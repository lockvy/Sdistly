<div class="eyebrow">Python packaging &nbsp; / &nbsp; Rust CLI</div>

# Know what ships.

Sdistly compares files in version control with a Python source distribution. Spot an omitted template, preview the exact change to MANIFEST.in, then check what your backend really ships.

<a class="cta" href="quick-start.md">Check your first package →</a> &nbsp; [Install Sdistly](installation.md)

```sh
sdistly check
sdistly fix --dry-run
sdistly fix
```

## Pick your evidence

| You have | Run | What it tells you |
|---|---|---|
| A source checkout | `sdistly check` | Which tracked files look missing under static rules |
| A finished archive | `sdistly check --archive dist/sample-1.tar.gz` | Which actual member paths differ from version control |
| A trusted package | `sdistly check --build` | Whether the checkout and a clean rebuild agree with the tracked files |

A real build executes project code. For an unknown project, start with the static check or an existing archive.

## Follow a finding

[Open the sample HTML report](../examples/reports/garden.html) and search for colors.json. The S001 finding identifies a tracked resource missing from the estimate. The proposed line includes just that file.

See [diagnostics](diagnostics.md), [comparison data](../BENCHMARKS.md) and the [Rust library](library-api.md). Press / to search the documentation.
