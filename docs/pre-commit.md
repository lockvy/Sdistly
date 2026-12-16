# Pre-commit

For an installed binary, add this local hook to .pre-commit-config.yaml.

```yaml
repos:
  - repo: local
    hooks:
      - id: sdistly
        name: Check source files
        language: system
        entry: sdistly check --static
        pass_filenames: false
        always_run: true
```

To build the pinned Rust hook in pre-commit's environment, use this instead.

```yaml
repos:
  - repo: https://github.com/lockvy/Sdistly
    rev: v0.1.0-alpha.1
    hooks:
      - id: sdistly
        args: [--strict]
```

Run `pre-commit run sdistly --all-files`. The hook checks the package as a whole and passes no filenames. Install the appropriate VCS on PATH. Run backend builds as a separate trusted job.
