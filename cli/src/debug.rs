use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};

use crate::assets::{
    AssetKind, SelectionFilter, Severity, discover_source_root, load_inventory, sorted_subdirs,
};
use crate::config::Config;
use crate::deploy::{
    ManagedManifest, ResolvedTargets, TargetOverrides, is_reparse_point, path_exists_or_reparse,
    paths_equivalent, read_junction_target, resolve_targets, strip_windows_verbatim_prefix,
};
use crate::json::{JsonValue, json_escape};

const MAX_RPC_HTTP_BYTES: usize = 8 * 1024 * 1024;
const RPC_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Default)]
pub struct DebugOptions {
    pub config: Option<PathBuf>,
    pub source: Option<PathBuf>,
    pub skills_dir: Option<PathBuf>,
    pub plugins_dir: Option<PathBuf>,
    pub gemini_skills_dir: Option<PathBuf>,
    pub no_bridge: bool,
    pub only: Option<AssetKind>,
    pub names: Vec<String>,
    pub live: bool,
    pub ls_address: Option<String>,
    pub strict: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncStatus {
    NotDeployed,
    LinkedOk(PathBuf),
    LinkedMismatch(PathBuf),
    CopiedInSync,
    CopiedDrifted(usize),
    Unmanaged,
}

impl SyncStatus {
    fn summary(&self) -> String {
        match self {
            SyncStatus::NotDeployed => "not deployed".to_string(),
            SyncStatus::LinkedOk(target) => format!("linked -> {}", target.display()),
            SyncStatus::LinkedMismatch(target) => {
                format!("linked (target mismatch -> {})", target.display())
            }
            SyncStatus::CopiedInSync => "copied (in-sync)".to_string(),
            SyncStatus::CopiedDrifted(diff) => format!("copied (drifted: {diff} file(s) differ)"),
            SyncStatus::Unmanaged => "unmanaged (exists on disk, not managed by CLI)".to_string(),
        }
    }
}

pub fn run(opts: DebugOptions) -> Result<()> {
    let loaded = Config::discover(opts.config.as_deref())?;
    let targets = resolve_targets(
        &loaded.config,
        loaded.path.as_deref(),
        TargetOverrides {
            skills_dir: opts.skills_dir.as_deref(),
            plugins_dir: opts.plugins_dir.as_deref(),
            gemini_skills_dir: opts.gemini_skills_dir.as_deref(),
            no_bridge: opts.no_bridge,
            ..TargetOverrides::default()
        },
    )?;

    let config_source = loaded
        .config
        .deploy
        .resolve_source(loaded.path.as_deref())?;
    let source_root = discover_source_root(opts.source.as_deref(), config_source.as_deref())?;
    let filter = SelectionFilter::from_config(&loaded.config.deploy, opts.only, opts.names.clone());
    let inventory = load_inventory(&source_root, &filter)?;

    println!("=== oh-my-antigravity debug ===");
    match &loaded.path {
        Some(path) => println!("Config: {}", path.display()),
        None => println!("Config: built-in defaults"),
    }
    println!("Source: {}", inventory.source_root.display());
    println!("Skills target: {}", targets.skills_dir.display());
    if let Some(bridge) = &targets.gemini_skills_dir {
        println!("Antigravity skills bridge: {}", bridge.display());
    } else {
        println!("Antigravity skills bridge: disabled");
    }
    println!("Plugins target: {}", targets.plugins_dir.display());

    let mut target_warnings = 0usize;

    if !inventory.diagnostics.is_empty() {
        println!("\n[Repository Diagnostics]");
        for diag in &inventory.diagnostics {
            print_diag("  ", diag.severity, &diag.message);
        }
    }

    if filter.wants_skills() {
        println!("\n[Skills ({})]", inventory.skills.len());
        let manifest = ManagedManifest::load(&targets.skills_dir)?;
        if inventory.skills.is_empty() {
            println!("  (none)");
        }
        for skill in &inventory.skills {
            let dest = targets.skills_dir.join(&skill.dir_name);
            let is_managed = manifest.entries.contains_key(&skill.dir_name);
            let status = inspect_target_sync(&skill.path, &dest, is_managed)?;
            if matches!(
                status,
                SyncStatus::CopiedDrifted(_) | SyncStatus::LinkedMismatch(_)
            ) {
                target_warnings += 1;
            }
            let bridge_note = match &targets.gemini_skills_dir {
                Some(bridge_dir) => {
                    let bridge_path = bridge_dir.join(&skill.dir_name);
                    let expected = if is_reparse_point(&dest) {
                        skill.path.as_path()
                    } else {
                        dest.as_path()
                    };
                    let (note, warn) = inspect_bridge(&bridge_path, expected, &dest);
                    if warn && !matches!(status, SyncStatus::NotDeployed) {
                        target_warnings += 1;
                    }
                    format!(" | bridge: {note}")
                }
                None => String::new(),
            };
            println!(
                "  - {} (name: {}) -> {}{}",
                skill.dir_name,
                skill.effective_name(),
                status.summary(),
                bridge_note
            );
            if let Some(desc) = &skill.description {
                println!("    desc: {}", truncate_single_line(desc, 100));
            }
            for diag in &skill.diagnostics {
                print_diag("    ", diag.severity, &diag.message);
            }
        }
        print_unmanaged_items(&targets.skills_dir, &manifest, "skills");
    }

    if filter.wants_plugins() {
        println!("\n[Plugins ({})]", inventory.plugins.len());
        let manifest = ManagedManifest::load(&targets.plugins_dir)?;
        if inventory.plugins.is_empty() {
            println!("  (none)");
        }
        for plugin in &inventory.plugins {
            let dest = targets.plugins_dir.join(&plugin.dir_name);
            let is_managed = manifest.entries.contains_key(&plugin.dir_name);
            let status = inspect_target_sync(&plugin.path, &dest, is_managed)?;
            if matches!(
                status,
                SyncStatus::CopiedDrifted(_) | SyncStatus::LinkedMismatch(_)
            ) {
                target_warnings += 1;
            }
            let mut parts = Vec::new();
            if !plugin.skills.is_empty() {
                parts.push(format!("skills={}", plugin.skills.len()));
            }
            if !plugin.agents.is_empty() {
                parts.push(format!("agents={}", plugin.agents.len()));
            }
            if plugin.has_rules {
                parts.push("rules".to_string());
            }
            if plugin.has_hooks {
                parts.push("hooks".to_string());
            }
            if !plugin.mcp_servers.is_empty() {
                parts.push(format!("mcp={}", plugin.mcp_servers.len()));
            }
            if plugin.disabled {
                parts.push("default=disabled".to_string());
            }
            let components = if parts.is_empty() {
                String::new()
            } else {
                format!(" [{}]", parts.join(", "))
            };
            println!(
                "  - {} (name: {}){} -> {}",
                plugin.dir_name,
                plugin.name,
                components,
                status.summary()
            );
            if let Some(desc) = &plugin.description {
                println!("    desc: {}", truncate_single_line(desc, 100));
            }
            for diag in &plugin.diagnostics {
                print_diag("    ", diag.severity, &diag.message);
            }
            for nested in &plugin.skills {
                for diag in &nested.diagnostics {
                    print_diag(
                        "    ",
                        diag.severity,
                        &format!("skills/{}: {}", nested.dir_name, diag.message),
                    );
                }
            }
        }
        print_unmanaged_items(&targets.plugins_dir, &manifest, "plugins");
    }

    // Optional live Language Server probe (GetAllPlugins).
    let ls_addr = opts
        .ls_address
        .clone()
        .or_else(|| env::var("ANTIGRAVITY_LS_ADDRESS").ok())
        .filter(|s| !s.trim().is_empty());
    if opts.live || ls_addr.is_some() {
        let addr = ls_addr.as_deref().unwrap_or("127.0.0.1:5387");
        let csrf = env::var("ANTIGRAVITY_CSRF_TOKEN").ok();
        println!("\n[Live Language Server Probe ({addr})]");
        match query_live_plugins(addr, csrf.as_deref(), &inventory.source_root) {
            Ok(live_plugins) => {
                if live_plugins.is_empty() {
                    println!("  Connected; no plugins reported.");
                } else {
                    for p in &live_plugins {
                        let state = if p.disabled { "disabled" } else { "enabled" };
                        let scope = if p.is_builtin {
                            "builtin"
                        } else if p.is_global {
                            "global"
                        } else {
                            "workspace"
                        };
                        println!(
                            "  - {} (dir: {}, {scope}, {state}) skills=[{}] mcp=[{}]",
                            p.name,
                            p.dir,
                            p.skills.join(", "),
                            p.mcp.join(", ")
                        );
                    }
                }
            }
            Err(err) => {
                if opts.live {
                    bail!("Live Language Server probe failed ({addr}): {err}");
                }
                println!("  Skipped (unreachable: {err})");
            }
        }
    }

    let errors = inventory.error_count();
    let warnings = inventory.warning_count() + target_warnings;
    println!("\nSummary: {errors} error(s), {warnings} warning(s).");

    if errors > 0 {
        bail!("Debug check failed with {errors} error(s).");
    }
    if opts.strict && warnings > 0 {
        bail!("Debug check failed under --strict with {warnings} warning(s).");
    }
    Ok(())
}

fn print_diag(indent: &str, severity: Severity, message: &str) {
    let tag = match severity {
        Severity::Error => "ERROR",
        Severity::Warning => "WARN ",
    };
    println!("{indent}[{tag}] {message}");
}

fn print_unmanaged_items(target_dir: &Path, manifest: &ManagedManifest, label: &str) {
    if !target_dir.is_dir() {
        return;
    }
    let Ok(subdirs) = sorted_subdirs(target_dir) else {
        return;
    };
    let unmanaged: Vec<String> = subdirs
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !manifest.entries.contains_key(name))
        .collect();
    if !unmanaged.is_empty() {
        println!("  Other unmanaged global {label}: {}", unmanaged.join(", "));
    }
}

pub fn inspect_target_sync(source: &Path, dest: &Path, is_managed: bool) -> Result<SyncStatus> {
    if !path_exists_or_reparse(dest) {
        return Ok(SyncStatus::NotDeployed);
    }
    if is_reparse_point(dest) {
        let target = read_junction_target(dest)?;
        if paths_equivalent(&target, source) {
            return Ok(SyncStatus::LinkedOk(target));
        }
        return Ok(SyncStatus::LinkedMismatch(target));
    }
    if !is_managed {
        return Ok(SyncStatus::Unmanaged);
    }
    let diff = count_dir_differences(source, dest)?;
    if diff == 0 {
        Ok(SyncStatus::CopiedInSync)
    } else {
        Ok(SyncStatus::CopiedDrifted(diff))
    }
}

fn inspect_bridge(bridge_path: &Path, expected_target: &Path, dest: &Path) -> (String, bool) {
    if !path_exists_or_reparse(bridge_path) {
        return ("missing".to_string(), true);
    }
    if is_reparse_point(bridge_path) {
        match read_junction_target(bridge_path) {
            Ok(actual) => {
                if paths_equivalent(&actual, expected_target) || paths_equivalent(&actual, dest) {
                    ("ok".to_string(), false)
                } else {
                    (format!("mismatch -> {}", actual.display()), true)
                }
            }
            Err(_) => ("unreadable link".to_string(), true),
        }
    } else {
        ("not a junction".to_string(), true)
    }
}

pub fn count_dir_differences(source: &Path, dest: &Path) -> Result<usize> {
    let mut src_files = BTreeMap::new();
    let mut dst_files = BTreeMap::new();
    collect_files(source, source, &mut src_files)?;
    collect_files(dest, dest, &mut dst_files)?;

    let mut diffs = 0usize;
    for (rel, src_path) in &src_files {
        match dst_files.get(rel) {
            Some(dst_path) => {
                let a = fs::read(src_path)?;
                let b = fs::read(dst_path)?;
                if a != b {
                    diffs += 1;
                }
            }
            None => diffs += 1,
        }
    }
    for rel in dst_files.keys() {
        if !src_files.contains_key(rel) {
            diffs += 1;
        }
    }
    Ok(diffs)
}

fn collect_files(root: &Path, current: &Path, out: &mut BTreeMap<String, PathBuf>) -> Result<()> {
    if !current.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, path);
        }
    }
    Ok(())
}

fn truncate_single_line(text: &str, max_chars: usize) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = compact.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}...")
    } else {
        prefix
    }
}

#[derive(Debug, Clone)]
pub struct LivePluginSummary {
    pub name: String,
    pub dir: String,
    pub disabled: bool,
    pub is_builtin: bool,
    pub is_global: bool,
    pub skills: Vec<String>,
    pub mcp: Vec<String>,
}

pub fn query_live_plugins(
    address: &str,
    csrf_token: Option<&str>,
    workspace: &Path,
) -> Result<Vec<LivePluginSummary>> {
    let host_port = address
        .strip_prefix("http://")
        .or_else(|| address.strip_prefix("https://"))
        .unwrap_or(address)
        .trim_end_matches('/');
    let sock_addrs = resolve_socket_addrs(host_port)?;
    let mut stream = connect_first(&sock_addrs, RPC_TIMEOUT)?;
    stream.set_write_timeout(Some(RPC_TIMEOUT))?;
    stream.set_read_timeout(Some(RPC_TIMEOUT))?;

    let ws_uri = path_to_file_uri(workspace);
    let body = format!(r#"{{"workspaceUris":[{}]}}"#, json_escape(&ws_uri));

    let mut req = format!(
        "POST /exa.language_server_pb.LanguageServerService/GetAllPlugins HTTP/1.1\r\n\
Host: {host_port}\r\n\
Content-Type: application/json\r\n\
Content-Length: {}\r\n\
Connection: close\r\n",
        body.len()
    );
    if let Some(token) = csrf_token.filter(|t| !t.trim().is_empty()) {
        req.push_str(&format!("x-codeium-csrf-token: {token}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(&body);

    stream.write_all(req.as_bytes())?;
    stream.flush()?;

    let deadline = Instant::now() + RPC_TIMEOUT;
    let response_bytes = read_rpc_http_body(stream, deadline)?;
    let response_text =
        std::str::from_utf8(&response_bytes).context("GetAllPlugins response is not UTF-8")?;
    let parsed = JsonValue::parse(response_text).context("invalid JSON from GetAllPlugins")?;

    let mut summaries = Vec::new();
    if let Some(plugins) = parsed.get("plugins").and_then(JsonValue::as_array) {
        for item in plugins {
            let name = item
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or("<unnamed>")
                .to_string();
            let dir = item
                .get("path")
                .and_then(JsonValue::as_str)
                .and_then(|p| p.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next())
                .unwrap_or("")
                .to_string();
            let disabled = item
                .get("disabled")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false);
            let is_builtin = item
                .get("isBuiltin")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false);
            let is_global = item
                .get("isGlobal")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false);
            let skills = item
                .get("skills")
                .and_then(JsonValue::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|s| s.get("name").and_then(JsonValue::as_str).map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let mcp = item
                .get("mcpServers")
                .and_then(JsonValue::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| {
                            m.get("serverName")
                                .and_then(JsonValue::as_str)
                                .map(String::from)
                        })
                        .collect()
                })
                .unwrap_or_default();
            summaries.push(LivePluginSummary {
                name,
                dir,
                disabled,
                is_builtin,
                is_global,
                skills,
                mcp,
            });
        }
    }
    Ok(summaries)
}

fn resolve_socket_addrs(host_port: &str) -> Result<Vec<SocketAddr>> {
    let addrs: Vec<SocketAddr> = host_port
        .to_socket_addrs()
        .with_context(|| format!("invalid Language Server address {host_port:?}"))?
        .collect();
    ensure!(!addrs.is_empty(), "could not resolve address {host_port:?}");
    Ok(addrs)
}

fn connect_first(addrs: &[SocketAddr], timeout: Duration) -> Result<TcpStream> {
    let mut last_err = None;
    for addr in addrs {
        match TcpStream::connect_timeout(addr, timeout) {
            Ok(stream) => return Ok(stream),
            Err(err) => last_err = Some(err),
        }
    }
    Err(last_err
        .map(anyhow::Error::from)
        .unwrap_or_else(|| anyhow::anyhow!("no socket addresses to connect to")))
}

fn path_to_file_uri(path: &Path) -> String {
    let cleaned = strip_windows_verbatim_prefix(path).replace('\\', "/");
    if cleaned.starts_with('/') {
        format!("file://{cleaned}")
    } else {
        format!("file:///{cleaned}")
    }
}

fn read_rpc_http_body(stream: TcpStream, deadline: Instant) -> Result<Vec<u8>> {
    struct TimedStream {
        stream: TcpStream,
        deadline: Instant,
    }
    impl Read for TimedStream {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(std::io::ErrorKind::TimedOut.into());
            }
            self.stream.set_read_timeout(Some(remaining))?;
            self.stream.read(buf)
        }
    }

    let mut reader =
        BufReader::new(TimedStream { stream, deadline }).take(MAX_RPC_HTTP_BYTES as u64 + 1);
    let mut status_line = String::new();
    reader.read_line(&mut status_line)?;
    ensure!(
        status_line.split_whitespace().nth(1) == Some("200"),
        "GetAllPlugins returned {}",
        status_line.trim()
    );

    let mut is_chunked = false;
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed.split_once(':') {
            if name.trim().eq_ignore_ascii_case("transfer-encoding")
                && value.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            } else if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = Some(value.trim().parse().context("invalid Content-Length")?);
            }
        }
    }

    let mut body = Vec::new();
    if is_chunked {
        loop {
            let mut size_line = String::new();
            reader.read_line(&mut size_line)?;
            let size =
                usize::from_str_radix(size_line.split(';').next().unwrap_or_default().trim(), 16)
                    .context("invalid chunk size")?;
            if size == 0 {
                break;
            }
            ensure!(size <= MAX_RPC_HTTP_BYTES - body.len(), "chunk too large");
            let start = body.len();
            body.resize(start + size, 0);
            reader.read_exact(&mut body[start..])?;
            let mut crlf = String::new();
            reader.read_line(&mut crlf)?;
        }
    } else if let Some(len) = content_length {
        ensure!(len <= MAX_RPC_HTTP_BYTES, "RPC response too large");
        body.resize(len, 0);
        reader.read_exact(&mut body)?;
    } else {
        reader.read_to_end(&mut body)?;
    }
    ensure!(reader.limit() > 0, "RPC response exceeded size limit");
    Ok(body)
}

#[allow(dead_code)]
fn _assert_targets_type(_: &ResolvedTargets) {}
