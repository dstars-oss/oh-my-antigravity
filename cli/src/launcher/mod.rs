pub mod font;
pub mod icon;
pub mod install;
pub mod process;

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use windows::Win32::System::Threading::DETACHED_PROCESS;

use crate::config::Config;

const INSPECTOR_TIMEOUT: Duration = Duration::from_secs(15);

pub fn launch(config_path: Option<PathBuf>, dry_run: bool) -> Result<()> {
    let loaded = Config::discover(config_path.as_deref())?;
    let exe = loaded.config.resolve_exe(loaded.path.as_deref())?;
    let image = exe
        .file_name()
        .context("invalid executable name")?
        .to_string_lossy();

    match &loaded.path {
        Some(path) => println!("Config: {}", path.display()),
        None => println!("Config: built-in defaults"),
    }

    let proxy = &loaded.config.proxy;
    let font = &loaded.config.font;
    let mut args = Vec::new();
    if proxy.enabled {
        args.push(format!("--proxy-server={}", proxy.server));
        if let Some(bypass) = proxy.proxy_bypass_list() {
            args.push(format!("--proxy-bypass-list={bypass}"));
        }
    }
    let inspector_port = if font.enabled {
        if dry_run {
            args.push("--inspect-brk=127.0.0.1:<port>".to_string());
            None
        } else {
            let port = font::reserve_loopback_port()?;
            args.push(format!("--inspect-brk=127.0.0.1:{port}"));
            Some(port)
        }
    } else {
        None
    };

    let mut command = Command::new(&exe);
    command
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS.0);
    if args.is_empty() {
        println!("Start: \"{}\"", exe.display());
    } else {
        println!("Start: \"{}\" {}", exe.display(), args.join(" "));
    }

    let no_proxy_env = proxy.no_proxy_env();
    let vars = [
        ("HTTP_PROXY", proxy.server.as_str()),
        ("HTTPS_PROXY", proxy.server.as_str()),
        ("ALL_PROXY", proxy.server.as_str()),
        ("NO_PROXY", no_proxy_env.as_str()),
    ];
    if !proxy.enabled {
        println!("Proxy: disabled");
    } else if !proxy.inject_env {
        // Environment names are case-insensitive on Windows.
        for (key, _) in vars {
            command.env_remove(key);
        }
        println!("Proxy environment: removed");
    } else {
        command.envs(vars);
        for (key, value) in vars {
            println!("{key}={value}");
        }
    }

    let verify = proxy.should_verify();
    if verify {
        println!(
            "Check: language_server.exe ({} ms timeout)",
            proxy.verify_timeout_ms
        );
    }

    if !font.enabled {
        println!("Font: disabled");
    } else {
        let family = font.effective_family();
        let mono = font.effective_mono_family();
        let size = font.size.format_px();
        let scale = font.size.format_scale();
        if mono != family {
            println!("Font: {family} / {size} (scale {scale}) (mono: {mono})");
        } else {
            println!("Font: {family} / {size} (scale {scale})");
        }
    }

    if dry_run {
        return Ok(());
    }

    ensure!(
        process::find(&image, None)?.is_none(),
        "{image} is already running. Fully exit Antigravity before launching AntigravityPlus."
    );
    let mut app = command
        .spawn()
        .with_context(|| format!("failed to start {}", exe.display()))?;
    println!("Started Antigravity (PID {}).", app.id());
    if let Some(port) = inspector_port {
        font::inject_via_inspector(port, &mut app, font, INSPECTOR_TIMEOUT)?;
        println!("Font check: ok (injected via inspector, debugger closed)");
    }
    if verify {
        let timeout = Duration::from_millis(proxy.verify_timeout_ms.into());
        let pid = process::verify_server(&mut app, &vars, timeout)?;
        println!("Proxy environment verified in language_server.exe (PID {pid}).");
    }
    Ok(())
}
