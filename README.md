<p align="center"><img src="assets/branding/banner.png" alt="Sdistly — Know what ships in your source distribution." width="100%"></p>

<p align="center">
  <a href="#installation">Install</a> ·
  <a href="https://lockvy.github.io/Sdistly/">Documentation</a> ·
  <a href="BENCHMARKS.md">Benchmarks</a> ·
  <a href="https://github.com/lockvy/Sdistly/releases">Releases</a> ·
  <a href="MIGRATION.md">Migrate</a>
</p>

[![Release](https://img.shields.io/github/v/release/lockvy/Sdistly?include_prereleases)](https://github.com/lockvy/Sdistly/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/lockvy/Sdistly/ci.yml?branch=main&label=CI)](https://github.com/lockvy/Sdistly/actions/workflows/ci.yml)
[![Tests](https://img.shields.io/github/actions/workflow/status/lockvy/Sdistly/test.yml?branch=main&label=tests)](https://github.com/lockvy/Sdistly/actions/workflows/test.yml)
[![Coverage at 777e43d](https://img.shields.io/badge/coverage-91.45%25-10b981)](COMPATIBILITY.md#coverage-method)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-276b56)](Cargo.toml)
[![Windows and Linux](https://img.shields.io/badge/Windows%20%7C%20Linux-x64%20%2B%20ARM64-276b56)](COMPATIBILITY.md#verification-matrix)
[![MIT](https://img.shields.io/github/license/lockvy/Sdistly)](LICENSE)
[![Documentation](https://img.shields.io/github/actions/workflow/status/lockvy/Sdistly/docs.yml?branch=main&label=docs)](https://lockvy.github.io/Sdistly/)

**Sdistly** checks whether the files you track in version control reach your Python source distribution. Find a missing template before publishing, inspect an existing archive without Python, or run your real build backend twice to catch a stale file list.

```sh
cargo install --locked --git https://github.com/lockvy/Sdistly sdistly
sdistly check
sdistly fix --dry-run
```

**Alpha.** Static mode estimates file selection. Use `--archive` to verify actual member names or `--build` for a trusted checkout. A Python build can execute project code.

## Contents

[Quick start](#quick-start) · [Demo](#demo) · [Modes](#analysis-modes) · [How tools compare](#how-tools-compare) · [Performance](#performance) · [Installation](#installation) · [Commands](#commands) · [Manifest rules](#manifest-rules) · [Configuration](#configuration) · [Migration](#migration) · [CI](#continuous-integration) · [Reports](#reports) · [Diagnostics](#diagnostics) · [Rust API](#rust-library) · [Architecture](#architecture) · [Testing](#testing) · [Platforms](#platforms) · [FAQ](#faq) · [Contributing](#contributing) · [License](#license)

## Quick start

A Python package may work from a checkout while a source install fails because a JSON file, compiled template input or test fixture was left out. In a setuptools project, run the following from the package root.

```sh
sdistly check
sdistly diff
sdistly fix
git add MANIFEST.in
sdistly check --build
```

Read the diff before applying it. If `src/garden/colors.json` is missing, the proposed rule is `include src/garden/colors.json`. This leaves future files in the same directory out of the rule. Stage the manifest after review. A real build can otherwise report the new manifest as untracked.

[Try a complete example in a fresh directory](docs/quick-start.md) · [Configure a different backend](docs/packaging-backends.md)

## Demo

![Recorded installation and CLI session](assets/screenshots/terminal.svg)

[Plain transcript](assets/screenshots/terminal.txt) · [Static image](assets/screenshots/terminal.png) · [Recording script](scripts/demo.py)

## Analysis modes

| Command | Evidence | Python |
|---|---|---|
| `sdistly check --static` | Estimates from tracked paths, metadata, defaults and ordered rules | None |
| `sdistly check --archive dist/sample-1.tar.gz` | Actual archive paths and declared sizes, without extracting files | None |
| `sdistly check --build` | Compares the checkout and a clean copy of tracked files using the real backend | Required |

Rust keeps the first two paths independent of Python. A VCS client is required in every mode. Sdistly checks filenames, not byte-for-byte identity. It does not validate an installed wheel. A clean build helps expose differences caused by plugins or old egg-info metadata. [Read how the comparison works](ARCHITECTURE.md).

## How tools compare

| Tool | Verified workflow | Useful when |
|---|---|---|
| [Sdistly](docs/cli-reference.md) | Static plans, existing archives, paired builds and exact rule diffs | You want one command for local review, monorepos and CI reports |
| [check-manifest](https://github.com/mgedmin/check-manifest) | Compares two builds with VCS files and suggests MANIFEST.in patterns | You rely on established Python behavior or zest.releaser |
| [check-sdist](https://github.com/henryiii/check-sdist) | Checks Git or filesystem contents with directional excludes and optional junk injection | You want a Git-focused comparison and bitfield exit codes |
| [pydistcheck](https://pypi.org/project/pydistcheck/) | Examines wheels, source distributions and conda packages for portability and size | You need artifact-level checks across distribution formats |

This table lists documented workflows. It does not infer feature absence from missing documentation. See the [upstream source review and compatibility ledger](COMPATIBILITY.md).

## Performance

The paired test runs **two setuptools builds per invocation** with isolation disabled. The following are warm medians from the Windows NTFS fixture at [777e43d](https://github.com/lockvy/Sdistly/commit/777e43df9202c4ace76c8e50ac92c585240cebac).

| Tracked files | Sdistly | check-manifest 0.51 | Time reduction | Sampled peak RSS, Rust / Python |
|---:|---:|---:|---:|---:|
| 100 | 1,304.87 ms | 1,479.20 ms | 11.8% | 83.37 / 115.39 MiB |
| 1,000 | 2,528.54 ms | 2,657.34 ms | 4.8% | 84.84 / 117.68 MiB |

![Wall time for real builds](assets/benchmarks/build.svg)

Larger runs measure static analysis separately, up to one million tracked files. No 10× build speedup was observed. The host ran other work during measurement. Three repeats, a short polling interval and warm filesystem caches limit precision.

[All timing tables, scaling and memory charts](BENCHMARKS.md) · [Raw samples](benchmarks/raw.json) · [Reproduction](BENCHMARKS.md#reproduce)

On the pinned check-manifest checkout itself, the [real-project trial](benchmarks/upstream.json) measured a warm median of 452.39 ms for Sdistly and 600.83 ms for check-manifest 0.51. Both ran the legacy setuptools build twice. The package has only 17 tracked files. See [the real-project method](docs/performance.md#real-project-comparison).

## Installation

Download a matching [release asset](https://github.com/lockvy/Sdistly/releases) and verify SHA256SUMS, or build with stable Rust and a system linker.

```sh
git clone https://github.com/lockvy/Sdistly.git
cd Sdistly
cargo install --locked --path .
sdistly --version
```

For modern builds install `python -m pip install build` in the selected environment. Pass `-p python` to use that executable. Legacy setup.py builds require setuptools. Use `--no-build-isolation` only when build dependencies are already installed.

[Windows, Linux and macOS instructions](docs/installation.md) · [Troubleshooting](docs/troubleshooting.md)

## Commands

| Command | Use |
|---|---|
| `sdistly [check] [PATH]` | Check a package. Defaults to the current directory. |
| `sdistly check --all --threads 4` | Analyze discovered projects with a bounded worker pool. |
| `sdistly init` or `sdistly generate` | Create a manifest and refuse an existing file. |
| `sdistly diff` or `sdistly fix --dry-run` | Preview a unified diff. |
| `sdistly fix --backup` | Keep a backup, append safe rules and recheck. |
| `sdistly explain S001` | Look up a finding. |
| `sdistly doctor` | Inspect VCS and interpreter availability. |
| `sdistly config` | Print effective configuration. |
| `sdistly completions zsh` | Generate completions for the chosen shell. |

Use `-q` for reduced output, `-v` for timing details and `--strict` to fail on warnings. Use `NO_COLOR` to suppress color. [All flags, environment variables and exit codes](docs/cli-reference.md).

## Manifest rules

```text
graft docs
prune docs/_build
recursive-include src/garden/templates *.html
global-exclude *.pyc
include src/garden/colors.json
```

The last matching directive wins. Sdistly reports repeated, ineffective or redundant rules without deleting them. Fixes preserve comments and existing line endings, and skip paths that need quoting or look unsafe. A fresh backup path is required. Changes are never staged automatically. [All eight directives](docs/manifest-syntax.md).

## Configuration

```toml
[tool.sdistly]
ignore = ["docs/_build/**", "*.tmp"]
ignore-bad-ideas = ["locale/*.mo"]
require = ["tests/fixtures/*.csv"]
strict = true
threads = 4
```

The first matching section wins. Dedicated sdistly.toml takes priority over pyproject.toml, followed by setup.cfg and tox.ini. In pyproject.toml the order is tool.sdistly, tool.manifestly and tool.check-manifest. CLI exclusions append to existing rules. [Defaults, pattern syntax and full schema](docs/configuration.md).

## Migration

Replace `check-manifest -v` with `sdistly check --build -v` for a trusted checkout. Legacy `-c` and `-u` retain initial failure status. The new `fix` command returns the result after rechecking. A conservative static estimate is the default. [Configuration examples and migration checklist](MIGRATION.md).

## Continuous integration

Run `sdistly check --format sarif --output sdist.sarif` and preserve the exit code. For release validation, supply the built archive. Save the report even on failure. [GitHub Actions, GitLab and generic CI](docs/github-actions.md) · [Pre-commit](docs/pre-commit.md).

## Reports

```sh
sdistly check --format html --output report.html
sdistly check --all --format json
```

HTML reports work offline. Search paths, filter by severity, expand directories, switch themes and export JSON. An edit report can also include the applied diff and the prior finding count. Output paths must be new.

[Text](assets/screenshots/terminal.txt) · [JSON](examples/reports/garden.json) · [Markdown](examples/reports/garden.md) · [SARIF](examples/reports/garden.sarif) · [Interactive HTML](https://lockvy.github.io/Sdistly/examples/reports/garden.html)

## Diagnostics

| Family | Examples | Response |
|---|---|---|
| S001–S006 | Missing or unexpected members, generated files, broken links, duplicate entries and required inputs | Correct the source list or backend settings. |
| M101–M103 | No tracked matches, duplicate rules and unchanged selection | Review rule order before removing anything. |
| Q001–Q007 | Artifacts, size, metadata, links and backend uncertainty | Inspect and verify the real distribution. |

Exit 0 means no blocking findings, 1 means findings and 2 means an operational or usage error. [Every code, severity and corrective action](docs/diagnostics.md).

## Rust library

```rust
use sdistly::{Mode, check};
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let report = check(Path::new("."), &Mode::Static)?;
    println!("{} tracked files", report.tracked);
    Ok(())
}
```

[Dependency setup and API guide](docs/library-api.md) · [Compiled example](examples/inspect.rs) · [Rustdoc](https://lockvy.github.io/Sdistly/api/sdistly/)

## Architecture

```mermaid
flowchart LR
  Roots[Project roots] --> Policy[Per-project configuration]
  Policy --> Pool[Parallel workers]
  Pool --> Paths[VCS inventory]
  Paths --> Compare[Compare]
  Rules[Ordered manifest rules] --> Compare
  Archive[Archive or paired builds] --> Compare
  Compare --> Plan[Diagnostics and fixes]
  Plan --> Reports[Reports]
```

Sorted inventories make results reproducible. Glob sets are compiled per run. Streaming tar inspection and bounded Windows metadata reuse reduce unnecessary I/O. One package exposes both a library and a CLI. [Detailed architecture, memory costs and tradeoffs](ARCHITECTURE.md).

```text
src/                  Library, command parser and report renderer
tests/                Git fixtures and CLI regression tests
scripts/              Compatibility, documentation and asset generation
benchmarks/           Synthetic repositories, measurements and charts
examples/             Rust integration and actual report outputs
docs/                 User guides and static website template
assets/               Logo variants, terminal recording and charts
.github/              Workflows, templates and dependency updates
```

## Testing

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
cargo doc --no-deps
python -m pip install -r scripts/test-requirements.txt
python scripts/compat.py target/release/sdistly
```

Use `target/release/sdistly.exe` on Windows. [Benchmark instructions](docs/performance.md) · [Coverage method](COMPATIBILITY.md#coverage-method).

## Platforms

Native builds and tests passed for x64 and ARM64 on Windows and Linux, and for Intel macOS. The compatibility suite exercises Git, Mercurial, SVN and Breezy, plus Python 3.12 with setuptools, Hatchling, Poetry Core, Flit Core, PDM and uv_build. Check the [verification matrix](COMPATIBILITY.md#verification-matrix) before assuming support for a different combination.

## FAQ

**Will a check edit my manifest?** Static and archive checks read inputs. Only explicit edits change MANIFEST.in. A Python build can write files in your checkout.

**Why does the build disagree with a static estimate?** Plugins, dynamic setup code and backend defaults can change selection. Compare a real archive and review the backend settings.

**Where does project data go?** Sdistly has no telemetry. Reports stay where you save them. Treat filenames as potentially private. External VCS and build programs have their own behavior.

[More answers](docs/faq.md) · [Troubleshooting](docs/troubleshooting.md) · [Roadmap](ROADMAP.md)

## Contributing

Start with a minimal reproducer. See [development and release instructions](CONTRIBUTING.md), [community conduct](CODE_OF_CONDUCT.md) and [private reporting](SECURITY.md).

## License

Distributed under the [MIT License](LICENSE). Sdistly adapts behavior from [Check Manifest](https://github.com/mgedmin/check-manifest), created by Marius Gedminas and contributors. Retain the copyright and permission notices when redistributing. Thanks to the maintainers of the Rust and Python packaging tools used here. [Third-party notices](THIRD_PARTY_NOTICES.md).

---

[Documentation](https://lockvy.github.io/Sdistly/) · [Releases](https://github.com/lockvy/Sdistly/releases) · [Issues](https://github.com/lockvy/Sdistly/issues) · [Changelog](CHANGELOG.md)

[![Downloads](https://img.shields.io/github/downloads/lockvy/Sdistly/total)](https://github.com/lockvy/Sdistly/releases)
[![Stars](https://img.shields.io/github/stars/lockvy/Sdistly)](https://github.com/lockvy/Sdistly/stargazers)
[![Forks](https://img.shields.io/github/forks/lockvy/Sdistly)](https://github.com/lockvy/Sdistly/forks)
[![Last commit](https://img.shields.io/github/last-commit/lockvy/Sdistly)](https://github.com/lockvy/Sdistly/commits/main/)
