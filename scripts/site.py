"""Build the static documentation from repository Markdown with Python Markdown."""
import html
import json
from pathlib import Path
import re
import shutil
import markdown

site = Path("site")
site.mkdir(exist_ok=True)
repo = "https://github.com/lockvy/Sdistly"
pages = [
    ("index","Overview"),("installation","Installation"),("quick-start","Quick start"),
    ("cli-reference","CLI reference"),("configuration","Configuration"),
    ("manifest-syntax","MANIFEST.in"),("diagnostics","Diagnostics"),
    ("packaging-backends","Python backends"),("github-actions","CI automation"),
    ("pre-commit","Pre-commit"),("library-api","Rust library"),("performance","Performance"),
    ("BENCHMARKS","Measurements"),("ARCHITECTURE","Architecture"),
    ("MIGRATION","Migration"),("COMPATIBILITY","Compatibility"),
    ("troubleshooting","Troubleshooting"),("faq","FAQ")
]
template = Path("docs/template.html").read_text(encoding="utf8")
shutil.copytree("assets",site/"assets",dirs_exist_ok=True)
shutil.copytree("examples/reports",site/"examples/reports",dirs_exist_ok=True)
texts = {}
for key, label in pages:
    source = Path(f"{key}.md") if key.isupper() else Path("docs",key+".md")
    raw = source.read_text(encoding="utf8")
    raw = re.sub(r"\x60{3}mermaid.*?\x60{3}", f"[View the architecture diagram on GitHub]({repo}/blob/main/ARCHITECTURE.md)", raw,flags=re.S)
    body = markdown.markdown(raw,extensions=["fenced_code","tables","toc","sane_lists"])
    def link(match):
        attr, val = match.groups()
        if val.startswith(("https://","#")):
            return match.group()
        path = val.removeprefix("../").removeprefix("docs/")
        if path.startswith(("assets/","examples/reports/")):
            return f'{attr}="{path}"'
        if Path(path).stem in dict(pages) and path.endswith(".md"):
            return f'{attr}="{Path(path).stem}.html"'
        return f'{attr}="{repo}/blob/main/{path}"'
    texts[key]=re.sub(r'(href|src)="([^"]+)"', link, body)
index = json.dumps({k:html.unescape(re.sub("<[^>]+>"," ",v)).lower() for k,v in texts.items()}).replace("<","\\u003c")
for i,(key,label) in enumerate(pages):
    nav = "".join(f'<a href="{k}.html" data-page="{k}" class="{"active" if k==key else ""}">{name}</a>' for k,name in pages)
    nextlink = ""
    if i+1<len(pages):
        nextkey,nextlabel=pages[i+1]
        nextlink=f'<a class="next" href="{nextkey}.html">Next &nbsp; / &nbsp; {nextlabel} →</a>'
    output = template.replace("@TITLE@",label).replace("@NAV@",nav).replace("@BODY@",texts[key]).replace("@NEXT@",nextlink).replace("@INDEX@",index)
    (site/(key+".html")).write_text(output,encoding="utf8")
for page in site.glob("*.html"):
    text=page.read_text(encoding="utf8")
    for url in re.findall(r'(?:href|src)="([^"]+)"',text):
        if not url.startswith(("https:", "#")):
            assert (site/url).exists(), (page,url)
print("Verified local links in",len(pages),"pages")
