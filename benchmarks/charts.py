"""Render tables and self-contained, accessible SVGs from measured trials."""
from pathlib import Path
from statistics import median, pstdev
import json
import math

raw = json.loads(Path("benchmarks/raw.json").read_text())
runs = {(r["files"], r["mode"]): r for r in raw["runs"]}
assets = Path("assets/benchmarks")
assets.mkdir(parents=True, exist_ok=True)


def values(r, key):
    return [x[key] for x in r["warm"] if x[key] is not None]


def med(r, key="ms"):
    v = values(r, key)
    return median(v) if v else 0


def plot(filename, title, series, unit, logarithmic=False):
    height = 92 + 43 * len(series)
    w = max(x[1] for x in series)
    lines = [f'<svg xmlns="http://www.w3.org/2000/svg" width="930" height="{height}" '
             f'viewBox="0 0 930 {height}" role="img"><title>{title}</title>',
             '<rect width="100%" height="100%" fill="#0d1117" rx="16"/>',
             '<g font-family="system-ui,sans-serif" fill="#f0f6fc">',
             f'<text x="30" y="40" font-size="21" font-weight="600">{title}</text>']
    for i, (label, value, color) in enumerate(series):
        y = 68 + i*43
        fraction = math.log1p(value)/math.log1p(w) if logarithmic else value/w
        lines += [f'<text x="30" y="{y+16}">{label}</text>',
                  f'<rect x="282" y="{y}" width="{fraction*475:.2f}" height="19" rx="4" fill="{color}"/>',
                  f'<text text-anchor="end" x="895" y="{y+16}">{value:,.2f} {unit}</text>']
    (assets / filename).write_text("\n".join(lines+["</g></svg>"]), encoding="utf8")


sizes = sorted(n for n, k in runs if k == "static")
paired = sorted(n for n, k in runs if k == "build")
green, grey = "#34d399", "#92a8bf"
plot("scaling.svg", "Static analysis · warm wall time (log1p scale)",
     [(f"{n:,} files", med(runs[n,"static"]), green) for n in sizes], "ms", True)
for filename, label, key, unit, factor in [
    ("build.svg", "Two builds · warm wall time", "ms", "ms", 1),
    ("memory.svg", "Two builds · sampled peak RSS", "sampled_rss_bytes", "MiB", 2**20)
]:
    series = [(f"{name}  /  {n:,} files", med(runs[n,k], key)/factor, col)
              for n in paired for name,k,col in [("Sdistly","build",green),("check-manifest","check-manifest",grey)]]
    if series and all(x[1] for x in series):
        plot(filename, label, series, unit)

summary = ["| Files | Sdistly | check-manifest | Baseline / Rust | Time change | Rust RSS | Python RSS |",
           "|---:|---:|---:|---:|---:|---:|---:|"]
for n in paired:
    a, b = runs[n,"build"], runs[n,"check-manifest"]
    x, y = med(a), med(b)
    summary.append(f"| {n:,} | {x:,.2f} ms | {y:,.2f} ms | {y/x:.2f}× | {(x/y-1)*100:+.1f}% | "
                   f"{med(a,'sampled_rss_bytes')/2**20:.2f} MiB | {med(b,'sampled_rss_bytes')/2**20:.2f} MiB |")

table, stages = [], []
for (n, kind), r in runs.items():
    ms = med(r)
    rss = med(r, "sampled_rss_bytes")
    table.append(f"| {n:,} | {kind} | {r['first']['ms']:.2f} | {ms:.2f} | {pstdev(values(r,'ms')):.2f} | "
                 + (f"{rss/2**20:.2f}" if rss else "n/a") + f" | {med(r,'cpu_percent'):.1f} | {n*1000/ms:,.0f} |")
    if "stages_ms" in r["first"]:
        stages.append(f"| {n:,} | {kind} | " + " | ".join(
            f"{median(s['stages_ms'][key] for s in r['warm']):.4f}" for key in
            ["vcs","parse","archive_or_build","compare_and_stat","suggest"])+" |")

Path("BENCHMARKS.md").write_text(f"""# Measurements

The comparable operation runs two setuptools source builds with isolation off. Both programs use the same Python, backend, working tree and Git index. Each tool first gets one unscored run, then {raw['options']['trials']} measured runs. The table shows medians. Negative time change means Sdistly took less time.

{chr(10).join(summary)}

![Build medians](assets/benchmarks/build.svg)
![Sampled process tree memory](assets/benchmarks/memory.svg)

Only sizes up to {raw['options']['full_limit']:,} run both builds. No full-build comparison above that limit is implied. Static checks estimate file selection and skip Python. ZIP checks inspect a prepared archive. Neither is interchangeable with a full build. The data does not establish a 10× end-to-end improvement.

![Scaling](assets/benchmarks/scaling.svg)

## Environment

- Revision [{raw['revision'][:8]}](https://github.com/lockvy/Sdistly/commit/{raw['revision']}) · release executable {raw['binary_bytes']:,} bytes
- {raw['cpu']} · {raw['ram']/2**30:.2f} GiB RAM · {raw['os']} · {raw['filesystem']}
- {raw['rust']} · Python {raw['python']} · check-manifest {raw['baseline']} · build {raw['build']} · setuptools {raw['setuptools']}

## Process results

First is a fresh process without an intentional warmup for that row. The filesystem cache was not flushed. Every repeat starts a new process. SD is population standard deviation across warm runs. RSS is median sampled peak summed resident memory including descendants. CPU is summed sampled CPU time divided by wall time and may exceed 100%. The sampler sleeps 5 ms between polls, adds overhead, can miss short-lived children and can double count shared memory. Zero CPU can reflect timer granularity. Version startup uses no files.

| Files | Mode | First ms | Warm ms | SD ms | RSS MiB | CPU % | Files/s |
|---:|---|---:|---:|---:|---:|---:|---:|
{chr(10).join(table)}

## Internal Rust stage medians in milliseconds

VCS includes listing, normalization and indexing. Parsing includes compiled filters. Comparison includes filesystem metadata and quality checks. Suggest measures rule construction. Preview process time also includes diff formatting and serialization. Timers exclude different overheads so columns need not sum to wall time.

| Files | Mode | VCS | Parse | Archive or builds | Compare | Suggest |
|---:|---|---:|---:|---:|---:|---:|
{chr(10).join(stages)}

## Reproduce

Use a disposable checkout with ample space. The largest run creates over 1.6 million tiny files across seven Git repositories inside .local/bench. The fixture has a src layout, JSON resources, test CSVs and documentation partitions as size increases. All content is synthetic. The benchmark reuses marked fixtures. Use a fresh checkout for independent trials.

```sh
python -m pip install -r scripts/test-requirements.txt
cargo build --release --locked
python benchmarks/run.py {' '.join(map(str, sizes))}
python benchmarks/charts.py
```

[Raw trials](benchmarks/raw.json) · [Earlier baseline before Windows optimization](benchmarks/baseline.json) · [Fixture generator](benchmarks/fixtures.py) · [Method](benchmarks/run.py)

Results are specific to one machine, warm caches and this fixture. Runs are grouped by program, other processes were active, and the small sample is descriptive. Static and ZIP timings include JSON output. Full Sdistly runs also produce JSON while check-manifest uses text. The benchmark does not measure a cold boot or enforce cache eviction.
""", encoding="utf8")

