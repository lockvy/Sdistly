//! Sdistly command-line interface.
mod report;
use anyhow::{Context, Result, bail, ensure};
use clap::{Args, CommandFactory, Parser, Subcommand};
use rayon::prelude::*;
use sdistly::{
    Mode, Report,
    config::{self, Format},
    manifest, vcs,
};
use similar::TextDiff;
use std::{
    ffi::OsString,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    version,
    about = "Check Python source distributions against version control",
    after_help = "Without a command, runs check. Static estimates never invoke Python.\nUse --build only on trusted projects. Backends can run arbitrary code."
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Estimate contents or compare a real sdist
    Check(Options),
    /// Create a new MANIFEST.in, including any safe suggestions
    Init(Options),
    /// Generate a new MANIFEST.in without overwriting one
    Generate(Options),
    /// Append safe rules and recheck
    Fix(Options),
    /// Show the proposed unified diff without editing
    Diff(Options),
    /// Describe diagnostic identifiers
    Explain { code: Option<String> },
    /// Print project, VCS and interpreter availability
    Doctor(Options),
    /// Print effective configuration and metadata as JSON
    Config(Options),
    /// Generate a shell completion script
    Completions { shell: clap_complete::Shell },
}
#[derive(Args)]
struct Options {
    /// Python project directory
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Estimate setuptools defaults without running Python
    #[arg(long="static",conflicts_with_all=["build","archive"])]
    static_mode: bool,
    /// Execute the backend twice, for trusted projects only
    #[arg(long, conflicts_with = "archive")]
    build: bool,
    /// Inspect an existing source archive without extraction
    #[arg(long, alias = "sdist")]
    archive: Option<PathBuf>,
    /// Build interpreter
    #[arg(short='p',long,default_value=if cfg!(windows){"python"}else{"python3"})]
    python: PathBuf,
    /// Use packages installed in the build interpreter
    #[arg(long)]
    no_build_isolation: bool,
    /// Create a missing MANIFEST.in
    #[arg(short = 'c', long)]
    create: bool,
    /// Append missing rules to MANIFEST.in
    #[arg(short = 'u', long)]
    update: bool,
    /// Preview proposed changes only
    #[arg(long)]
    dry_run: bool,
    /// Preserve the original as MANIFEST.in.bak
    #[arg(long)]
    backup: bool,
    /// Analyze all nested packages in parallel
    #[arg(long)]
    all: bool,
    /// Maximum number of project workers
    #[arg(long)]
    threads: Option<usize>,
    /// Additional comma-separated global exclusion globs
    #[arg(long, value_delimiter = ',')]
    ignore: Vec<String>,
    /// Suppress generated-file findings matching these patterns
    #[arg(long, value_delimiter = ',')]
    ignore_bad_ideas: Vec<String>,
    /// Fail on warnings as well as errors
    #[arg(long)]
    strict: bool,
    /// text, json, markdown, html, sarif
    #[arg(long)]
    format: Option<Format>,
    /// Save the report to a new file
    #[arg(long, short)]
    output: Option<PathBuf>,
    /// Only print failures in text mode
    #[arg(short, long)]
    quiet: bool,
    /// Show phase timing and configuration
    #[arg(short, long)]
    verbose: bool,
}
fn parse() -> Cli {
    let mut args: Vec<OsString> = std::env::args_os().collect();
    if !matches!(
        args.get(1).and_then(|s| s.to_str()),
        Some(
            "check"
                | "init"
                | "generate"
                | "fix"
                | "diff"
                | "explain"
                | "doctor"
                | "config"
                | "completions"
                | "help"
                | "-h"
                | "--help"
                | "-V"
                | "--version"
        )
    ) {
        args.insert(1, "check".into());
    }
    Cli::parse_from(args)
}

fn run() -> Result<bool> {
    let action = parse().command;
    let (create, update, preview) = (
        matches!(action, Action::Generate(_) | Action::Init(_)),
        matches!(action, Action::Fix(_)),
        matches!(action, Action::Diff(_)),
    );
    let doctor = matches!(action, Action::Doctor(_));
    let config_only = matches!(action, Action::Config(_));
    let opts = match action {
        Action::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), "sdistly", &mut io::stdout());
            return Ok(false);
        }
        Action::Explain { code } => {
            let mut found = false;
            for line in include_str!("diagnostics.tsv").lines() {
                if code
                    .as_ref()
                    .is_none_or(|s| line.starts_with(&s.to_uppercase()))
                {
                    println!("{}", line.replace('\t', "  "));
                    found = true
                }
            }
            ensure!(
                found,
                "unknown diagnostic, run sdistly explain for the list"
            );
            return Ok(false);
        }
        Action::Check(o)
        | Action::Init(o)
        | Action::Generate(o)
        | Action::Fix(o)
        | Action::Diff(o)
        | Action::Config(o)
        | Action::Doctor(o) => o,
    };
    let edit = update || create || opts.create || opts.update;
    let dry = preview || opts.dry_run;
    ensure!(
        !opts.all || (!edit && opts.archive.is_none() && !preview),
        "select one project for edits, diffs or archive comparisons"
    );
    ensure!(
        !edit || opts.archive.is_none() || dry,
        "an existing archive cannot be revalidated after editing, use --build or --dry-run"
    );
    let roots = vcs::roots(&opts.path, opts.all)?;
    let mut jobs = Vec::new();
    for root in roots {
        let mut p = config::load(&root).with_context(|| format!("project {}", root.display()))?;
        p.config.strict |= opts.strict;
        p.config.ignore.extend(opts.ignore.clone());
        p.config
            .ignore_bad_ideas
            .extend(opts.ignore_bad_ideas.clone());
        if let Some(f) = opts.format {
            p.config.format = f
        }
        if let Some(n) = opts.threads {
            p.config.threads = Some(n)
        }
        jobs.push((root, p));
    }
    let threads = jobs[0].1.config.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(1)
            .min(256)
    });
    ensure!((1..=256).contains(&threads), "threads must be 1..256");
    if config_only {
        println!(
            "{}",
            serde_json::to_string_pretty(&jobs.iter().map(|(_, p)| p).collect::<Vec<_>>())?
        );
        return Ok(false);
    }
    if doctor {
        for (root, p) in jobs {
            let (v, files) = vcs::tracked(&root)?;
            println!(
                "{} · {} · {v} · {} tracked · {}",
                p.name,
                p.backend,
                files.len(),
                p.source
            );
        }
        let version = std::process::Command::new(&opts.python)
            .arg("--version")
            .output();
        println!(
            "Build interpreter: {}",
            version
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|| "unavailable (optional)".into())
        );
        return Ok(false);
    }
    let mode = if opts.build {
        Mode::Build {
            python: opts.python.clone(),
            isolate: !opts.no_build_isolation,
        }
    } else if let Some(a) = &opts.archive {
        Mode::Archive(a.clone())
    } else {
        Mode::Static
    };
    let format = jobs[0].1.config.format;
    ensure!(
        jobs.iter().all(|(_, p)| p.config.format == format),
        "mixed report formats, select one with --format"
    );
    if !opts.quiet && io::stderr().is_terminal() && (opts.all || opts.build) {
        eprintln!(
            "Analyzing {} package(s) · {} …",
            jobs.len(),
            if opts.build {
                "building checkout + clean copy"
            } else {
                "reading version control"
            }
        );
    }
    let task = |(root, p): &(PathBuf, config::Project)| -> Result<Report> {
        sdistly::analyze(root, p, &mode).with_context(|| format!("checking {}", p.name))
    };
    let mut results = if jobs.len() == 1 {
        vec![task(&jobs[0])?]
    } else {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads.min(jobs.len()))
            .build()?
            .install(|| jobs.par_iter().map(task).collect::<Result<Vec<_>>>())?
    };
    let mut diff = String::new();
    let mut before = None;
    let original_failure = results[0].failed(jobs[0].1.config.strict);
    if dry || edit {
        let (root, p) = &jobs[0];
        let r = &results[0];
        if edit && !dry {
            ensure!(
                p.backend == "setuptools" || p.backend.starts_with("setuptools."),
                "{} may ignore MANIFEST.in, configure the backend directly",
                p.backend
            )
        }
        let new = manifest::append(&r.manifest, &r.suggestions);
        diff = TextDiff::from_lines(&r.manifest, &new)
            .unified_diff()
            .header("a/MANIFEST.in", "b/MANIFEST.in")
            .to_string();
        let exists = root.join("MANIFEST.in").try_exists()?;
        if edit && !dry && (!exists || !diff.is_empty() || create) {
            let only = create || opts.create && !opts.update && !update;
            if only && exists && create {
                bail!("MANIFEST.in already exists, use fix")
            }
            if !only || !exists {
                manifest::apply(root, &r.manifest, &new, opts.backup, only)?;
                before = Some(r.findings.len());
                results[0] =
                    task(&jobs[0]).context("MANIFEST.in written but revalidation failed")?;
                if !opts.quiet {
                    eprintln!(
                        "Wrote MANIFEST.in and rechecked. Review and stage it with version control."
                    )
                }
            }
        }
    }
    let failed = results
        .iter()
        .zip(&jobs)
        .any(|(r, (_, p))| r.failed(p.config.strict))
        || ((opts.update || opts.create) && original_failure);
    let stdout = io::stdout();
    let color =
        stdout.is_terminal() && std::env::var_os("NO_COLOR").is_none() && opts.output.is_none();
    for (r, (_, p)) in results.iter_mut().zip(&jobs) {
        if !p.config.reports.show_suggestions {
            r.suggestions.clear()
        }
    }
    let output = if dry && format == Format::Text {
        diff
    } else {
        report::render(
            &results,
            format,
            &diff,
            before,
            report::Style {
                color,
                verbose: opts.verbose,
                quiet: opts.quiet,
                stats: jobs[0].1.config.reports.show_statistics,
            },
        )?
    };
    if let Some(path) = opts.output {
        let mut f = std::fs::File::create_new(&path).with_context(|| {
            format!("choose a new report path, cannot create {}", path.display())
        })?;
        f.write_all(output.as_bytes())?;
    } else {
        stdout.lock().write_all(output.as_bytes())?
    }
    Ok(failed)
}
fn main() -> ExitCode {
    match run() {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => 1.into(),
        Err(e) => {
            eprintln!("error: {e:#}");
            2.into()
        }
    }
}
