# Continuous integration

## GitHub Actions

Use a static check on pull requests to avoid executing the package backend. Add a trusted build only where project code is allowed to run.

```yaml
name: Check sdist
on: [push, pull_request]
permissions:
  contents: read
jobs:
  manifest:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          persist-credentials: false
      - run: cargo install --locked --git https://github.com/lockvy/Sdistly --tag v0.1.0-alpha.1 sdistly
      - run: sdistly check --format sarif --output sdist.sarif
      - if: always()
        uses: actions/upload-artifact@v7
        with:
          name: sdist-report
          path: sdist.sarif
```

The command exits nonzero on findings even when a report was saved. The artifact step retains those findings for review. For GitHub code scanning, paths must be relative to the repository. Run at the package root and account for monorepo prefixes before uploading.

## GitLab CI

```yaml
manifest:
  image: rust:latest
  script:
    - cargo install --locked --git https://github.com/lockvy/Sdistly --tag v0.1.0-alpha.1 sdistly
    - sdistly check --all --format json --output sdist.json
  artifacts:
    when: always
    paths: [sdist.json]
```

## Other runners

Check out the full project including submodules and install a pinned binary. For an existing release artifact use `sdistly check --archive "$SDIST" --format markdown --output result.md` and preserve the process exit code. Give each job a new output path.
