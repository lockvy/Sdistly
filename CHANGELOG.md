# Sdistly 0.1.0-alpha.1

Initial public prerelease for Python package maintainers. Static estimates, archive comparisons, paired backend builds, manifest fixes and local reports are available. Review the [installation guide](https://github.com/lockvy/Sdistly/blob/main/docs/installation.md) and [migration notes](https://github.com/lockvy/Sdistly/blob/main/MIGRATION.md).

On the recorded Windows fixture, two-build median wall time was 11.8% lower at 100 files and 4.8% lower at 1,000 files than check-manifest 0.51. [Method and raw trials](https://github.com/lockvy/Sdistly/blob/main/BENCHMARKS.md) identify the measured revision. These are workload-specific results.

Static analysis is approximate. Only trusted projects should use --build. Non-setuptools backends need backend-specific edits. No bzip2 or zest.releaser support. The CLI and report schema can change before 1.0.

Select a binary from the attached assets for your OS and architecture. Verify its SHA-256 against SHA256SUMS and rename it to sdistly or sdistly.exe. The binaries are unsigned. LICENSE and THIRD_PARTY_NOTICES.md accompany this release.
