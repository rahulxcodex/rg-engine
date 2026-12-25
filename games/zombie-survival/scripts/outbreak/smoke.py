"""Run against the production build with python scripts/outbreak/smoke.py."""

from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]


def exercise(browser, url, touch):
    page = browser.new_page(
        viewport={"width": 800, "height": 450}, has_touch=touch, is_mobile=touch
    )
    page.set_default_timeout(180000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
    page.goto(url)
    page.click("#manual")
    page.click("#close")
    page.click("#kit")
    page.select_option("#finish", index=1)
    page.click("#apply")
    page.click("#settings")
    page.select_option("#quality", label="Low")
    page.check("#captions")
    page.check("#reducedFlash")
    page.locator("#world").evaluate("el=>el.value=42")
    page.click("#apply")
    assert page.evaluate("JSON.parse(localStorage.getItem('rg-deadzone')).world") == 42
    if touch:
        page.tap("#deploy")
    else:
        page.click("#deploy")
    page.wait_for_function("Number(document.querySelector('#view').dataset.ticks)>2")
    assert page.is_visible("#hud")
    assert "PACK" in page.inner_text("#pickup")
    assert page.inner_text("#ammo") == "30"
    if touch:
        page.tap("#pickup")
        page.tap("#supply2")
        page.wait_for_function("document.querySelector('#shield').textContent==='75'")
        page.tap("#swap")
        page.wait_for_function("document.querySelector('#ammo').textContent==='15'")
        stick = page.locator("#stick")
        rect = stick.bounding_box()
        session = page.context.new_cdp_session(page)
        point = {"x": rect["x"] + 53, "y": rect["y"] + 12, "id": 1}
        session.send(
            "Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [point]}
        )
        assert stick.locator("b").evaluate("el=>!!el.style.transform")
        session.send(
            "Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []}
        )
        page.tap("#pause")
    else:
        page.keyboard.press("e")
        page.mouse.down()
        page.wait_for_function("Number(document.querySelector('#kills').textContent)>0")
        page.mouse.up()
        page.keyboard.press("r")
        page.wait_for_function("document.querySelector('#ammo').textContent==='30'")
        page.keyboard.press("q")
        page.wait_for_function("document.querySelector('#supply5 b').textContent==='0'")
        page.keyboard.down("w")
        page.wait_for_function(
            "document.querySelector('#pickup').textContent.includes('Plate')"
        )
        page.keyboard.up("w")
        page.keyboard.press("Escape")
    page.wait_for_selector("#resume")
    before = page.get_attribute("#view", "data-ticks")
    page.wait_for_timeout(200)
    assert page.get_attribute("#view", "data-ticks") == before
    page.click("#resume")
    page.wait_for_function(
        "n=>Number(document.querySelector('#view').dataset.ticks)>n", arg=int(before)
    )
    page.evaluate("window.dispatchEvent(new Event('blur'))")
    page.click("#exit")
    page.click("#again")
    page.wait_for_function(
        "document.querySelector('#kills').textContent==='0' && document.querySelector('#shield').textContent==='25'"
    )
    assert page.is_visible("#hud")
    assert not errors, errors
    print("PASS", "touch" if touch else "keyboard/mouse")
    page.close()


if __name__ == "__main__":
    handler = partial(
        SimpleHTTPRequestHandler, directory=str(ROOT / "web/outbreak/dist")
    )
    with ThreadingHTTPServer(
        ("127.0.0.1", 0), handler
    ) as server, sync_playwright() as pw:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(
            executable_path=which("chromium"),
            args=["--enable-unsafe-swiftshader", "--use-angle=swiftshader"],
        )
        for touch in (False, True):
            exercise(browser, f"http://127.0.0.1:{server.server_port}", touch)
        browser.close()
