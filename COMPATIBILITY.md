# Compatibility ledger

Reference [be051fb2d161f8c5a17e271d1f80c009f94fa802](https://github.com/mgedmin/check-manifest/tree/be051fb2d161f8c5a17e271d1f80c009f94fa802) identifies itself as 0.52.dev0. The benchmark baseline is the installable 0.51. The upstream implementation lives in check_manifest.py alongside tests.py, setup.py, tox.ini and the setuptools manifest. Its dependencies include build, setuptools and tomli on older Python.

- [x] CLI aliases, source argument, 0/1/2 exit classes and separate generated-file exclusions
- [x] Legacy configuration priority and global patterns, with new section overrides
- [x] Git index with recursive submodules, parent repository lookup and NUL separators
- [x] Mercurial, Bazaar/Breezy and SVN adapters. See verification matrix for live coverage.
- [x] Explicit checkout and clean builds, version handoff and asymmetric comparison
- [x] Tar, gzip and ZIP inventories, normalized paths, Unicode and common root validation
- [x] Append and create with narrowly scoped suggestions, backup and preview
- [ ] bzip2 archives, Python zest.releaser plugin, non-UTF-8 VCS paths and exact output parity

## Design evidence

The [upstream issues](https://github.com/mgedmin/check-manifest/issues) include requests for archive input, ordered exclusions, useful warnings for ineffective directives, backend awareness and avoiding repeated builds. The source compares tracked paths against the clean distribution and uses the union of both distributions for unexpected files. It collects exclusions even when later directives undo them. Sdistly preserves the asymmetric comparison and evaluates all eight directives in order. Copying files and invoking build twice remain expensive. Only the explicit build mode performs that work.

[check-sdist](https://github.com/henryiii/check-sdist) offers Git and filesystem modes with directional ignores. [pydistcheck](https://pypi.org/project/pydistcheck/) inspects package portability and size. [python-pkginfo](https://github.com/PyO3/python-pkginfo-rs) parses Python package metadata in Rust. [Maturin](https://crates.io/crates/maturin) builds distributions. None of this establishes priority for a Rust implementation. The name Manifestly is already used by [another Python CLI](https://pypi.org/project/manifestly/). Sdistly keeps the legacy [tool.manifestly] spelling as an alias.

## Intentional differences

Static selection is an estimate. Real backend behavior requires an archive or build. Invalid manifest syntax is an operational error. Nested paths use segment-aware globs, with ** for recursion. Include rules after exclusions restore comparison. Generated-file checks include egg-info contents. A deleted tracked file is an error. Exact suggestions skip whitespace, glob metacharacters, links, generated files and selected sensitive or build paths. Sdistly never stages files. The fix command rechecks and returns the new status. Compatibility switches retain a failing initial status. Backend plugins and their configuration are outside the static model.

## Verification matrix

[GitHub run 49650481862](https://github.com/lockvy/Sdistly/actions/runs/49650481862) compiled native release binaries and ran tests on all four targets below. Every target also ran the SVN XML unit test. The extra Unix test covers symbolic links.

| Target | Rust tests | Scope |
|---|---:|---|
| x86_64-pc-windows-msvc | 30 | Windows x64 |
| aarch64-pc-windows-msvc | 30 | Windows ARM64 |
| x86_64-unknown-linux-gnu | 31 | Ubuntu 24.04 x64 |
| aarch64-unknown-linux-gnu | 31 | Ubuntu 24.04 ARM64 |

The [separate macOS workflow](https://github.com/lockvy/Sdistly/actions/runs/49690877654) passed the Intel native build and tests for the alpha tag. Apple Silicon is a separate job. Earlier hosted jobs expired without acquiring runners. Only use a binary if the corresponding native job succeeded and a release checksum is available.

| Integration | Evidence |
|---|---|
| Git | Real repositories in the Rust suite, staged changes, delete, subdirectory and Unicode cases |
| Mercurial, Subversion, Breezy | Ubuntu live-client smoke tests with added UTF-8 paths and ignore checks, see scripts/vcs.py |
| Bazaar | Working-copy support via Breezy. The fallback historical bzr executable has no independent live test. |
| Python 3.12 | Local Windows and Ubuntu test jobs with real source builds |
| setuptools, Hatchling, Poetry Core, Flit Core, PDM and uv_build | Minimal two-build smoke test for each, no isolation |
| setuptools | Additional isolated build on Windows and comparison with check-manifest 0.51 |

The compatibility harness checks shared files on matched projects, untracked inclusions, missing resources, configuration ignores, update status and the different suggested include syntax. See [scripts/compat.py](scripts/compat.py). Neither the reference implementation nor the Python test environment ships inside the binary.

## Coverage method

On the Windows x64 checkout at 777e43d, LLVM counted 1,069 executed lines out of 1,169 instrumented source lines (91.45%). The analysis module src/lib.rs reached 263/291 lines (90.38%). The combined measurement ran the Rust tests and scripts/compat.py against the instrumented executable. Region coverage was 85.92%. CI stores a separate Linux LCOV artifact. Coverage measures execution and cannot establish full compatibility.
