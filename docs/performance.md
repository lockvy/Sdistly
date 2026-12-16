# Performance

Start with `sdistly check -v`. Read the VCS, parse, archive_or_build, compare_and_stat and suggest timings. For multiple packages use `--all --threads 4`. More workers can increase memory or saturate a shared disk, especially with Python builds.

A one-million-file NTFS fixture exposed high per-file metadata cost. Consecutive files in a directory now share a bounded enumeration of up to 16,384 Windows entries after seven direct lookups. The reported warm median went from 14,764 ms to 1,797 ms between the two recorded revisions. Cached operating system data and background work also affect the result.

See [measurements](../BENCHMARKS.md) for the hardware, actual paired comparisons, charts, variability, limits and reproduction instructions. For a short smoke run, execute `python benchmarks/run.py 100 1000` after building in release mode, then `python benchmarks/charts.py`. Both commands replace generated benchmark files in the checkout.

## Real project comparison

The [pinned upstream project](https://github.com/mgedmin/check-manifest/tree/be051fb2d161f8c5a17e271d1f80c009f94fa802) uses a legacy setup.py, documentation, tests and a hand-authored manifest. Its 17 tracked files give a small-package comparison. The alpha tag used the same Windows host and sampler as the synthetic workloads. One first run preceded three warm runs of each command.

| Operation | Warm median | Sampled peak RSS |
|---|---:|---:|
| Static estimate | 47.40 ms | 17.54 MiB |
| Sdistly paired builds | 452.39 ms | 46.60 MiB |
| check-manifest 0.51 paired builds | 600.83 ms | 78.59 MiB |

After reviewing the upstream setup.py and installing the test requirements, run `python benchmarks/upstream.py --build`. This downloads a pinned commit and executes its packaging code in a disposable checkout. The [raw samples](../benchmarks/upstream.json) include the exact revisions. Startup and Python import costs dominate small packages, so the result should not be extrapolated to large repositories.
