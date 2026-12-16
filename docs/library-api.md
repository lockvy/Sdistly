# Rust library

The library and executable are two targets in one Cargo package. Add the local checkout as a dependency using `sdistly = { path = "../Sdistly" }` and `anyhow = "1"` in your dependencies table.

```rust
use sdistly::{Mode, check};
use std::path::Path;
fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let report = check(Path::new(&path), &Mode::Static)?;
    for finding in report.findings {
        println!("{} {}", finding.code, finding.path);
    }
    Ok(())
}
```

Run the [compiled example](../examples/inspect.rs) with `cargo run --example inspect -- ./your-project`. Use `vcs::roots` to find package roots first. For an archive, pass `Mode::Archive(path.into())`. For trusted builds, use `Mode::Build { python: "python3".into(), isolate: true }`.

Use `config::load`, adjust `project.config` and pass the project to `analyze` for custom policy. An Ok report can still contain errors. Evaluate `report.failed(strict)` to implement a gate. To inspect just the member inventory call `archive::inspect`. To query directives use `manifest::Manifest::parse` followed by `decision`. Editing is separate from analysis and must be requested explicitly. The alpha data model can change.
