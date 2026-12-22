mod assets;
mod config;
mod debug;
mod deploy;
mod json;
mod launcher;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::assets::AssetKind;
use crate::config::DeployMode;
use crate::debug::DebugOptions;
use crate::deploy::DeployOptions;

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
    /// Deploy repository skills and plugins to the global Antigravity directories.
    Deploy {
        /// Source repository directory containing `skills/` and `plugins/`.
        #[arg(long, value_name = "DIRECTORY")]
        source: Option<PathBuf>,
        /// Deployment mode: `copy` (portable) or `link` (directory junctions for live debugging).
        #[arg(long, value_enum)]
        mode: Option<DeployMode>,
        /// Override target skills directory (default: %USERPROFILE%\.agents\skills).
        #[arg(long, value_name = "DIRECTORY")]
        skills_dir: Option<PathBuf>,
        /// Override target plugins directory (default: %USERPROFILE%\.gemini\config\plugins).
        #[arg(long, value_name = "DIRECTORY")]
        plugins_dir: Option<PathBuf>,
        /// Override Antigravity global skills bridge directory (default: %USERPROFILE%\.gemini\config\skills).
        #[arg(long, value_name = "DIRECTORY")]
        gemini_skills_dir: Option<PathBuf>,
        /// Skip creating Antigravity global skills bridge junctions in ~/.gemini/config/skills.
        #[arg(long)]
        no_bridge: bool,
        /// Deploy only skills or only plugins.
        #[arg(long, value_enum)]
        only: Option<AssetKind>,
        /// Deploy specific skill/plugin directory names (repeatable).
        #[arg(long = "name", value_name = "NAME")]
        names: Vec<String>,
        /// Remove previously managed assets no longer selected by this deployment.
        #[arg(long)]
        prune: bool,
        /// Remove all (or `--name` filtered) assets managed by oh-my-antigravity.
        #[arg(long)]
        clean: bool,
        /// Allow overwriting existing unmanaged directories in target locations.
        #[arg(long)]
        force: bool,
    },
    /// Validate repository skills/plugins, check deployment drift, and optionally probe live Language Server state.
    #[command(visible_alias = "doctor")]
    Debug {
        /// Source repository directory containing `skills/` and `plugins/`.
        #[arg(long, value_name = "DIRECTORY")]
        source: Option<PathBuf>,
        /// Override target skills directory (default: %USERPROFILE%\.agents\skills).
        #[arg(long, value_name = "DIRECTORY")]
        skills_dir: Option<PathBuf>,
        /// Override target plugins directory (default: %USERPROFILE%\.gemini\config\plugins).
        #[arg(long, value_name = "DIRECTORY")]
        plugins_dir: Option<PathBuf>,
        /// Override Antigravity global skills bridge directory (default: %USERPROFILE%\.gemini\config\skills).
        #[arg(long, value_name = "DIRECTORY")]
        gemini_skills_dir: Option<PathBuf>,
        /// Skip checking Antigravity global skills bridge junctions.
        #[arg(long)]
        no_bridge: bool,
        /// Inspect only skills or only plugins.
        #[arg(long, value_enum)]
        only: Option<AssetKind>,
        /// Inspect specific skill/plugin directory names (repeatable).
        #[arg(long = "name", value_name = "NAME")]
        names: Vec<String>,
        /// Require querying the local Language Server `GetAllPlugins` RPC endpoint.
        #[arg(long)]
        live: bool,
        /// Explicit Language Server address (e.g., 127.0.0.1:5387).
        #[arg(long, value_name = "HOST:PORT")]
        ls_address: Option<String>,
        /// Exit non-zero if any warnings are found.
        #[arg(long)]
        strict: bool,
    },
}

pub(crate) fn local_app_data() -> Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?,
    ))
}

pub(crate) fn user_profile() -> Result<PathBuf> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
        .context("USERPROFILE is not set")
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.action.unwrap_or(Action::Launch) {
        Action::Launch => launcher::launch(cli.config, cli.dry_run),
        Action::Install { output_dir } => {
            launcher::install::run(cli.config, output_dir, cli.dry_run)
        }
        Action::Deploy {
            source,
            mode,
            skills_dir,
            plugins_dir,
            gemini_skills_dir,
            no_bridge,
            only,
            names,
            prune,
            clean,
            force,
        } => deploy::run(DeployOptions {
            config: cli.config,
            source,
            mode,
            skills_dir,
            plugins_dir,
            gemini_skills_dir,
            no_bridge,
            only,
            names,
            prune,
            clean,
            force,
            dry_run: cli.dry_run,
        }),
        Action::Debug {
            source,
            skills_dir,
            plugins_dir,
            gemini_skills_dir,
            no_bridge,
            only,
            names,
            live,
            ls_address,
            strict,
        } => debug::run(DebugOptions {
            config: cli.config,
            source,
            skills_dir,
            plugins_dir,
            gemini_skills_dir,
            no_bridge,
            only,
            names,
            live,
            ls_address,
            strict,
        }),
    };
    if let Err(error) = result {
        eprintln!("Error: {error:#}");
        launcher::install::show_shortcut_error(&format!("{error:#}"));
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
    fn cli_parses_launch_install_deploy_and_debug_forms() {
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

        let deploy_cli = Cli::parse_from([
            "oh-my-antigravity",
            "deploy",
            "--mode",
            "link",
            "--only",
            "skills",
            "--name",
            "doc-coauthoring",
            "--prune",
            "--dry-run",
        ]);
        assert!(matches!(
            deploy_cli.action,
            Some(Action::Deploy {
                mode: Some(DeployMode::Link),
                only: Some(AssetKind::Skills),
                prune: true,
                clean: false,
                ..
            })
        ));
        assert!(deploy_cli.dry_run);

        let debug_cli = Cli::parse_from([
            "oh-my-antigravity",
            "doctor",
            "--strict",
            "--live",
            "--ls-address",
            "127.0.0.1:5387",
        ]);
        assert!(matches!(
            debug_cli.action,
            Some(Action::Debug {
                strict: true,
                live: true,
                ls_address: Some(ref addr),
                ..
            }) if addr == "127.0.0.1:5387"
        ));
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
