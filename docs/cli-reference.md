# Command reference

`sdistly [check] [PATH] [OPTIONS]` searches upward from PATH or the current directory for setup.py, setup.cfg or pyproject.toml. A bare command name takes precedence over a directory name. Use `./fix` to disambiguate. `-h` and `--help` show usage. `-V` and `--version` print the version.

| Command | Effect |
|---|---|
| `check` | Compare sources. Read only by default. |
| `init`, `generate` | Create MANIFEST.in with suggested rules, possibly empty. Refuse existing files. |
| `fix` | Append rules, preserve existing bytes, then reanalyze. |
| `diff` | Show a unified diff without writing. |
| `config` | Print resolved project settings as a JSON array. |
| `doctor` | Query VCS and run the chosen interpreter with --version. |
| `explain [CODE]` | Print all diagnostics or those with the given prefix. |
| `completions SHELL` | Generate bash, elvish, fish, powershell or zsh completion code. |

The first seven commands accept a project path. Analysis and edit options apply to check, init, generate, fix and diff. Config and doctor inspect projects only.

| Option | Effect |
|---|---|
| `--static` | Default. Estimate selection without Python. |
| `--build` | Run two real builds. **Only use on trusted projects.** |
| `--archive FILE`, `--sdist FILE` | Compare a local .tar.gz, .tgz, .tar or .zip relative to the current directory. |
| `-p PROGRAM`, `--python PROGRAM` | Select a Python executable for build or doctor. |
| `--no-build-isolation` | Pass --no-isolation to the PEP 517 frontend. |
| `-c`, `--create` | Create if absent. Keep the initial failing status. |
| `-u`, `--update` | Append or create. Keep the initial failing status. |
| `--dry-run` | Preview only. Text shows a diff. JSON and HTML include the diff. |
| `--backup` | Save the original as MANIFEST.in.bak, refusing an existing backup. |
| `--all` | Discover nested projects. Incompatible with editing, diff and single archive input. |
| `--threads N` | Limit concurrent projects to 1–256 workers. |
| `--ignore GLOBS` | Append comma-separated global exclusions. |
| `--ignore-bad-ideas GLOBS` | Separately suppress generated-file errors. |
| `--strict` | Fail on warnings. Informational findings stay advisory. |
| `--format FORMAT` | text, json, markdown, sarif or html. |
| `-o FILE`, `--output FILE` | Write a new report file. Existing paths are refused. |
| `-q`, `--quiet` | Suppress text summaries and suggestions. |
| `-v`, `--verbose` | Include timing, config source and informational text findings. |

Select one analysis mode. Existing archives support previews only. The CLI uses stdout for reports and stderr for progress, write notifications and operational errors. Exit 0 means no blocking findings, 1 means findings and 2 means usage, project, I/O, manifest syntax or build failure. One operational failure stops a multi-project report. JSON reports include a projects array, diff and before_findings. Timing fields vary.

## Environment

Set `NO_COLOR` to disable terminal color. PATH resolves external programs. Standard Git and build variables are inherited. The clean build receives SETUPTOOLS_SCM_PRETEND_VERSION from the first archive prefix. Sdistly has no project-defined command environment variables.

```sh
sdistly check --all --threads 4 --format json
sdistly check --format html --output report.html
sdistly completions bash > sdistly.bash
sdistly explain S001
```
