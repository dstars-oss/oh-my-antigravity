use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use clap::ValueEnum;

use crate::config::{DeployConfig, strip_matching_quotes};
use crate::json::JsonValue;

pub const SKILLS_DIR_NAME: &str = "skills";
pub const PLUGINS_DIR_NAME: &str = "plugins";
const SKILL_MD: &str = "SKILL.md";
const PLUGIN_JSON: &str = "plugin.json";

const ALLOWED_PLUGIN_FIELDS: [&str; 10] = [
    "name",
    "description",
    "logo",
    "suggestedPrompts",
    "displayName",
    "version",
    "author",
    "homepage",
    "repository",
    "disabled",
];

const ALLOWED_LOGO_EXTS: [&str; 5] = ["png", "svg", "jpg", "jpeg", "webp"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AssetKind {
    Skills,
    Plugins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
        }
    }

    pub fn warning(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillAsset {
    pub dir_name: String,
    pub path: PathBuf,
    pub skill_md: PathBuf,
    pub name: Option<String>,
    pub description: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
}

impl SkillAsset {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }

    pub fn effective_name(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.dir_name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginAsset {
    pub dir_name: String,
    pub path: PathBuf,
    pub manifest_path: PathBuf,
    pub name: String,
    pub description: Option<String>,
    pub disabled: bool,
    pub skills: Vec<SkillAsset>,
    pub agents: Vec<String>,
    pub has_rules: bool,
    pub has_hooks: bool,
    pub mcp_servers: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}

impl PluginAsset {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
            || self.skills.iter().any(SkillAsset::has_errors)
    }
}

#[derive(Debug, Clone)]
pub struct AssetInventory {
    pub source_root: PathBuf,
    pub skills: Vec<SkillAsset>,
    pub plugins: Vec<PluginAsset>,
    pub diagnostics: Vec<Diagnostic>,
}

impl AssetInventory {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
            || self.skills.iter().any(SkillAsset::has_errors)
            || self.plugins.iter().any(PluginAsset::has_errors)
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
            + self
                .skills
                .iter()
                .flat_map(|s| &s.diagnostics)
                .filter(|d| d.severity == Severity::Error)
                .count()
            + self
                .plugins
                .iter()
                .map(|p| {
                    p.diagnostics
                        .iter()
                        .filter(|d| d.severity == Severity::Error)
                        .count()
                        + p.skills
                            .iter()
                            .flat_map(|s| &s.diagnostics)
                            .filter(|d| d.severity == Severity::Error)
                            .count()
                })
                .sum::<usize>()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
            + self
                .skills
                .iter()
                .flat_map(|s| &s.diagnostics)
                .filter(|d| d.severity == Severity::Warning)
                .count()
            + self
                .plugins
                .iter()
                .map(|p| {
                    p.diagnostics
                        .iter()
                        .filter(|d| d.severity == Severity::Warning)
                        .count()
                        + p.skills
                            .iter()
                            .flat_map(|s| &s.diagnostics)
                            .filter(|d| d.severity == Severity::Warning)
                            .count()
                })
                .sum::<usize>()
    }
}

#[derive(Debug, Clone, Default)]
pub struct SelectionFilter {
    pub only: Option<AssetKind>,
    pub names: Vec<String>,
    pub include_skills: Vec<String>,
    pub exclude_skills: Vec<String>,
    pub include_plugins: Vec<String>,
    pub exclude_plugins: Vec<String>,
}

impl SelectionFilter {
    pub fn from_config(deploy: &DeployConfig, only: Option<AssetKind>, names: Vec<String>) -> Self {
        Self {
            only,
            names,
            include_skills: deploy.include_skills.clone(),
            exclude_skills: deploy.exclude_skills.clone(),
            include_plugins: deploy.include_plugins.clone(),
            exclude_plugins: deploy.exclude_plugins.clone(),
        }
    }

    pub fn wants_skills(&self) -> bool {
        !matches!(self.only, Some(AssetKind::Plugins))
    }

    pub fn wants_plugins(&self) -> bool {
        !matches!(self.only, Some(AssetKind::Skills))
    }

    pub fn matches_skill(&self, dir_name: &str) -> bool {
        if !self.wants_skills() {
            return false;
        }
        if !self.names.is_empty() {
            return self.names.iter().any(|n| n == dir_name);
        }
        if !self.include_skills.is_empty() && !self.include_skills.iter().any(|n| n == dir_name) {
            return false;
        }
        !self.exclude_skills.iter().any(|n| n == dir_name)
    }

    pub fn matches_plugin(&self, dir_name: &str) -> bool {
        if !self.wants_plugins() {
            return false;
        }
        if !self.names.is_empty() {
            return self.names.iter().any(|n| n == dir_name);
        }
        if !self.include_plugins.is_empty() && !self.include_plugins.iter().any(|n| n == dir_name) {
            return false;
        }
        !self.exclude_plugins.iter().any(|n| n == dir_name)
    }
}

pub fn discover_source_root(
    explicit: Option<&Path>,
    config_source: Option<&Path>,
) -> Result<PathBuf> {
    if let Some(path) = explicit.or(config_source) {
        let abs = std::path::absolute(path)?;
        ensure!(
            abs.is_dir(),
            "Source directory does not exist: {}",
            abs.display()
        );
        ensure!(
            abs.join(SKILLS_DIR_NAME).is_dir() || abs.join(PLUGINS_DIR_NAME).is_dir(),
            "Source directory {} must contain a `skills/` or `plugins/` directory.",
            abs.display()
        );
        return Ok(abs);
    }

    let mut roots = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(exe) = env::current_exe()
        && let Some(parent) = exe.parent()
    {
        roots.push(parent.to_path_buf());
    }

    for start in roots {
        if let Some(found) = find_asset_repo_upward(&start) {
            return Ok(std::path::absolute(found)?);
        }
    }

    bail!(
        "Could not locate repository root containing `skills/` and `plugins/`. \
         Run inside the repository, pass `--source <DIR>`, or set `[deploy].source` in config.toml."
    )
}

fn find_asset_repo_upward(start: &Path) -> Option<PathBuf> {
    for ancestor in start.ancestors() {
        let has_skills = ancestor.join(SKILLS_DIR_NAME).is_dir();
        let has_plugins = ancestor.join(PLUGINS_DIR_NAME).is_dir();
        let has_marker = ancestor.join("cli").join("Cargo.toml").is_file()
            || ancestor.join(".git").exists()
            || ancestor.join("config.example.toml").is_file();
        if (has_skills && has_plugins) || ((has_skills || has_plugins) && has_marker) {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

pub fn load_inventory(source_root: &Path, filter: &SelectionFilter) -> Result<AssetInventory> {
    let mut skills = Vec::new();
    let mut plugins = Vec::new();
    let mut diagnostics = Vec::new();

    if filter.wants_skills() {
        let skills_root = source_root.join(SKILLS_DIR_NAME);
        if skills_root.is_dir() {
            for entry in sorted_subdirs(&skills_root)? {
                let dir_name = entry.0;
                let dir_path = entry.1;
                if !filter.matches_skill(&dir_name) {
                    continue;
                }
                skills.push(inspect_skill(&dir_name, &dir_path));
            }
        }
    }

    if filter.wants_plugins() {
        let plugins_root = source_root.join(PLUGINS_DIR_NAME);
        if plugins_root.is_dir() {
            for entry in sorted_subdirs(&plugins_root)? {
                let dir_name = entry.0;
                let dir_path = entry.1;
                if !filter.matches_plugin(&dir_name) {
                    continue;
                }
                plugins.push(inspect_plugin(&dir_name, &dir_path));
            }
        }
    }

    if !filter.names.is_empty() {
        for requested in &filter.names {
            let found_skill = skills.iter().any(|s| s.dir_name == *requested);
            let found_plugin = plugins.iter().any(|p| p.dir_name == *requested);
            if !found_skill && !found_plugin {
                diagnostics.push(Diagnostic::error(format!(
                    "Requested asset `{requested}` was not found under {}",
                    source_root.display()
                )));
            }
        }
    }

    // Detect duplicate skill names.
    let mut skill_names: HashMap<String, String> = HashMap::new();
    for skill in &skills {
        if let Some(name) = &skill.name
            && let Some(prev) = skill_names.insert(name.clone(), skill.dir_name.clone())
        {
            diagnostics.push(Diagnostic::error(format!(
                "Duplicate skill name `{name}` declared by both `skills/{prev}` and `skills/{}`",
                skill.dir_name
            )));
        }
    }

    // Detect duplicate plugin names (Antigravity silently drops the second one).
    let mut plugin_names: HashMap<String, String> = HashMap::new();
    let mut mcp_owners: HashMap<String, String> = HashMap::new();
    for plugin in &plugins {
        if let Some(prev) = plugin_names.insert(plugin.name.clone(), plugin.dir_name.clone()) {
            diagnostics.push(Diagnostic::error(format!(
                "Duplicate plugin name `{}` declared by both `plugins/{prev}` and `plugins/{}` (Antigravity silently drops collisions)",
                plugin.name, plugin.dir_name
            )));
        }
        for server in &plugin.mcp_servers {
            if let Some(prev) = mcp_owners.insert(server.clone(), plugin.dir_name.clone()) {
                diagnostics.push(Diagnostic::warning(format!(
                    "Duplicate MCP server name `{server}` across `plugins/{prev}` and `plugins/{}` (MCP server names share one global namespace)",
                    plugin.dir_name
                )));
            }
        }
    }

    Ok(AssetInventory {
        source_root: source_root.to_path_buf(),
        skills,
        plugins,
        diagnostics,
    })
}

pub fn sorted_subdirs(root: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(root)
        .with_context(|| format!("failed to read directory {}", root.display()))?
    {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            dirs.push((name, path));
        }
    }
    dirs.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(dirs)
}

pub fn inspect_skill(dir_name: &str, dir_path: &Path) -> SkillAsset {
    let skill_md = dir_path.join(SKILL_MD);
    let mut diagnostics = Vec::new();
    let mut name = None;
    let mut description = None;

    if !skill_md.is_file() {
        diagnostics.push(Diagnostic::error(format!(
            "Missing required `{SKILL_MD}` in {}",
            dir_path.display()
        )));
    } else {
        match fs::read_to_string(&skill_md) {
            Ok(content) => match parse_skill_frontmatter(&content) {
                Ok((fields, body)) => {
                    match fields
                        .get("name")
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                    {
                        Some(parsed_name) => {
                            if !is_kebab_case(parsed_name) {
                                diagnostics.push(Diagnostic::warning(format!(
                                    "Skill `name` ({parsed_name:?}) should use lowercase kebab-case"
                                )));
                            }
                            if parsed_name != dir_name {
                                diagnostics.push(Diagnostic::warning(format!(
                                    "Skill `name` ({parsed_name:?}) differs from directory name ({dir_name:?})"
                                )));
                            }
                            name = Some(parsed_name.to_string());
                        }
                        None => {
                            diagnostics.push(Diagnostic::error(
                                "SKILL.md frontmatter is missing required `name` field",
                            ));
                        }
                    }

                    match fields
                        .get("description")
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                    {
                        Some(parsed_desc) => {
                            if parsed_desc.len() < 12 {
                                diagnostics.push(Diagnostic::warning(
                                    "Skill `description` is very short; clear trigger guidance improves activation",
                                ));
                            }
                            description = Some(parsed_desc.to_string());
                        }
                        None => {
                            diagnostics.push(Diagnostic::error(
                                "SKILL.md frontmatter is missing required `description` field",
                            ));
                        }
                    }

                    if body.trim().is_empty() {
                        diagnostics.push(Diagnostic::warning(
                            "SKILL.md has empty body instructions after frontmatter",
                        ));
                    }

                    for missing in find_missing_relative_links(dir_path, body) {
                        diagnostics.push(Diagnostic::warning(format!(
                            "Relative link target `{missing}` does not exist under skill directory"
                        )));
                    }
                }
                Err(err) => {
                    diagnostics.push(Diagnostic::error(format!(
                        "Invalid SKILL.md frontmatter: {err}"
                    )));
                }
            },
            Err(err) => {
                diagnostics.push(Diagnostic::error(format!(
                    "Failed to read {SKILL_MD}: {err}"
                )));
            }
        }
    }

    SkillAsset {
        dir_name: dir_name.to_string(),
        path: dir_path.to_path_buf(),
        skill_md,
        name,
        description,
        diagnostics,
    }
}

pub fn inspect_plugin(dir_name: &str, dir_path: &Path) -> PluginAsset {
    let manifest_path = dir_path.join(PLUGIN_JSON);
    let mut diagnostics = Vec::new();
    let mut name = dir_name.to_string();
    let mut description = None;
    let mut disabled = false;

    if !manifest_path.is_file() {
        diagnostics.push(Diagnostic::error(format!(
            "Missing required `{PLUGIN_JSON}` in {}",
            dir_path.display()
        )));
    } else {
        match fs::read_to_string(&manifest_path) {
            Ok(raw) => match JsonValue::parse_jsonc(&raw) {
                Ok(parsed) => {
                    if let Some(entries) = parsed.as_object() {
                        for (key, value) in entries {
                            if !ALLOWED_PLUGIN_FIELDS.contains(&key.as_str()) {
                                diagnostics.push(Diagnostic::warning(format!(
                                    "Unknown top-level field `{key}` in plugin.json (silently discarded by Antigravity)"
                                )));
                            }
                            match key.as_str() {
                                "name" => match value.as_str().map(str::trim) {
                                    Some(s) if !s.is_empty() => {
                                        if !is_kebab_case(s) {
                                            diagnostics.push(Diagnostic::warning(format!(
                                                "Plugin `name` ({s:?}) should use lowercase kebab-case"
                                            )));
                                        }
                                        name = s.to_string();
                                    }
                                    _ => diagnostics.push(Diagnostic::error(
                                        "plugin.json `name` must be a non-empty string",
                                    )),
                                },
                                "description" => match value.as_str().map(str::trim) {
                                    Some(s) if !s.is_empty() => description = Some(s.to_string()),
                                    _ => diagnostics.push(Diagnostic::warning(
                                        "plugin.json `description` should be a non-empty string",
                                    )),
                                },
                                "disabled" => match value.as_bool() {
                                    Some(flag) => disabled = flag,
                                    None => diagnostics.push(Diagnostic::error(
                                        "plugin.json `disabled` must be a boolean",
                                    )),
                                },
                                "logo" => match value.as_str().map(str::trim) {
                                    Some(logo) if !logo.is_empty() => {
                                        validate_plugin_logo(dir_path, logo, &mut diagnostics);
                                    }
                                    _ => diagnostics.push(Diagnostic::warning(
                                        "plugin.json `logo` should be a non-empty relative path",
                                    )),
                                },
                                "suggestedPrompts" => match value.as_array() {
                                    Some(prompts) => {
                                        if prompts.len() > 3 {
                                            diagnostics.push(Diagnostic::warning(format!(
                                                "plugin.json `suggestedPrompts` has {} items; Antigravity ignores prompts beyond 3",
                                                prompts.len()
                                            )));
                                        }
                                    }
                                    None => diagnostics.push(Diagnostic::error(
                                        "plugin.json `suggestedPrompts` must be an array of strings",
                                    )),
                                },
                                _ => {}
                            }
                        }
                        if description.is_none() {
                            diagnostics.push(Diagnostic::warning(
                                "plugin.json is missing `description` (used in UI and search)",
                            ));
                        }
                    } else {
                        diagnostics.push(Diagnostic::error(
                            "plugin.json top-level value must be a JSON object",
                        ));
                    }
                }
                Err(err) => {
                    diagnostics.push(Diagnostic::error(format!(
                        "Invalid JSONC in plugin.json: {err}"
                    )));
                }
            },
            Err(err) => {
                diagnostics.push(Diagnostic::error(format!(
                    "Failed to read plugin.json: {err}"
                )));
            }
        }
    }

    // Check hooks.json placement & syntax.
    let root_hooks = dir_path.join("hooks.json");
    let nested_hooks = dir_path.join("hooks").join("hooks.json");
    let has_hooks = root_hooks.is_file();
    if has_hooks {
        match fs::read_to_string(&root_hooks).and_then(|s| {
            JsonValue::parse(&s)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        }) {
            Ok(val) if val.as_object().is_some() => {}
            Ok(_) => diagnostics.push(Diagnostic::error(
                "hooks.json top-level value must be a JSON object",
            )),
            Err(err) => diagnostics.push(Diagnostic::error(format!("Invalid hooks.json: {err}"))),
        }
    } else if nested_hooks.is_file() {
        diagnostics.push(Diagnostic::warning(
            "Found `hooks/hooks.json` without root `hooks.json`; native Antigravity plugins only load `<plugin>/hooks.json`",
        ));
    }

    // Check mcp_config.json syntax & collect server names.
    let mut mcp_servers = Vec::new();
    let mcp_path = dir_path.join("mcp_config.json");
    if mcp_path.is_file() {
        match fs::read_to_string(&mcp_path) {
            Ok(raw) => match JsonValue::parse(&raw) {
                Ok(parsed) => {
                    if let Some(servers) = parsed.get("mcpServers").and_then(JsonValue::as_object) {
                        for (server_name, _) in servers {
                            mcp_servers.push(server_name.clone());
                        }
                    } else {
                        diagnostics.push(Diagnostic::warning(
                            "mcp_config.json does not contain a `mcpServers` object",
                        ));
                    }
                }
                Err(err) => {
                    diagnostics.push(Diagnostic::error(format!("Invalid mcp_config.json: {err}")));
                }
            },
            Err(err) => {
                diagnostics.push(Diagnostic::error(format!(
                    "Failed to read mcp_config.json: {err}"
                )));
            }
        }
    }

    // Inspect bundled skills.
    let mut skills = Vec::new();
    let nested_skills_dir = dir_path.join(SKILLS_DIR_NAME);
    if nested_skills_dir.is_dir()
        && let Ok(subdirs) = sorted_subdirs(&nested_skills_dir)
    {
        for (skill_dir_name, skill_path) in subdirs {
            skills.push(inspect_skill(&skill_dir_name, &skill_path));
        }
    }

    // Inspect bundled agents and rules.
    let mut agents = Vec::new();
    let agents_dir = dir_path.join("agents");
    if agents_dir.is_dir()
        && let Ok(entries) = fs::read_dir(&agents_dir)
    {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && let Some(stem) = path.file_stem()
            {
                agents.push(stem.to_string_lossy().into_owned());
            }
        }
        agents.sort();
    }

    let rules_dir = dir_path.join("rules");
    let has_rules = rules_dir.is_dir()
        && fs::read_dir(&rules_dir)
            .ok()
            .is_some_and(|mut it| it.any(|e| e.ok().is_some_and(|e| e.path().is_file())));

    PluginAsset {
        dir_name: dir_name.to_string(),
        path: dir_path.to_path_buf(),
        manifest_path,
        name,
        description,
        disabled,
        skills,
        agents,
        has_rules,
        has_hooks,
        mcp_servers,
        diagnostics,
    }
}

fn validate_plugin_logo(plugin_dir: &Path, logo: &str, diagnostics: &mut Vec<Diagnostic>) {
    if logo.starts_with("http://") || logo.starts_with("https://") || Path::new(logo).is_absolute()
    {
        diagnostics.push(Diagnostic::warning(format!(
            "plugin.json `logo` ({logo:?}) must be a relative path; URLs and absolute paths are silently rejected"
        )));
        return;
    }
    let ext_ok = Path::new(logo)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            ALLOWED_LOGO_EXTS
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(ext))
        });
    if !ext_ok {
        diagnostics.push(Diagnostic::warning(format!(
            "plugin.json `logo` ({logo:?}) should end with one of .png, .svg, .jpg, .jpeg, .webp"
        )));
    }
    if !plugin_dir.join(logo).is_file() {
        diagnostics.push(Diagnostic::warning(format!(
            "plugin.json `logo` file `{logo}` does not exist in plugin directory"
        )));
    }
}

pub fn parse_skill_frontmatter(content: &str) -> Result<(BTreeMap<String, String>, &str)> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut offset = 0usize;
    let first_line = next_line(content, &mut offset)
        .context("SKILL.md is empty; expected YAML frontmatter starting with `---`")?;
    ensure!(
        first_line.trim() == "---",
        "SKILL.md must start with YAML frontmatter delimiter `---`"
    );

    let fm_start = offset;
    let mut fm_end = None;
    while let Some(line) = next_line(content, &mut offset) {
        if line.trim() == "---" {
            fm_end = Some((offset - line.len(), offset));
            break;
        }
    }
    let (block_end, body_start) =
        fm_end.context("unterminated YAML frontmatter (missing closing `---`)")?;
    let fm_text = &content[fm_start..block_end];
    let body = &content[body_start..];

    let lines: Vec<&str> = fm_text.lines().collect();
    let mut fields = BTreeMap::new();
    let mut idx = 0usize;

    while idx < lines.len() {
        let line = lines[idx];
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx += 1;
            continue;
        }
        ensure!(
            !line.starts_with([' ', '\t']),
            "unexpected indented line in YAML frontmatter: {line:?}"
        );
        let (key, raw_value) = line
            .split_once(':')
            .with_context(|| format!("expected `key: value` in frontmatter line {line:?}"))?;
        let key = key.trim().to_string();
        let val = raw_value.trim();

        if matches!(val, ">" | ">-" | ">+" | "|" | "|-" | "|+") {
            let folded = val.starts_with('>');
            idx += 1;
            let mut block_lines = Vec::new();
            let mut base_indent: Option<usize> = None;
            while idx < lines.len() {
                let next = lines[idx];
                if next.trim().is_empty() {
                    block_lines.push("");
                    idx += 1;
                    continue;
                }
                let indent = next.len() - next.trim_start_matches([' ', '\t']).len();
                if indent == 0 {
                    break;
                }
                let min_indent = *base_indent.get_or_insert(indent);
                let strip = indent.min(min_indent);
                block_lines.push(&next[strip..]);
                idx += 1;
            }
            let joined = if folded {
                fold_yaml_block(&block_lines)
            } else {
                block_lines.join("\n").trim_end().to_string()
            };
            fields.insert(key, joined);
        } else {
            let cleaned = strip_matching_quotes(val).trim().to_string();
            fields.insert(key, cleaned);
            idx += 1;
        }
    }

    Ok((fields, body))
}

fn next_line<'a>(input: &'a str, offset: &mut usize) -> Option<&'a str> {
    if *offset >= input.len() {
        return None;
    }
    let start = *offset;
    match input[start..].find('\n') {
        Some(rel) => {
            *offset = start + rel + 1;
            Some(&input[start..*offset])
        }
        None => {
            *offset = input.len();
            Some(&input[start..])
        }
    }
}

fn fold_yaml_block(lines: &[&str]) -> String {
    let mut out = String::new();
    let mut prev_blank = false;
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            prev_blank = true;
            continue;
        }
        if !out.is_empty() {
            if prev_blank {
                out.push_str("\n\n");
            } else {
                out.push(' ');
            }
        }
        out.push_str(trimmed);
        prev_blank = false;
    }
    out
}

fn is_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn find_missing_relative_links(skill_dir: &Path, body: &str) -> Vec<String> {
    let mut missing = Vec::new();
    let mut in_fence = false;

    for line in body.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut rest = line;
        while let Some(idx) = rest.find("](") {
            let after = &rest[idx + 2..];
            let Some(close) = after.find(')') else {
                break;
            };
            let target = after[..close].trim();
            if target.starts_with("./") || target.starts_with("../") {
                let clean = target
                    .split(['#', '?'])
                    .next()
                    .unwrap_or(target)
                    .trim_matches(['<', '>']);
                if !clean.is_empty() && !skill_dir.join(clean).exists() {
                    missing.push(clean.to_string());
                }
            }
            rest = &after[close + 1..];
        }
    }
    missing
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
            "oh-my-antigravity-assets-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parses_folded_and_inline_skill_frontmatter() {
        let content = "---\r\nname: doc-coauthoring\r\ndescription: >-\r\n  First line\r\n  second line.\r\n---\r\n# Body\r\n";
        let (fields, body) = parse_skill_frontmatter(content).unwrap();
        assert_eq!(
            fields.get("name").map(String::as_str),
            Some("doc-coauthoring")
        );
        assert_eq!(
            fields.get("description").map(String::as_str),
            Some("First line second line.")
        );
        assert_eq!(body.trim(), "# Body");
    }

    #[test]
    fn validates_skill_and_plugin_diagnostics() {
        let root = unique_temp_dir("validate");
        let good_skill = root.join("skills").join("demo-skill");
        fs::create_dir_all(good_skill.join("scripts")).unwrap();
        fs::write(good_skill.join("scripts").join("run.ps1"), "echo hi").unwrap();
        fs::write(
            good_skill.join("SKILL.md"),
            "---\nname: demo-skill\ndescription: A valid skill with an existing script.\n---\nRun [script](./scripts/run.ps1) and [missing](./references/missing.md).\n",
        )
        .unwrap();

        let bad_plugin = root.join("plugins").join("my-plugin");
        fs::create_dir_all(bad_plugin.join("hooks")).unwrap();
        fs::write(
            bad_plugin.join("plugin.json"),
            "// JSONC allowed\n{\"name\":\"my-plugin\",\"extraField\":123,}\n",
        )
        .unwrap();
        fs::write(bad_plugin.join("hooks").join("hooks.json"), "{}").unwrap();

        let inv = load_inventory(&root, &SelectionFilter::default()).unwrap();
        assert_eq!(inv.skills.len(), 1);
        assert!(!inv.skills[0].has_errors());
        assert!(
            inv.skills[0]
                .diagnostics
                .iter()
                .any(|d| d.message.contains("missing.md"))
        );

        assert_eq!(inv.plugins.len(), 1);
        assert!(!inv.plugins[0].has_errors());
        assert!(
            inv.plugins[0]
                .diagnostics
                .iter()
                .any(|d| d.message.contains("extraField"))
        );
        assert!(
            inv.plugins[0]
                .diagnostics
                .iter()
                .any(|d| d.message.contains("hooks/hooks.json"))
        );

        fs::remove_dir_all(&root).unwrap();
    }
}
