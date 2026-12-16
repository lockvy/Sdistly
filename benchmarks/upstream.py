"""Optional real-world fixture using the audited upstream source at a fixed commit."""
import json
import subprocess as sp
import sys
import tempfile
from pathlib import Path
from statistics import median
from run import cmd, exe, trial, version

revision = "be051fb2d161f8c5a17e271d1f80c009f94fa802"
url = "https://github.com/mgedmin/check-manifest.git"


def main():
    if len(sys.argv) != 2 or sys.argv[1] != "--build":
        raise SystemExit("Review the pinned upstream setup.py before running with --build")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        sp.run(["git", "init", "-q"], cwd=root, check=True)
        sp.run(["git", "fetch", "--quiet", "--depth=1", url, revision], cwd=root, check=True)
        sp.run(["git", "checkout", "-q", "--detach", revision], cwd=root, check=True)
        if cmd("git", "-C", root, "rev-parse", "HEAD") != revision:
            raise RuntimeError("Unexpected upstream revision")
        samples = dict(revision=cmd("git", "rev-parse", "HEAD"), upstream=revision,
                       python=sys.version.split()[0], baseline=version("check-manifest"),
                       setuptools=version("setuptools"), binary_bytes=exe.stat().st_size)
        for name, argv in [
            ("static", [exe, "check", root, "--format", "json"]),
            ("build", [exe, "check", root, "--build", "-p", sys.executable,
                       "--no-build-isolation", "--format", "json"]),
            ("check-manifest", [sys.executable, "-m", "check_manifest",
                                "--no-build-isolation", root]),
        ]:
            first, *warm = [trial(argv) for _ in range(4)]
            samples[name] = dict(first=first, warm=warm)
            print(name, "warm median ms", round(median(x["ms"] for x in warm), 2))
        Path("benchmarks/upstream.json").write_text(json.dumps(samples, indent=2)+"\n")


if __name__ == "__main__":
    main()
