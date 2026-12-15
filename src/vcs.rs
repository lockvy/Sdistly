//! Locate package roots and query version control using native clients.
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::Command,
};
use walkdir::WalkDir;

fn project(p: &Path) -> bool {
    p.join("setup.py").is_file()
        || p.join("pyproject.toml").is_file()
        || p.join("setup.cfg").is_file()
}
pub fn roots(start: &Path, all: bool) -> Result<Vec<PathBuf>> {
    let start = start
        .canonicalize()
        .with_context(|| format!("cannot open {}", start.display()))?;
    ensure!(start.is_dir(), "expected a project directory");
    if !all {
        return start
            .ancestors()
            .find(|p| project(p))
            .map(|p| vec![p.into()])
            .context("no setup.py, setup.cfg or pyproject.toml in this directory or its parents");
    }
    let mut out = Vec::new();
    for e in WalkDir::new(&start).into_iter().filter_entry(|e| {
        e.depth() == 0
            || !matches!(
                e.file_name().to_str(),
                Some(
                    ".git"
                        | ".hg"
                        | ".svn"
                        | ".bzr"
                        | "dist"
                        | "build"
                        | "target"
                        | ".local"
                        | "venv"
                        | ".venv"
                        | ".tox"
                        | "__pycache__"
                        | "node_modules"
                )
            )
    }) {
        let e = e?;
        if e.file_type().is_dir() && project(e.path()) {
            out.push(e.into_path())
        }
    }
    out.sort();
    ensure!(!out.is_empty(), "no Python packages found");
    Ok(out)
}
pub(crate) fn normalize(s: &str) -> Result<String> {
    let p = s.replace('\\', "/");
    ensure!(
        !p.starts_with('/') && !p.contains(['\0', ':']) && !p.split('/').any(|s| s == ".."),
        "unsafe relative path {s:?}"
    );
    let p = p
        .split('/')
        .filter(|s| !matches!(*s, "" | "."))
        .collect::<Vec<_>>()
        .join("/");
    ensure!(!p.is_empty(), "empty relative path");
    #[cfg(target_os = "macos")]
    let p = {
        use unicode_normalization::UnicodeNormalization;
        p.nfc().collect()
    };
    Ok(p)
}

fn svn(xml: &str) -> Result<Vec<String>> {
    let tree = roxmltree::Document::parse(xml)?;
    Ok(tree
        .descendants()
        .filter(|n| n.has_tag_name("entry"))
        .filter_map(|e| {
            let path = e.attribute("path")?;
            let status = e
                .children()
                .find(|n| n.has_tag_name("wc-status"))?
                .attribute("item")?;
            (path != "." && !matches!(status, "unversioned" | "external" | "ignored"))
                .then(|| path.to_owned())
        })
        .collect())
}
/// List tracked files relative to this package, including staged changes.
pub fn tracked(root: &Path) -> Result<(&'static str, BTreeSet<String>)> {
    for parent in root.ancestors() {
        for (name, args) in [
            ("git", &["ls-files", "-z", "--recurse-submodules"][..]),
            ("hg", &["status", "-ncamd0", "."]),
            ("bzr", &["ls", "-VR", "--kind=file", "--null"]),
            ("svn", &["status", "-vq", "--xml"]),
        ] {
            if !parent.join(format!(".{name}")).exists() {
                continue;
            }
            let run = |exe: &str| Command::new(exe).current_dir(root).args(args).output();
            let out = if name == "bzr" {
                run("brz").or_else(|_| run(name))
            } else {
                run(name)
            }
            .with_context(|| format!("cannot start {name}, install its CLI and check PATH"))?;
            ensure!(
                out.status.success(),
                "{name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let raw = String::from_utf8(out.stdout).context("VCS paths must be UTF-8")?;
            let mut set = BTreeSet::new();
            if name == "svn" {
                for p in svn(&raw)? {
                    let p = normalize(&p)?;
                    if !root.join(&p).is_dir() {
                        set.insert(p);
                    }
                }
            } else {
                for p in raw.split_terminator('\0') {
                    set.insert(normalize(p)?);
                }
            }
            ensure!(!set.is_empty(), "no files added to {name} in this package");
            return Ok((name, set));
        }
    }
    bail!("no version control metadata found (git, hg, bzr, svn)")
}
#[test]
fn svn_status() {
    assert_eq!(svn(r#"<status><entry path="."><wc-status item="normal"/></entry><entry path="a"><wc-status item="added"/></entry><entry path="ext"><wc-status item="external"/></entry></status>"#).unwrap(),["a"])
}
