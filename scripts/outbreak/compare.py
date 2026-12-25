"""Build a portable side-by-side inspection page from two review runs."""

from base64 import b64encode
from pathlib import Path
import json
import sys

target = Path(__file__).resolve().parents[2] / "target"
old, new = [target / s for s in sys.argv[1:3]]
views = [
    (
        "West Road",
        "Start at the center line. Check the rifle, gloved hand and supply silhouettes.",
    ),
    ("Parked car", "Compare the window openings, car interior and walker silhouette."),
    ("Clinic approach", "Read the entrance sign and check the path through the trees."),
    (
        "Triage aisle",
        "Locate the medkit and the second exit. Compare room and weapon lighting.",
    ),
]
page = """<!doctype html>
<html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Deadzone · West Road review</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#101615;color:#f2f2e9;font:16px/1.45 system-ui,sans-serif}
main{max-width:1680px;margin:auto;padding:4vw}small,figcaption{font:600 13px monospace;letter-spacing:.09em;text-transform:uppercase;color:#e5b677}
h1{font-size:clamp(32px,5vw,70px);line-height:1.05;margin:.22em 0;letter-spacing:-.055em}
h2{font-size:24px;margin:0;letter-spacing:-.02em}p{color:#b9c4bf;max-width:77ch;margin:10px 0 20px}
section{border-top:1px solid #41504c;padding:28px 0 40px}.pair{display:grid;grid-template-columns:1fr 1fr;gap:16px}
figure{margin:0}img{width:100%;height:auto;display:block}figcaption{margin-bottom:10px;color:#9dc5b3}
button{color:#eaece6;background:#1f2f2c;border:1px solid #50605d;border-radius:4px;padding:10px 16px;cursor:pointer}
button[aria-pressed=true]{background:#bad5c5;color:#101615}
nav{position:sticky;top:0;background:#101615;padding:12px 0;display:flex;gap:6px;flex-wrap:wrap;z-index:2}
body[data-mode=original] figure+figure,body[data-mode=revised] figure:first-child{display:none}
body:not([data-mode=both]) .pair{grid-template-columns:1fr;max-width:960px}
@media(max-width:750px){.pair{grid-template-columns:1fr}}
</style><body data-mode="both"><main>
<small>Deadzone &nbsp; / &nbsp; Karst Valley &nbsp; / &nbsp; Review build</small>
<h1>West Road to the clinic</h1>
<p>Four fixed views at a 1.62 m eye height, captured in Chromium with Low graphics on SwiftShader. The baseline was recovered from the development record. Its HUD may retain the spawn prompt between camera positions.</p>
<nav><button aria-pressed="true" data-id="both">Side by side</button>
<button aria-pressed="false" data-id="original">Baseline</button>
<button aria-pressed="false" data-id="revised">Revised</button></nav>
"""
for i, (title, description) in enumerate(views):
    page += (
        f'<section><h2>0{i+1} &nbsp; {title}</h2><p>{description}</p><div class="pair">'
    )
    for label, folder in [("Baseline", old), ("Revised", new)]:
        image = b64encode((folder / f"{i}.jpg").read_bytes()).decode()
        page += f'<figure><figcaption>{label}</figcaption><img alt="{label} · {title}" src="data:image/jpeg;base64,{image}"></figure>'
    page += "</div></section>"
stats = json.loads((new / "metrics.json").read_text())
if "validation" in stats:
    data = stats["validation"]["crowd"]
    ordered = sorted(data["frames"])
    p95 = ordered[(len(ordered) * 95 + 99) // 100 - 1]
    page += f"""<section><h2>Software rendering check</h2><p>Chromium {stats['browser']} · {stats['drawSize'][0]} × {stats['drawSize'][1]} internal pixels · {len(ordered)} samples · {p95:.1f} ms p95. The stress fixture started with {data['start']} infected and smoke. Target hardware still needs testing.</p></section>"""
page += """</main><script>
const buttons=document.querySelectorAll('button')
for(const b of buttons)b.onclick=()=>{
 document.body.dataset.mode=b.dataset.id
 for(const el of buttons)el.setAttribute('aria-pressed',el===b)
}
</script></body></html>"""
(target / "Comparison.html").write_text(page)
