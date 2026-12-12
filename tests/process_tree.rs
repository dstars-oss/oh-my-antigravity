//! A self-contained Windows process tree. No real Antigravity or proxy is needed.
use std::{env, fs, process::Command, thread, time::Duration};

const PROXY: &str = "http://127.0.0.1:18971";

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
        if env::var_os("CHECK_REMOVAL").is_some() {
            for key in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"] {
                assert!(env::var_os(key).is_none());
            }
            println!("Removed inherited variables");
            return;
        }
        let mut server = Command::new(dir.join("language_server.exe"));
        if env::var_os("DROP_HTTPS").is_some() {
            server.env_remove("HTTPS_PROXY");
        }
        assert!(server.status().unwrap().success());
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
    let desktop = scratch.join(format!("mock-desktop-{id}.exe"));
    let backend = scratch.join("language_server.exe");
    fs::copy(&me, &desktop).unwrap();
    fs::copy(&me, &backend).unwrap();

    let launch = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"));
        command
            .args(["launch", "--antigravity-exe"])
            .arg(&desktop)
            .args(["--proxy", PROXY, "--no-proxy", "localhost,.test"])
            .env("http_proxy", "http://127.0.0.1:1")
            .env("https_proxy", "http://127.0.0.1:1")
            .env("all_proxy", "http://127.0.0.1:1")
            .env("no_proxy", "*")
            .env_remove("DROP_HTTPS")
            .env_remove("CHECK_REMOVAL");
        command
    };

    let ok = launch().output().unwrap();
    assert!(ok.status.success(), "{ok:?}");
    assert!(String::from_utf8_lossy(&ok.stdout).contains("verified in language_server.exe"));
    let missing = launch().env("DROP_HTTPS", "1").output().unwrap();
    assert!(!missing.status.success(), "{missing:?}");
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("HTTPS_PROXY"),
        "{missing:?}"
    );
    let removed = launch()
        .env("CHECK_REMOVAL", "1")
        .arg("--no-env")
        .output()
        .unwrap();
    assert!(
        removed.status.success()
            && String::from_utf8_lossy(&removed.stdout).contains("Removed inherited variables"),
        "{removed:?}"
    );

    fs::remove_file(backend).unwrap();
    fs::remove_file(desktop).unwrap();
    fs::remove_dir(scratch).unwrap();
    println!(
        "Verified duplicate prevention, child inheritance, missing-variable detection and --no-env."
    );
}
