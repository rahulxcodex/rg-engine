"""REVIEW=1 npm run portable --prefix web/outbreak, then python scripts/outbreak/review.py NAME."""

from pathlib import Path
from shutil import which
import sys, json, time
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[2]
folder = root / "target" / sys.argv[1]
folder.mkdir(exist_ok=True)
build = (
    Path(sys.argv[2])
    if len(sys.argv) > 2 and sys.argv[2] != "--stress"
    else root / "target/Deadzone.html"
)
views = [
    (-56, 36, 0, -0.16),
    (-56, 26, 0.61, -0.14),
    (-43, 31, -2.8, 0),
    (-41, 38, 3.14159, -0.36),
]
with sync_playwright() as pw:
    b = pw.chromium.launch(
        executable_path=which("chromium"),
        args=["--enable-unsafe-swiftshader", "--use-angle=swiftshader"],
    )
    page = b.new_page(viewport={"width": 960, "height": 540}, offline=True)
    page.set_default_timeout(180000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda m: print(m.text[:180]) if m.type == "error" else None)
    page.add_init_script(
        """let seed=516; Math.random=()=> (seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296;
    localStorage.setItem('rg-deadzone',JSON.stringify({spawn:1,quality:'Low'}))"""
    )
    start = time.monotonic()
    page.route(
        "https://offline.invalid/",
        lambda route: route.fulfill(path=build, content_type="text/html"),
    )
    page.goto("https://offline.invalid/")
    page.click("#deploy")
    page.wait_for_function("window.review && review.run.ticks()>0", timeout=120000)
    metrics = {
        "browser": b.version,
        "startup": time.monotonic() - start,
        "bytes": (build).stat().st_size,
    }
    metrics.update(
        page.evaluate(
            """()=>{const g=review;cancelAnimationFrame(g.request);g.reset();g.tick();
      return {software:g.software,spawn:g.player.toArray(),clinic:g.caches.filter(([x,z])=>x===-41&&z===41),
      doors:[36,46].map(z=>g.nav.free(-41,z)),sounds:Object.keys(g.sounds),drawSize:[g.canvas.width,g.canvas.height]}}"""
        )
    )
    print(metrics, flush=True)
    for i, view in enumerate(views):
        page.evaluate(
            """([x,z,yaw,pitch])=>{const g=review;g.player.set(x,0,z);g.eye.position.set(x,1.62,z);g.yaw=yaw;g.pitch=pitch;g.tick();g.draw()}""",
            view,
        )
        page.screenshot(path=folder / f"{i}.jpg", quality=92)
    metrics["frames"] = page.evaluate(
        """async()=>{let t=performance.now(),times=[];for(let i=0;i<14;i++){
      review.tick();review.draw();await new Promise(requestAnimationFrame);let now=performance.now();times.push(now-t);t=now}return times.slice(2)}"""
    )
    if "--stress" in sys.argv:
        fixture = Path(__file__).with_name("stress.js").read_text()
        metrics["validation"] = page.evaluate(fixture)
        if "--repeat" in sys.argv:
            metrics["repeat"] = [page.evaluate(fixture) for _ in range(2)]
    page.evaluate("review.stop()")
    (folder / "metrics.json").write_text(json.dumps(metrics, indent=2))
    assert not errors, errors
    b.close()
