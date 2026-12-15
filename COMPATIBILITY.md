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
