"""Render the original folded-box mark and repository graphics."""
from pathlib import Path
from resvg_py import svg_to_bytes

dest = Path("assets/branding")
dest.mkdir(exist_ok=True, parents=True)
mark = """<g stroke-linejoin="round" stroke-linecap="round">
<path d="M15 34 63 8 113 34 64 61Z" fill="#34d399"/>
<path d="M15 43 59 68V120L15 95Z" fill="#10b981"/>
<path d="M69 69 113 43V61L69 87Z" fill="INK"/>
<path d="m70 100 11 10 33-37" stroke="INK" stroke-width="12" fill="none"/>
<path d="m41 21 48 26" stroke="GAP" stroke-width="7"/>
</g>"""
for mode, ink, gap in [("light","#10352f","#fff"),("dark","#f0f6fc","#0d1117")]:
    shape = mark.replace("INK", ink).replace("GAP", gap)
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 128 128">{shape}</svg>'
    (dest / f"logo-{mode}.svg").write_text(svg)
    (dest / f"logo-{mode}.png").write_bytes(svg_to_bytes(svg_string=svg))
(dest / "favicon.svg").write_text(svg.replace('>'+shape, '><rect rx="22" width="128" height="128" fill="#0d1117"/>'+shape))
for name, h in [("banner",360), ("social",640)]:
    grid = "".join(f'<path d="M{x} 0v{h}" stroke="#183231"/>' for x in range(10,1280,48))
    grid += "".join(f'<path d="M0 {y}h1280" stroke="#183231"/>' for y in range(12,h,48))
    output = f"""<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="{h}">
    <rect width="100%" height="100%" fill="#0d1117"/>{grid}
    <g transform="translate(72 {h/2-108}) scale(1.68)">{shape}</g>
    <g font-family="Segoe UI, DejaVu Sans, sans-serif" transform="translate(352 {h/2})">
    <text y="-65" font-size="21" fill="#34d399" letter-spacing="5">PYTHON PACKAGING   /   RUST CLI</text>
    <text y="43" fill="#f0f6fc" font-size="112" font-weight="700" letter-spacing="-4">Sdistly</text>
    <text y="110" font-size="35" fill="#c9d7e4">Know what ships in your source distribution.</text></g></svg>"""
    (dest / f"{name}.png").write_bytes(svg_to_bytes(svg_string=output))
