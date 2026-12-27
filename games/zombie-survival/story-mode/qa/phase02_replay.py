#!/usr/bin/env python3
"""Phase 02 — Playwright Chromium camera replay, collision overlay, horizon sweeps,
streaming round trips, and visual capture script.

Uses the preinstalled Python Playwright + Chromium with SwiftShader software WebGL2
(functional/visual verification only — excluded from hardware performance claims).
"""
import json
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
OUT_DIR = Path(os.environ.get("P02_OUT", HERE / "results" / "latest"))
OUT_DIR.mkdir(parents=True, exist_ok=True)


def main():
    errors = []
    with sync_playwright() as p:
        browser = p.chromium.launch(
            args=["--no-sandbox", "--enable-unsafe-swiftshader"],
        )
        try:
            page = browser.new_page(viewport={"width": 960, "height": 540})
            page.on("pageerror", lambda err: errors.append(str(err)))

            url = os.environ.get("P02_URL", "http://127.0.0.1:3100/?collision")
            page.goto(url, wait_until="domcontentloaded", timeout=60000)
            page.locator("#walk-open").click()
            page.locator("#walk-status").filter(has_text="I01").wait_for(timeout=60000)

            summary = page.evaluate("() => window.__p02Debug?.getDataSummary()")
            assert summary, "window.__p02Debug missing"
            assert summary["collisionVisible"] is True, "collision overlay did not enable via ?collision"
            assert summary["grass"] >= 300, f"low grass count: {summary['grass']}"
            assert summary["understory"] >= 100, f"low understory count: {summary['understory']}"
            assert summary["fallenTimber"] >= 20, f"low fallenTimber count: {summary['fallenTimber']}"
            assert summary["storytellingProps"] >= 20, f"low storytellingProps: {summary['storytellingProps']}"
            assert summary["breakables"] >= 6, f"low breakables: {summary['breakables']}"

            canvas = page.locator("#walk-view")
            canvas.scroll_into_view_if_needed()
            canvas.screenshot(path=str(OUT_DIR / "i01_collision_overlay.png"))
            page.evaluate("() => window.__p02Debug.setCollisionVisible(false)")
            page.wait_for_timeout(150)
            canvas.screenshot(path=str(OUT_DIR / "i01_clean.png"))

            # Camera sweep over clinic, pad, gardens, and all 5 horizon high points.
            for site_id in ["I1", "I2", "I4", "A3", "B2", "D1", "E2", "F4"]:
                page.locator("#walk-site").select_option(site_id)
                page.locator("#walk-status").filter(has_text=site_id).wait_for(timeout=15000)
                page.wait_for_timeout(200)
                canvas.screenshot(path=str(OUT_DIR / f"site_{site_id}.png"))

            # Verify 3 round trips between I1 and I4 through the live WASM host + JS world.
            round_trip = page.evaluate("""async () => {
              const { Clinic } = await import('./pkg/second_bell.js');
              const { landscape } = await import('./valley.js');
              const c = Clinic.start();
              const data = JSON.parse(c.valley_scene());
              const w = landscape(data);
              const ids = new Set();
              let dupes = 0;
              for (const s of w.sites) {
                if (ids.has(s.id)) dupes++;
                ids.add(s.id);
              }
              let missingFloors = 0;
              for (let trip = 0; trip < 3; trip++) {
                for (const [x, z] of [[959, 959], [1200, 1120], [1420, 1240], [1690, 1400], [1420, 1240], [959, 959]]) {
                  if (!Number.isFinite(w.ground(x, z))) missingFloors++;
                }
              }
              const hash = c.world_delta_hash();
              c.free();
              return { sites: w.sites.length, dupes, missingFloors, hash };
            }""")
            assert round_trip["dupes"] == 0, f"duplicate sites: {round_trip}"
            assert round_trip["missingFloors"] == 0, f"missing floors: {round_trip}"
            assert round_trip["sites"] == 132

            assert not errors, f"page errors: {errors}"
            result = {"ok": True, "summary": summary, "round_trip": round_trip, "out_dir": str(OUT_DIR)}
            (OUT_DIR / "replay_report.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
            print(json.dumps(result, indent=2))
        finally:
            browser.close()


if __name__ == "__main__":
    main()
