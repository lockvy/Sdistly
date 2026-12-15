//! Explicit compatibility builds. Backends execute arbitrary project code.
use crate::{
    archive::{Inventory, inspect},
    config::Project,
};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

pub(crate) fn pair(
    root: &Path,
    project: &Project,
    tracked: &BTreeSet<String>,
    python: &Path,
    isolate: bool,
) -> Result<(Inventory, Inventory)> {
    let python = if python.components().count() > 1 {
        // Resolving a venv symlink would silently select the system Python.
        std::path::absolute(python)?
    } else {
        python.to_owned()
    };
    let run = |cwd: &Path, version: Option<&str>| -> Result<Inventory> {
        let out = tempfile::tempdir()?;
        let mut cmd = Command::new(&python);
        cmd.current_dir(cwd);
        if let Some(bin) = python.parent().filter(|p| p.is_absolute()) {
            let path = std::env::var_os("PATH").unwrap_or_default();
            let dirs = std::iter::once(bin.to_owned()).chain(std::env::split_paths(&path));
            cmd.env("PATH", std::env::join_paths(dirs)?);
        }
        if let Some(v) = version {
            cmd.env("SETUPTOOLS_SCM_PRETEND_VERSION", v);
        }
        if project.pep517 {
            cmd.args(["-m", "build", "--sdist", ".", "--outdir"])
                .arg(out.path());
            if !isolate {
                cmd.arg("--no-isolation");
            }
        } else {
            cmd.args(["setup.py", "sdist", "-d"]).arg(out.path());
        }
        let result = cmd
            .output()
            .context("could not run Python, select an interpreter with -p")?;
        ensure!(
            result.status.success(),
            "sdist build failed in {} (check python -m build and backend requirements)\n{}{}",
            if version.is_none() {
                "checkout"
            } else {
                "clean copy"
            },
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let files = fs::read_dir(out.path())?.collect::<Result<Vec<_>, _>>()?;
        ensure!(files.len() == 1, "expected exactly one built sdist");
        inspect(&files[0].path())
    };
    let first = run(root, None)?;
    let dir = tempfile::tempdir()?;
    let canonical = root.canonicalize()?;
    for p in tracked.iter().map(String::as_str).chain(
        ["MANIFEST.in", "pyproject.toml", "setup.py", "setup.cfg"]
            .into_iter()
            .filter(|s| !tracked.contains(*s)),
    ) {
        let src = root.join(p);
        if !src.try_exists()? {
            continue;
        }
        ensure!(
            src.canonicalize()?.starts_with(&canonical) && src.is_file(),
            "cannot copy external link or directory {p}"
        );
        let dest = dir.path().join(p);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(src, dest).with_context(|| format!("copying {p}"))?;
    }
    let clean = run(dir.path(), first.prefix.rsplit_once('-').map(|(_, v)| v))?;
    Ok((first, clean))
}
