# Troubleshooting

| Symptom | Check |
|---|---|
| No version control data | Run from inside the checkout. Install the corresponding VCS client. An extracted tarball alone has no tracked baseline. |
| Empty project inventory | Stage source files and use `sdistly doctor`. Git submodules should be initialized. |
| Wrong package selected | Pass its root explicitly. Discovery also recognizes configuration-only pyproject.toml and setup.cfg files. |
| No module named build | Install build with the same interpreter supplied to -p. |
| Clean build fails | Look for untracked readme files, missing version information and imports outside the package. |
| Static check passes but archive fails | Compare backend defaults, generated files and stale egg-info data. A real build takes precedence. |
| New MANIFEST.in reported as unexpected | Review it, then add it to version control. |
| Configuration ignored | Run `sdistly config`. Higher-priority sections replace lower ones. |
| Cannot save a report or backup | Choose a fresh path. Existing files are protected. |
| Archive rejected | Supply a supported sdist with one common directory and relative member names. |
| Cargo command missing after installation | Add Cargo's bin directory to PATH and start a new shell. |

For an issue, include the program version, platform, backend version, command, expected result and a minimal synthetic reproduction. Redact private names from reports.
