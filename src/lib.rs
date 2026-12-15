//! Analyze Python packages without executing project code unless explicitly requested.
//!
//! The default mode estimates setuptools selection. Use an existing archive
//! to verify actual file names, or opt into two backend builds for trusted code.
pub mod archive;
mod build;
pub mod config;
pub mod manifest;
pub mod vcs;

use anyhow::{Result, ensure};
use config::Project;
use manifest::{Manifest, patterns};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

const IGNORE: &[&str] = &[
    "PKG-INFO",
    "*.egg-info/*",
    "setup.cfg",
    ".hgtags",
    ".hgsigs",
    ".hgignore",
    ".gitignore",
    ".bzrignore",
    ".gitattributes",
    ".circleci/config.yml",
    ".gitpod.yml",
    ".travis.yml",
    "Jenkinsfile",
    "*.mo",
];
const GENERATED: &[&str] = &[
    "PKG-INFO",
    "*.egg-info",
    "*.egg-info/**",
    "*.mo",
    "*.py[co]",
    "*.so",
    "*.pyd",
    "*~",
    ".*.sw[po]",
    ".#*",
];
const JUNK: &[&str] = &[
    ".DS_Store",
    "Thumbs.db",
    "desktop.ini",
    "__pycache__/**",
    ".pytest_cache/**",
    ".mypy_cache/**",
    ".idea/**",
    "*.tmp",
    "*.bak",
    "*.whl",
    "dist/**",
    "build/**",
    "*.py[co]",
    "*~",
    "*.swp",
];
const DEFAULTS: &[&str] = &[
    "setup.py",
    "setup.cfg",
    "pyproject.toml",
    "MANIFEST.in",
    "README",
    "README.rst",
    "README.md",
    "README.txt",
    "LICEN[CS]E*",
    "COPYING*",
    "NOTICE*",
    "AUTHORS*",
    "src/**/*.py",
    "src/**/*.pyi",
    "**/py.typed",
    "tests/test*.py",
    "test/test*.py",
];

/// Only Build can start a Python process.
#[derive(Default, Clone, Debug)]
pub enum Mode {
    #[default]
    Static,
    Archive(PathBuf),
    Build {
        python: PathBuf,
        isolate: bool,
    },
}
#[derive(Debug, Serialize, Clone)]
pub struct Finding {
    pub code: &'static str,
    pub path: String,
    pub message: String,
    pub severity: &'static str,
}
impl Finding {
    fn new(code: &'static str, path: &str, msg: &str) -> Self {
        let severity = match code {
            "S001" | "S002" | "S003" | "S004" | "S005" | "S006" => "error",
            "M103" | "Q003" | "Q004" | "Q005" | "Q006" => "info",
            _ => "warning",
        };
        Self {
            code,
            path: path.into(),
            message: msg.into(),
            severity,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub project: String,
    pub backend: String,
    pub vcs: &'static str,
    pub mode: &'static str,
    pub config: String,
    pub tracked: usize,
    pub included: usize,
    pub sizes: BTreeMap<String, u64>,
    pub findings: Vec<Finding>,
    pub suggestions: Vec<String>,
    pub elapsed_ms: f64,
    pub stages_ms: BTreeMap<&'static str, f64>,
    #[serde(skip)]
    pub manifest: String,
}
impl Report {
    pub fn failed(&self, strict: bool) -> bool {
        self.findings
            .iter()
            .any(|f| f.severity == "error" || (strict && f.severity == "warning"))
    }
}

fn elapsed(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}
fn category(p: &str) -> &'static str {
    if p.starts_with("docs/") || p.starts_with("README") {
        "documentation"
    } else if p.starts_with("test") {
        "tests or fixtures"
    } else if p.starts_with("LICEN") || p.starts_with("COPYING") {
        "license"
    } else if p.ends_with(".toml") || p.ends_with(".cfg") || p.ends_with(".ini") {
        "configuration"
    } else if p.ends_with(".py") {
        "Python source"
    } else {
        "resource"
    }
}
/// Analyze one package using its local configuration.
pub fn check(root: &Path, mode: &Mode) -> Result<Report> {
    analyze(root, &config::load(root)?, mode)
}

// Win32 directory entries already carry size and link metadata. Amortize
// enumeration only for runs of adjacent siblings. Sparse directories and
// cache misses still use the direct path lookup.
#[cfg(windows)]
#[derive(Default)]
struct Siblings<'a> {
    parent: &'a str,
    count: usize,
    entries: std::collections::HashMap<String, fs::Metadata>,
}
#[cfg(windows)]
impl<'a> Siblings<'a> {
    fn get(&mut self, root: &Path, path: &'a str) -> std::io::Result<fs::Metadata> {
        let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
        if self.parent != dir {
            self.entries.clear();
            self.parent = dir;
            self.count = 0;
        }
        self.count += 1;
        if self.count == 8
            && let Ok(list) = fs::read_dir(root.join(dir))
        {
            for entry in list.take(16384).flatten() {
                if let (Ok(key), Ok(meta)) = (entry.file_name().into_string(), entry.metadata()) {
                    self.entries.insert(key, meta);
                }
            }
        }
        self.entries
            .remove(name)
            .map_or_else(|| fs::symlink_metadata(root.join(path)), Ok)
    }
}
/// Analyze with explicit configuration. Relative archive paths use the caller's cwd.
pub fn analyze(root: &Path, project: &Project, mode: &Mode) -> Result<Report> {
    let start = Instant::now();
    let c = &project.config;
    let mut stages = BTreeMap::new();
    let (vcs, tracked) = vcs::tracked(root)?;
    stages.insert("vcs", elapsed(start));
    let parse = Instant::now();
    let text = config::read(&root.join("MANIFEST.in"))?.unwrap_or_default();
    let mut rules = Manifest::parse(&text)?;
    let ignores = patterns(
        c.ignore
            .iter()
            .map(String::as_str)
            .chain(IGNORE.iter().copied().filter(|_| !c.ignore_default_rules)),
        true,
    )?;
    let ignored =
        |p: &str| ignores.is_match(p) || (!c.ignore_default_rules && p.starts_with(".github/"));
    let generated = patterns(GENERATED.iter().copied(), true)?;
    let exceptions = patterns(c.ignore_bad_ideas.iter().map(String::as_str), true)?;
    let junk = patterns(JUNK.iter().copied(), true)?;
    let defaults = patterns(
        DEFAULTS
            .iter()
            .copied()
            .chain(project.package_data.iter().map(String::as_str)),
        false,
    )?;
    stages.insert("parse", elapsed(parse));
    let arch = Instant::now();
    let mut first = None;
    let mut inventory = match mode {
        Mode::Static => None,
        Mode::Archive(p) => Some(archive::inspect(p)?),
        Mode::Build { python, isolate } => {
            let (a, b) = build::pair(root, project, &tracked, python, *isolate)?;
            first = Some(a);
            Some(b)
        }
    };
    stages.insert("archive_or_build", elapsed(arch));
    let compare = Instant::now();
    let mut findings = vec![];
    let mut missing = Vec::new();
    let mut sizes = BTreeMap::new();
    let setuptools = project.backend == "setuptools" || project.backend.starts_with("setuptools.");
    let mut included = 0;
    let mut has_readme = false;
    let mut has_license = false;
    #[cfg(windows)]
    let mut siblings = Siblings::default();
    for p in &tracked {
        let bad = generated.is_match(p);
        if bad && !exceptions.is_match(p) {
            findings.push(Finding::new(
                "S003",
                p,
                "Generated file tracked by version control",
            ))
        }
        if junk.is_match(p) && !bad {
            findings.push(Finding::new(
                "Q001",
                p,
                "Cache, temporary file or build artifact tracked",
            ))
        }
        #[cfg(windows)]
        let metadata = siblings.get(root, p);
        #[cfg(not(windows))]
        let metadata = fs::symlink_metadata(root.join(p));
        let meta = match metadata {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                findings.push(Finding::new("S004", p, "Tracked file missing on disk"));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        let link = meta.is_symlink();
        if link {
            let valid = root
                .join(p)
                .canonicalize()
                .is_ok_and(|t| root.canonicalize().is_ok_and(|r| t.starts_with(r)));
            findings.push(if valid {
                Finding::new("Q005", p, "Link target needs backend verification")
            } else {
                Finding::new("S004", p, "Broken or external symbolic link")
            });
        }
        let default = defaults.is_match(p)
            || project.metadata_files.contains(p)
            || (p.ends_with(".py")
                && p.split_once('/')
                    .is_none_or(|(dir, _)| tracked.contains(&format!("{dir}/__init__.py"))));
        let selected = rules.record(p, default);
        let present = if let Some(inv) = &inventory {
            inv.files.contains_key(p)
        } else {
            selected.unwrap_or(default)
        };
        if inventory.is_none() && present {
            included += 1;
            *sizes.entry(category(p).to_owned()).or_insert(0u64) += meta.len();
            if meta.len() > 10 * 1024 * 1024 {
                findings.push(Finding::new("Q002", p, "File exceeds 10 MiB"))
            }
        }
        if present {
            has_readme |= p.starts_with("README");
            has_license |= category(p) == "license";
        }
        if ignored(p) {
            continue;
        }
        let required = project.metadata_files.contains(p);
        if selected == Some(false) && setuptools && !required {
            if category(p) == "configuration" {
                findings.push(Finding::new("Q006", p, "Configuration explicitly excluded"))
            }
            continue;
        }
        if !present {
            let msg = if inventory.is_none() {
                "Estimated missing"
            } else {
                "Missing from sdist"
            };
            let code = if inventory.is_none() && !setuptools && !required {
                "Q007"
            } else {
                "S001"
            };
            findings.push(Finding::new(code, p, &format!("{msg} ({})", category(p))));
            if setuptools && !bad && !link && !junk.is_match(p) && selected != Some(true) {
                missing.push(p)
            }
        }
    }
    rules.lint(&mut findings);
    for p in &project.metadata_files {
        if !tracked.contains(p) {
            findings.push(Finding::new(
                "S006",
                p,
                "Declared metadata file is not tracked",
            ))
        }
    }
    for pattern in &c.require {
        let matcher = patterns([pattern.as_str()], false)?;
        if !tracked.iter().any(|p| matcher.is_match(p)) {
            findings.push(Finding::new(
                "S006",
                pattern,
                "Required pattern matches no tracked file",
            ))
        }
        for p in tracked.iter().filter(|p| matcher.is_match(p)) {
            if inventory.as_ref().map_or_else(
                || rules.decision(p) == Some(false),
                |i| !i.files.contains_key(p),
            ) {
                findings.push(Finding::new(
                    "S006",
                    p,
                    "Required file excluded or absent from archive",
                ))
            }
        }
    }
    if let Some(inv) = inventory.as_mut() {
        included = inv.files.len();
        let mut unexpected = BTreeSet::new();
        for (p, n) in &inv.files {
            let size = sizes.entry(category(p).to_owned()).or_insert(0u64);
            *size = size
                .checked_add(*n)
                .ok_or_else(|| anyhow::anyhow!("invalid archive size"))?;
            if *n > 10 * 1024 * 1024 {
                findings.push(Finding::new("Q002", p, "File exceeds 10 MiB"))
            }
            if junk.is_match(p) {
                findings.push(Finding::new("Q001", p, "Build artifact in distribution"))
            }
        }
        for dist in std::iter::once(&*inv).chain(first.iter()) {
            for p in &dist.duplicates {
                findings.push(Finding::new("S005", p, "Duplicate archive entry"))
            }
            for p in &dist.links {
                findings.push(Finding::new("Q005", p, "Archive contains a link"))
            }
            for p in dist.files.keys() {
                let uv_metadata = project.backend == "uv_build"
                    && !c.ignore_default_rules
                    && p == "pyproject.toml.orig";
                if !tracked.contains(p)
                    && !uv_metadata
                    && !ignored(p)
                    && (!setuptools || rules.decision(p) != Some(false))
                {
                    unexpected.insert(p);
                }
            }
        }
        for p in unexpected {
            findings.push(Finding::new("S002", p, "In distribution but not tracked"))
        }
    }
    if !has_readme {
        findings.push(Finding::new(
            "Q003",
            "README",
            "No top-level README selected",
        ))
    }
    if !has_license {
        findings.push(Finding::new(
            "Q004",
            "LICENSE",
            "Check whether a license file should ship",
        ))
    }
    stages.insert("compare_and_stat", elapsed(compare));
    let plan = Instant::now();
    let suggestions = missing
        .into_iter()
        .filter_map(|p| manifest::suggest(p))
        .collect();
    stages.insert("suggest", elapsed(plan));
    let rank = |f: &Finding| match f.severity {
        "error" => 0,
        "warning" => 1,
        _ => 2,
    };
    findings.sort_by(|a, b| {
        (rank(a), a.code, &a.path, &a.message).cmp(&(rank(b), b.code, &b.path, &b.message))
    });
    findings.dedup_by(|a, b| a.code == b.code && a.path == b.path && a.message == b.message);
    ensure!(!tracked.is_empty(), "no tracked files");
    Ok(Report {
        project: project.name.clone(),
        backend: project.backend.clone(),
        vcs,
        mode: match mode {
            Mode::Static => "static",
            Mode::Archive(_) => "archive",
            Mode::Build { .. } => "build",
        },
        config: project.source.clone(),
        tracked: tracked.len(),
        included,
        sizes,
        findings,
        suggestions,
        elapsed_ms: elapsed(start),
        stages_ms: stages,
        manifest: text,
    })
}
