use std::collections::BTreeMap;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_WRITE, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::FSCTL_SET_REPARSE_POINT;
use windows::Win32::System::SystemServices::IO_REPARSE_TAG_MOUNT_POINT;
use windows::core::{HSTRING, Owned};

use crate::assets::{
    AssetInventory, AssetKind, SelectionFilter, Severity, discover_source_root, load_inventory,
};
use crate::config::{Config, DeployMode, resolve_config_path};

pub const MANAGED_MANIFEST_NAME: &str = ".oh-my-antigravity-managed.toml";

#[derive(Debug, Clone, Default)]
pub struct DeployOptions {
    pub config: Option<PathBuf>,
    pub source: Option<PathBuf>,
    pub mode: Option<DeployMode>,
    pub skills_dir: Option<PathBuf>,
    pub plugins_dir: Option<PathBuf>,
    pub gemini_skills_dir: Option<PathBuf>,
    pub no_bridge: bool,
    pub only: Option<AssetKind>,
    pub names: Vec<String>,
    pub prune: bool,
    pub clean: bool,
    pub force: bool,
    pub dry_run: bool,
}

#[derive(Debug, Clone)]
pub struct ResolvedTargets {
    pub mode: DeployMode,
    pub skills_dir: PathBuf,
    pub plugins_dir: PathBuf,
    pub gemini_skills_dir: Option<PathBuf>,
    pub prune: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedManifest {
    #[serde(default = "default_manifest_version")]
    pub version: u32,
    #[serde(default)]
    pub entries: BTreeMap<String, ManagedEntry>,
}

fn default_manifest_version() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedEntry {
    pub mode: DeployMode,
    pub source: String,
    #[serde(default)]
    pub bridged: bool,
}

impl ManagedManifest {
    pub fn load(dir: &Path) -> Result<Self> {
        let path = dir.join(MANAGED_MANIFEST_NAME);
        if !path.is_file() {
            return Ok(Self {
                version: default_manifest_version(),
                entries: BTreeMap::new(),
            });
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed to read managed manifest {}", path.display()))?;
        toml::from_str(&raw)
            .with_context(|| format!("failed to parse managed manifest {}", path.display()))
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        let path = dir.join(MANAGED_MANIFEST_NAME);
        if self.entries.is_empty() {
            if path.is_file() {
                fs::remove_file(&path).with_context(|| {
                    format!("failed to remove empty manifest {}", path.display())
                })?;
            }
            return Ok(());
        }
        fs::create_dir_all(dir)
            .with_context(|| format!("failed to create directory {}", dir.display()))?;
        let rendered = toml::to_string_pretty(self).context("failed to serialize manifest")?;
        fs::write(&path, rendered)
            .with_context(|| format!("failed to write managed manifest {}", path.display()))?;
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct TargetOverrides<'a> {
    pub mode: Option<DeployMode>,
    pub skills_dir: Option<&'a Path>,
    pub plugins_dir: Option<&'a Path>,
    pub gemini_skills_dir: Option<&'a Path>,
    pub no_bridge: bool,
    pub prune: bool,
}

pub fn resolve_targets(
    config: &Config,
    config_path: Option<&Path>,
    overrides: TargetOverrides<'_>,
) -> Result<ResolvedTargets> {
    let mode = overrides.mode.unwrap_or(config.deploy.mode);
    let skills_dir = match overrides.skills_dir {
        Some(path) => resolve_config_path(path, None)?,
        None => config.deploy.resolve_skills_dir(config_path)?,
    };
    let plugins_dir = match overrides.plugins_dir {
        Some(path) => resolve_config_path(path, None)?,
        None => config.deploy.resolve_plugins_dir(config_path)?,
    };
    let bridge_enabled = !overrides.no_bridge && config.deploy.bridge_gemini_skills;
    let gemini_skills_dir = if bridge_enabled {
        let candidate = match overrides.gemini_skills_dir {
            Some(path) => resolve_config_path(path, None)?,
            None => config.deploy.resolve_gemini_skills_dir(config_path)?,
        };
        if paths_equivalent(&candidate, &skills_dir) {
            None
        } else {
            Some(candidate)
        }
    } else {
        None
    };

    Ok(ResolvedTargets {
        mode,
        skills_dir,
        plugins_dir,
        gemini_skills_dir,
        prune: overrides.prune || config.deploy.prune,
    })
}

pub fn run(opts: DeployOptions) -> Result<()> {
    let loaded = Config::discover(opts.config.as_deref())?;
    let targets = resolve_targets(
        &loaded.config,
        loaded.path.as_deref(),
        TargetOverrides {
            mode: opts.mode,
            skills_dir: opts.skills_dir.as_deref(),
            plugins_dir: opts.plugins_dir.as_deref(),
            gemini_skills_dir: opts.gemini_skills_dir.as_deref(),
            no_bridge: opts.no_bridge,
            prune: opts.prune,
        },
    )?;

    match &loaded.path {
        Some(path) => println!("Config: {}", path.display()),
        None => println!("Config: built-in defaults"),
    }

    if opts.clean {
        return run_clean(&targets, opts.only, &opts.names, opts.dry_run);
    }

    let config_source = loaded
        .config
        .deploy
        .resolve_source(loaded.path.as_deref())?;
    let source_root = discover_source_root(opts.source.as_deref(), config_source.as_deref())?;
    let filter = SelectionFilter::from_config(&loaded.config.deploy, opts.only, opts.names.clone());
    let inventory = load_inventory(&source_root, &filter)?;

    println!("Source: {}", inventory.source_root.display());
    println!("Mode: {}", targets.mode);
    if filter.wants_skills() {
        println!("Skills target: {}", targets.skills_dir.display());
        if let Some(bridge) = &targets.gemini_skills_dir {
            println!("Antigravity skills bridge: {}", bridge.display());
        }
    }
    if filter.wants_plugins() {
        println!("Plugins target: {}", targets.plugins_dir.display());
    }

    validate_before_deploy(&inventory)?;

    let mut deployed_skills = 0usize;
    let mut deployed_plugins = 0usize;
    let mut pruned = 0usize;

    if filter.wants_skills() {
        let mut manifest = ManagedManifest::load(&targets.skills_dir)?;
        for skill in &inventory.skills {
            let dest = targets.skills_dir.join(&skill.dir_name);
            let is_managed = manifest.entries.contains_key(&skill.dir_name);
            ensure_writable_target(&dest, is_managed, opts.force, "skill", &skill.dir_name)?;

            let bridge_dest = targets
                .gemini_skills_dir
                .as_ref()
                .map(|dir| dir.join(&skill.dir_name));
            let bridge_target = match targets.mode {
                DeployMode::Copy => dest.clone(),
                DeployMode::Link => skill.path.clone(),
            };
            if let Some(bridge_path) = &bridge_dest {
                ensure_writable_bridge(
                    bridge_path,
                    &bridge_target,
                    is_managed,
                    opts.force,
                    &skill.dir_name,
                )?;
            }

            if opts.dry_run {
                println!(
                    "[dry-run] skill `{}`: {} {} -> {}",
                    skill.dir_name,
                    targets.mode,
                    skill.path.display(),
                    dest.display()
                );
                if let Some(bridge_path) = &bridge_dest {
                    println!(
                        "[dry-run] bridge `{}`: junction {} -> {}",
                        skill.dir_name,
                        bridge_path.display(),
                        bridge_target.display()
                    );
                }
            } else {
                fs::create_dir_all(&targets.skills_dir)?;
                install_directory_entry(&skill.path, &dest, targets.mode)?;
                let mut bridged = false;
                if let Some(bridge_path) = &bridge_dest {
                    if let Some(parent) = bridge_path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    install_directory_entry(&bridge_target, bridge_path, DeployMode::Link)?;
                    bridged = true;
                }
                manifest.entries.insert(
                    skill.dir_name.clone(),
                    ManagedEntry {
                        mode: targets.mode,
                        source: normalize_display_path(&skill.path),
                        bridged,
                    },
                );
                println!(
                    "Deployed skill `{}` ({}) -> {}",
                    skill.dir_name,
                    targets.mode,
                    dest.display()
                );
                if let Some(bridge_path) = &bridge_dest {
                    println!(
                        "  Bridged -> {} -> {}",
                        bridge_path.display(),
                        bridge_target.display()
                    );
                }
            }
            deployed_skills += 1;
        }

        if targets.prune && opts.names.is_empty() {
            let selected: Vec<&str> = inventory
                .skills
                .iter()
                .map(|s| s.dir_name.as_str())
                .collect();
            let stale: Vec<String> = manifest
                .entries
                .keys()
                .filter(|name| !selected.contains(&name.as_str()))
                .cloned()
                .collect();
            for name in stale {
                let entry = manifest.entries.get(&name).cloned();
                let dest = targets.skills_dir.join(&name);
                let bridge_path = targets
                    .gemini_skills_dir
                    .as_ref()
                    .filter(|_| entry.as_ref().is_some_and(|e| e.bridged))
                    .map(|dir| dir.join(&name));
                if opts.dry_run {
                    println!("[dry-run] prune skill `{name}`: {}", dest.display());
                    if let Some(bridge) = &bridge_path {
                        println!("[dry-run] prune bridge `{name}`: {}", bridge.display());
                    }
                } else {
                    remove_managed_entry(&dest)?;
                    if let Some(bridge) = &bridge_path {
                        remove_managed_entry(bridge)?;
                    }
                    manifest.entries.remove(&name);
                    println!("Pruned managed skill `{name}`.");
                }
                pruned += 1;
            }
        }

        if !opts.dry_run {
            manifest.save(&targets.skills_dir)?;
        }
    }

    if filter.wants_plugins() {
        let mut manifest = ManagedManifest::load(&targets.plugins_dir)?;
        for plugin in &inventory.plugins {
            let dest = targets.plugins_dir.join(&plugin.dir_name);
            let is_managed = manifest.entries.contains_key(&plugin.dir_name);
            ensure_writable_target(&dest, is_managed, opts.force, "plugin", &plugin.dir_name)?;

            if opts.dry_run {
                println!(
                    "[dry-run] plugin `{}`: {} {} -> {}",
                    plugin.dir_name,
                    targets.mode,
                    plugin.path.display(),
                    dest.display()
                );
            } else {
                fs::create_dir_all(&targets.plugins_dir)?;
                install_directory_entry(&plugin.path, &dest, targets.mode)?;
                manifest.entries.insert(
                    plugin.dir_name.clone(),
                    ManagedEntry {
                        mode: targets.mode,
                        source: normalize_display_path(&plugin.path),
                        bridged: false,
                    },
                );
                println!(
                    "Deployed plugin `{}` ({}) -> {}",
                    plugin.dir_name,
                    targets.mode,
                    dest.display()
                );
            }
            deployed_plugins += 1;
        }

        if targets.prune && opts.names.is_empty() {
            let selected: Vec<&str> = inventory
                .plugins
                .iter()
                .map(|p| p.dir_name.as_str())
                .collect();
            let stale: Vec<String> = manifest
                .entries
                .keys()
                .filter(|name| !selected.contains(&name.as_str()))
                .cloned()
                .collect();
            for name in stale {
                let dest = targets.plugins_dir.join(&name);
                if opts.dry_run {
                    println!("[dry-run] prune plugin `{name}`: {}", dest.display());
                } else {
                    remove_managed_entry(&dest)?;
                    manifest.entries.remove(&name);
                    println!("Pruned managed plugin `{name}`.");
                }
                pruned += 1;
            }
        }

        if !opts.dry_run {
            manifest.save(&targets.plugins_dir)?;
        }
    }

    let action_label = if opts.dry_run {
        "Dry-run summary"
    } else {
        "Deploy complete"
    };
    println!(
        "{action_label}: {deployed_skills} skill(s), {deployed_plugins} plugin(s), {pruned} pruned."
    );
    Ok(())
}

fn run_clean(
    targets: &ResolvedTargets,
    only: Option<AssetKind>,
    names: &[String],
    dry_run: bool,
) -> Result<()> {
    let mut removed_skills = 0usize;
    let mut removed_plugins = 0usize;

    if !matches!(only, Some(AssetKind::Plugins)) {
        let mut manifest = ManagedManifest::load(&targets.skills_dir)?;
        let to_remove: Vec<String> = manifest
            .entries
            .keys()
            .filter(|name| names.is_empty() || names.iter().any(|n| n == *name))
            .cloned()
            .collect();
        for name in to_remove {
            let entry = manifest.entries.get(&name).cloned();
            let dest = targets.skills_dir.join(&name);
            let bridge_path = targets
                .gemini_skills_dir
                .as_ref()
                .filter(|_| entry.as_ref().is_some_and(|e| e.bridged))
                .map(|dir| dir.join(&name));
            if dry_run {
                println!(
                    "[dry-run] remove managed skill `{name}`: {}",
                    dest.display()
                );
                if let Some(bridge) = &bridge_path {
                    println!("[dry-run] remove bridge `{name}`: {}", bridge.display());
                }
            } else {
                remove_managed_entry(&dest)?;
                if let Some(bridge) = &bridge_path {
                    remove_managed_entry(bridge)?;
                }
                manifest.entries.remove(&name);
                println!("Removed managed skill `{name}`.");
            }
            removed_skills += 1;
        }
        if !dry_run {
            manifest.save(&targets.skills_dir)?;
        }
    }

    if !matches!(only, Some(AssetKind::Skills)) {
        let mut manifest = ManagedManifest::load(&targets.plugins_dir)?;
        let to_remove: Vec<String> = manifest
            .entries
            .keys()
            .filter(|name| names.is_empty() || names.iter().any(|n| n == *name))
            .cloned()
            .collect();
        for name in to_remove {
            let dest = targets.plugins_dir.join(&name);
            if dry_run {
                println!(
                    "[dry-run] remove managed plugin `{name}`: {}",
                    dest.display()
                );
            } else {
                remove_managed_entry(&dest)?;
                manifest.entries.remove(&name);
                println!("Removed managed plugin `{name}`.");
            }
            removed_plugins += 1;
        }
        if !dry_run {
            manifest.save(&targets.plugins_dir)?;
        }
    }

    let label = if dry_run {
        "Dry-run clean summary"
    } else {
        "Clean complete"
    };
    println!("{label}: removed {removed_skills} skill(s), {removed_plugins} plugin(s).");
    Ok(())
}

fn validate_before_deploy(inventory: &AssetInventory) -> Result<()> {
    for diag in &inventory.diagnostics {
        if diag.severity == Severity::Warning {
            eprintln!("Warning: {}", diag.message);
        }
    }
    for skill in &inventory.skills {
        for diag in &skill.diagnostics {
            if diag.severity == Severity::Warning {
                eprintln!("Warning [skill/{}]: {}", skill.dir_name, diag.message);
            }
        }
    }
    for plugin in &inventory.plugins {
        for diag in &plugin.diagnostics {
            if diag.severity == Severity::Warning {
                eprintln!("Warning [plugin/{}]: {}", plugin.dir_name, diag.message);
            }
        }
    }

    if !inventory.has_errors() {
        return Ok(());
    }

    let mut errors = Vec::new();
    for diag in &inventory.diagnostics {
        if diag.severity == Severity::Error {
            errors.push(diag.message.clone());
        }
    }
    for skill in &inventory.skills {
        for diag in &skill.diagnostics {
            if diag.severity == Severity::Error {
                errors.push(format!("skill/{}: {}", skill.dir_name, diag.message));
            }
        }
    }
    for plugin in &inventory.plugins {
        for diag in &plugin.diagnostics {
            if diag.severity == Severity::Error {
                errors.push(format!("plugin/{}: {}", plugin.dir_name, diag.message));
            }
        }
        for nested in &plugin.skills {
            for diag in &nested.diagnostics {
                if diag.severity == Severity::Error {
                    errors.push(format!(
                        "plugin/{}/skills/{}: {}",
                        plugin.dir_name, nested.dir_name, diag.message
                    ));
                }
            }
        }
    }
    bail!(
        "Refusing to deploy invalid assets ({} error(s)):\n  - {}",
        errors.len(),
        errors.join("\n  - ")
    );
}

fn ensure_writable_target(
    dest: &Path,
    is_managed: bool,
    force: bool,
    kind: &str,
    name: &str,
) -> Result<()> {
    if path_exists_or_reparse(dest) && !is_managed && !force {
        bail!(
            "Target {kind} `{name}` already exists at {} and is not managed by oh-my-antigravity. \
             Pass `--force` to take ownership and overwrite it.",
            dest.display()
        );
    }
    Ok(())
}

fn ensure_writable_bridge(
    bridge_path: &Path,
    expected_target: &Path,
    is_managed: bool,
    force: bool,
    name: &str,
) -> Result<()> {
    if !path_exists_or_reparse(bridge_path) || is_managed || force {
        return Ok(());
    }
    if is_reparse_point(bridge_path)
        && let Ok(existing_target) = read_junction_target(bridge_path)
        && paths_equivalent(&existing_target, expected_target)
    {
        return Ok(());
    }
    bail!(
        "Antigravity skills bridge `{name}` already exists at {} and is not managed by oh-my-antigravity. \
         Pass `--force` to overwrite it or `--no-bridge` to skip bridging.",
        bridge_path.display()
    );
}

fn install_directory_entry(source: &Path, dest: &Path, mode: DeployMode) -> Result<()> {
    ensure!(
        !paths_equivalent(source, dest),
        "Refusing to deploy {} onto itself",
        source.display()
    );
    if path_exists_or_reparse(dest) {
        remove_managed_entry(dest)?;
    }
    match mode {
        DeployMode::Copy => copy_dir_recursive(source, dest),
        DeployMode::Link => create_junction(dest, source),
    }
}

pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)
        .with_context(|| format!("failed to create directory {}", dst.display()))?;
    for entry in
        fs::read_dir(src).with_context(|| format!("failed to read directory {}", src.display()))?
    {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else if file_type.is_file() {
            fs::copy(&from, &to).with_context(|| {
                format!("failed to copy {} -> {}", from.display(), to.display())
            })?;
        } else if file_type.is_symlink() {
            if from.is_dir() {
                copy_dir_recursive(&from, &to)?;
            } else if from.is_file() {
                fs::copy(&from, &to).with_context(|| {
                    format!("failed to copy {} -> {}", from.display(), to.display())
                })?;
            }
        }
    }
    Ok(())
}

pub fn path_exists_or_reparse(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

pub fn is_reparse_point(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0)
        .unwrap_or(false)
}

pub fn read_junction_target(path: &Path) -> Result<PathBuf> {
    let raw = fs::read_link(path)
        .with_context(|| format!("failed to read link target of {}", path.display()))?;
    Ok(PathBuf::from(strip_windows_verbatim_prefix(&raw)))
}

pub fn remove_managed_entry(path: &Path) -> Result<()> {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    let is_reparse = (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0;
    if is_reparse {
        // Removing a directory junction with `remove_dir` detaches only the reparse point
        // and never touches files inside the target directory.
        if meta.is_dir() || fs::remove_dir(path).is_ok() {
            let _ = fs::remove_dir(path);
            if fs::symlink_metadata(path).is_ok() {
                fs::remove_dir(path).with_context(|| {
                    format!("failed to remove directory junction {}", path.display())
                })?;
            }
        } else {
            fs::remove_file(path)
                .with_context(|| format!("failed to remove symlink {}", path.display()))?;
        }
    } else if meta.is_dir() {
        fs::remove_dir_all(path)
            .with_context(|| format!("failed to remove directory {}", path.display()))?;
    } else {
        fs::remove_file(path)
            .with_context(|| format!("failed to remove file {}", path.display()))?;
    }
    Ok(())
}

pub fn create_junction(link: &Path, target: &Path) -> Result<()> {
    let abs_target = std::path::absolute(target)?;
    ensure!(
        abs_target.is_dir(),
        "Junction target must be an existing directory: {}",
        abs_target.display()
    );

    let print_name = strip_windows_verbatim_prefix(&abs_target);
    let substitute_name = if let Some(unc) = print_name.strip_prefix(r"\\") {
        format!(r"\??\UNC\{unc}")
    } else {
        format!(r"\??\{print_name}")
    };

    let sub_u16: Vec<u16> = substitute_name.encode_utf16().collect();
    let print_u16: Vec<u16> = print_name.encode_utf16().collect();
    let sub_bytes = u16::try_from(sub_u16.len() * 2).context("junction target path too long")?;
    let print_bytes = u16::try_from(print_u16.len() * 2).context("junction print path too long")?;
    let print_offset = sub_bytes
        .checked_add(2)
        .context("junction target path too long")?;
    let reparse_data_len = 8u16
        .checked_add(sub_bytes)
        .and_then(|v| v.checked_add(2))
        .and_then(|v| v.checked_add(print_bytes))
        .and_then(|v| v.checked_add(2))
        .context("junction reparse buffer overflow")?;

    let mut buffer = Vec::with_capacity(8 + usize::from(reparse_data_len));
    buffer.extend_from_slice(&IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes());
    buffer.extend_from_slice(&reparse_data_len.to_le_bytes());
    buffer.extend_from_slice(&0u16.to_le_bytes());
    buffer.extend_from_slice(&0u16.to_le_bytes());
    buffer.extend_from_slice(&sub_bytes.to_le_bytes());
    buffer.extend_from_slice(&print_offset.to_le_bytes());
    buffer.extend_from_slice(&print_bytes.to_le_bytes());
    for unit in &sub_u16 {
        buffer.extend_from_slice(&unit.to_le_bytes());
    }
    buffer.extend_from_slice(&0u16.to_le_bytes());
    for unit in &print_u16 {
        buffer.extend_from_slice(&unit.to_le_bytes());
    }
    buffer.extend_from_slice(&0u16.to_le_bytes());

    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(link)
        .with_context(|| format!("failed to create junction directory {}", link.display()))?;

    let set_result = (|| -> Result<()> {
        let handle = unsafe {
            Owned::new(CreateFileW(
                &HSTRING::from(link),
                FILE_GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                None,
            )?)
        };
        let mut returned = 0u32;
        unsafe {
            DeviceIoControl(
                *handle,
                FSCTL_SET_REPARSE_POINT,
                Some(buffer.as_ptr().cast()),
                u32::try_from(buffer.len()).context("junction buffer too large")?,
                None,
                0,
                Some(&mut returned),
                None,
            )?;
        }
        Ok(())
    })();

    if let Err(err) = set_result {
        let _ = fs::remove_dir(link);
        return Err(err).with_context(|| {
            format!(
                "failed to create directory junction {} -> {}",
                link.display(),
                abs_target.display()
            )
        });
    }

    Ok(())
}

pub fn strip_windows_verbatim_prefix(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if let Some(rest) = raw
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| raw.strip_prefix(r"\??\UNC\"))
    {
        format!(r"\\{rest}")
    } else if let Some(rest) = raw
        .strip_prefix(r"\\?\")
        .or_else(|| raw.strip_prefix(r"\??\"))
    {
        rest.to_string()
    } else {
        raw.into_owned()
    }
}

pub fn normalize_display_path(path: &Path) -> String {
    strip_windows_verbatim_prefix(path)
}

pub fn paths_equivalent(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
        let cleaned = strip_windows_verbatim_prefix(&abs).replace('/', "\\");
        cleaned.trim_end_matches('\\').to_ascii_lowercase()
    };
    norm(a) == norm(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "oh-my-antigravity-deploy-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn junction_round_trip_and_safe_removal_preserves_target() {
        let root = unique_temp_dir("junction");
        let target = root.join("source-skill");
        let link = root.join("linked-skill");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("SKILL.md"), "hello").unwrap();

        create_junction(&link, &target).unwrap();
        assert!(is_reparse_point(&link));
        assert_eq!(fs::read_to_string(link.join("SKILL.md")).unwrap(), "hello");

        let resolved = read_junction_target(&link).unwrap();
        assert!(
            paths_equivalent(&resolved, &target),
            "expected {}, got {}",
            target.display(),
            resolved.display()
        );

        // Removing the junction must never delete files inside target.
        remove_managed_entry(&link).unwrap();
        assert!(!path_exists_or_reparse(&link));
        assert_eq!(
            fs::read_to_string(target.join("SKILL.md")).unwrap(),
            "hello"
        );

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn managed_manifest_protects_unmanaged_entries() {
        let root = unique_temp_dir("protect");
        let existing = root.join("shuorenhua");
        fs::create_dir_all(&existing).unwrap();

        assert!(ensure_writable_target(&existing, false, false, "skill", "shuorenhua").is_err());
        assert!(ensure_writable_target(&existing, true, false, "skill", "shuorenhua").is_ok());
        assert!(ensure_writable_target(&existing, false, true, "skill", "shuorenhua").is_ok());

        fs::remove_dir_all(&root).unwrap();
    }
}
