//! Compile ordered MANIFEST.in directives, then reuse them across both inventories.
use crate::Finding;
use anyhow::{Context, Result, bail, ensure};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::{collections::HashSet, fs, io::Write, path::Path};

pub(crate) fn patterns<'a>(
    globs: impl IntoIterator<Item = &'a str>,
    global: bool,
) -> Result<GlobSet> {
    let mut b = GlobSetBuilder::new();
    for p in globs {
        if p.is_empty() {
            continue;
        }
        let pat = if global { format!("**/{p}") } else { p.into() };
        b.add(
            GlobBuilder::new(&pat)
                .literal_separator(true)
                .backslash_escape(false)
                .build()
                .with_context(|| format!("invalid pattern {p:?}"))?,
        );
    }
    Ok(b.build()?)
}

struct Rule {
    line: usize,
    text: String,
    include: bool,
    matcher: GlobSet,
    hits: usize,
    changes: usize,
}
#[derive(Default)]
pub struct Manifest {
    rules: Vec<Rule>,
}
impl Manifest {
    pub fn parse(input: &str) -> Result<Self> {
        let mut rules = Vec::new();
        let mut buf = String::new();
        for (n, line) in input.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            if let Some(part) = line.strip_suffix('\\') {
                buf.push_str(part.trim_end());
                buf.push(' ');
                continue;
            }
            buf.push_str(line);
            let parts = buf.split_whitespace().collect::<Vec<_>>();
            let text = parts.join(" ");
            let args = &parts[1..];
            let line = n + 1;
            ensure!(
                !args.is_empty()
                    && args.iter().all(|s| !s.starts_with('/')
                        && !s.ends_with('/')
                        && !s.split('/').any(|x| x == "..")),
                "MANIFEST.in:{line}: missing or invalid path in {text}"
            );
            let (include, matcher) = match parts[0] {
                "include" | "exclude" => (
                    parts[0] == "include",
                    patterns(args.iter().copied(), false)?,
                ),
                "global-include" | "global-exclude" => (
                    parts[0] == "global-include",
                    patterns(args.iter().copied(), true)?,
                ),
                "prune" | "graft" if args.len() == 1 => (
                    parts[0] == "graft",
                    patterns([format!("{}/**", args[0]).as_str()], false)?,
                ),
                "recursive-include" | "recursive-exclude" if args.len() > 1 => {
                    let ps = args[1..]
                        .iter()
                        .map(|p| format!("{}/**/{p}", args[0]))
                        .collect::<Vec<_>>();
                    (
                        parts[0] == "recursive-include",
                        patterns(ps.iter().map(String::as_str), false)?,
                    )
                }
                _ => bail!("MANIFEST.in:{line}: unknown directive or wrong argument count: {text}"),
            };
            rules.push(Rule {
                line,
                text,
                include,
                matcher,
                hits: 0,
                changes: 0,
            });
            buf.clear();
        }
        ensure!(buf.is_empty(), "MANIFEST.in: unfinished continuation");
        Ok(Self { rules })
    }
    /// Return the last matching directive. None means backend defaults apply.
    pub fn decision(&self, path: &str) -> Option<bool> {
        self.rules
            .iter()
            .rev()
            .find(|r| r.matcher.is_match(path))
            .map(|r| r.include)
    }
    pub(crate) fn record(&mut self, path: &str, default: bool) -> Option<bool> {
        let mut state = None;
        for r in &mut self.rules {
            if r.matcher.is_match(path) {
                r.hits += 1;
                if state.unwrap_or(default) != r.include {
                    r.changes += 1
                }
                state = Some(r.include);
            }
        }
        state
    }
    pub(crate) fn lint(&self, issues: &mut Vec<Finding>) {
        let mut seen = HashSet::new();
        for r in &self.rules {
            let path = format!("MANIFEST.in:{}", r.line);
            let (code, msg) = if !seen.insert(&r.text) {
                ("M102", "Repeated rule, check ordering")
            } else if r.hits == 0 {
                ("M101", "No tracked matches")
            } else if r.changes == 0 {
                ("M103", "No change to estimated selection")
            } else {
                continue;
            };
            issues.push(Finding::new(code, &path, &format!("{msg}: {}", r.text)));
        }
    }
}

pub(crate) fn suggest(path: &str) -> Option<String> {
    if path.contains(char::is_whitespace)
        || path.contains(['*', '?', '[', ']', '{', '}', '#', '\\'])
        || path.chars().any(char::is_control)
        || path.split('/').any(|s| {
            s.starts_with(".env")
                || matches!(
                    s,
                    ".git" | ".ssh" | "dist" | "build" | "target" | "node_modules"
                )
                || s.ends_with(".pem")
                || s.ends_with(".key")
        })
    {
        return None;
    }
    Some(format!("include {path}"))
}
pub fn append(old: &str, lines: &[String]) -> String {
    let mut out = old.to_owned();
    let nl = if old.contains("\r\n") { "\r\n" } else { "\n" };
    if !lines.is_empty() && !old.is_empty() && !old.ends_with('\n') {
        out.push_str(nl)
    }
    for line in lines {
        out.push_str(line);
        out.push_str(nl)
    }
    out
}
/// Publish an already reviewed plan. Refuse changed inputs and existing backups.
pub fn apply(root: &Path, old: &str, new: &str, backup: bool, create_only: bool) -> Result<()> {
    let path = root.join("MANIFEST.in");
    ensure!(!path.is_symlink(), "refusing to replace a symlink");
    let original = crate::config::read(&path)?;
    ensure!(
        !create_only || original.is_none(),
        "MANIFEST.in already exists"
    );
    ensure!(
        original.as_deref().unwrap_or_default() == old,
        "MANIFEST.in changed, run check again"
    );
    Manifest::parse(new)?;
    let mut tmp = tempfile::NamedTempFile::new_in(root)?;
    tmp.write_all(new.as_bytes())?;
    if original.is_some() {
        let perms = fs::metadata(&path)?.permissions();
        ensure!(!perms.readonly(), "MANIFEST.in is read-only");
        tmp.as_file().set_permissions(perms)?;
        if backup {
            let mut f = fs::File::create_new(root.join("MANIFEST.in.bak"))
                .context("cannot create MANIFEST.in.bak")?;
            f.write_all(old.as_bytes())?;
            f.sync_all()?;
        }
    }
    tmp.as_file().sync_all()?;
    if original.is_some() {
        tmp.persist(&path)?;
    } else {
        tmp.persist_noclobber(&path)?;
    }
    ensure!(
        fs::read_to_string(&path)? == new,
        "manifest verification failed"
    );
    Ok(())
}
