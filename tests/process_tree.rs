//! A self-contained Windows process tree. No real Antigravity or proxy is needed.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const PROXY: &str = "http://127.0.0.1:18971";
const CHILD_STDOUT: &str = "Child stdout should be detached";
const PROXY_ENV_KEYS: [&str; 4] = ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"];

struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn create(path: PathBuf) -> Self {
        fs::create_dir(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        if let Err(err) = remove_dir_all_eventually(&self.path, Duration::from_secs(5)) {
            if thread::panicking() {
                eprintln!("warning: failed to clean up {}: {err}", self.path.display());
            } else {
                panic!("failed to remove {}: {err}", self.path.display());
            }
        }
    }
}

fn toml_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn toml_path(path: &Path) -> String {
    toml_string(&path.to_string_lossy())
}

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

fn remove_dir_all_eventually(path: &Path, timeout: Duration) -> std::io::Result<()> {
    let start = Instant::now();
    loop {
        match fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) if start.elapsed() < timeout => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(err) => return Err(err),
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
        println!("{CHILD_STDOUT}");
        let done = env::var_os("DONE_FILE").map(PathBuf::from);
        if env::var_os("CHECK_DISABLED").is_some() {
            let extra_args: Vec<String> = env::args().skip(1).collect();
            assert!(
                extra_args.is_empty(),
                "expected no proxy arguments when proxy.enabled = false, got {extra_args:?}"
            );
            for key in PROXY_ENV_KEYS {
                assert!(
                    env::var_os(key).is_none(),
                    "{key} should not be injected when proxy.enabled = false"
                );
            }
            if let Some(path) = done {
                fs::write(path, "disabled").unwrap();
            }
            return;
        }

        assert_eq!(
            env::args().nth(1).unwrap(),
            format!("--proxy-server={PROXY}")
        );
        assert_eq!(
            env::args().nth(2).unwrap(),
            "--proxy-bypass-list=localhost;.test;[::1]"
        );

        if env::var_os("CHECK_REMOVAL").is_some() {
            for key in PROXY_ENV_KEYS {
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

    let id = std::process::id();
    let scratch = ScratchDir::create(dir.join(format!("AntigravityPlus test {id}")));
    let scratch_dir = scratch.path();
    let backend = scratch_dir.join("language_server.exe");
    fs::copy(&me, &backend).unwrap();

    // 1. Duplicate running instance detection via config file.
    let duplicate_cfg = scratch_dir.join("duplicate.toml");
    fs::write(
        &duplicate_cfg,
        format!("[antigravity]\nexe = {}\n", toml_path(&me)),
    )
    .unwrap();
    let duplicate = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&duplicate_cfg)
        .env("VERIFY_EXISTING_INSTANCE", "1")
        .output()
        .unwrap();
    assert!(
        !duplicate.status.success()
            && String::from_utf8_lossy(&duplicate.stderr).contains("already running"),
        "{duplicate:?}"
    );

    let launch_with_config = |config: &Path, done: &Path| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"));
        command
            .args(["launch", "--config"])
            .arg(config)
            .env("http_proxy", "http://127.0.0.1:1")
            .env("https_proxy", "http://127.0.0.1:1")
            .env("all_proxy", "http://127.0.0.1:1")
            .env("no_proxy", "*")
            .env("DONE_FILE", done)
            .env_remove("DROP_HTTPS")
            .env_remove("CHECK_REMOVAL")
            .env_remove("CHECK_DISABLED");
        command
    };

    // 2. Normal launch with TOML config (relative exe path + no_proxy array).
    let desktop_ok_name = format!("mock-desktop-{id}-ok.exe");
    let desktop_ok = scratch_dir.join(&desktop_ok_name);
    let done_ok = scratch_dir.join("ok.done");
    let cfg_ok = scratch_dir.join("ok.toml");
    fs::copy(&me, &desktop_ok).unwrap();
    fs::write(
        &cfg_ok,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nno_proxy = [\"localhost\", \".test\", \"::1\"]\ninject_env = true\n",
            toml_string(&desktop_ok_name),
            toml_string(PROXY),
        ),
    )
    .unwrap();
    let ok = launch_with_config(&cfg_ok, &done_ok).output().unwrap();
    let ok_stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(ok.status.success(), "{ok:?}");
    assert!(
        ok_stdout.contains("verified in language_server.exe"),
        "{ok:?}"
    );
    assert!(
        ok_stdout.contains("--proxy-bypass-list=localhost;.test;[::1]"),
        "{ok:?}"
    );
    assert!(!ok_stdout.contains(CHILD_STDOUT), "{ok:?}");

    // 3. Missing HTTPS_PROXY detection in language_server.exe.
    let desktop_missing = scratch_dir.join(format!("mock-desktop-{id}-missing.exe"));
    let done_missing = scratch_dir.join("missing.done");
    let cfg_missing = scratch_dir.join("missing.toml");
    fs::copy(&me, &desktop_missing).unwrap();
    fs::write(
        &cfg_missing,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nno_proxy = \"localhost, .test, ::1\"\n",
            toml_path(&desktop_missing),
            toml_string(PROXY),
        ),
    )
    .unwrap();
    let missing = launch_with_config(&cfg_missing, &done_missing)
        .env("DROP_HTTPS", "1")
        .output()
        .unwrap();
    assert!(!missing.status.success(), "{missing:?}");
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("HTTPS_PROXY"),
        "{missing:?}"
    );

    // 4. inject_env = false removes inherited proxy env vars while keeping Chromium proxy flags.
    let desktop_removed = scratch_dir.join(format!("mock-desktop-{id}-removed.exe"));
    let done_removed = scratch_dir.join("removed.done");
    let cfg_removed = scratch_dir.join("removed.toml");
    fs::copy(&me, &desktop_removed).unwrap();
    fs::write(
        &cfg_removed,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nno_proxy = \"localhost, .test, ::1\"\ninject_env = false\n",
            toml_path(&desktop_removed),
            toml_string(PROXY),
        ),
    )
    .unwrap();
    let removed = launch_with_config(&cfg_removed, &done_removed)
        .env("CHECK_REMOVAL", "1")
        .output()
        .unwrap();
    let removed_stdout = String::from_utf8_lossy(&removed.stdout);
    assert!(removed.status.success(), "{removed:?}");
    assert!(!removed_stdout.contains(CHILD_STDOUT), "{removed:?}");
    assert_eq!(
        wait_for_file(&done_removed, Duration::from_secs(5)),
        "removed"
    );

    // 5. enabled = false omits Chromium proxy flags and does not inject proxy env vars.
    let desktop_disabled = scratch_dir.join(format!("mock-desktop-{id}-disabled.exe"));
    let done_disabled = scratch_dir.join("disabled.done");
    let cfg_disabled = scratch_dir.join("disabled.toml");
    fs::copy(&me, &desktop_disabled).unwrap();
    fs::write(
        &cfg_disabled,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nenabled = false\nserver = {}\nno_proxy = [\"localhost\", \".test\", \"::1\"]\n",
            toml_path(&desktop_disabled),
            toml_string(PROXY),
        ),
    )
    .unwrap();
    let mut disabled_cmd = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"));
    disabled_cmd
        .arg("--config")
        .arg(&cfg_disabled)
        .env("DONE_FILE", &done_disabled)
        .env("CHECK_DISABLED", "1")
        .env_remove("DROP_HTTPS")
        .env_remove("CHECK_REMOVAL");
    for key in PROXY_ENV_KEYS {
        disabled_cmd.env_remove(key);
    }
    let disabled = disabled_cmd.output().unwrap();
    let disabled_stdout = String::from_utf8_lossy(&disabled.stdout);
    assert!(disabled.status.success(), "{disabled:?}");
    assert!(disabled_stdout.contains("Proxy: disabled"), "{disabled:?}");
    assert!(!disabled_stdout.contains(CHILD_STDOUT), "{disabled:?}");
    assert!(!disabled_stdout.contains("--proxy-server"), "{disabled:?}");
    assert!(
        !disabled_stdout.contains("--proxy-bypass-list"),
        "{disabled:?}"
    );
    assert_eq!(
        wait_for_file(&done_disabled, Duration::from_secs(5)),
        "disabled"
    );

    // 6. Error handling: missing --config file and unknown TOML field.
    let nonexistent_cfg = scratch_dir.join("does-not-exist.toml");
    let missing_file = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&nonexistent_cfg)
        .output()
        .unwrap();
    assert!(!missing_file.status.success(), "{missing_file:?}");
    assert!(
        !String::from_utf8_lossy(&missing_file.stderr)
            .trim()
            .is_empty(),
        "{missing_file:?}"
    );

    let unknown_cfg = scratch_dir.join("unknown.toml");
    fs::write(
        &unknown_cfg,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nunexpected_key = true\n",
            toml_path(&desktop_ok),
            toml_string(PROXY),
        ),
    )
    .unwrap();
    let unknown_field = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "-c"])
        .arg(&unknown_cfg)
        .output()
        .unwrap();
    assert!(!unknown_field.status.success(), "{unknown_field:?}");
    assert!(
        String::from_utf8_lossy(&unknown_field.stderr).contains("unexpected_key"),
        "{unknown_field:?}"
    );

    assert_eq!(wait_for_file(&done_ok, Duration::from_secs(5)), "done");
    assert_eq!(wait_for_file(&done_missing, Duration::from_secs(5)), "done");

    drop(scratch);
    println!(
        "Verified config-driven duplicate prevention, bypass list, detached stdio, child inheritance, missing-variable detection, inject_env=false, proxy.enabled=false, and config errors."
    );
}
