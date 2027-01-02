#!/usr/bin/env python3
"""Stitch individual Blender Cycles PNG renders (s01.png..s24.png) into labeled 2x2 contact sheets."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

RENDERS = Path(__file__).resolve().parents[1] / "renders" / "side_stories"

TITLES = {
    1: "S01 · The last jar (G03 jar + blue lid + ice trays)",
    2: "S02 · No fixed address (visor photo + sleeve + key)",
    3: "S03 · Cold supper (3 shutter handles + date wheel tin)",
    4: "S04 · The rain register (wet census + ink tray + folio)",
    5: "S05 · A brakeman's thumb (twin lines + pointer + plate)",
    6: "S06 · Green flags (case + white shoe + high/low flags)",
    7: "S07 · The borrowed net (brass rings + scale + lifeline)",
    8: "S08 · A name in wax (mast + red wax seal + chain)",
    9: "S09 · Copper saints (3 winding tags + 8cm saint)",
    10: "S10 · Night wages (tin + 12 packets + lamp + coat)",
    11: "S11 · The wrong number (6 bells, dead cup 5 + shade)",
    12: "S12 · A wall between us (vent envelopes + curtain)",
    13: "S13 · All rise (charcoal ticket + hearing aid + loop)",
    14: "S14 · Stamp duty (wash dish + stone tile + folio)",
    15: "S15 · The white dog (pawprints + rescue harness)",
    16: "S16 · Measure twice (range poles + vernier + ballast)",
    17: "S17 · Twelve left boots (lamp circle + stretcher cloth)",
    18: "S18 · A room of their own (bunks + flags + 2 keys)",
    19: "S19 · Weather permitting (snow caps + copper + tow)",
    20: "S20 · A minute of silence (tape + bird waveforms)",
    21: "S21 · Vacancy (hanging guest book + luminous sheets)",
    22: "S22 · No ballast (8-mark scale + cases + rollers)",
    23: "S23 · The red stripe (3 panes + tape + observer)",
    24: "S24 · The spare voice (scratched cylinder + horn)",
}


def font(size):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
    return ImageFont.truetype(p, size) if Path(p).exists() else ImageFont.load_default()


def stitch(batch):
    start = (batch - 1) * 4 + 1
    ids = list(range(start, start + 4))
    w, h = 640, 480
    sheet = Image.new("RGB", (w * 2, h * 2), (24, 26, 30))
    draw = ImageDraw.Draw(sheet)
    f = font(18)
    for idx, sid in enumerate(ids):
        p = RENDERS / f"s{sid:02d}.png"
        if not p.exists():
            continue
        im = Image.open(p).convert("RGB").resize((w, h))
        ox = (idx % 2) * w
        oy = (idx // 2) * h
        sheet.paste(im, (ox, oy))
        draw.rectangle([ox, oy + h - 32, ox + w, oy + h], fill=(16, 18, 22))
        draw.text((ox + 12, oy + h - 26), TITLES.get(sid, f"S{sid:02d}"), fill=(238, 232, 214), font=f)
    out = RENDERS / f"batch{batch}_s{start:02d}_s{start+3:02d}.png"
    sheet.save(out)
    print(f"Wrote {out}")


if __name__ == "__main__":
    batches = [int(a) for a in sys.argv[1:]] or [1, 2, 3, 4, 5, 6]
    for b in batches:
        stitch(b)
