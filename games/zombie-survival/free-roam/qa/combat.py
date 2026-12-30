"""Check WebGL combat with Playwright and a local Chromium installation.

Run from free-roam after building. Use a temporary fresh browser profile and
step animation frames explicitly so a click lasts less than one game tick.
"""
import base64
import os
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread

from playwright.sync_api import sync_playwright


def verify(page, url, output):
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.add_init_script("window.requestAnimationFrame = fn => window.nextFrame = fn")
    page.goto(url, wait_until="domcontentloaded")
    page.wait_for_function("!!window.__karstQA", polling=250, timeout=180000)
    page.evaluate("document.querySelector('#play').click()")
    page.wait_for_function("!!document.pointerLockElement", polling=100)

    def capture(name, weapon, rounds):
        image = page.evaluate("""() => {
          window.nextFrame(performance.now());
          return document.querySelector('canvas').toDataURL();
        }""")
        (output / f"{name}.png").write_bytes(base64.b64decode(image.split(",")[1]))
        hud = page.locator("#hud").text_content()
        print(name, hud, page.evaluate("__karstQA.stats()"), flush=True)
        assert weapon in hud and rounds in hud, hud

    capture("spawn", "Rifle", "30 / 90")
    page.mouse.click(240, 150)
    capture("shot", "Rifle", "29 / 90")
    page.keyboard.press("2")
    capture("sidearm", "Pistol", "15 /")
    assert not errors, errors


if __name__ == "__main__":
    destination = Path(os.getenv("OUTPUT", "qa/combat"))
    destination.mkdir(exist_ok=True, parents=True)
    handler = partial(SimpleHTTPRequestHandler, directory="app")
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server, sync_playwright() as pw:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(
            executable_path=os.getenv("CHROME", "/usr/bin/chromium"),
            args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        )
        try:
            verify(browser.new_page(viewport={"width": 480, "height": 300}),
                   f"http://127.0.0.1:{server.server_port}/", destination)
        finally:
            browser.close()
            server.shutdown()
