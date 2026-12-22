use std::{
    env, fs,
    io::Write,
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

use crate::config::{CONFIG_FILE_NAME, Config, DEFAULT_CONFIG_TEMPLATE};
use crate::launcher::icon;
use crate::local_app_data;

const NAME: &str = "AntigravityPlus";
const PROGRAM: &str = env!("CARGO_PKG_NAME");

struct InstallConfig {
    path: PathBuf,
    config: Config,
    create_default: bool,
}

fn resolve_install_config(config_arg: Option<&Path>, dir: &Path) -> Result<InstallConfig> {
    if let Some(explicit) = config_arg {
        let path = std::path::absolute(explicit)?;
        let config = Config::load(&path)?;
        return Ok(InstallConfig {
            path,
            config,
            create_default: false,
        });
    }

    let path = std::path::absolute(dir.join(CONFIG_FILE_NAME))?;
    if path.exists() {
        let config = Config::load(&path)?;
        Ok(InstallConfig {
            path,
            config,
            create_default: false,
        })
    } else {
        let config = Config::default();
        config.validate()?;
        Ok(InstallConfig {
            path,
            config,
            create_default: true,
        })
    }
}

fn write_default_config_if_needed(path: &Path, create_default: bool) -> Result<()> {
    if !create_default {
        return Ok(());
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("cannot create {}", path.display()))?;
    file.write_all(DEFAULT_CONFIG_TEMPLATE.as_bytes())
        .with_context(|| format!("cannot write {}", path.display()))?;
    Ok(())
}

pub fn run(config_arg: Option<PathBuf>, output_dir: Option<PathBuf>, dry_run: bool) -> Result<()> {
    let (dir, menu) = match output_dir {
        Some(dir) => {
            let path = std::path::absolute(dir)?;
            (path.clone(), path)
        }
        None => (
            std::path::absolute(local_app_data()?.join(PROGRAM))?,
            PathBuf::from(env::var_os("APPDATA").context("APPDATA is not set")?)
                .join(r"Microsoft\Windows\Start Menu\Programs"),
        ),
    };
    let install_cfg = resolve_install_config(config_arg.as_deref(), &dir)?;
    let app = install_cfg.config.resolve_exe(Some(&install_cfg.path))?;
    let installed = dir.join(format!("{PROGRAM}.exe"));
    let icon_path = dir.join(format!("{NAME}.ico"));
    let shortcut = menu.join(format!("{NAME}.lnk"));
    let args = shortcut_args(&install_cfg.path)?;

    if dry_run && install_cfg.create_default {
        println!(
            "Config: {} (will create default)",
            install_cfg.path.display()
        );
    } else {
        println!("Config: {}", install_cfg.path.display());
    }
    println!("Install: {}", installed.display());
    println!("Shortcut: {}", shortcut.display());
    println!("Arguments: {args}");
    println!("Icon source: {}", app.display());
    println!("Icon: {},0", icon_path.display());
    if dry_run {
        return Ok(());
    }

    let bytes = icon::extract(&app)
        .with_context(|| format!("cannot extract icon from {}", app.display()))?;
    let source = env::current_exe()?;
    fs::create_dir_all(&dir)?;
    fs::create_dir_all(&menu)?;
    write_default_config_if_needed(&install_cfg.path, install_cfg.create_default)?;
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

fn shortcut_args(config_path: &Path) -> Result<String> {
    let path = config_path.to_str().context("invalid config path")?;
    Ok(format!("launch --config {}", quote_windows_arg(path)))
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
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "oh-my-antigravity-install-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn shortcut_args_quotes_config_path_only_when_needed() {
        assert_eq!(
            shortcut_args(Path::new(r"C:\Tools\oh-my-antigravity\config.toml")).unwrap(),
            r"launch --config C:\Tools\oh-my-antigravity\config.toml"
        );
        assert_eq!(
            shortcut_args(Path::new(r"D:\Test App\config.toml")).unwrap(),
            r#"launch --config "D:\Test App\config.toml""#
        );
    }

    #[test]
    fn install_config_creates_default_when_missing_and_preserves_existing() {
        let dir = unique_temp_dir("default-preserve");
        let target = dir.join(CONFIG_FILE_NAME);

        // Missing -> marks for default creation
        let initial = resolve_install_config(None, &dir).unwrap();
        assert_eq!(initial.path, target);
        assert!(initial.create_default);
        assert_eq!(initial.config, Config::default());

        write_default_config_if_needed(&initial.path, initial.create_default).unwrap();
        assert_eq!(
            fs::read_to_string(&target).unwrap(),
            DEFAULT_CONFIG_TEMPLATE
        );

        // User edits config.toml -> install loads & validates without overwriting
        let custom = "[proxy]\nserver = \"http://127.0.0.1:8181\"\n";
        fs::write(&target, custom).unwrap();
        let existing = resolve_install_config(None, &dir).unwrap();
        assert_eq!(existing.path, target);
        assert!(!existing.create_default);
        assert_eq!(existing.config.proxy.server, "http://127.0.0.1:8181");
        write_default_config_if_needed(&existing.path, existing.create_default).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), custom);

        // Invalid existing config.toml fails validation
        fs::write(&target, "[proxy]\nunknown_key = true\n").unwrap();
        assert!(resolve_install_config(None, &dir).is_err());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn install_config_with_explicit_path_binds_without_duplicating() {
        let dir = unique_temp_dir("explicit");
        let install_dir = dir.join("install");
        fs::create_dir_all(&install_dir).unwrap();
        let explicit = dir.join("shared.toml");
        fs::write(&explicit, "[proxy]\nenabled = false\n").unwrap();

        let resolved = resolve_install_config(Some(&explicit), &install_dir).unwrap();
        assert_eq!(resolved.path, explicit);
        assert!(!resolved.create_default);
        assert!(!resolved.config.proxy.enabled);
        write_default_config_if_needed(&resolved.path, resolved.create_default).unwrap();
        assert!(!install_dir.join(CONFIG_FILE_NAME).exists());

        // Missing explicit path fails
        let missing = dir.join("missing.toml");
        assert!(resolve_install_config(Some(&missing), &install_dir).is_err());

        fs::remove_dir_all(&dir).unwrap();
    }
}
