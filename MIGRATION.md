# Migrating from check-manifest

Run both tools first on a trusted checkout with the same interpreter and isolation policy. Keep the existing configuration until you understand any differences.

| Existing command | Sdistly |
|---|---|
| `check-manifest` | `sdistly check --build` |
| `check-manifest -v path` | `sdistly check path --build -v` |
| `check-manifest --no-build-isolation -p python` | `sdistly check --build --no-build-isolation -p python` |
| `check-manifest -c` | `sdistly check --build -c` |
| `check-manifest -u` | `sdistly check --build -u` |
| `check-manifest --ignore '*.cfg'` | `sdistly check --build --ignore '*.cfg'` |

Use `sdistly fix --dry-run` before making changes. The fix command returns the rechecked status. Legacy -c and -u preserve the original failure for compatibility. Stage a created MANIFEST.in before checking a real distribution. A subsequent build can report the new file as untracked.

```ini
[check-manifest]
ignore =
    docs/_build/**
    tools/local.py
ignore-bad-ideas =
    translations/*.mo
```

The equivalent dedicated configuration is

```toml
[tool.sdistly]
ignore = ["docs/_build/**", "tools/local.py"]
ignore-bad-ideas = ["translations/*.mo"]
```

For pre-commit replace the existing hook with [the static hook](docs/pre-commit.md). In release CI run [an explicit build or archive comparison](docs/github-actions.md). Static mode needs no Python, while real builds require a compatible frontend and backend. Review the [compatibility ledger](COMPATIBILITY.md) for intentional changes, including ordered rules, exact suggestions and stricter syntax.
