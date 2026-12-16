# Performance

Start with `sdistly check -v`. Read the VCS, parse, archive_or_build, compare_and_stat and suggest timings. For multiple packages use `--all --threads 4`. More workers can increase memory or saturate a shared disk, especially with Python builds.

A one-million-file NTFS fixture exposed high per-file metadata cost. Consecutive files in a directory now share a bounded enumeration of up to 16,384 Windows entries after seven direct lookups. The reported warm median went from 14,764 ms to 1,797 ms between the two recorded revisions. Cached operating system data and background work also affect the result.

See [measurements](../BENCHMARKS.md) for the hardware, actual paired comparisons, charts, variability, limits and reproduction instructions. For a short smoke run, execute `python benchmarks/run.py 100 1000` after building in release mode, then `python benchmarks/charts.py`. Both commands replace generated benchmark files in the checkout.
