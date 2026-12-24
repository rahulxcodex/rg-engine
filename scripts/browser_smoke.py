"""Run after wasm-bindgen builds web/pkg. Requires Playwright and Chromium."""

from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from os import getenv
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import sync_playwright


ROOT = Path(__file__).resolve().parents[1]


def check_pixels(canvas):
    # Count distinct RGB triples. A ticking but blank canvas must fail.
    assert canvas.evaluate("""c => {
        const data = c.getContext('2d').getImageData(0,0,c.width,c.height).data;
        return new Set(new Uint32Array(data.buffer)).size > 100;
    }""")


def exercise(browser, url, mobile):
    direct_touch = mobile and "readback=0" in url
    page = browser.new_page(
        device_scale_factor=3 if direct_touch else 1,
        viewport={"width": 840 if direct_touch else 640, "height": 460 if direct_touch else 360},
        has_touch=mobile,
        is_mobile=mobile,
    )
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    page.set_default_timeout(90000)
    try:
        page.goto(url)
        page.wait_for_function("!document.querySelector('#enter').disabled")
        page.wait_for_function("Number(document.querySelector('#room').dataset.visible) > 0")
        canvas = page.locator("#room")
        mode = canvas.get_attribute("data-presentation")
        if mode == "readback":
            page.wait_for_function("Number(document.querySelector('#room').dataset.presented) >= 2")
            check_pixels(canvas)
        if direct_touch:
            assert mode == "direct"
            # Rounding each dimension may add a partial row or column.
            assert canvas.evaluate("c => c.width * c.height <= 923000 && c.width * c.height > 0")
        if mobile:
            page.tap("#enter")
            box = page.locator("#stick").bounding_box()
            session = page.context.new_cdp_session(page)
            point = {"x": box["x"] + box["width"] / 2, "y": box["y"] + 10, "id": 1}
            session.send("Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [point]})
            knob = page.locator("#stick div")
            assert knob.evaluate("el => !!el.style.transform")
            session.send("Input.dispatchTouchEvent", {"type": "touchCancel", "touchPoints": []})
            page.wait_for_function("!document.querySelector('#stick div').style.transform")
            page.tap('[data-hold="jump"]')
        else:
            page.click("#enter")
            page.wait_for_selector("body.playing")
            for key, action in [("f", "smoke"), ("v", "optic"), ("q", "quality")]:
                page.keyboard.press(key)
                assert page.locator(f'[data-toggle="{action}"]').get_attribute("aria-pressed") == "true"
            page.keyboard.press("e")
            page.keyboard.down("w")
            try:
                page.wait_for_selector("#checkpoint", state="visible")
                page.evaluate("window.dispatchEvent(new Event('blur'))")
            finally:
                page.keyboard.up("w")
        before = int(canvas.get_attribute("data-tick"))
        page.set_viewport_size({"width": 512, "height": 320})
        page.wait_for_function("tick => Number(document.querySelector('#room').dataset.tick) > tick", arg=before)
        if mode == "readback":
            page.wait_for_function("document.querySelector('#room').width === 512")
            check_pixels(canvas)
        assert not errors, errors
        name = "direct-touch" if direct_touch else "touch" if mobile else "keyboard"
        page.screenshot(path=ROOT / "target" / f"browser-{name}.png")
        print(name, mode, canvas.evaluate("c => ({...c.dataset})"))
    finally:
        if errors:
            print(errors)
        page.close()


def main():
    if not (ROOT / "web/pkg/rg_demo.js").exists():
        raise SystemExit("Build web/pkg first. See docs/release-review.md")
    handler = partial(SimpleHTTPRequestHandler, directory=str(ROOT / "web"))
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server, sync_playwright() as pw:
        Thread(target=server.serve_forever, daemon=True).start()
        # Installed Chrome can use the hardware adapter on Windows machines
        # where the bundled headless shell exposes no WebGPU adapter.
        channel = getenv("RG_BROWSER_CHANNEL")
        browser = pw.chromium.launch(channel=channel) if channel else pw.chromium.launch(
            executable_path=which("chromium"),
            args=["--enable-unsafe-webgpu", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        )
        try:
            url = f"http://127.0.0.1:{server.server_port}/"
            exercise(browser, url, False)
            exercise(browser, url + "?readback=1", True)
            if channel:
                exercise(browser, url + "?readback=0", True)
        finally:
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
