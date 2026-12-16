# Measurements

The comparable operation runs two setuptools source builds with isolation off. Both programs use the same Python, backend, working tree and Git index. Each tool first gets one unscored run, then 3 measured runs. The table shows medians. Negative time change means Sdistly took less time.

| Files | Sdistly | check-manifest | Baseline / Rust | Time change | Rust RSS | Python RSS |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 1,304.87 ms | 1,479.20 ms | 1.13× | -11.8% | 83.37 MiB | 115.39 MiB |
| 1,000 | 2,528.54 ms | 2,657.34 ms | 1.05× | -4.8% | 84.84 MiB | 117.68 MiB |

![Build medians](assets/benchmarks/build.svg)
![Sampled process tree memory](assets/benchmarks/memory.svg)

Only sizes up to 1,000 run both builds. No full-build comparison above that limit is implied. Static checks estimate file selection and skip Python. ZIP checks inspect a prepared archive. Neither is interchangeable with a full build. The data does not establish a 10× end-to-end improvement.

![Scaling](assets/benchmarks/scaling.svg)

## Environment

- Revision [777e43df](https://github.com/lockvy/Sdistly/commit/777e43df9202c4ace76c8e50ac92c585240cebac) · release executable 4,078,080 bytes
- 12th Gen Intel(R) Core(TM) i7-12700K · 31.75 GiB RAM · Windows-11-10.0.26100-SP0 · NTFS
- rustc 1.100.1 (20ddd0171 2026-11-25) · Python 3.12.10 · check-manifest 0.51 · build 1.6.1 · setuptools 84.2.1

## Process results

First is a fresh process without an intentional warmup for that row. The filesystem cache was not flushed. Every repeat starts a new process. SD is population standard deviation across warm runs. RSS is median sampled peak summed resident memory including descendants. CPU is summed sampled CPU time divided by wall time and may exceed 100%. The sampler sleeps 5 ms between polls, adds overhead, can miss short-lived children and can double count shared memory. Zero CPU can reflect timer granularity. Version startup uses no files.

| Files | Mode | First ms | Warm ms | SD ms | RSS MiB | CPU % | Files/s |
|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | startup | 25.77 | 22.76 | 0.43 | n/a | 0.0 | 0 |
| 0 | python-startup | 201.50 | 157.23 | 4.92 | 38.79 | 92.5 | 0 |
| 100 | static | 48.01 | 48.00 | 1.22 | 18.16 | 31.1 | 2,083 |
| 100 | zip | 50.08 | 48.25 | 0.39 | 18.43 | 64.8 | 2,072 |
| 100 | build | 1282.55 | 1304.87 | 22.50 | 83.37 | 89.6 | 77 |
| 100 | check-manifest | 1433.51 | 1479.20 | 1.30 | 115.39 | 89.8 | 68 |
| 100 | generate-preview | 55.18 | 54.84 | 0.38 | 14.70 | 28.5 | 1,823 |
| 1,000 | static | 64.25 | 54.44 | 4.83 | 19.55 | 28.7 | 18,370 |
| 1,000 | zip | 52.79 | 53.38 | 4.43 | 20.02 | 29.9 | 18,734 |
| 1,000 | build | 2483.27 | 2528.54 | 44.92 | 84.84 | 91.6 | 395 |
| 1,000 | check-manifest | 2603.94 | 2657.34 | 23.88 | 117.68 | 95.8 | 376 |
| 1,000 | generate-preview | 61.75 | 63.18 | 1.02 | 19.66 | 49.4 | 15,828 |
| 10,000 | static | 137.49 | 70.59 | 1.40 | 19.59 | 64.1 | 141,666 |
| 10,000 | zip | 99.63 | 99.64 | 1.32 | 19.34 | 47.0 | 100,363 |
| 10,000 | generate-preview | 91.19 | 90.60 | 0.20 | 19.50 | 34.6 | 110,374 |
| 50,000 | static | 488.00 | 139.65 | 4.15 | 30.66 | 78.3 | 358,046 |
| 50,000 | zip | 286.73 | 286.62 | 1.66 | 33.66 | 81.8 | 174,450 |
| 100,000 | static | 939.10 | 225.67 | 2.79 | 37.34 | 83.1 | 443,123 |
| 100,000 | zip | 506.12 | 511.73 | 0.73 | 60.99 | 91.6 | 195,414 |
| 500,000 | static | 1468.06 | 923.42 | 15.22 | 135.67 | 99.8 | 541,463 |
| 1,000,000 | static | 2787.90 | 1796.65 | 11.88 | 246.07 | 103.4 | 556,590 |

## Internal Rust stage medians in milliseconds

VCS includes listing, normalization and indexing. Parsing includes compiled filters. Comparison includes filesystem metadata and quality checks. Suggest measures rule construction. Preview process time also includes diff formatting and serialization. Timers exclude different overheads so columns need not sum to wall time.

| Files | Mode | VCS | Parse | Archive or builds | Compare | Suggest |
|---:|---|---:|---:|---:|---:|---:|
| 100 | static | 24.1667 | 0.7609 | 0.0011 | 0.4740 | 0.0002 |
| 100 | zip | 23.8744 | 0.7624 | 0.3252 | 0.4834 | 0.0001 |
| 100 | build | 25.0797 | 0.7565 | 1252.4911 | 0.5069 | 0.0001 |
| 100 | generate-preview | 25.2796 | 0.6727 | 0.0016 | 0.4751 | 0.0205 |
| 1,000 | static | 18.2062 | 0.8351 | 0.0012 | 1.6033 | 0.0002 |
| 1,000 | zip | 18.6234 | 0.7615 | 2.3874 | 1.8322 | 0.0002 |
| 1,000 | build | 26.4072 | 0.7756 | 2471.1716 | 1.9229 | 0.0002 |
| 1,000 | generate-preview | 26.4252 | 0.7074 | 0.0011 | 1.6035 | 0.1945 |
| 10,000 | static | 30.1267 | 0.7820 | 0.0012 | 11.5895 | 0.0002 |
| 10,000 | zip | 30.1853 | 0.7724 | 23.2958 | 14.3980 | 0.0002 |
| 10,000 | generate-preview | 30.1106 | 0.7028 | 0.0012 | 12.2745 | 1.7918 |
| 50,000 | static | 51.3333 | 0.7629 | 0.0012 | 56.7394 | 0.0002 |
| 50,000 | zip | 53.3173 | 0.7978 | 122.8568 | 73.0314 | 0.0002 |
| 100,000 | static | 78.8961 | 0.8106 | 0.0011 | 111.4624 | 0.0003 |
| 100,000 | zip | 79.8289 | 0.7932 | 245.2465 | 144.2919 | 0.0002 |
| 500,000 | static | 305.9994 | 0.7471 | 0.0010 | 581.3474 | 0.0002 |
| 1,000,000 | static | 598.8984 | 0.7179 | 0.0004 | 1155.9240 | 0.0002 |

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
