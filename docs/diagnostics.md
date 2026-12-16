# Diagnostic reference

Errors fail checks. Warnings fail with --strict. Informational findings are advisory. Run **sdistly explain CODE** to read the matching entry. Only S001 can generate an automatic include, and only for safe paths on setuptools. All other changes require review.

| Code | Severity | Meaning and next action |
|---|---|---|
| S001 | error | Tracked file missing. Check backend selection or add the suggested include rule. |
| S002 | error | Untracked archive member. Stage the source or remove generated files from the package. |
| S003 | error | Generated file tracked. Remove it from version control or explicitly ignore the exception. |
| S004 | error | Missing file or unsafe link. Restore the tracked file or repair the link. |
| S005 | error | Duplicate member name. Rebuild with unique archive paths. |
| S006 | error | Required input missing. Restore metadata or a required fixture and check exclusions. |
| M101 | warning | No tracked matches. Check the glob, spelling and working directory. |
| M102 | warning | Repeated rule. Check intervening directives before removing it. |
| M103 | info | Rule leaves the estimate unchanged. Verify backend defaults before pruning. |
| Q001 | warning | Cache or build artifact. Remove it from the package. |
| Q002 | warning | File exceeds 10 MiB. Verify it belongs in the source release. |
| Q003 | info | No README found. Check your project documentation. |
| Q004 | info | No license file found. Check applicable distribution terms. |
| Q005 | info | Link present. Verify backend link handling. |
| Q006 | info | Configuration excluded. Confirm this was intentional. |
| Q007 | warning | Backend selection uncertain. Verify with a trusted build or existing archive. |
