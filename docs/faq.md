# Frequently asked questions

### Is Python required?

Static and archive checks need a VCS client. A build needs the selected Python interpreter and appropriate packaging tools.

### Can I remove check-manifest?

Run both on the same trusted revision first. Compare the build-mode results and review the [migration guide](../MIGRATION.md). The default is an estimate. There is no Python zest.releaser hook.

### Why use another packaging checker?

Sdistly joins version control comparisons, offline archive inspection, ordered manifest analysis, opt-in repairs and CI reports. Portability testing for installed wheels remains a separate job.

### Does it change my files?

Ordinary static and archive checks read inputs. Explicit output creates a file. Fix, init, generate, -c and -u can write MANIFEST.in. A real build can write any files its backend chooses.

### How does a monorepo work?

Use `check --all`. Discovery skips common build, dependency and VCS directories. Projects use their own configuration. A parent package inventory can include child projects. Exclude those paths explicitly if needed.

### What leaves my computer?

The analyzer has no telemetry. Reports can contain filenames. HTML uses inline assets. Version control clients and Python builds operate under your local settings and may access networks.

### How should I compare speed?

Use the [paired benchmark](../BENCHMARKS.md). Both programs run two builds. Static analysis and archive inspection have different workloads.

### Where do I configure a backend?

Keep backend requirements in pyproject.toml. Use [configuration](configuration.md) for comparison rules. See [packaging backends](packaging-backends.md) for the six smoke-tested choices.
