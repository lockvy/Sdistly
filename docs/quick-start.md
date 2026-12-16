# Find a missing resource

Start in a fresh directory with Git, Sdistly and Python available. The setup command only writes a tiny example. Python is optional if you create the files by hand.

```sh
git init
python -c "from pathlib import Path as P; P('setup.py').write_text('from setuptools import setup\nsetup(name=\x27sample\x27, version=\x271\x27, packages=[])\n'); P('colors.json').write_text('{}')"
git add setup.py colors.json
sdistly check
```

The first check exits 1 with S001 for `colors.json`. Review the one-line addition before writing.

```sh
sdistly fix --dry-run
sdistly fix
git add MANIFEST.in
sdistly check
```

The new line reads `include colors.json`. Staging is important because the real distribution includes MANIFEST.in itself. For this trusted example, install setuptools and run `sdistly check --build -p python`. For an existing archive use `sdistly check --archive dist/sample-1.tar.gz` with the actual path.

The [recorded session](../assets/screenshots/terminal.txt) uses a package in src/garden. Its missing resource produces the same diagnostic. Sdistly compares paths, so two files with identical names and different contents count as a match.
