mod config;
mod font;
mod icon;
mod install;
mod process;

use std::env;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use windows::Win32::System::Threading::DETACHED_PROCESS;

use crate::config::Config;

const INSPECTOR_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    action: Option<Action>,
    /// Path to the TOML configuration file.
    #[arg(short, long, value_name = "PATH", global = true)]
    config: Option<PathBuf>,
    /// Preview without starting Antigravity or writing files.
    #[arg(long, global = true)]
    dry_run: bool,
}

#[derive(Subcommand)]
enum Action {
    /// Start a fresh Antigravity process (default).
    Launch,
    /// Install the launcher, config file, and AntigravityPlus shortcut for this user.
    Install {
        /// Put all installed files here without changing the Start Menu.
        #[arg(long, value_name = "DIRECTORY")]
        output_dir: Option<PathBuf>,
    },
}

pub(crate) fn local_app_data() -> Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?,
    ))
}

fn launch(config_path: Option<PathBuf>, dry_run: bool) -> Result<()> {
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

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.action.unwrap_or(Action::Launch) {
        Action::Launch => launch(cli.config, cli.dry_run),
        Action::Install { output_dir } => install::run(cli.config, output_dir, cli.dry_run),
    };
    if let Err(error) = result {
        eprintln!("Error: {error:#}");
        install::show_shortcut_error(&format!("{error:#}"));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn cli_parses_default_launch_and_install_forms() {
        let default = Cli::parse_from(["oh-my-antigravity"]);
        assert!(default.action.is_none());
        assert_eq!(default.config, None);
        assert!(!default.dry_run);

        let default_with_flags =
            Cli::parse_from(["oh-my-antigravity", "--config", "custom.toml", "--dry-run"]);
        assert!(default_with_flags.action.is_none());
        assert_eq!(
            default_with_flags.config,
            Some(PathBuf::from("custom.toml"))
        );
        assert!(default_with_flags.dry_run);

        let launch_short = Cli::parse_from([
            "oh-my-antigravity",
            "launch",
            "-c",
            "custom.toml",
            "--dry-run",
        ]);
        assert!(matches!(launch_short.action, Some(Action::Launch)));
        assert_eq!(launch_short.config, Some(PathBuf::from("custom.toml")));
        assert!(launch_short.dry_run);

        let install_cli = Cli::parse_from([
            "oh-my-antigravity",
            "install",
            "-c",
            "custom.toml",
            "--output-dir",
            "dist",
            "--dry-run",
        ]);
        assert!(matches!(
            install_cli.action,
            Some(Action::Install {
                output_dir: Some(ref dir)
            }) if dir == &PathBuf::from("dist")
        ));
        assert_eq!(install_cli.config, Some(PathBuf::from("custom.toml")));
        assert!(install_cli.dry_run);
    }

    #[test]
    fn removed_legacy_flags_are_rejected() {
        for args in [
            vec![
                "oh-my-antigravity",
                "launch",
                "--proxy",
                "http://127.0.0.1:7897",
            ],
            vec!["oh-my-antigravity", "launch", "--no-proxy", "localhost"],
            vec!["oh-my-antigravity", "launch", "--antigravity-exe", "a.exe"],
            vec!["oh-my-antigravity", "launch", "--no-env"],
            vec!["oh-my-antigravity", "launch", "--no-env-check"],
            vec![
                "oh-my-antigravity",
                "launch",
                "--env-check-timeout-ms",
                "1000",
            ],
            vec![
                "oh-my-antigravity",
                "install",
                "--proxy",
                "http://127.0.0.1:7897",
            ],
        ] {
            assert!(
                Cli::try_parse_from(&args).is_err(),
                "expected error for {args:?}"
            );
        }
    }
}
