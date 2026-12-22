use std::mem::{offset_of, size_of, size_of_val};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use windows::Wdk::System::Threading::{NtQueryInformationProcess, ProcessBasicInformation};
use windows::Win32::Foundation::ERROR_NO_MORE_FILES;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    OpenProcess, PEB, PROCESS_BASIC_INFORMATION, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
    RTL_USER_PROCESS_PARAMETERS,
};
use windows::core::Owned;

const SERVER: &str = "language_server.exe";

fn session_id(pid: u32) -> Result<u32> {
    let mut session = 0;
    unsafe { ProcessIdToSessionId(pid, &mut session)? };
    Ok(session)
}

pub fn find(image: &str, parent: Option<u32>) -> Result<Option<u32>> {
    let session = session_id(std::process::id())?;
    let snapshot = unsafe { Owned::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?) };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    unsafe { Process32FirstW(*snapshot, &mut entry)? };
    loop {
        if parent.is_none_or(|pid| entry.th32ParentProcessID == pid) {
            let name = entry
                .szExeFile
                .split(|&ch| ch == 0)
                .next()
                .unwrap_or_default();
            if String::from_utf16_lossy(name).eq_ignore_ascii_case(image)
                && session_id(entry.th32ProcessID).ok() == Some(session)
            {
                return Ok(Some(entry.th32ProcessID));
            }
        }
        if let Err(err) = unsafe { Process32NextW(*snapshot, &mut entry) } {
            if err.code() == ERROR_NO_MORE_FILES.to_hresult() {
                return Ok(None);
            }
            return Err(err.into());
        }
    }
}

pub fn verify_server(app: &mut Child, expected: &[(&str, &str)], timeout: Duration) -> Result<u32> {
    let start = Instant::now();
    let mut candidate = None;
    while start.elapsed() < timeout {
        if let Some(status) = app.try_wait()? {
            bail!("Antigravity exited before the proxy environment could be verified ({status}).");
        }
        match find(SERVER, Some(app.id()))? {
            Some(pid) => {
                let (last, since) = candidate.get_or_insert((pid, Instant::now()));
                if *last != pid {
                    candidate = Some((pid, Instant::now()));
                } else if since.elapsed() >= Duration::from_secs(1) {
                    let block = server_environment(pid, app.id())
                        .with_context(|| format!("cannot verify {SERVER} (PID {pid})"))?;
                    let missing = mismatches(&block, expected);
                    ensure!(
                        missing.is_empty(),
                        "{SERVER} has missing or incorrect variables: {}",
                        missing.join(", ")
                    );
                    return Ok(pid);
                }
            }
            None => candidate = None,
        }
        thread::sleep(Duration::from_millis(150));
    }
    bail!(
        "No stable {SERVER} child found within {} ms. Check Antigravity startup.",
        timeout.as_millis()
    )
}

fn mismatches<'a>(block: &str, expected: &[(&'a str, &str)]) -> Vec<&'a str> {
    expected
        .iter()
        .filter_map(|&(key, value)| {
            let found = block
                .split('\0')
                .filter_map(|line| line.split_once('='))
                .any(|(name, actual)| key.eq_ignore_ascii_case(name) && value == actual);
            (!found).then_some(key)
        })
        .collect()
}

// Inspect only the newly launched desktop's direct backend. Never log the
// environment block: unrelated entries can include private credentials.
fn server_environment(pid: u32, parent: u32) -> Result<String> {
    ensure!(
        cfg!(target_pointer_width = "64"),
        "use a 64-bit build for environment verification"
    );
    let server = unsafe {
        Owned::new(OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
            false,
            pid,
        )?)
    };
    let mut info = PROCESS_BASIC_INFORMATION::default();
    let status = unsafe {
        NtQueryInformationProcess(
            *server,
            ProcessBasicInformation,
            (&raw mut info).cast(),
            size_of_val(&info) as u32,
            std::ptr::null_mut(),
        )
    };
    ensure!(
        status.0 >= 0,
        "cannot query process information ({status:?})"
    );
    ensure!(
        info.InheritedFromUniqueProcessId == parent as usize,
        "backend parent changed"
    );

    let read_ptr = |address: usize| -> Result<usize> {
        let mut value = 0usize;
        unsafe {
            ReadProcessMemory(
                *server,
                address as _,
                (&raw mut value).cast(),
                size_of::<usize>(),
                None,
            )?
        };
        Ok(value)
    };
    let params = read_ptr(info.PebBaseAddress as usize + offset_of!(PEB, ProcessParameters))?;
    // In 64-bit Windows the Environment pointer immediately follows the
    // public RTL_USER_PROCESS_PARAMETERS prefix (through CommandLine).
    let mut address = read_ptr(params + size_of::<RTL_USER_PROCESS_PARAMETERS>())?;
    let mut block = Vec::new();
    while block.len() < 128 * 1024 {
        // Never span a page boundary: the last readable page may contain the terminator.
        let mut page = [0u16; 2048];
        let bytes = size_of_val(&page) - address % size_of_val(&page);
        unsafe { ReadProcessMemory(*server, address as _, page.as_mut_ptr().cast(), bytes, None)? };
        let from = block.len().saturating_sub(1);
        block.extend_from_slice(&page[..bytes / 2]);
        if let Some(end) = block[from..].windows(2).position(|pair| pair == [0, 0]) {
            return Ok(String::from_utf16_lossy(&block[..from + end]));
        }
        address += bytes;
    }
    bail!("backend environment exceeds the 256 KiB verification limit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_names_case_insensitively_but_match_entire_values() {
        let block = "https_proxy=http://host:1234\0NO_PROXY=localhost\0";
        let expected = [
            ("HTTPS_PROXY", "http://host:1234"),
            ("HTTP_PROXY", "http://host:1234"),
            ("NO_PROXY", "local"),
        ];
        assert_eq!(mismatches(block, &expected), ["HTTP_PROXY", "NO_PROXY"]);
    }
}
