"""Collect license files for the locked crates, grouping identical texts."""
import json
from pathlib import Path
import subprocess

metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1"]))
items = {}
lines = ["# Third-party notices", "",
         "Sdistly adapts behavior and default rules from [check-manifest](https://github.com/mgedmin/check-manifest/tree/be051fb2d161f8c5a17e271d1f80c009f94fa802). Copyright (c) 2013 Marius Gedminas and contributors. Its MIT notice is reproduced in [LICENSE](LICENSE).", "",
         "## Locked dependencies", "",
         "These are the Cargo metadata declarations, including target-specific and build-only dependencies. Python and version control programs run separately. Their implementations are not bundled.", "",
         "| Crate | Declared license |", "|---|---|"]
for pkg in sorted(metadata["packages"], key=lambda p:p["name"]):
    name, ver = pkg["name"], pkg["version"]
    if not pkg["source"]:
        continue
    key = f"{name} {ver}"
    lines.append(f"| [{key}](https://crates.io/crates/{name}/{ver}) | {pkg['license']} |")
    folder = Path(pkg["manifest_path"]).parent
    files = sorted(p for p in folder.iterdir() if p.is_file()
                   and p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "COPYRIGHT", "LICENCE")))
    if not files:
        if name == "r-efi":
            # UEFI-only dependency, absent from all supported builds.
            continue
        raise RuntimeError(name)
    for f in files:
        text = "\n".join(s.rstrip() for s in f.read_text(encoding="utf8").strip().splitlines())
        items.setdefault(text, []).append(key + " / " + f.name)

for text, keys in items.items():
    lines.extend(["", "### " + ", ".join(keys), "", "~~~~text", text, "~~~~"])
Path("THIRD_PARTY_NOTICES.md").write_text("\n".join(lines)+"\n", encoding="utf8")
