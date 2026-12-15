# Measurements

The comparable operation runs two setuptools source builds with isolation off. Both programs use the same Python, backend, working tree and Git index. Each tool first gets one unscored run, then 3 measured runs. The table shows medians. Negative time change means Sdistly took less time.

| Files | Sdistly | check-manifest | Baseline / Rust | Time change | Rust RSS | Python RSS |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 1,297.78 ms | 1,418.07 ms | 1.09× | -8.5% | 81.13 MiB | 112.64 MiB |
| 1,000 | 2,628.03 ms | 2,816.91 ms | 1.07× | -6.7% | 82.58 MiB | 114.92 MiB |

![Build medians](assets/benchmarks/build.svg)
![Sampled process tree memory](assets/benchmarks/memory.svg)

Only sizes up to 1,000 run both builds. No full-build comparison above that limit is implied. Static checks estimate file selection and skip Python. ZIP checks inspect a prepared archive. Neither is interchangeable with a full build. The data does not establish a 10× end-to-end improvement.

![Scaling](assets/benchmarks/scaling.svg)

## Environment

- Revision [9131fbd7](https://github.com/lockvy/Sdistly/commit/9131fbd77ac9179c407a239cac1390cc147d9477) · release executable 3,710,464 bytes
- 12th Gen Intel(R) Core(TM) i7-12700K · 31.75 GiB RAM · Windows-11-10.0.26100-SP0 · NTFS
- rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10 · check-manifest 0.51 · build 1.6.1 · setuptools 84.2.1

## Process results

First is a fresh process without an intentional warmup for that row. The filesystem cache was not flushed. Every repeat starts a new process. SD is population standard deviation across warm runs. RSS is median sampled peak summed resident memory including descendants. CPU is summed sampled CPU time divided by wall time and may exceed 100%. The sampler sleeps 5 ms between polls, adds overhead, can miss short-lived children and can double count shared memory. Zero CPU can reflect timer granularity. Version startup uses no files.

| Files | Mode | First ms | Warm ms | SD ms | RSS MiB | CPU % | Files/s |
|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | startup | 23.81 | 21.27 | 0.05 | n/a | 0.0 | 0 |
| 0 | python-startup | 181.16 | 157.08 | 0.74 | 37.89 | 90.3 | 0 |
| 100 | static | 45.35 | 44.91 | 0.28 | 14.77 | 69.6 | 2,227 |
| 100 | zip | 45.04 | 44.70 | 0.15 | 17.09 | 69.9 | 2,237 |
| 100 | build | 1286.41 | 1297.78 | 1.88 | 81.13 | 92.6 | 77 |
| 100 | check-manifest | 1450.31 | 1418.07 | 4.79 | 112.64 | 91.9 | 71 |
| 100 | generate-preview | 46.39 | 46.41 | 0.34 | 15.38 | 33.7 | 2,155 |
| 1,000 | static | 46.58 | 46.42 | 0.25 | 15.36 | 33.7 | 21,541 |
| 1,000 | zip | 55.18 | 54.39 | 0.92 | 15.09 | 84.7 | 18,387 |
| 1,000 | build | 2782.02 | 2628.03 | 26.39 | 82.58 | 92.9 | 381 |
| 1,000 | check-manifest | 2815.60 | 2816.91 | 18.90 | 114.92 | 92.1 | 355 |
| 1,000 | generate-preview | 56.15 | 54.95 | 0.53 | 14.51 | 28.6 | 18,197 |
| 10,000 | static | 62.47 | 63.79 | 3.21 | 18.99 | 73.5 | 156,770 |
| 10,000 | zip | 109.50 | 109.94 | 0.89 | 20.29 | 71.1 | 90,960 |
| 10,000 | generate-preview | 85.26 | 77.25 | 0.62 | 21.21 | 79.8 | 129,454 |
| 50,000 | static | 137.37 | 137.31 | 0.45 | 28.95 | 79.7 | 364,141 |
| 50,000 | zip | 371.54 | 372.75 | 4.41 | 44.50 | 88.0 | 134,137 |
| 100,000 | static | 220.54 | 220.01 | 0.89 | 38.05 | 92.1 | 454,530 |
| 100,000 | zip | 717.73 | 719.09 | 12.31 | 83.73 | 96.8 | 139,064 |
| 500,000 | static | 945.82 | 934.10 | 2.24 | 126.45 | 100.4 | 535,274 |
| 1,000,000 | static | 1823.85 | 1815.51 | 4.32 | 239.32 | 100.7 | 550,811 |

## Internal Rust stage medians in milliseconds

VCS includes listing, normalization and indexing. Parsing includes compiled filters. Comparison includes filesystem metadata and quality checks. Suggest measures rule construction. Preview process time also includes diff formatting and serialization. Timers exclude different overheads so columns need not sum to wall time.

| Files | Mode | VCS | Parse | Archive or builds | Compare | Suggest |
|---:|---|---:|---:|---:|---:|---:|
| 100 | static | 24.9350 | 0.7433 | 0.0011 | 0.5738 | 0.0001 |
| 100 | zip | 24.8904 | 0.7515 | 0.5015 | 0.6211 | 0.0002 |
| 100 | build | 25.3686 | 0.7506 | 1249.2502 | 0.5991 | 0.0002 |
| 100 | generate-preview | 25.2165 | 0.6775 | 0.0012 | 0.5649 | 0.0192 |
| 1,000 | static | 25.9006 | 0.7418 | 0.0015 | 1.6633 | 0.0001 |
| 1,000 | zip | 25.9065 | 0.7506 | 4.2148 | 1.9212 | 0.0002 |
| 1,000 | build | 26.0044 | 0.7553 | 2576.6577 | 2.0462 | 0.0002 |
| 1,000 | generate-preview | 26.0178 | 0.6853 | 0.0012 | 1.7198 | 0.1756 |
| 10,000 | static | 30.6273 | 0.6975 | 0.0014 | 12.8180 | 0.0001 |
| 10,000 | zip | 30.8768 | 0.7361 | 42.8460 | 15.3183 | 0.0001 |
| 10,000 | generate-preview | 30.5455 | 0.6460 | 0.0013 | 13.0303 | 1.6364 |
| 50,000 | static | 52.3779 | 0.7749 | 0.0011 | 59.9218 | 0.0001 |
| 50,000 | zip | 52.4477 | 0.7858 | 218.3264 | 74.9329 | 0.0002 |
| 100,000 | static | 79.5441 | 0.8065 | 0.0012 | 117.5175 | 0.0001 |
| 100,000 | zip | 80.7265 | 0.8745 | 453.8035 | 149.6262 | 0.0002 |
| 500,000 | static | 308.3784 | 0.8830 | 0.0015 | 591.8413 | 0.0001 |
| 1,000,000 | static | 597.5704 | 0.9406 | 0.0014 | 1167.2790 | 0.0001 |

## Reproduce

Use a disposable checkout with ample space. The largest run creates over 1.6 million tiny files across seven Git repositories inside .local/bench. The fixture has a src layout, JSON resources, test CSVs and documentation partitions as size increases. All content is synthetic. The benchmark reuses marked fixtures. Use a fresh checkout for independent trials.

```sh
python -m pip install -r scripts/test-requirements.txt
cargo build --release --locked
python benchmarks/run.py 100 1000 10000 50000 100000 500000 1000000
python benchmarks/charts.py
```

[Raw trials](benchmarks/raw.json) · [Earlier baseline before Windows optimization](benchmarks/baseline.json) · [Fixture generator](benchmarks/fixtures.py) · [Method](benchmarks/run.py)

Results are specific to one machine, warm caches and this fixture. Runs are grouped by program, other processes were active, and the small sample is descriptive. Static and ZIP timings include JSON output. Full Sdistly runs also produce JSON while check-manifest uses text. The benchmark does not measure a cold boot or enforce cache eviction.
