"""Exercise real backends and compare controlled fixtures to check-manifest."""
from pathlib import Path
import json
import subprocess as sp
import sys
import tempfile
import warnings
import zipfile

binary = Path(sys.argv[1]).resolve()
reference = [sys.executable, "-m", "check_manifest", "--no-build-isolation"]
native = [binary, "check", "--build", "--no-build-isolation", "-p", sys.executable]
backends = {
    "setuptools.build_meta": "setuptools",
    "hatchling.build": "hatchling",
    "poetry.core.masonry.api": "poetry-core",
    "flit_core.buildapi": "flit_core",
    "pdm.backend": "pdm-backend",
    "uv_build": "uv-build",
}


def run(args, expected=0):
    p = sp.run(args, cwd=root, text=True, encoding="utf8", capture_output=True)
    assert p.returncode == expected, (args, p.returncode, p.stdout, p.stderr)
    return p.stdout + p.stderr


def package(backend):
    (root / "src/sample").mkdir(parents=True)
    (root / "src/sample/__init__.py").write_text('"""Fixture."""\n')
    (root / "pyproject.toml").write_text(
        f'[build-system]\nrequires=["{backends[backend]}"]\nbuild-backend="{backend}"\n'
        '[project]\nname="sample"\nversion="1.0.0"\ndescription="Example"\n'
    )
    run(["git", "init", "-q"])
    run(["git", "add", "."])


for backend in backends:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        package(backend)
        run(native)
        print("PASS", backend, flush=True)

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    package("setuptools.build_meta")
    (root / "tox.ini").write_text("[check-manifest]\nignore =\n    drop.me\n")
    (root / "drop.me").touch()
    (root / "fixture.csv").write_text("sample")
    (root / "MANIFEST.in").write_text("include tox.ini\n")
    run(["git", "add", "."])
    for tool in [native, reference]:
        text = run(tool, 1)
        assert "fixture.csv" in text and "drop.me" not in text, text
        run(tool + ["--ignore", "fixture.csv"])
        (root / "extra.dat").write_text("not tracked")
        (root / "MANIFEST.in").write_text("include tox.ini extra.dat fixture.csv\n")
        assert "extra.dat" in run(tool, 1)
        (root / "extra.dat").unlink()
        (root / "MANIFEST.in").write_text("include tox.ini\n")
        run(tool + ["-u"], 1)
        rules = (root / "MANIFEST.in").read_text()
        assert ("include fixture.csv" if tool == native else "include *.csv") in rules, rules
        run(tool)
        (root / "MANIFEST.in").write_text("include tox.ini\n")
    print("PASS missing, unexpected, ignores, updates, generated rules and exit codes")
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", UserWarning)
        with zipfile.ZipFile(root / "duplicate.zip", "w") as z:
            z.writestr("x/dup", "one")
            z.writestr("x/dup", "two")
    assert "S005" in run([binary, "--archive", "duplicate.zip"], 1)
    print("PASS duplicate zip members")
