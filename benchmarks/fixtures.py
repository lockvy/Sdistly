"""Create an exact number of tracked files in an isolated synthetic package."""
from pathlib import Path
import subprocess
from concurrent.futures import ThreadPoolExecutor


def prepare(root: Path, size: int):
    if size < 6:
        raise ValueError("need at least 6 files")
    if (root / ".git" / "fixture-ready").is_file():
        assert (root / ".git" / "fixture-ready").read_text() == str(size)
        return
    root.mkdir(parents=True, exist_ok=False)
    (root / "src/sample").mkdir(parents=True)
    (root / "src/sample/__init__.py").write_text('"""Benchmark package."""\n')
    (root / "README.md").write_text("# Sample\n")
    (root / "LICENSE").write_text("Synthetic test fixture\n")
    (root / "pyproject.toml").write_text(
        '[build-system]\nrequires=["setuptools"]\nbuild-backend="setuptools.build_meta"\n'
        '[project]\nname="sample"\nversion="1.0"\n'
    )
    (root / "MANIFEST.in").write_text(
        "recursive-include src/sample *.json\nrecursive-include tests *.csv\n"
        "recursive-include docs *.rst\n"
    )

    def batch(start):
        stem, suffix = [("src/sample/data", "json"), ("tests/fixtures", "csv"),
                        ("docs", "rst")][(start // 1000) % 3]
        folder = root / stem / str(start // 1000)
        folder.mkdir(parents=True, exist_ok=True)
        for i in range(start, min(start + 1000, size - 5)):
            (folder / f"row{i}.{suffix}").write_bytes(b"123\n")

    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(batch, range(0, size - 5, 1000)))
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "-c", "core.autocrlf=false", "add", "."], cwd=root, check=True)
    (root / ".git" / "fixture-ready").write_text(str(size))


if __name__ == "__main__":
    import sys
    for arg in sys.argv[1:]:
        print("Preparing", arg, flush=True)
        prepare(Path(".local/bench") / arg, int(arg))
