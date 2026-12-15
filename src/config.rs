//! Read one configuration section per project, without loading Python.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Text,
    Json,
    Sarif,
    Markdown,
    Html,
}
impl std::str::FromStr for Format {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        serde_json::from_value(serde_json::Value::String(s.into())).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Reports {
    pub show_statistics: bool,
    pub show_suggestions: bool,
}
impl Default for Reports {
    fn default() -> Self {
        Self {
            show_statistics: true,
            show_suggestions: true,
        }
    }
}

/// The selected section replaces lower-priority sections in full.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    pub ignore: Vec<String>,
    pub ignore_default_rules: bool,
    pub ignore_bad_ideas: Vec<String>,
    pub strict: bool,
    pub threads: Option<usize>,
    pub format: Format,
    pub backend: Option<String>,
    pub reports: Reports,
    pub require: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Project {
    pub name: String,
    pub backend: String,
    pub source: String,
    pub config: Config,
    pub metadata_files: Vec<String>,
    pub pep517: bool,
    pub package_data: Vec<String>,
}
pub(crate) fn read(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

fn ini(input: &str) -> Result<Option<Config>> {
    let mut active = false;
    let mut c = Config::default();
    let mut key = String::new();
    for (i, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if line.starts_with('[') {
            if active {
                break;
            }
            active = line == "[check-manifest]";
            continue;
        }
        if !active {
            continue;
        }
        let value =
            if raw.starts_with(char::is_whitespace) && !key.is_empty() && !line.contains('=') {
                line
            } else {
                let (k, v) = line
                    .split_once(['=', ':'])
                    .with_context(|| format!("expected key = value on line {}", i + 1))?;
                key = k.trim().to_ascii_lowercase();
                v.trim()
            };
        match key.as_str() {
            "ignore" if !value.is_empty() => c.ignore.push(value.into()),
            "ignore-bad-ideas" if !value.is_empty() => c.ignore_bad_ideas.push(value.into()),
            "ignore-default-rules" => {
                c.ignore_default_rules = match value.to_ascii_lowercase().as_str() {
                    "1" | "true" | "yes" | "on" => true,
                    "0" | "false" | "no" | "off" => false,
                    _ => bail!("invalid boolean at line {}", i + 1),
                }
            }
            _ => (),
        }
    }
    Ok(active.then_some(c))
}

pub fn load(root: &Path) -> Result<Project> {
    let text = read(&root.join("pyproject.toml"))?.unwrap_or_default();
    let doc: toml::Table = toml::from_str(&text).context("invalid pyproject.toml")?;
    let tool = doc.get("tool");
    let mut selected = None;
    if let Some(s) = read(&root.join("sdistly.toml"))? {
        selected = Some((
            "sdistly.toml".to_owned(),
            toml::from_str(&s).context("invalid sdistly.toml")?,
        ));
    } else {
        for section in ["sdistly", "manifestly", "check-manifest"] {
            if let Some(v) = tool.and_then(|t| t.get(section)) {
                let src = format!("pyproject.toml [tool.{section}]");
                selected = Some((src.clone(), v.clone().try_into().context(src)?));
                break;
            }
        }
        if selected.is_none() {
            for file in ["setup.cfg", "tox.ini"] {
                if let Some(s) = read(&root.join(file))?
                    && let Some(c) = ini(&s).context(file)?
                {
                    selected = Some((file.into(), c));
                    break;
                }
            }
        }
    }
    let (source, config) = selected.unwrap_or_else(|| ("defaults".into(), Config::default()));
    ensure!(
        config.threads.is_none_or(|n| (1..=256).contains(&n)),
        "threads must be 1..256"
    );
    let backend = doc
        .get("build-system")
        .and_then(|t| t.get("build-backend"))
        .map(|v| v.as_str().context("build-backend must be a string"))
        .transpose()?;
    let name = doc
        .get("project")
        .or_else(|| tool.and_then(|v| v.get("poetry")))
        .and_then(|p| p.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| root.file_name().and_then(|s| s.to_str()).unwrap_or("."))
        .to_owned();
    let mut metadata_files = Vec::new();
    if let Some(p) = doc.get("project") {
        for k in ["readme", "license"] {
            if let Some(x) = p.get(k)
                && let Some(path) = x
                    .get("file")
                    .and_then(|v| v.as_str())
                    .or_else(|| if k == "readme" { x.as_str() } else { None })
            {
                metadata_files.push(path.into())
            }
        }
    }
    let mut package_data = Vec::new();
    if let Some(data) = tool
        .and_then(|v| v.get("setuptools"))
        .and_then(|v| v.get("package-data"))
        .and_then(|v| v.as_table())
    {
        for (pkg, globs) in data {
            let prefix = if pkg == "*" {
                "**".into()
            } else {
                pkg.replace('.', "/")
            };
            for g in globs
                .as_array()
                .context("package-data must contain arrays")?
            {
                let g = g.as_str().context("invalid package-data pattern")?;
                package_data.push(format!("{prefix}/{g}"));
                package_data.push(format!("src/{prefix}/{g}"));
            }
        }
    }
    let detected = backend.unwrap_or("setuptools");
    let chosen = config
        .backend
        .as_deref()
        .filter(|s| *s != "auto")
        .unwrap_or(detected);
    ensure!(!chosen.trim().is_empty(), "empty backend");
    Ok(Project {
        name,
        backend: chosen.into(),
        pep517: backend.is_some() || !root.join("setup.py").is_file(),
        source,
        config,
        metadata_files,
        package_data,
    })
}
