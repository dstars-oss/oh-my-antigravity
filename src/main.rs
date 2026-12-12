mod icon;
mod install;
mod process;

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use clap::{Args, Parser, Subcommand};

const PROXY: &str = "http://127.0.0.1:7897";
const BYPASS: &str = "localhost,127.0.0.1,::1";

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Start a fresh Antigravity process (default).
    Launch(Launch),
    /// Install the launcher and AntigravityPlus shortcut for this user.
    Install {
        #[command(flatten)]
        settings: Settings,
        /// Put all three files here without changing the Start Menu.
        #[arg(long, value_name = "DIRECTORY")]
        output_dir: Option<PathBuf>,
    },
}

#[derive(Args)]
struct Settings {
    /// Override the default installation under %LOCALAPPDATA%\Programs.
    #[arg(long, value_name = "PATH")]
    antigravity_exe: Option<PathBuf>,
    /// Proxy URL for Chromium and the language server.
    #[arg(long, default_value = PROXY)]
    proxy: String,
    /// Hosts excluded from the proxy by clients that honor NO_PROXY.
    #[arg(long, default_value = BYPASS)]
    no_proxy: String,
    /// Preview without starting Antigravity or writing files.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Parser)]
struct Launch {
    #[command(flatten)]
    settings: Settings,
    /// Use the Chromium proxy only, removing inherited proxy environment variables.
    #[arg(long)]
    no_env: bool,
    /// Skip verification of language_server.exe, keeping the proxy environment.
    #[arg(long)]
    no_env_check: bool,
    /// Time to wait for language_server.exe, in milliseconds. Zero disables the check.
    #[arg(long, default_value_t = 15_000)]
    env_check_timeout_ms: u32,
}

fn local_app_data() -> Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?,
    ))
}

impl Settings {
    fn executable(&self) -> Result<PathBuf> {
        // The proxy appears in Chromium's command line and the saved shortcut.
        ensure!(
            !self.proxy.is_empty()
                && !self.proxy.contains('@')
                && !self.proxy.contains(char::is_whitespace),
            "Provide a proxy address without spaces or embedded credentials."
        );
        let path = match &self.antigravity_exe {
            Some(explicit) => std::path::absolute(explicit)?,
            None => local_app_data()?.join(r"Programs\antigravity\Antigravity.exe"),
        };
        ensure!(
            path.is_file(),
            "Antigravity not found at {}. Use --antigravity-exe <PATH>.",
            path.display()
        );
        Ok(path)
    }

    fn variables(&self) -> [(&'static str, &str); 4] {
        [
            ("HTTP_PROXY", &self.proxy),
            ("HTTPS_PROXY", &self.proxy),
            ("ALL_PROXY", &self.proxy),
            ("NO_PROXY", &self.no_proxy),
        ]
    }
}

fn launch(options: Launch) -> Result<()> {
    let settings = options.settings;
    let exe = settings.executable()?;
    let image = exe
        .file_name()
        .context("invalid executable name")?
        .to_string_lossy();
    let arg = format!("--proxy-server={}", settings.proxy);
    let mut command = Command::new(&exe);
    command.arg(&arg);
    println!("Start: \"{}\" {arg}", exe.display());

    let vars = settings.variables();
    if options.no_env {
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
    let verify = !options.no_env && !options.no_env_check && options.env_check_timeout_ms > 0;
    if verify {
        println!(
            "Check: language_server.exe ({} ms timeout)",
            options.env_check_timeout_ms
        );
    }
    if settings.dry_run {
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
    if verify {
        let timeout = Duration::from_millis(options.env_check_timeout_ms.into());
        let pid = process::verify_server(&mut app, &vars, timeout)?;
        println!("Proxy environment verified in language_server.exe (PID {pid}).");
    }
    Ok(())
}

fn main() -> ExitCode {
    let action = Cli::parse()
        .action
        .unwrap_or_else(|| Action::Launch(Launch::parse_from(["launch"])));
    let result = match action {
        Action::Launch(options) => launch(options),
        Action::Install {
            settings,
            output_dir,
        } => install::run(settings, output_dir),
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

    #[test]
    fn default_proxy_is_process_scoped_with_local_bypass() {
        let options = Launch::parse_from(["launch"]);
        assert_eq!(
            options.settings.variables(),
            [
                ("HTTP_PROXY", "http://127.0.0.1:7897"),
                ("HTTPS_PROXY", "http://127.0.0.1:7897"),
                ("ALL_PROXY", "http://127.0.0.1:7897"),
                ("NO_PROXY", "localhost,127.0.0.1,::1"),
            ]
        );
        assert!(!options.no_env && !options.no_env_check);
    }

    #[test]
    fn credentials_do_not_reach_the_launch_or_install_plan() {
        let launch = Launch::parse_from(["launch", "--proxy", "http://user:private@proxy:8080"]);
        let err = launch.settings.executable().unwrap_err().to_string();
        assert!(err.contains("credentials") && !err.contains("private"));
    }

    #[test]
    fn cli_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
