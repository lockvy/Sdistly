use sdistly::{
    Mode, archive, check, config,
    manifest::{self, Manifest},
    vcs,
};
use std::{fs, io::Write, path::Path, process::Command};
use tempfile::{TempDir, tempdir};
const BIN: &str = env!("CARGO_BIN_EXE_sdistly");
fn git(p: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(p)
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out)
}
fn write(root: &Path, p: &str, s: &str) {
    let path = root.join(p);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, s).unwrap();
}
fn pkg(files: &[(&str, &str)]) -> TempDir {
    let d = tempdir().unwrap();
    git(d.path(), &["init", "-q"]);
    write(
        d.path(),
        "pyproject.toml",
        "[project]\nname='test'\nversion='1'",
    );
    for (p, s) in files {
        write(d.path(), p, s)
    }
    git(d.path(), &["add", "-f", "."]);
    d
}
fn run(d: &TempDir, args: &[&str], code: i32) -> String {
    let out = Command::new(BIN)
        .current_dir(d.path())
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(code), "{args:?} {out:?}");
    String::from_utf8(out.stdout).unwrap()
}
#[test]
fn implicit_static_never_executes() {
    let d = pkg(&[("setup.py", "raise SystemExit(99)"), ("lib/file.txt", "")]);
    assert!(run(&d, &["-p", "no-such-interpreter"], 1).contains("S001"));
    assert!(!d.path().join("MANIFEST.in").exists());
    run(&d, &["--build", "-p", "no-such-interpreter"], 2);
}
#[test]
fn snapshot() {
    let d = pkg(&[("extra.csv", "")]);
    assert_eq!(
        run(&d, &["check", "--quiet"], 1),
        "S001  error  extra.csv  Estimated missing (resource)\n"
    );
    assert_eq!(
        run(&d, &["diff"], 1),
        "--- a/MANIFEST.in\n+++ b/MANIFEST.in\n@@ -0,0 +1 @@\n+include extra.csv\n"
    );
}
#[test]
fn manifest_order() {
    let m=Manifest::parse("graft data\nprune data/private\ninclude data/private/open\nrecursive-exclude data *.bin\nglobal-include *.ok\nglobal-exclude *.tmp\nrecursive-include src *.c *.h\nexclude root.*").unwrap();
    for (p, x) in [
        ("data/ok", true),
        ("data/private/x", false),
        ("data/private/open", true),
        ("data/d/x.bin", false),
        ("src/a/b.h", true),
        ("src/x.c", true),
        ("a/z.ok", true),
        ("data/z.tmp", false),
        ("root.txt", false),
    ] {
        assert_eq!(m.decision(p), Some(x), "{p}")
    }
    assert_eq!(m.decision("other/root.txt"), None);
}
#[test]
fn continuations() {
    let m = Manifest::parse("# comment\ninclude a \\\n b # more\n").unwrap();
    assert_eq!(m.decision("b"), Some(true));
}
#[test]
fn recursive_properties() {
    for depth in 0..40 {
        let p = format!("src/{}a.csv", "d/".repeat(depth));
        let m = Manifest::parse("recursive-include src *.csv\nprune other").unwrap();
        assert_eq!(m.decision(&p), Some(true));
        assert_eq!(m.decision(&format!("lib/{p}")), None);
    }
}
#[test]
fn malformed_directives() {
    for s in [
        "include",
        "wrong x",
        "recursive-exclude x",
        "graft x y",
        "prune /x",
        "include ../x",
        "include [",
        "include x \\",
    ] {
        assert!(Manifest::parse(s).is_err(), "{s}")
    }
}
#[test]
fn config_priority() {
    let d = pkg(&[
        (
            "setup.cfg",
            "[check-manifest]\nignore =\n  x\n  y\nignore-default-rules = yes\nignore-bad-ideas = a",
        ),
        ("tox.ini", "[check-manifest]\nignore = z"),
    ]);
    let p = d.path();
    let c = config::load(p).unwrap().config;
    assert!(c.ignore_default_rules);
    assert_eq!(c.ignore, ["x", "y"]);
    assert_eq!(c.ignore_bad_ideas, ["a"]);
    write(p, "setup.cfg", "[metadata]");
    assert_eq!(config::load(p).unwrap().config.ignore, ["z"]);
    write(p, "pyproject.toml", "[tool.check-manifest]\nignore=['i']");
    assert_eq!(config::load(p).unwrap().config.ignore, ["i"]);
    write(
        p,
        "pyproject.toml",
        "[tool.sdistly]\nignore=['j']\n[tool.check-manifest]\nignore=['i']",
    );
    assert_eq!(config::load(p).unwrap().config.ignore, ["j"]);
    write(p, "sdistly.toml", "strict=true\nthreads=2");
    assert!(config::load(p).unwrap().config.strict);
}
#[test]
fn invalid_config() {
    let d = pkg(&[]);
    for s in [
        "[",
        "[tool.sdistly]\nstrict=2",
        "[tool.sdistly]\ninvalid=true",
        "[tool.sdistly]\nthreads=0",
        "[tool.sdistly]\nformat='csv'",
    ] {
        write(d.path(), "pyproject.toml", s);
        assert!(config::load(d.path()).is_err())
    }
}
#[test]
fn bad_ideas() {
    let d = pkg(&[
        ("data.pyc", ""),
        ("PKG-INFO", ""),
        ("a.egg-info/data", ""),
        (".github/x/y", ""),
        ("language.mo", ""),
    ]);
    let o = run(&d, &["--ignore", "*.pyc"], 1);
    assert_eq!(o.matches("S003").count(), 4);
    run(
        &d,
        &[
            "--ignore",
            "*.pyc",
            "--ignore-bad-ideas",
            "*.pyc,PKG-INFO,*.egg-info/**,*.mo",
        ],
        0,
    );
}
#[test]
fn duplicates_and_lint() {
    let d = pkg(&[
        (
            "MANIFEST.in",
            "include setup.py\ninclude setup.py\ninclude absent\n",
        ),
        ("setup.py", ""),
    ]);
    let o = run(&d, &["--strict", "-v"], 1);
    for code in ["M101", "M102", "M103"] {
        assert!(o.contains(code))
    }
    run(&d, &[], 0);
}
#[test]
fn unicode_space_hidden() {
    let d = pkg(&[
        ("é/包.csv", ""),
        ("dir/file name.txt", ""),
        (".dot", ""),
        (".env", ""),
    ]);
    let r = check(d.path(), &Mode::Static).unwrap();
    assert_eq!(r.suggestions, ["include .dot", "include é/包.csv"]);
    assert_eq!(r.findings.iter().filter(|f| f.code == "S001").count(), 4);
}
#[test]
fn safely_update() {
    let d = pkg(&[
        ("MANIFEST.in", "# keep\r\ninclude y\r\n"),
        ("x", ""),
        ("y", ""),
    ]);
    let old = fs::read(d.path().join("MANIFEST.in")).unwrap();
    assert!(run(&d, &["fix", "--dry-run"], 1).contains("+include x"));
    assert_eq!(fs::read(d.path().join("MANIFEST.in")).unwrap(), old);
    run(&d, &["fix", "--backup"], 0);
    assert_eq!(fs::read(d.path().join("MANIFEST.in.bak")).unwrap(), old);
    assert_eq!(
        fs::read(d.path().join("MANIFEST.in")).unwrap(),
        b"# keep\r\ninclude y\r\ninclude x\r\n"
    );
    assert!(run(&d, &["diff"], 0).is_empty());
    assert!(manifest::apply(d.path(), "old", "include z", true, false).is_err());
}
#[test]
fn readonly() {
    let d = pkg(&[("MANIFEST.in", "#")]);
    let p = d.path().join("MANIFEST.in");
    let saved = fs::metadata(&p).unwrap().permissions();
    let mut ro = saved.clone();
    ro.set_readonly(true);
    fs::set_permissions(&p, ro).unwrap();
    assert!(manifest::apply(d.path(), "#", "include z", false, false).is_err());
    fs::set_permissions(p, saved).unwrap();
}
#[test]
fn create_update() {
    let d = pkg(&[("x", "")]);
    run(&d, &["-c"], 1);
    run(&d, &["generate"], 2);
    run(&d, &["-u"], 0);
    let other = pkg(&[]);
    run(&other, &["init"], 0);
    assert!(other.path().join("MANIFEST.in").exists())
}
#[test]
fn missing_file() {
    let d = pkg(&[("gone", "")]);
    fs::remove_file(d.path().join("gone")).unwrap();
    assert!(run(&d, &[], 1).contains("S004"));
}
#[test]
fn missing_vcs() {
    let d = tempdir().unwrap();
    write(d.path(), "setup.py", "");
    run(&d, &[], 2);
    git(d.path(), &["init", "-q"]);
    run(&d, &[], 2);
}
#[test]
fn no_project() {
    let d = tempdir().unwrap();
    run(&d, &[], 2);
    run(&d, &["--all"], 2);
}
#[test]
fn monorepo() {
    let d = tempdir().unwrap();
    git(d.path(), &["init", "-q"]);
    for f in ["a", "z"] {
        write(
            d.path(),
            &format!("{f}/pyproject.toml"),
            &format!("[project]\nname='{f}'"),
        );
        write(d.path(), &format!("{f}/a.txt"), "");
    }
    write(d.path(), "a/setup.cfg", "[check-manifest]\nignore=a.txt");
    git(d.path(), &["add", "."]);
    let json: serde_json::Value = serde_json::from_str(&run(
        &d,
        &["check", "--all", "--threads", "2", "--format", "json"],
        1,
    ))
    .unwrap();
    assert_eq!(json["projects"][0]["project"], "a");
    assert_eq!(json["projects"][1]["findings"][0]["code"], "S001");
    run(&d, &["fix", "--all"], 2);
}
#[test]
fn metadata() {
    let d = pkg(&[("src/pkg/item.csv", "")]);
    write(
        d.path(),
        "pyproject.toml",
        "[project]\nreadme='other'\nlicense={file='LICENSE'}\n[tool.setuptools.package-data]\npkg=['*.csv']\n[tool.sdistly]\nrequire=['tests/*.txt']",
    );
    let o = run(&d, &[], 1);
    assert_eq!(o.matches("S006").count(), 3);
    assert!(!o.contains("S001"));
}
#[test]
fn other_backend() {
    let d = pkg(&[("x", "")]);
    write(
        d.path(),
        "pyproject.toml",
        "[build-system]\nbuild-backend='flit_core.buildapi'",
    );
    assert!(run(&d, &[], 0).contains("Q007"));
    run(&d, &["fix"], 2);
}
fn tar(p: &Path, names: &[&str]) {
    let mut b = tar::Builder::new(flate2::write::GzEncoder::new(
        fs::File::create(p).unwrap(),
        flate2::Compression::fast(),
    ));
    for n in names {
        let mut h = tar::Header::new_gnu();
        h.set_size(1);
        h.set_mode(0o644);
        b.append_data(&mut h, n, &b"x"[..]).unwrap()
    }
    b.into_inner().unwrap().finish().unwrap();
}
#[test]
fn archive_differences() {
    let d = pkg(&[("need.csv", "")]);
    let file = d.path().join("a.tar.gz");
    tar(
        &file,
        &[
            "a/pyproject.toml",
            "a/extra.tmp",
            "a/extra.tmp",
            "a/PKG-INFO",
        ],
    );
    let o = run(&d, &["--archive", "a.tar.gz"], 1);
    for s in ["S001", "S002", "S005", "Q001"] {
        assert!(o.contains(s))
    }
    tar(&file, &["p/pyproject.toml", "p/need.csv"]);
    run(&d, &["--archive", "a.tar.gz"], 0);
    tar(&file, &["a/x", "b/x"]);
    assert!(archive::inspect(&file).is_err());
}
#[test]
fn zip_paths() {
    let d = tempdir().unwrap();
    for (p, ok) in [
        ("pkg/ñ.txt", true),
        ("pkg/../x", false),
        ("root", false),
        ("/x", false),
    ] {
        let file = d.path().join("a.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
        zip.start_file(p, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"x").unwrap();
        drop(zip.finish().unwrap());
        assert_eq!(archive::inspect(&file).is_ok(), ok);
    }
}
#[test]
fn bad_archive() {
    let d = pkg(&[]);
    for p in ["bad.zip", "x.tar.gz", "unknown.whl", "bad.tar"] {
        write(d.path(), p, "wrong");
        run(&d, &["--archive", p], 2);
    }
}
#[test]
fn reports() {
    let d = pkg(&[("missing.csv", "")]);
    for (fmt, expected) in [
        ("sarif", "2.1.0"),
        ("markdown", "| S001"),
        ("html", "Export JSON"),
        ("json", "stages_ms"),
    ] {
        assert!(run(&d, &["--format", fmt], 1).contains(expected))
    }
    run(&d, &["--output", "out.html", "--format", "html"], 1);
    run(&d, &["--output", "out.html"], 2);
}
#[test]
fn commands() {
    let d = pkg(&[]);
    for (args, key) in [
        (&["doctor"][..], "tracked"),
        (&["config"], "backend"),
        (&["completions", "bash"], "sdistly"),
        (&["--help"], "Commands"),
        (&["explain", "S001"], "Tracked"),
        (&["--version"], env!("CARGO_PKG_VERSION")),
    ] {
        assert!(run(&d, args, 0).contains(key))
    }
    run(&d, &["explain", "Z999"], 2);
    run(&d, &["--build", "--static"], 2);
}
#[test]
fn project_parent() {
    let d = pkg(&[("nested/lib/a.py", "")]);
    assert_eq!(
        vcs::roots(&d.path().join("nested/lib"), false).unwrap(),
        [d.path().canonicalize().unwrap()]
    );
}
#[cfg(unix)]
#[test]
fn links() {
    let d = pkg(&[("a", "")]);
    std::os::unix::fs::symlink("a", d.path().join("link")).unwrap();
    std::os::unix::fs::symlink("absent", d.path().join("broken")).unwrap();
    git(d.path(), &["add", "."]);
    let output = run(&d, &["-v"], 1);
    assert!(output.contains("Q005") && output.contains("S004"));
}
#[test]
fn sibling_metadata_and_oversize() {
    let d = pkg(&[]);
    for i in 0..32 {
        write(d.path(), &format!("docs/{i:02}.txt"), "test");
    }
    let p = d.path().join("docs/16.txt");
    fs::File::create(p)
        .unwrap()
        .set_len(11 * 1024 * 1024)
        .unwrap();
    write(d.path(), "MANIFEST.in", "graft docs\nexclude tox.ini\n");
    write(d.path(), "tox.ini", "[check-manifest]");
    git(d.path(), &["add", "."]);
    fs::remove_file(d.path().join("docs/30.txt")).unwrap();
    let o = run(&d, &["-v"], 1);
    for code in ["S004", "Q002", "Q006"] {
        assert!(o.contains(code), "{o}")
    }
}
#[test]
fn required_even_after_prune() {
    let d = pkg(&[("tests/case.csv", ""), ("MANIFEST.in", "prune tests")]);
    write(
        d.path(),
        "pyproject.toml",
        "[tool.sdistly]\nrequire=['tests/*.csv']",
    );
    assert!(run(&d, &[], 1).contains("S006"));
}
#[test]
fn large_archive_member() {
    let d = pkg(&[("expected", "")]);
    let file = d.path().join("sample.tar.gz");
    tar(&file, &["a/pyproject.toml", "a/expected", "a/a.pyc"]);
    assert!(run(&d, &["--archive", "sample.tar.gz", "--ignore", "*.pyc"], 0).contains("Q001"));
}
