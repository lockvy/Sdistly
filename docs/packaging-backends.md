# Python packaging backends

## Three levels of evidence

1. Static mode reads tracked paths and packaging metadata. It estimates common setuptools defaults, src packages, top-level modules, README and license names, tests, typed markers and selected package-data patterns. It never starts Python. An estimate may miss dynamic modules, plugins, custom layouts, untracked inclusions and generated files.
2. Archive mode reads the central directory or streams tar headers and member data. One common top-level directory is required. No entries are extracted. Names, sizes, duplicate entries and link flags are inspected. ZIP payload CRCs and package contents are outside this check.
3. Build mode invokes the selected interpreter with `-m build --sdist` for modern projects. The frontend handles PEP 517 hooks and PEP 518 build dependencies. PEP 621 supplies name and metadata file references. A setup.py without an explicit backend uses `setup.py sdist`. The first build runs in the checkout. The second uses a temporary copy of tracked files plus available packaging inputs.

**Building can execute arbitrary project code**, download requirements and write metadata such as .egg-info into the checkout. Isolation separates Python dependencies. It provides no operating system sandbox. Use static or archive mode for inspection. Only run builds for trusted inputs. Build output and the clean tree use temporary directories. Internal file links are copied by value. External links and directory links cannot be copied into the clean build.

| Backend tested | Module | Selection advice |
|---|---|---|
| setuptools | setuptools.build_meta | Review MANIFEST.in and package-data |
| Hatchling | hatchling.build | Check the sdist target |
| Poetry | poetry.core.masonry.api | Review packages and include/exclude settings |
| Flit | flit_core.buildapi | Inspect tool.flit.sdist |
| PDM | pdm.backend | Review tool.pdm.build |
| uv | uv_build | Check source inclusion settings and generated metadata |

Each smoke test builds a minimal src/sample package twice. The suite does not certify every backend feature. Static advice for other backends is advisory. The real build and an archive are the preferred evidence for custom backends. A backend requiring parent files or live VCS data may fail in the clean copy.
