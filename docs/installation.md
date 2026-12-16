# Installation

Use a version control client on PATH. Static checks and archive inspection run without Python. The default build interpreter is `python` on Windows and `python3` elsewhere.

## Build from source

Install [Rust stable](https://rustup.rs/) with its platform linker. On Windows use the MSVC toolchain and Visual Studio C++ Build Tools. On Linux install the system C build tools. On macOS install the Command Line Tools. From PowerShell, bash or zsh run

```sh
git clone https://github.com/lockvy/Sdistly.git
cd Sdistly
cargo install --locked --path .
sdistly --version
```

Ensure `$HOME/.cargo/bin` or `%USERPROFILE%\.cargo\bin` is on PATH. For a local build without installation, use `cargo build --locked --release` and run `target/release/sdistly` or `target\release\sdistly.exe`.

## Release assets

On the [release page](https://github.com/lockvy/Sdistly/releases) select the desired version and download the file matching your architecture together with SHA256SUMS. Only use assets actually listed there. Compare the hash with the matching line before running. The binaries are unsigned.

- Windows x64 uses `sdistly-x86_64-pc-windows-msvc.exe`. For ARM64 use the `aarch64` prefix in place of `x86_64`. Check with `Get-FileHash .\sdistly-x86_64-pc-windows-msvc.exe -Algorithm SHA256`. Rename the verified file to `sdistly.exe` and place it in a directory on PATH.
- Linux uses `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`. Run `sha256sum sdistly-x86_64-unknown-linux-gnu` then `install -m 755 sdistly-x86_64-unknown-linux-gnu ~/.local/bin/sdistly` after creating the directory.
- macOS uses `x86_64-apple-darwin` or `aarch64-apple-darwin`. Mac binaries have individual .sha256 sidecars. Download the matching pair, run `shasum -a 256 -c sdistly-x86_64-apple-darwin.sha256` with the appropriate architecture, then use the same install command with the correct filename. Build locally if platform signing policies prevent execution.

No registry or package manager release is required. Remove a Cargo installation with `cargo uninstall sdistly`.

## Optional build support

Install the Python frontend in a virtual environment with `python -m pip install build`. Select it via `sdistly check --build -p python`. For offline use, preinstall the exact backend requirements and pass `--no-build-isolation`. Legacy setup.py execution needs setuptools in that interpreter.
