"""Run after a REVIEW=1 build. Capture the fixed 90 s route at ten frames per second."""

import base64
import json
import subprocess
from pathlib import Path
from shutil import which
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[2]
folder = root / "target" / "encounter"
folder.mkdir(exist_ok=True)
route = Path(__file__).with_name("encounter.js").read_text()
with sync_playwright() as pw:
    browser = pw.chromium.launch(
        executable_path=which("chromium"),
        args=["--enable-unsafe-swiftshader", "--use-angle=swiftshader"],
    )
    page = browser.new_page(viewport={"width": 960, "height": 540}, offline=True)
    page.set_default_timeout(180000)
    page.on("pageerror", lambda err: print(err, flush=True))
    page.add_init_script(
        """let seed=516; Math.random=()=> (seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296;
    localStorage.setItem('rg-deadzone',JSON.stringify({spawn:1,quality:'Low'}))"""
    )
    page.route(
        "https://offline.invalid/",
        lambda route: route.fulfill(
            path=root / "target/Deadzone.html", content_type="text/html"
        ),
    )
    page.goto("https://offline.invalid/")
    page.click("#deploy")
    page.wait_for_function("window.review && review.run.ticks()>0")
    page.evaluate("cancelAnimationFrame(review.request)")
    log = page.evaluate(route, False)
    print(log, flush=True)
    assert log[-1][3] > 0 and log[-1][4] == 1 and log[-1][6:8] == [1, 3]
    page.evaluate(route, True)
    for i in range(900):
        frame = page.evaluate("captureFrame()")
        (folder / f"{i:04}.jpg").write_bytes(base64.b64decode(frame))
        if i % 100 == 0:
            print(i, flush=True)
    (folder / "route.json").write_text(json.dumps(page.evaluate("finishCapture()")))
    with (folder / "audio.raw").open("wb") as f:
        for i in range(0, 90 * 22050 * 4, 49152):
            f.write(
                base64.b64decode(
                    page.evaluate(
                        "i=>btoa(String.fromCharCode(...stereo.slice(i,i+49152)))", i
                    )
                )
            )
    browser.close()
subprocess.run(
    [
        "ffmpeg",
        "-y",
        "-loglevel",
        "error",
        "-framerate",
        "10",
        "-i",
        "%04d.jpg",
        "-f",
        "s16le",
        "-ar",
        "22050",
        "-ac",
        "2",
        "-i",
        "audio.raw",
        "-c:v",
        "libx264",
        "-vf",
        "pad=ceil(iw/2)*2:ceil(ih/2)*2",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        "-c:a",
        "aac",
        "route.mp4",
    ],
    cwd=folder,
    check=True,
)
