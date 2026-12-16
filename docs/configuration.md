# Configuration

The first matching section wins as a whole. Each discovered package resolves its own settings.

1. `sdistly.toml` at the package root, with unprefixed keys
2. `[tool.sdistly]` in pyproject.toml
3. `[tool.manifestly]`, an alias for the proposed name
4. `[tool.check-manifest]` in pyproject.toml
5. `[check-manifest]` in setup.cfg, then tox.ini
6. Built-in defaults

CLI ignore lists append. Explicit format and threads override settings. Strict mode can be enabled from either source. For a combined report, use one format and set the worker cap on the CLI or in the first project in path order. That project also selects text statistics.

```toml
[tool.sdistly]
strict = true
threads = 4
format = "text"
backend = "auto"
ignore = ["docs/build/**", "*.tmp", ".idea/**"]
ignore-default-rules = false
ignore-bad-ideas = ["translations/*.mo"]
require = ["tests/fixtures/*.csv"]

[tool.sdistly.reports]
show_statistics = true
show_suggestions = true
```

| Key | Default and behavior |
|---|---|
| strict | false |
| threads | Available parallelism, capped at 256 |
| format | text. Also json, markdown, html, sarif |
| backend | auto reads build-system.build-backend, falling back to setuptools. Overrides classification only. The frontend still uses the real project. |
| ignore | Empty list of additional global globs |
| ignore-default-rules | false. True removes built-in comparison filters. |
| ignore-bad-ideas | Empty list, independent of ignore |
| require | Empty list. Rooted globs must match tracked files. Detects explicit static exclusions and missing archive members. |
| reports.show_statistics | true, affects text summary |
| reports.show_suggestions | true, controls displayed rules without disabling fixes |

Use forward slashes. A global glob may start at any directory boundary. `*` stays within one path segment. `**` spans directories. Defaults ignore PKG-INFO, *.egg-info/*, setup.cfg, .hgtags, .hgsigs, .hgignore, .gitignore, .bzrignore, .gitattributes, the root .github tree, .circleci/config.yml, .gitpod.yml, .travis.yml, Jenkinsfile and *.mo. uv_build also ignores an untracked pyproject.toml.orig. Generated-file findings are evaluated independently.

Legacy INI files accept ignore, ignore-default-rules and ignore-bad-ideas. Put each glob on a separate indented line. True values include yes, true, on and 1. Use `sdistly config` to inspect the winning section. Invalid TOML, types, unknown tool keys and out-of-range thread counts are errors. Check compiles the actual globs.
