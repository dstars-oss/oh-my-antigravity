use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize, IPersistFile,
};
use windows::Win32::System::Threading::{GetStartupInfoW, STARTF_TITLEISLINKNAME, STARTUPINFOW};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW, SW_SHOWMINNOACTIVE};
use windows::core::{HSTRING, Interface, w};

use crate::{BYPASS, Settings, icon, local_app_data};

const NAME: &str = "AntigravityPlus";
const PROGRAM: &str = env!("CARGO_PKG_NAME");

pub fn run(settings: Settings, output_dir: Option<PathBuf>) -> Result<()> {
    let app = settings.executable()?;
    let (dir, menu) = match output_dir {
        Some(dir) => {
            let path = std::path::absolute(dir)?;
            (path.clone(), path)
        }
        None => (
            local_app_data()?.join(PROGRAM),
            PathBuf::from(env::var_os("APPDATA").context("APPDATA is not set")?)
                .join(r"Microsoft\Windows\Start Menu\Programs"),
        ),
    };
    let installed = dir.join(format!("{PROGRAM}.exe"));
    let icon_path = dir.join(format!("{NAME}.ico"));
    let shortcut = menu.join(format!("{NAME}.lnk"));
    let args = shortcut_args(&settings, &app)?;

    println!("Install: {}", installed.display());
    println!("Shortcut: {}", shortcut.display());
    println!("Arguments: {args}");
    println!("Icon source: {}", app.display());
    println!("Icon: {},0", icon_path.display());
    if settings.dry_run {
        return Ok(());
    }

    let bytes = icon::extract(&app)
        .with_context(|| format!("cannot extract icon from {}", app.display()))?;
    let source = env::current_exe()?;
    fs::create_dir_all(&dir)?;
    fs::create_dir_all(&menu)?;
    if !installed.exists() || installed.canonicalize()? != source.canonicalize()? {
        fs::copy(&source, &installed)
            .with_context(|| format!("cannot install {}", installed.display()))?;
    }
    fs::write(&icon_path, bytes).context("cannot save AntigravityPlus.ico")?;
    create_shortcut(&shortcut, &installed, &args, &dir, &icon_path)
        .context("cannot save AntigravityPlus.lnk")?;
    println!("Created {}.", shortcut.display());
    Ok(())
}

fn shortcut_args(settings: &Settings, app: &Path) -> Result<String> {
    let mut args = format!("launch --proxy {}", quote_windows_arg(&settings.proxy));
    if settings.no_proxy != BYPASS {
        args.push_str(" --no-proxy ");
        args.push_str(&quote_windows_arg(&settings.no_proxy));
    }
    if settings.antigravity_exe.is_some() {
        args.push_str(" --antigravity-exe ");
        args.push_str(&quote_windows_arg(
            app.to_str().context("invalid executable path")?,
        ));
    }
    Ok(args)
}

fn quote_windows_arg(arg: &str) -> String {
    if arg.is_empty() {
        return "\"\"".to_string();
    }

    if !arg.chars().any(|c| c == '"' || c.is_whitespace()) {
        return arg.to_string();
    }

    let mut quoted = String::from("\"");
    let mut backslashes = 0;

    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            _ => {
                quoted.push_str(&"\\".repeat(backslashes));
                backslashes = 0;
                quoted.push(ch);
            }
        }
    }

    quoted.push_str(&"\\".repeat(backslashes * 2));
    quoted.push('"');
    quoted
}

struct ComApartment;
impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn create_shortcut(path: &Path, target: &Path, args: &str, dir: &Path, icon: &Path) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _apartment = ComApartment;
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(target))?;
        link.SetArguments(&HSTRING::from(args))?;
        link.SetWorkingDirectory(&HSTRING::from(dir))?;
        link.SetIconLocation(&HSTRING::from(icon), 0)?;
        link.SetShowCmd(SW_SHOWMINNOACTIVE)?;
        link.cast::<IPersistFile>()?
            .Save(&HSTRING::from(path), true)?;
    }
    Ok(())
}

pub fn show_shortcut_error(message: &str) {
    let mut info = STARTUPINFOW::default();
    unsafe {
        GetStartupInfoW(&mut info);
        if info.dwFlags.contains(STARTF_TITLEISLINKNAME) {
            let _ = MessageBoxW(
                None,
                &HSTRING::from(message),
                w!("AntigravityPlus"),
                MB_ICONERROR,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Cli};
    use clap::Parser;

    #[test]
    fn default_shortcut_needs_no_installation_specific_path() {
        let Some(Action::Install { settings: cfg, .. }) =
            Cli::parse_from(["app", "install"]).action
        else {
            unreachable!()
        };
        assert_eq!(
            shortcut_args(&cfg, Path::new("unused")).unwrap(),
            "launch --proxy http://127.0.0.1:7897"
        );
    }

    #[test]
    fn shortcut_keeps_overrides_with_spaces() {
        let Some(Action::Install { settings: cfg, .. }) = Cli::parse_from([
            "app",
            "install",
            "--proxy",
            "http://localhost:8181",
            "--no-proxy",
            "localhost, .test",
            "--antigravity-exe",
            "relative.exe",
        ])
        .action
        else {
            unreachable!()
        };
        assert_eq!(
            shortcut_args(&cfg, Path::new(r"D:\Test App\Antigravity.exe")).unwrap(),
            r#"launch --proxy http://localhost:8181 --no-proxy "localhost, .test" --antigravity-exe "D:\Test App\Antigravity.exe""#
        );
    }
}
