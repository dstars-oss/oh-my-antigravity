//! A self-contained Windows process tree. No real Antigravity or proxy is needed.
use std::{
    env, fs,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const PROXY: &str = "http://127.0.0.1:18971";
const CHILD_STDOUT: &str = "Child stdout should be detached";

fn wait_for_file(path: &Path, timeout: Duration) -> String {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if let Ok(content) = fs::read_to_string(path)
            && !content.is_empty()
        {
            return content;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("timed out waiting for {}", path.display());
}

fn remove_file_eventually(path: &Path, timeout: Duration) {
    let start = Instant::now();
    loop {
        match fs::remove_file(path) {
            Ok(()) => return,
            Err(err) if start.elapsed() < timeout => {
                let _ = err;
                thread::sleep(Duration::from_millis(50));
            }
            Err(err) => panic!("failed to remove {}: {err}", path.display()),
        }
    }
}

fn main() {
    let me = env::current_exe().unwrap();
    let dir = me.parent().unwrap();
    if env::var_os("VERIFY_EXISTING_INSTANCE").is_some() {
        panic!("the launcher started an already-running image");
    }
    if me.ends_with("language_server.exe") {
        thread::sleep(Duration::from_millis(1800));
        return;
    }
    if me
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .starts_with("mock-desktop-")
    {
        assert_eq!(
            env::args().nth(1).unwrap(),
            format!("--proxy-server={PROXY}")
        );
        assert_eq!(
            env::args().nth(2).unwrap(),
            "--proxy-bypass-list=localhost;.test;[::1]"
        );
        println!("{CHILD_STDOUT}");
        let done = env::var_os("DONE_FILE").map(std::path::PathBuf::from);
        if env::var_os("CHECK_REMOVAL").is_some() {
            for key in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"] {
                assert!(env::var_os(key).is_none());
            }
            if let Some(path) = done {
                fs::write(path, "removed").unwrap();
            }
            return;
        }
        let mut server = Command::new(dir.join("language_server.exe"));
        if env::var_os("DROP_HTTPS").is_some() {
            server.env_remove("HTTPS_PROXY");
        }
        assert!(server.status().unwrap().success());
        if let Some(path) = done {
            fs::write(path, "done").unwrap();
        }
        return;
    }

    let duplicate = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--antigravity-exe"])
        .arg(&me)
        .env("VERIFY_EXISTING_INSTANCE", "1")
        .output()
        .unwrap();
    assert!(
        !duplicate.status.success()
            && String::from_utf8_lossy(&duplicate.stderr).contains("already running"),
        "{duplicate:?}"
    );

    let id = std::process::id();
    let scratch = dir.join(format!("AntigravityPlus test {id}"));
    fs::create_dir(&scratch).unwrap();
    let backend = scratch.join("language_server.exe");
    fs::copy(&me, &backend).unwrap();

    let launch = |desktop: &Path, done: &Path| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"));
        command
            .args(["launch", "--antigravity-exe"])
            .arg(desktop)
            .args(["--proxy", PROXY, "--no-proxy", "localhost, .test, ::1"])
            .env("http_proxy", "http://127.0.0.1:1")
            .env("https_proxy", "http://127.0.0.1:1")
            .env("all_proxy", "http://127.0.0.1:1")
            .env("no_proxy", "*")
            .env("DONE_FILE", done)
            .env_remove("DROP_HTTPS")
            .env_remove("CHECK_REMOVAL");
        command
    };

    let desktop_ok = scratch.join(format!("mock-desktop-{id}-ok.exe"));
    let done_ok = scratch.join("ok.done");
    fs::copy(&me, &desktop_ok).unwrap();
    let ok = launch(&desktop_ok, &done_ok).output().unwrap();
    let ok_stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(ok.status.success(), "{ok:?}");
    assert!(ok_stdout.contains("verified in language_server.exe"));
    assert!(ok_stdout.contains("--proxy-bypass-list=localhost;.test;[::1]"));
    assert!(!ok_stdout.contains(CHILD_STDOUT));

    let desktop_missing = scratch.join(format!("mock-desktop-{id}-missing.exe"));
    let done_missing = scratch.join("missing.done");
    fs::copy(&me, &desktop_missing).unwrap();
    let missing = launch(&desktop_missing, &done_missing)
        .env("DROP_HTTPS", "1")
        .output()
        .unwrap();
    assert!(!missing.status.success(), "{missing:?}");
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("HTTPS_PROXY"),
        "{missing:?}"
    );

    let desktop_removed = scratch.join(format!("mock-desktop-{id}-removed.exe"));
    let done_removed = scratch.join("removed.done");
    fs::copy(&me, &desktop_removed).unwrap();
    let removed = launch(&desktop_removed, &done_removed)
        .env("CHECK_REMOVAL", "1")
        .arg("--no-env")
        .output()
        .unwrap();
    let removed_stdout = String::from_utf8_lossy(&removed.stdout);
    assert!(removed.status.success(), "{removed:?}");
    assert!(!removed_stdout.contains(CHILD_STDOUT));
    assert_eq!(
        wait_for_file(&done_removed, Duration::from_secs(5)),
        "removed"
    );

    assert_eq!(wait_for_file(&done_ok, Duration::from_secs(5)), "done");
    assert_eq!(wait_for_file(&done_missing, Duration::from_secs(5)), "done");

    for path in [
        &done_ok,
        &done_missing,
        &done_removed,
        &desktop_ok,
        &desktop_missing,
        &desktop_removed,
        &backend,
    ] {
        remove_file_eventually(path, Duration::from_secs(5));
    }
    fs::remove_dir(scratch).unwrap();
    println!(
        "Verified duplicate prevention, bypass list, detached stdio, child inheritance, missing-variable detection and --no-env."
    );
}
