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
