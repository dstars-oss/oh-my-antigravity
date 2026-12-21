//! A self-contained Windows process tree. No real Antigravity or proxy is needed.
use std::{
    env, fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const PROXY: &str = "http://127.0.0.1:18971";
const CHILD_STDOUT: &str = "Child stdout should be detached";
const PROXY_ENV_KEYS: [&str; 4] = ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"];
const MOCK_WS_ACCEPT: &str = "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=";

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

fn read_http_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut tmp).unwrap();
        assert!(n > 0, "unexpected EOF while reading HTTP request");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
    };
    let headers = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let leftover = buf[header_end + 4..].to_vec();
    (headers, leftover)
}

fn read_exact_from_buf(
    stream: &mut TcpStream,
    buf: &mut Vec<u8>,
    pos: &mut usize,
    dest: &mut [u8],
) {
    let mut filled = 0;
    while filled < dest.len() {
        let avail = buf.len() - *pos;
        if avail > 0 {
            let take = avail.min(dest.len() - filled);
            dest[filled..filled + take].copy_from_slice(&buf[*pos..*pos + take]);
            *pos += take;
            filled += take;
            if *pos == buf.len() {
                buf.clear();
                *pos = 0;
            }
            continue;
        }
        let mut tmp = [0u8; 4096];
        let n = stream.read(&mut tmp).unwrap();
        assert!(n > 0, "unexpected EOF while reading WebSocket frame");
        buf.extend_from_slice(&tmp[..n]);
    }
}

fn read_ws_client_frame(
    stream: &mut TcpStream,
    buf: &mut Vec<u8>,
    pos: &mut usize,
) -> (u8, String) {
    let mut hdr = [0u8; 2];
    read_exact_from_buf(stream, buf, pos, &mut hdr);
    let opcode = hdr[0] & 0x0F;
    let masked = (hdr[1] & 0x80) != 0;
    assert!(masked, "client WebSocket frame must be masked");
    let len7 = hdr[1] & 0x7F;
    let payload_len = match len7 {
        0..=125 => usize::from(len7),
        126 => {
            let mut ext = [0u8; 2];
            read_exact_from_buf(stream, buf, pos, &mut ext);
            usize::from(u16::from_be_bytes(ext))
        }
        127 => {
            let mut ext = [0u8; 8];
            read_exact_from_buf(stream, buf, pos, &mut ext);
            usize::try_from(u64::from_be_bytes(ext)).unwrap()
        }
        _ => unreachable!(),
    };
    let mut mask = [0u8; 4];
    read_exact_from_buf(stream, buf, pos, &mut mask);
    let mut payload = vec![0u8; payload_len];
    read_exact_from_buf(stream, buf, pos, &mut payload);
    for (idx, byte) in payload.iter_mut().enumerate() {
        *byte ^= mask[idx & 3];
    }
    (opcode, String::from_utf8(payload).unwrap_or_default())
}

fn send_ws_server_text(stream: &mut TcpStream, text: &str) {
    let payload = text.as_bytes();
    let mut frame = Vec::with_capacity(payload.len() + 10);
    frame.push(0x81);
    if payload.len() <= 125 {
        frame.push(payload.len() as u8);
    } else if payload.len() <= u16::MAX as usize {
        frame.push(126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        frame.push(127);
        frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(payload);
    stream.write_all(&frame).unwrap();
    stream.flush().unwrap();
}

fn run_mock_inspector(port: u16) -> String {
    let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)).unwrap();

    // 1. Serve /json/list
    let (mut http_stream, _) = listener.accept().unwrap();
    http_stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let (req_headers, _) = read_http_request(&mut http_stream);
    assert!(
        req_headers.starts_with("GET /json/list HTTP/1.1"),
        "unexpected inspector HTTP request: {req_headers:?}"
    );
    let body = format!(
        r#"[{{"id":"mock-target","type":"node","webSocketDebuggerUrl":"ws://127.0.0.1:{port}/mock-target"}}]"#
    );
    let response = format!(
        "HTTP/1.0 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    http_stream.write_all(response.as_bytes()).unwrap();
    http_stream.flush().unwrap();
    // Electron keeps /json/list open even when the client asks for Connection: close.
    let (mut ws_stream, _) = listener.accept().unwrap();
    drop(http_stream);
    ws_stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let (ws_headers, mut buf) = read_http_request(&mut ws_stream);
    assert!(
        ws_headers.starts_with("GET /mock-target HTTP/1.1"),
        "unexpected inspector WS request: {ws_headers:?}"
    );
    let upgrade = format!(
        "HTTP/1.1 101 Switching Protocols\r\n\
Upgrade: websocket\r\n\
Connection: Upgrade\r\n\
Sec-WebSocket-Accept: {MOCK_WS_ACCEPT}\r\n\r\n"
    );
    ws_stream.write_all(upgrade.as_bytes()).unwrap();
    ws_stream.flush().unwrap();

    let mut pos = 0usize;
    let mut captured_eval = None;
    let mut resumed = false;

    loop {
        let (opcode, msg) = read_ws_client_frame(&mut ws_stream, &mut buf, &mut pos);
        if opcode == 0x8 {
            break;
        }
        assert_eq!(opcode, 0x1, "unexpected WS opcode {opcode}");
        if msg.contains("\"Debugger.enable\"") {
            send_ws_server_text(&mut ws_stream, r#"{"id":1,"result":{"debuggerId":"mock"}}"#);
        } else if msg.contains("\"Runtime.runIfWaitingForDebugger\"") {
            send_ws_server_text(&mut ws_stream, r#"{"id":2,"result":{}}"#);
            send_ws_server_text(
                &mut ws_stream,
                r#"{"method":"Debugger.paused","params":{"callFrames":[{"callFrameId":"frame-0"}],"reason":"Break on start"}}"#,
            );
        } else if msg.contains("\"Debugger.evaluateOnCallFrame\"")
            || msg.contains("\"Runtime.evaluate\"")
        {
            captured_eval = Some(msg);
            send_ws_server_text(
                &mut ws_stream,
                r#"{"id":3,"result":{"result":{"type":"string","value":"ok"}}}"#,
            );
        } else if msg.contains("\"Debugger.resume\"") {
            resumed = true;
            send_ws_server_text(&mut ws_stream, r#"{"id":4,"result":{}}"#);
        }
    }

    assert!(resumed, "launcher never sent Debugger.resume");
    captured_eval.expect("launcher never evaluated font payload")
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
        let extra_args: Vec<String> = env::args().skip(1).collect();

        if env::var_os("CHECK_MOCK_INSPECTOR").is_some() {
            let port: u16 = extra_args
                .iter()
                .find_map(|arg| arg.strip_prefix("--inspect-brk=127.0.0.1:"))
                .expect("expected --inspect-brk=127.0.0.1:<port> argument")
                .parse()
                .expect("invalid inspector port");
            let captured = run_mock_inspector(port);
            if let Some(path) = done {
                fs::write(path, format!("resumed\n{captured}")).unwrap();
            }
            return;
        }

        if env::var_os("CHECK_DISABLED").is_some() {
            assert!(
                extra_args.is_empty(),
                "expected no proxy or inspector arguments when both proxy and font are disabled, got {extra_args:?}"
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
            extra_args.first().map(String::as_str),
            Some(format!("--proxy-server={PROXY}").as_str())
        );
        assert_eq!(
            extra_args.get(1).map(String::as_str),
            Some("--proxy-bypass-list=localhost;.test;[::1]")
        );
        assert!(
            !extra_args
                .iter()
                .any(|arg| arg.starts_with("--inspect-brk")),
            "unexpected --inspect-brk when font.enabled = false: {extra_args:?}"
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
        format!(
            "[antigravity]\nexe = {}\n\n[font]\nenabled = false\n",
            toml_path(&me)
        ),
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
            .env_remove("CHECK_DISABLED")
            .env_remove("CHECK_MOCK_INSPECTOR");
        command
    };

    // 2. Normal launch with TOML config (relative exe path + no_proxy array; font disabled for proxy-only mock).
    let desktop_ok_name = format!("mock-desktop-{id}-ok.exe");
    let desktop_ok = scratch_dir.join(&desktop_ok_name);
    let done_ok = scratch_dir.join("ok.done");
    let cfg_ok = scratch_dir.join("ok.toml");
    fs::copy(&me, &desktop_ok).unwrap();
    fs::write(
        &cfg_ok,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nno_proxy = [\"localhost\", \".test\", \"::1\"]\ninject_env = true\n\n[font]\nenabled = false\n",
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
    assert!(ok_stdout.contains("Font: disabled"), "{ok:?}");
    assert!(!ok_stdout.contains(CHILD_STDOUT), "{ok:?}");

    // 3. Missing HTTPS_PROXY detection in language_server.exe.
    let desktop_missing = scratch_dir.join(format!("mock-desktop-{id}-missing.exe"));
    let done_missing = scratch_dir.join("missing.done");
    let cfg_missing = scratch_dir.join("missing.toml");
    fs::copy(&me, &desktop_missing).unwrap();
    fs::write(
        &cfg_missing,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nno_proxy = \"localhost, .test, ::1\"\n\n[font]\nenabled = false\n",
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
            "[antigravity]\nexe = {}\n\n[proxy]\nserver = {}\nno_proxy = \"localhost, .test, ::1\"\ninject_env = false\n\n[font]\nenabled = false\n",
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

    // 5. proxy.enabled = false and font.enabled = false omit proxy flags, env vars, and --inspect-brk.
    let desktop_disabled = scratch_dir.join(format!("mock-desktop-{id}-disabled.exe"));
    let done_disabled = scratch_dir.join("disabled.done");
    let cfg_disabled = scratch_dir.join("disabled.toml");
    fs::copy(&me, &desktop_disabled).unwrap();
    fs::write(
        &cfg_disabled,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nenabled = false\nserver = {}\nno_proxy = [\"localhost\", \".test\", \"::1\"]\n\n[font]\nenabled = false\n",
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
        .env_remove("CHECK_REMOVAL")
        .env_remove("CHECK_MOCK_INSPECTOR");
    for key in PROXY_ENV_KEYS {
        disabled_cmd.env_remove(key);
    }
    let disabled = disabled_cmd.output().unwrap();
    let disabled_stdout = String::from_utf8_lossy(&disabled.stdout);
    assert!(disabled.status.success(), "{disabled:?}");
    assert!(disabled_stdout.contains("Proxy: disabled"), "{disabled:?}");
    assert!(disabled_stdout.contains("Font: disabled"), "{disabled:?}");
    assert!(!disabled_stdout.contains(CHILD_STDOUT), "{disabled:?}");
    assert!(!disabled_stdout.contains("--proxy-server"), "{disabled:?}");
    assert!(
        !disabled_stdout.contains("--proxy-bypass-list"),
        "{disabled:?}"
    );
    assert!(!disabled_stdout.contains("--inspect-brk"), "{disabled:?}");
    assert_eq!(
        wait_for_file(&done_disabled, Duration::from_secs(5)),
        "disabled"
    );

    // 6. Omitting [font] applies the default UI and code fonts and resumes the child.
    let default_summary =
        "Font: HYTangMeiRen, HYTangMeiRen 55W / 13px (scale 0.928571) (mono: IntelHY)";
    let desktop_font_default = scratch_dir.join(format!("mock-desktop-{id}-font-default.exe"));
    let done_font_default = scratch_dir.join("font-default.done");
    let cfg_font_default = scratch_dir.join("font-default.toml");
    fs::copy(&me, &desktop_font_default).unwrap();
    fs::write(
        &cfg_font_default,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nenabled = false\n",
            toml_path(&desktop_font_default),
        ),
    )
    .unwrap();
    let font_default = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&cfg_font_default)
        .env("DONE_FILE", &done_font_default)
        .env("CHECK_MOCK_INSPECTOR", "1")
        .env_remove("DROP_HTTPS")
        .env_remove("CHECK_REMOVAL")
        .env_remove("CHECK_DISABLED")
        .output()
        .unwrap();
    let font_default_stdout = String::from_utf8_lossy(&font_default.stdout);
    assert!(font_default.status.success(), "{font_default:?}");
    assert!(
        font_default_stdout.contains(default_summary),
        "{font_default:?}"
    );
    assert!(
        font_default_stdout.contains("Font check: ok (injected via inspector, debugger closed)"),
        "{font_default:?}"
    );
    let captured_default = wait_for_file(&done_font_default, Duration::from_secs(5));
    assert!(
        captured_default.starts_with("resumed\n"),
        "{captured_default}"
    );
    assert!(
        captured_default.contains("HYTangMeiRen 55W"),
        "{captured_default}"
    );
    assert!(captured_default.contains("IntelHY"), "{captured_default}");
    assert!(
        captured_default.contains("--app-font-scale: 0.928571"),
        "{captured_default}"
    );
    assert!(
        captured_default.contains("--font-size: 13px"),
        "{captured_default}"
    );
    assert!(
        captured_default.contains("--font-weight-normal: 400 !important;"),
        "{captured_default}"
    );
    assert!(
        captured_default.contains("--agy-gsf-italic: italic !important;"),
        "{captured_default}"
    );
    assert!(
        captured_default.contains("font-variation-settings: normal !important;"),
        "{captured_default}"
    );

    // 7. Custom [font] (family, mono_family, "15px" size) injects expected CSS variables & scale.
    let desktop_font_custom = scratch_dir.join(format!("mock-desktop-{id}-font-custom.exe"));
    let done_font_custom = scratch_dir.join("font-custom.done");
    let cfg_font_custom = scratch_dir.join("font-custom.toml");
    fs::copy(&me, &desktop_font_custom).unwrap();
    fs::write(
        &cfg_font_custom,
        format!(
            "[antigravity]\nexe = {}\n\n[proxy]\nenabled = false\n\n[font]\nfamily = \"Cascadia Code\"\nmono_family = \"Fira Code\"\nsize = \"15px\"\n",
            toml_path(&desktop_font_custom),
        ),
    )
    .unwrap();
    let font_custom = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&cfg_font_custom)
        .env("DONE_FILE", &done_font_custom)
        .env("CHECK_MOCK_INSPECTOR", "1")
        .env_remove("DROP_HTTPS")
        .env_remove("CHECK_REMOVAL")
        .env_remove("CHECK_DISABLED")
        .output()
        .unwrap();
    let font_custom_stdout = String::from_utf8_lossy(&font_custom.stdout);
    assert!(font_custom.status.success(), "{font_custom:?}");
    assert!(
        font_custom_stdout
            .contains("Font: Cascadia Code / 15px (scale 1.071429) (mono: Fira Code)"),
        "{font_custom:?}"
    );
    assert!(
        font_custom_stdout.contains("Font check: ok (injected via inspector, debugger closed)"),
        "{font_custom:?}"
    );
    let captured_custom = wait_for_file(&done_font_custom, Duration::from_secs(5));
    assert!(
        captured_custom.starts_with("resumed\n"),
        "{captured_custom}"
    );
    assert!(
        captured_custom.contains("Cascadia Code"),
        "{captured_custom}"
    );
    assert!(captured_custom.contains("Fira Code"), "{captured_custom}");
    assert!(
        captured_custom.contains("--app-font-scale: 1.071429"),
        "{captured_custom}"
    );
    assert!(
        captured_custom.contains("--font-size: 15px"),
        "{captured_custom}"
    );

    // 8. --dry-run reports the same defaults without launching the process.
    let done_dry_run = scratch_dir.join("dry-run.done");
    let dry_run = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&cfg_font_default)
        .arg("--dry-run")
        .env("DONE_FILE", &done_dry_run)
        .env("CHECK_MOCK_INSPECTOR", "1")
        .output()
        .unwrap();
    let dry_run_stdout = String::from_utf8_lossy(&dry_run.stdout);
    assert!(dry_run.status.success(), "{dry_run:?}");
    assert!(dry_run_stdout.contains(default_summary), "{dry_run:?}");
    assert!(
        dry_run_stdout.contains("--inspect-brk=127.0.0.1:<port>"),
        "{dry_run:?}"
    );
    assert!(
        !done_dry_run.exists(),
        "--dry-run should not launch the target executable"
    );

    // 9. Error handling: missing --config file, unknown TOML field, invalid [font] size and family.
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

    let bad_font_size_cfg = scratch_dir.join("bad-font-size.toml");
    fs::write(
        &bad_font_size_cfg,
        format!(
            "[antigravity]\nexe = {}\n\n[font]\nsize = \"64px\"\n",
            toml_path(&desktop_ok),
        ),
    )
    .unwrap();
    let bad_font_size = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&bad_font_size_cfg)
        .output()
        .unwrap();
    assert!(!bad_font_size.status.success(), "{bad_font_size:?}");
    assert!(
        String::from_utf8_lossy(&bad_font_size.stderr).contains("48px"),
        "{bad_font_size:?}"
    );

    let bad_font_family_cfg = scratch_dir.join("bad-font-family.toml");
    fs::write(
        &bad_font_family_cfg,
        format!(
            "[antigravity]\nexe = {}\n\n[font]\nfamily = \"IntelHY; }} body {{ color: red\"\n",
            toml_path(&desktop_ok),
        ),
    )
    .unwrap();
    let bad_font_family = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"))
        .args(["launch", "--config"])
        .arg(&bad_font_family_cfg)
        .output()
        .unwrap();
    assert!(!bad_font_family.status.success(), "{bad_font_family:?}");
    assert!(
        String::from_utf8_lossy(&bad_font_family.stderr).contains("CSS-breaking"),
        "{bad_font_family:?}"
    );

    assert_eq!(wait_for_file(&done_ok, Duration::from_secs(5)), "done");
    assert_eq!(wait_for_file(&done_missing, Duration::from_secs(5)), "done");

    drop(scratch);
    println!(
        "Verified config-driven duplicate prevention, bypass list, detached stdio, child inheritance, missing-variable detection, inject_env=false, proxy.enabled=false, inspector font injection, dry-run, and config errors."
    );
}
