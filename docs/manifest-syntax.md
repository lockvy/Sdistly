# MANIFEST.in guide

Setuptools uses this file to adjust its source distribution list. A wheel has separate package-data rules. If a template is missing from an installed wheel, verify the wheel too.

```text
# Select a root file and all documentation
include CHANGELOG.md
graft docs
prune docs/_build
recursive-include src/app/templates *.html *.txt
recursive-exclude src/app/templates draft*
global-include py.typed
global-exclude *.pyc
exclude docs/private.txt
```

| Pair | Matching scope |
|---|---|
| include / exclude | One or more root-relative globs |
| recursive-include / recursive-exclude | Directory followed by one or more descendant patterns |
| global-include / global-exclude | Patterns at any directory depth |
| graft / prune | A single directory tree |

Commands run in order. Later rules can restore an excluded path. The final exclusion suppresses ordinary setuptools differences for that file. Explicit requirements still apply. Lines can continue with a trailing backslash. Blank lines and text after # are ignored. Use / between segments. Avoid leading or trailing slashes.

**Editing policy.** A generated rule names one specific tracked path. This avoids pulling future files into a broad recursive glob. Paths with whitespace or glob syntax need manual review. So do symbolic links, generated files and sensitive-looking names. A duplicate may be deliberate after an exclusion, so it is never removed automatically. Review repeated, ineffective and redundant rules with `sdistly check -v`.

For non-setuptools projects, use the backend's file selection settings. Static analysis cannot evaluate dynamic setup code. Consult [setuptools file selection](https://setuptools.pypa.io/en/latest/userguide/miscellaneous.html) before relying on implicit inclusions.
