"""Run process-level trials. Invoke from the repository root."""
from pathlib import Path
from importlib.metadata import version
import argparse
import json
import os
import platform
import subprocess as sp
import sys
import tempfile
import time
import zipfile

import psutil
from fixtures import prepare

out = Path("benchmarks/raw.json")
exe = Path("target/release/sdistly" + (".exe" if os.name == "nt" else "")).resolve()


def cmd(*args):
    return sp.check_output(args, text=True).strip()


def trial(argv, expect=0):
    peak, cpu = 0, {}
    with tempfile.TemporaryFile() as output:
        start = time.perf_counter()
        with psutil.Popen(argv, stdout=output, stderr=sp.STDOUT) as p:
            while p.poll() is None:
                rss = 0
                try:
                    for proc in [p, *p.children(recursive=True)]:
                        with proc.oneshot():
                            rss += proc.memory_info().rss
                            times = proc.cpu_times()
                            cpu[proc.pid] = times.user + times.system
                except (psutil.NoSuchProcess, psutil.AccessDenied):
                    pass
                peak = max(peak, rss)
                time.sleep(.005)
            seconds = time.perf_counter() - start
            output.seek(0)
            data = output.read()
            if p.returncode != expect:
                raise RuntimeError(data[:2000])
    row = dict(ms=seconds*1000, sampled_rss_bytes=peak or None,
               cpu_percent=sum(cpu.values())*100/seconds if cpu else None)
    if "--format" in argv:
        report = json.loads(data)["projects"][0]
        row.update(stages_ms=report["stages_ms"], tracked=report["tracked"])
    return row


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("sizes", nargs="*", type=int, default=[100, 1000, 10000])
    parser.add_argument("--trials", type=int, default=3)
    parser.add_argument("--full-limit", type=int, default=1000)
    parser.add_argument("--archive-limit", type=int, default=100000)
    args = parser.parse_args()
    disk = next((d.fstype for d in psutil.disk_partitions(all=True)
                 if Path(d.mountpoint) == Path(Path.cwd().anchor)), "unknown")
    cpu = platform.processor()
    if os.name == "nt":
        import winreg
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE,
                            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") as key:
            cpu = winreg.QueryValueEx(key, "ProcessorNameString")[0].strip()
    results = dict(cpu=cpu, ram=psutil.virtual_memory().total, os=platform.platform(),
                   filesystem=disk, python=platform.python_version(), rust=cmd("rustc", "-V"),
                   baseline=version("check-manifest"), build=version("build"),
                   setuptools=version("setuptools"), binary_bytes=exe.stat().st_size,
                   revision=cmd("git", "rev-parse", "HEAD"), options=vars(args), runs=[])
    def group(n, name, argv, expect=0):
        print(n, name, flush=True)
        samples = [trial(argv, expect) for _ in range(args.trials+1)]
        assert all(s.get("tracked", n) == n for s in samples)
        results["runs"].append(dict(files=n, mode=name, first=samples[0], warm=samples[1:]))
        out.write_text(json.dumps(results, indent=2)+"\n")
    group(0, "startup", [exe, "--version"])
    group(0, "python-startup", [sys.executable, "-m", "check_manifest", "--version"])
    for n in args.sizes:
        root = Path(".local/bench") / str(n)
        prepare(root, n)
        native = [exe, "check", root, "--format", "json"]
        group(n, "static", native)
        if n <= args.archive_limit:
            archive = root.parent / f"{n}.zip"
            with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as z:
                for name in sp.check_output(["git", "ls-files", "-z"], cwd=root).decode().split("\0")[:-1]:
                    z.write(root / name, "sample-1.0/"+name)
            group(n, "zip", native+["--archive", archive])
        if n <= args.full_limit:
            group(n, "build", native+["--build", "--no-build-isolation", "-p", sys.executable])
            group(n, "check-manifest", [sys.executable, "-m", "check_manifest",
                                       "--no-build-isolation", root])
        if n <= 10000:
            manifest = root / "MANIFEST.in"
            original = manifest.read_bytes()
            try:
                manifest.write_bytes(b"# preview\n")
                group(n, "generate-preview", [exe, "fix", root, "--dry-run", "--format", "json"], 1)
            finally:
                manifest.write_bytes(original)


if __name__ == "__main__":
    main()
