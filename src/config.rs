use std::env;
use std::fmt;
use std::fs;
use std::net::Ipv6Addr;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer};

use crate::local_app_data;

pub const CONFIG_FILE_NAME: &str = "config.toml";
const PROGRAM: &str = env!("CARGO_PKG_NAME");
const DEFAULT_PROXY_SERVER: &str = "http://127.0.0.1:7897";
const DEFAULT_NO_PROXY: [&str; 3] = ["localhost", "127.0.0.1", "::1"];
const DEFAULT_VERIFY_TIMEOUT_MS: u32 = 15_000;
const DEFAULT_FONT_FAMILY: &str = "IntelHY";
const DEFAULT_FONT_SIZE_PX: f64 = 13.0;
const MIN_FONT_SIZE_PX: f64 = 8.0;
const MAX_FONT_SIZE_PX: f64 = 48.0;

pub const DEFAULT_CONFIG_TEMPLATE: &str = r#"# oh-my-antigravity configuration file
#
# Launch discovery order when `--config` is omitted:
#   1. <oh-my-antigravity.exe directory>\config.toml
#   2. %LOCALAPPDATA%\oh-my-antigravity\config.toml
#   3. Built-in defaults

[antigravity]
# Optional path to Antigravity.exe.
# Relative paths are resolved relative to the directory containing this file.
# Omit this key to use %LOCALAPPDATA%\Programs\antigravity\Antigravity.exe.
# exe = 'C:\Users\you\AppData\Local\Programs\antigravity\Antigravity.exe'

[proxy]
# Enable or disable proxy injection.
# When false, no Chromium proxy flags are added, proxy environment variables
# are left untouched, and language_server.exe verification is skipped.
enabled = true

# Proxy URL for Chromium and the language server.
# Must not contain spaces or embedded credentials (user:pass@host).
server = "http://127.0.0.1:7897"

# Hosts excluded from the proxy (NO_PROXY and Chromium --proxy-bypass-list).
# Accepts either a TOML array of strings or a comma/semicolon-separated string.
no_proxy = ["localhost", "127.0.0.1", "::1"]

# Inject HTTP_PROXY / HTTPS_PROXY / ALL_PROXY / NO_PROXY into the child process.
# When false, inherited proxy environment variables are removed and verification is skipped.
inject_env = true

# Verify that language_server.exe inherits the expected proxy environment variables.
verify_env = true

# Maximum time in milliseconds to wait for language_server.exe verification.
# Set to 0 to disable verification.
verify_timeout_ms = 15000

[font]
# Enable or disable process-scoped UI font injection via Electron's one-shot Node Inspector.
# Does not modify Antigravity installation files; closes the inspector immediately after injection.
enabled = true

# Primary UI font family (single family name or comma-separated list).
family = "IntelHY"

# Optional monospace/code font family. Omit or leave blank to inherit `family`.
# mono_family = "IntelHY"

# Base UI font size in pixels (8..=48). Accepts a string like "13px" or a number like 13.
size = "13px"
"#;

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub antigravity: AntigravityConfig,
    pub proxy: ProxyConfig,
    pub font: FontConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AntigravityConfig {
    #[serde(deserialize_with = "deserialize_optional_path")]
    pub exe: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProxyConfig {
    pub enabled: bool,
    pub server: String,
    #[serde(deserialize_with = "deserialize_no_proxy")]
    pub no_proxy: Vec<String>,
    pub inject_env: bool,
    pub verify_env: bool,
    pub verify_timeout_ms: u32,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            server: DEFAULT_PROXY_SERVER.to_string(),
            no_proxy: DEFAULT_NO_PROXY.into_iter().map(str::to_string).collect(),
            inject_env: true,
            verify_env: true,
            verify_timeout_ms: DEFAULT_VERIFY_TIMEOUT_MS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FontSize(f64);

impl Default for FontSize {
    fn default() -> Self {
        Self(DEFAULT_FONT_SIZE_PX)
    }
}

impl FontSize {
    pub fn px(self) -> f64 {
        self.0
    }

    pub fn scale(self) -> f64 {
        self.0 / 14.0
    }

    pub fn format_px(self) -> String {
        if self.0.fract() == 0.0 {
            format!("{}px", self.0 as i64)
        } else {
            let formatted = format!("{:.4}", self.0);
            let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
            format!("{trimmed}px")
        }
    }

    pub fn format_scale(self) -> String {
        let formatted = format!("{:.6}", self.scale());
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        trimmed.to_string()
    }
}

impl<'de> Deserialize<'de> for FontSize {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FontSizeVisitor;

        impl Visitor<'_> for FontSizeVisitor {
            type Value = FontSize;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a pixel font size such as \"13px\", \"13.5px\", or 13")
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> std::result::Result<Self::Value, E> {
                Ok(FontSize(value as f64))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> std::result::Result<Self::Value, E> {
                Ok(FontSize(value as f64))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> std::result::Result<Self::Value, E> {
                if !value.is_finite() {
                    return Err(E::custom("font size must be a finite number"));
                }
                Ok(FontSize(value))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> std::result::Result<Self::Value, E> {
                let trimmed = value.trim();
                let number_part = trimmed
                    .len()
                    .checked_sub(2)
                    .filter(|&idx| {
                        trimmed.is_char_boundary(idx) && trimmed[idx..].eq_ignore_ascii_case("px")
                    })
                    .map_or(trimmed, |idx| trimmed[..idx].trim());
                let parsed: f64 = number_part.parse().map_err(|_| {
                    E::custom(format!(
                        "invalid font size {value:?}; expected e.g. \"13px\" or 13"
                    ))
                })?;
                if !parsed.is_finite() {
                    return Err(E::custom("font size must be a finite number"));
                }
                Ok(FontSize(parsed))
            }
        }

        deserializer.deserialize_any(FontSizeVisitor)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontConfig {
    pub enabled: bool,
    pub family: String,
    #[serde(deserialize_with = "deserialize_optional_string")]
    pub mono_family: Option<String>,
    pub size: FontSize,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            family: DEFAULT_FONT_FAMILY.to_string(),
            mono_family: None,
            size: FontSize::default(),
        }
    }
}

impl FontConfig {
    pub fn effective_family(&self) -> &str {
        self.family.trim()
    }

    pub fn effective_mono_family(&self) -> &str {
        self.mono_family
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.effective_family())
    }

    pub fn validate(&self) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        validate_font_family("family", &self.family)?;
        if let Some(mono) = self.mono_family.as_deref()
            && !mono.trim().is_empty()
        {
            validate_font_family("mono_family", mono)?;
        }
        let px = self.size.px();
        ensure!(
            px.is_finite() && (MIN_FONT_SIZE_PX..=MAX_FONT_SIZE_PX).contains(&px),
            "Font `size` must be between {MIN_FONT_SIZE_PX}px and {MAX_FONT_SIZE_PX}px."
        );
        Ok(())
    }
}

fn validate_font_family(field: &str, value: &str) -> Result<()> {
    let trimmed = value.trim();
    ensure!(
        !trimmed.is_empty(),
        "Font `{field}` must not be empty when [font].enabled is true."
    );
    ensure!(
        !trimmed.chars().any(char::is_control)
            && !trimmed.contains('{')
            && !trimmed.contains('}')
            && !trimmed.contains(';')
            && !trimmed.contains('\\')
            && !trimmed.contains("/*")
            && !trimmed.contains("*/"),
        "Font `{field}` contains invalid control or CSS-breaking characters."
    );
    let mut count = 0usize;
    for part in trimmed.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let unquoted = strip_matching_quotes(part);
        ensure!(
            !unquoted.trim().is_empty() && !unquoted.contains('"') && !unquoted.contains('\''),
            "Font `{field}` contains invalid quotes or an empty family name."
        );
        count += 1;
    }
    ensure!(
        count > 0,
        "Font `{field}` must specify at least one font family name."
    );
    Ok(())
}

pub(crate) fn strip_matching_quotes(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoadedConfig {
    pub config: Config,
    pub path: Option<PathBuf>,
}

impl Config {
    pub fn parse(content: &str) -> Result<Self> {
        let config: Self = toml::from_str(content)?;
        config.validate()?;
        Ok(config)
    }

    pub fn load(path: &Path) -> Result<Self> {
        ensure!(
            path.exists(),
            "Config file not found at {}.",
            path.display()
        );
        ensure!(
            path.is_file(),
            "Config path is not a file: {}.",
            path.display()
        );
        let content = fs::read_to_string(path)
            .with_context(|| format!("failed to read config file {}", path.display()))?;
        Self::parse(&content).with_context(|| format!("invalid config file {}", path.display()))
    }

    pub fn discover(explicit: Option<&Path>) -> Result<LoadedConfig> {
        if let Some(path) = explicit {
            let abs = std::path::absolute(path)?;
            let config = Self::load(&abs)?;
            return Ok(LoadedConfig {
                config,
                path: Some(abs),
            });
        }

        let mut candidates = Vec::with_capacity(2);
        if let Ok(exe) = env::current_exe()
            && let Some(dir) = exe.parent()
        {
            candidates.push(dir.join(CONFIG_FILE_NAME));
        }
        if let Ok(app_data) = local_app_data() {
            candidates.push(app_data.join(PROGRAM).join(CONFIG_FILE_NAME));
        }
        Self::discover_in(&candidates)
    }

    fn discover_in(candidates: &[PathBuf]) -> Result<LoadedConfig> {
        for candidate in candidates {
            if candidate.is_file() {
                let abs = std::path::absolute(candidate)?;
                let config = Self::load(&abs)?;
                return Ok(LoadedConfig {
                    config,
                    path: Some(abs),
                });
            }
        }
        let config = Self::default();
        config.validate()?;
        Ok(LoadedConfig { config, path: None })
    }

    pub fn validate(&self) -> Result<()> {
        self.proxy.validate()?;
        self.font.validate()?;
        Ok(())
    }

    pub fn exe_path(&self, config_path: Option<&Path>) -> Result<PathBuf> {
        let explicit = self
            .antigravity
            .exe
            .as_deref()
            .filter(|path| !path.as_os_str().to_string_lossy().trim().is_empty());
        match explicit {
            Some(path) if path.is_absolute() => Ok(std::path::absolute(path)?),
            Some(path) => match config_path.and_then(Path::parent) {
                Some(base) if !base.as_os_str().is_empty() => {
                    Ok(std::path::absolute(base.join(path))?)
                }
                _ => Ok(std::path::absolute(path)?),
            },
            None => Ok(local_app_data()?.join(r"Programs\antigravity\Antigravity.exe")),
        }
    }

    pub fn resolve_exe(&self, config_path: Option<&Path>) -> Result<PathBuf> {
        let path = self.exe_path(config_path)?;
        ensure!(
            path.is_file(),
            "Antigravity not found at {}. Set [antigravity].exe in your config.toml.",
            path.display()
        );
        Ok(path)
    }
}

impl ProxyConfig {
    pub fn validate(&self) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        // The proxy appears in Chromium's command line and process environment.
        ensure!(
            !self.server.is_empty()
                && !self.server.contains('@')
                && !self.server.contains(char::is_whitespace),
            "Provide a proxy address without spaces or embedded credentials."
        );
        Ok(())
    }

    pub fn should_verify(&self) -> bool {
        self.enabled && self.inject_env && self.verify_env && self.verify_timeout_ms > 0
    }

    fn normalized_no_proxy(&self) -> Vec<String> {
        normalize_no_proxy(&self.no_proxy)
    }

    pub fn no_proxy_env(&self) -> String {
        self.normalized_no_proxy().join(",")
    }

    pub fn proxy_bypass_list(&self) -> Option<String> {
        let rules: Vec<String> = self
            .normalized_no_proxy()
            .into_iter()
            .map(|rule| {
                if rule.parse::<Ipv6Addr>().is_ok() {
                    format!("[{rule}]")
                } else {
                    rule
                }
            })
            .collect();
        (!rules.is_empty()).then(|| rules.join(";"))
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StringOrSeq {
    One(String),
    Many(Vec<String>),
}

fn normalize_no_proxy<I, S>(entries: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    entries
        .into_iter()
        .flat_map(|entry| {
            entry
                .as_ref()
                .split([',', ';'])
                .map(str::trim)
                .filter(|rule| !rule.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn deserialize_no_proxy<'de, D>(deserializer: D) -> std::result::Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    match StringOrSeq::deserialize(deserializer)? {
        StringOrSeq::One(raw) => Ok(normalize_no_proxy([raw])),
        StringOrSeq::Many(list) => Ok(normalize_no_proxy(list)),
    }
}

fn deserialize_optional_path<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<PathBuf>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.filter(|s| !s.trim().is_empty()).map(PathBuf::from))
}

fn deserialize_optional_string<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.filter(|s| !s.trim().is_empty()))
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
            "oh-my-antigravity-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_template_round_trips_and_matches_example_file() {
        let parsed = Config::parse(DEFAULT_CONFIG_TEMPLATE).unwrap();
        assert_eq!(parsed, Config::default());
        assert_eq!(parsed.proxy.no_proxy_env(), "localhost,127.0.0.1,::1");
        assert_eq!(
            parsed.proxy.proxy_bypass_list().as_deref(),
            Some("localhost;127.0.0.1;[::1]")
        );
        assert!(parsed.proxy.should_verify());
        assert!(parsed.font.enabled);
        assert_eq!(parsed.font.effective_family(), "IntelHY");
        assert_eq!(parsed.font.effective_mono_family(), "IntelHY");
        assert_eq!(parsed.font.size.px(), 13.0);
        assert_eq!(parsed.font.size.format_px(), "13px");

        let example = include_str!("../config.example.toml").replace("\r\n", "\n");
        let template = DEFAULT_CONFIG_TEMPLATE.replace("\r\n", "\n");
        assert_eq!(template, example);
    }

    #[test]
    fn partial_config_uses_defaults_for_omitted_fields() {
        let empty = Config::parse("").unwrap();
        assert_eq!(empty, Config::default());

        let partial = Config::parse(
            r#"
[proxy]
server = "http://127.0.0.1:9000"
verify_env = false
"#,
        )
        .unwrap();
        assert_eq!(partial.proxy.server, "http://127.0.0.1:9000");
        assert!(partial.proxy.enabled);
        assert!(partial.proxy.inject_env);
        assert!(!partial.proxy.verify_env);
        assert_eq!(partial.proxy.verify_timeout_ms, 15_000);
        assert_eq!(partial.proxy.no_proxy_env(), "localhost,127.0.0.1,::1");
        assert!(!partial.proxy.should_verify());
        assert_eq!(partial.antigravity.exe, None);
        assert_eq!(partial.font, FontConfig::default());
    }

    #[test]
    fn no_proxy_accepts_array_and_string_and_normalizes_ipv6() {
        let from_string = Config::parse(
            r#"
[proxy]
no_proxy = " localhost, .internal ; ::1, [::1], 2001:db8::/32 , "
"#,
        )
        .unwrap();
        let from_array = Config::parse(
            r#"
[proxy]
no_proxy = ["localhost, .internal", " ; ::1 ", "[::1]", "2001:db8::/32", " "]
"#,
        )
        .unwrap();
        assert_eq!(from_string, from_array);
        assert_eq!(
            from_string.proxy.no_proxy_env(),
            "localhost,.internal,::1,[::1],2001:db8::/32"
        );
        assert_eq!(
            from_string.proxy.proxy_bypass_list().as_deref(),
            Some("localhost;.internal;[::1];[::1];2001:db8::/32")
        );

        let empty_str = Config::parse("[proxy]\nno_proxy = \" , ; \"").unwrap();
        assert_eq!(empty_str.proxy.no_proxy_env(), "");
        assert_eq!(empty_str.proxy.proxy_bypass_list(), None);

        let empty_arr = Config::parse("[proxy]\nno_proxy = []").unwrap();
        assert_eq!(empty_arr.proxy.no_proxy_env(), "");
        assert_eq!(empty_arr.proxy.proxy_bypass_list(), None);
    }

    #[test]
    fn unknown_fields_are_rejected() {
        assert!(Config::parse("[unknown]\nfoo = 1").is_err());
        assert!(Config::parse("[antigravity]\nunknown = \"x\"").is_err());
        assert!(Config::parse("[proxy]\nunknown = true").is_err());
        assert!(Config::parse("[font]\nunknown = \"x\"").is_err());
    }

    #[test]
    fn credentials_and_spaces_rejected_without_leaking_secret() {
        let err = Config::parse(
            r#"
[proxy]
server = "http://user:super-secret@proxy.example:8080"
"#,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("credentials") && err.contains("spaces"));
        assert!(!err.contains("super-secret"));
        assert!(!err.contains("proxy.example"));

        let space_err = Config::parse("[proxy]\nserver = \"http://127.0.0.1:7897 extra\"")
            .unwrap_err()
            .to_string();
        assert!(space_err.contains("spaces"));
        assert!(!space_err.contains("extra"));

        let empty_err = Config::parse("[proxy]\nserver = \"\"")
            .unwrap_err()
            .to_string();
        assert!(empty_err.contains("credentials"));
    }

    #[test]
    fn proxy_disabled_skips_validation_and_verification() {
        let cfg = Config::parse(
            r#"
[proxy]
enabled = false
server = "http://user:secret@invalid host"
"#,
        )
        .unwrap();
        assert!(!cfg.proxy.enabled);
        assert!(!cfg.proxy.should_verify());
    }

    #[test]
    fn should_verify_respects_inject_verify_and_timeout() {
        let no_inject = Config::parse("[proxy]\ninject_env = false").unwrap();
        assert!(!no_inject.proxy.should_verify());

        let no_verify = Config::parse("[proxy]\nverify_env = false").unwrap();
        assert!(!no_verify.proxy.should_verify());

        let zero_timeout = Config::parse("[proxy]\nverify_timeout_ms = 0").unwrap();
        assert!(!zero_timeout.proxy.should_verify());
    }

    #[test]
    fn font_config_parses_sizes_mono_family_and_disabled() {
        for (input, expected_px, expected_fmt) in [
            ("size = \"13px\"", 13.0, "13px"),
            ("size = \"13.5PX\"", 13.5, "13.5px"),
            ("size = \" 14 \"", 14.0, "14px"),
            ("size = 15", 15.0, "15px"),
            ("size = 12.5", 12.5, "12.5px"),
            ("size = 8", 8.0, "8px"),
            ("size = \"48px\"", 48.0, "48px"),
        ] {
            let cfg = Config::parse(&format!("[font]\n{input}\n")).unwrap();
            assert_eq!(cfg.font.size.px(), expected_px, "input={input}");
            assert_eq!(cfg.font.size.format_px(), expected_fmt, "input={input}");
        }

        let inherited =
            Config::parse("[font]\nfamily = \"Fira Code\"\nmono_family = \"  \"\n").unwrap();
        assert_eq!(inherited.font.mono_family, None);
        assert_eq!(inherited.font.effective_family(), "Fira Code");
        assert_eq!(inherited.font.effective_mono_family(), "Fira Code");

        let overridden = Config::parse(
            "[font]\nfamily = \"Inter\"\nmono_family = \"JetBrains Mono\"\nsize = 14\n",
        )
        .unwrap();
        assert_eq!(overridden.font.effective_family(), "Inter");
        assert_eq!(overridden.font.effective_mono_family(), "JetBrains Mono");
        assert_eq!(overridden.font.size.format_scale(), "1");

        let disabled =
            Config::parse("[font]\nenabled = false\nfamily = \"bad; { }\"\nsize = 999\n").unwrap();
        assert!(!disabled.font.enabled);
    }

    #[test]
    fn font_config_rejects_invalid_sizes_and_css_breaking_families() {
        for bad in [
            "[font]\nsize = 7.9\n",
            "[font]\nsize = 48.1\n",
            "[font]\nsize = \"0px\"\n",
            "[font]\nsize = \"13em\"\n",
            "[font]\nsize = \"abc\"\n",
            "[font]\nsize = nan\n",
            "[font]\nsize = inf\n",
            "[font]\nfamily = \"\"\n",
            "[font]\nfamily = \"   \"\n",
            "[font]\nfamily = \" , \"\n",
            "[font]\nfamily = \"IntelHY; color: red\"\n",
            "[font]\nfamily = \"IntelHY { }\"\n",
            "[font]\nfamily = \"IntelHY /* comment */\"\n",
            "[font]\nfamily = \"IntelHY\\\\bad\"\n",
            "[font]\nfamily = \"IntelHY\\nNext\"\n",
            "[font]\nmono_family = \"Bad;Font\"\n",
        ] {
            assert!(Config::parse(bad).is_err(), "expected error for:\n{bad}");
        }
    }

    #[test]
    fn antigravity_exe_handles_empty_whitespace_and_relative_paths() {
        let blank = Config::parse("[antigravity]\nexe = \"   \"").unwrap();
        assert_eq!(blank.antigravity.exe, None);

        let relative = Config::parse("[antigravity]\nexe = \"bin/Antigravity.exe\"").unwrap();
        let config_file = Path::new(r"C:\Tools\oma\config.toml");
        assert_eq!(
            relative.exe_path(Some(config_file)).unwrap(),
            PathBuf::from(r"C:\Tools\oma\bin\Antigravity.exe")
        );

        let parent_rel = Config::parse("[antigravity]\nexe = \"../app/Antigravity.exe\"").unwrap();
        assert_eq!(
            parent_rel.exe_path(Some(config_file)).unwrap(),
            PathBuf::from(r"C:\Tools\app\Antigravity.exe")
        );

        let abs = Config::parse("[antigravity]\nexe = 'D:\\Apps\\Antigravity.exe'").unwrap();
        assert_eq!(
            abs.exe_path(Some(config_file)).unwrap(),
            PathBuf::from(r"D:\Apps\Antigravity.exe")
        );
    }

    #[test]
    fn discovery_prefers_first_existing_candidate_and_falls_back_to_defaults() {
        let dir = unique_temp_dir("discover");
        let first = dir.join("first.toml");
        let second = dir.join("second.toml");

        // None exist -> built-in defaults
        let fallback = Config::discover_in(&[first.clone(), second.clone()]).unwrap();
        assert_eq!(fallback.path, None);
        assert_eq!(fallback.config, Config::default());

        // Second exists -> uses second
        fs::write(&second, "[proxy]\nserver = \"http://127.0.0.1:2222\"\n").unwrap();
        let from_second = Config::discover_in(&[first.clone(), second.clone()]).unwrap();
        assert_eq!(from_second.path.as_deref(), Some(second.as_path()));
        assert_eq!(from_second.config.proxy.server, "http://127.0.0.1:2222");

        // First also exists -> prefers first
        fs::write(&first, "[proxy]\nserver = \"http://127.0.0.1:1111\"\n").unwrap();
        let from_first = Config::discover_in(&[first.clone(), second.clone()]).unwrap();
        assert_eq!(from_first.path.as_deref(), Some(first.as_path()));
        assert_eq!(from_first.config.proxy.server, "http://127.0.0.1:1111");

        // Explicit missing path fails clearly
        let missing = dir.join("missing.toml");
        let err = Config::discover(Some(&missing)).unwrap_err().to_string();
        assert!(err.contains("not found"));

        fs::remove_dir_all(&dir).unwrap();
    }
}
