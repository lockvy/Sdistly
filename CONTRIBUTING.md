# Contributing

Start with a small reproducible packaging case. A good first change is a test that demonstrates a path, backend or platform discrepancy. Avoid uploading real private projects or archives.

1. Fork the repository and branch from main. Use names such as `fix/nested-glob`.
2. Install Rust stable, Git and Python 3.12 for the comparison harness. Create an isolated virtual environment and install `scripts/test-requirements.txt`.
3. Add a focused regression fixture to tests/suite.rs or scripts/compat.py. Keep output deterministic except measured time.
4. Run the checks below and update the corresponding documentation and compatibility ledger.
5. Use conventional commits such as `fix: respect nested exclusion order`. Explain the observable change, platform coverage and any outstanding limits in the pull request.

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release --locked
cargo doc --no-deps
python scripts/compat.py target/release/sdistly
```

Use the .exe suffix on Windows. Run `python scripts/site.py` with Python Markdown installed to reproduce the website. For coverage install llvm-tools-preview and cargo-llvm-cov, then follow the coverage workflow. For performance changes include raw repeated measurements. Never substitute a static result for a backend comparison.

## Maintainer release procedure

Review the native matrix, backend and VCS fixtures, license inventory, coverage and release notes. Set the version in Cargo.toml, refresh Cargo.lock, regenerate notices with `python scripts/notices.py` and commit. Test a fresh clone. Push an annotated v-prefixed tag matching the Cargo version. The release workflow validates the version and publishes binaries and checksums. Hyphenated tags are prereleases. Verify downloaded hashes and run a matching binary before announcing. Pages follows main. Registry publication is separate.
