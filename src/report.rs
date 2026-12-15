use anyhow::Result;
use sdistly::{Report, config::Format};
use serde_json::json;
use std::fmt::Write;
pub struct Style {
    pub color: bool,
    pub quiet: bool,
    pub verbose: bool,
    pub stats: bool,
}
fn size(n: u64) -> String {
    if n >= 1048576 {
        format!("{:.2} MiB", n as f64 / 1048576.)
    } else if n >= 1024 {
        format!("{:.1} KiB", n as f64 / 1024.)
    } else {
        format!("{n} B")
    }
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "&#124;")
        .replace(['\n', '\r'], " ")
}
fn uri(path: &str) -> String {
    path.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"/-._".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
pub fn render(
    reports: &[Report],
    fmt: Format,
    diff: &str,
    before: Option<usize>,
    style: Style,
) -> Result<String> {
    let data = || json!({"projects":reports,"diff":diff,"before_findings":before});
    match fmt {
        Format::Json => return Ok(serde_json::to_string_pretty(&data())? + "\n"),
        Format::Html => {
            return Ok(include_str!("report.html")
                .replace("%%DATA%%", &data().to_string().replace('<', "\\u003c")));
        }
        Format::Sarif => {
            let runs=reports.iter().map(|p|{
 let results=p.findings.iter().map(|f|json!({"ruleId":f.code,"level":if f.severity=="info"{"note"}else{f.severity},"message":{"text":format!("{}: {} ({})",p.project,f.message,f.path)},"locations":[{"physicalLocation":{"artifactLocation":{"uri":uri(f.path.split(':').next().unwrap_or_default())}}}]})).collect::<Vec<_>>();
 json!({"tool":{"driver":{"name":"Sdistly","version":env!("CARGO_PKG_VERSION")}},"results":results})
 }).collect::<Vec<_>>();
            return Ok(
                serde_json::to_string_pretty(&json!({"version":"2.1.0","runs":runs}))? + "\n",
            );
        }
        _ => (),
    }
    let mut out = String::new();
    let md = fmt == Format::Markdown;
    for p in reports {
        if md {
            writeln!(
                out,
                "## {} · {}\n\n{} / {} · {} tracked · {} selected\n\n| Code | Severity | File | Finding |\n|---|---|---|---|",
                escape(&p.project),
                p.mode,
                escape(&p.backend),
                p.vcs,
                p.tracked,
                p.included
            )?;
        } else if !style.quiet {
            let (green, end) = if style.color {
                ("\x1b[1;32m", "\x1b[0m")
            } else {
                ("", "")
            };
            writeln!(
                out,
                "{green}Sdistly{end}  {}  ·  {}  ·  {}  ·  {}",
                p.project, p.backend, p.vcs, p.mode
            )?;
            if style.stats {
                writeln!(
                    out,
                    "{} tracked  ·  {} selected  ·  {}  ·  {:.1} ms",
                    p.tracked,
                    p.included,
                    size(p.sizes.values().copied().fold(0, u64::saturating_add)),
                    p.elapsed_ms
                )?;
            }
            if p.mode == "static" {
                writeln!(
                    out,
                    "Estimate only. Verify with --archive or a trusted --build."
                )?
            }
            if style.verbose {
                writeln!(
                    out,
                    "Configuration: {}\nTimings (ms): {:?}",
                    p.config, p.stages_ms
                )?
            }
            if p.findings.is_empty() {
                writeln!(out, "No discrepancies found.")?
            }
        }
        for f in &p.findings {
            if md {
                writeln!(
                    out,
                    "| {} | {} | {} | {} |",
                    f.code,
                    f.severity,
                    escape(&f.path),
                    escape(&f.message)
                )?
            } else if f.severity != "info" || style.verbose {
                writeln!(out, "{}  {}  {}  {}", f.code, f.severity, f.path, f.message)?
            }
        }
        if !p.suggestions.is_empty() && !style.quiet {
            writeln!(out, "\nSuggested MANIFEST.in rules")?;
            for s in &p.suggestions {
                writeln!(out, "    {}", if md { escape(s) } else { s.clone() })?
            }
            writeln!(out, "Preview with sdistly fix --dry-run")?;
        }
    }
    if reports.len() > 1 && !style.quiet {
        writeln!(
            out,
            "\n{} projects · {} findings",
            reports.len(),
            reports.iter().map(|p| p.findings.len()).sum::<usize>()
        )?
    }
    Ok(out)
}
