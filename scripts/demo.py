"""Install the local checkout and record actual terminal output in an SVG."""
import html
import json
import os
import subprocess
import tempfile
from pathlib import Path
from resvg_py import svg_to_bytes

repo = Path.cwd()
out = repo / "assets/screenshots"
out.mkdir(exist_ok=True)
examples = repo / "examples/reports"
examples.mkdir(exist_ok=True)
log = []
prefix = repo / ".local/demo"
env = dict(os.environ, CARGO_TARGET_DIR=str(repo / "target"), PATH=str(prefix / "bin")+os.pathsep+os.environ["PATH"])
root = repo


def capture(args, status=0, show=True):
    p = subprocess.run([str(prefix / "bin" / "sdistly"), *args[1:]] if args[0]=="sdistly" else args, env=env, cwd=root, capture_output=True, encoding="utf-8")
    assert p.returncode == status, (args, p.stdout, p.stderr)
    if show:
        log.append("$ " + " ".join(args))
        log.extend((p.stdout+p.stderr).strip().splitlines())
    return p.stdout


capture(["cargo","install","--locked","--path",".","--root",".local/demo","--quiet"])
capture(["sdistly","--version"])
with tempfile.TemporaryDirectory() as d:
    root = Path(d)
    (root/"src/garden").mkdir(parents=True)
    (root/"src/garden/__init__.py").write_text('"""Garden."""\n')
    (root/"src/garden/colors.json").write_text('{"mint":"#34d399"}\n')
    (root/"pyproject.toml").write_text('[project]\nname="garden"\nversion="1.0"\n')
    (root/"README.md").write_text("# Garden\n")
    (root/"LICENSE").write_text("Demo fixture\n")
    capture(["git","init","-q"],show=False)
    capture(["git","config","core.autocrlf","false"],show=False)
    capture(["git","add","."],show=False)
    capture(["sdistly","check"],1)
    for fmt, ext in [("html","html"),("markdown","md"),("json","json"),("sarif","sarif")]:
        data=capture(["sdistly","check","--format",fmt],1,False)
        if fmt in ("json","sarif"):
            json.loads(data)
        (examples/f"garden.{ext}").write_text(data,encoding="utf8")
    capture(["sdistly","fix","--dry-run"],1)
    capture(["sdistly","fix"])
    capture(["git","add","MANIFEST.in"])
    capture(["sdistly","check"])
(out/"terminal.txt").write_text("\n".join(log)+"\n",encoding="utf8")
h = 100 + len(log)*27
svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="1130" height="{h}" viewBox="0 0 1130 {h}">',
       '<title>Install, check and fix a missing package resource</title>',
       '<rect width="100%" height="100%" fill="#0d1117" rx="18"/>',
       '<path d="M0 54H1130" stroke="#303841"/>',
       '<text x="32" y="34" font-family="sans-serif" fill="#9bafbb" font-size="17">Sdistly   /   setuptools example   ·   garden</text>',
       '<style>@keyframes appear{0%{opacity:0}100%{opacity:1}}@media(prefers-reduced-motion:no-preference){.row{animation:appear .15s both}}</style>',
       '<g font-family="Consolas,DejaVu Sans Mono,monospace" font-size="19">']
for i,line in enumerate(log):
    color = "#34d399" if line.startswith(("$","+include")) else "#ffb390" if line.startswith("S001") else "#d7e3ee"
    svg.append(f'<text class="row" style="animation-delay:{i*.19:.2f}s" x="32" y="{90+i*27}" fill="{color}" xml:space="preserve">{html.escape(line)}</text>')
svg = "\n".join(svg+["</g></svg>"])
(out/"terminal.svg").write_text(svg,encoding="utf8")
(out/"terminal.png").write_bytes(svg_to_bytes(svg_string=svg))
