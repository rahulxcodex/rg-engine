#!/usr/bin/env python3
"""Generate crisp, weathered original signage & story clue textures for West Road
hero buildings: I3 Blue Laundry, I5 Garden Pump, and I02-I06 homes."""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
T7 = REPO_ROOT / "blender" / "textures" / "phase07"
T7.mkdir(parents=True, exist_ok=True)


def _font(size: int, bold: bool = False):
    cands = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ]
    for p in cands:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def _add_grime(img: Image.Image, strength: float = 0.22, seed: int = 7) -> Image.Image:
    rng = np.random.default_rng(seed)
    arr = np.asarray(img, dtype=np.float32)
    h, w = arr.shape[:2]
    low = rng.normal(0.0, 1.0, (max(4, h // 16), max(4, w // 16))).astype(np.float32)
    low_im = Image.fromarray(((low * 0.2 + 0.5).clip(0, 1) * 255).astype(np.uint8)).resize((w, h), Image.BILINEAR)
    streak = rng.normal(0.0, 1.0, (max(4, h // 48), w)).astype(np.float32)
    streak_im = Image.fromarray(((streak * 0.18 + 0.5).clip(0, 1) * 255).astype(np.uint8)).resize((w, h), Image.BILINEAR)
    g = np.asarray(low_im, dtype=np.float32) / 255.0 * 0.6 + np.asarray(streak_im, dtype=np.float32) / 255.0 * 0.4
    yy = np.linspace(0, 1, h)[:, None]
    edge = (np.exp(-yy * 8.0) + np.exp(-(1.0 - yy) * 7.0)) * 0.25
    mult = (1.0 - strength * (g * 0.9 + edge)).clip(0.55, 1.05)
    if arr.ndim == 3 and arr.shape[2] == 4:
        arr[:, :, :3] = (arr[:, :, :3] * mult[:, :, None]).clip(0, 255)
    else:
        arr = (arr * mult[:, :, None]).clip(0, 255)
    return Image.fromarray(arr.astype(np.uint8))


def make_all_westroad_textures() -> None:
    # 1. I3 Blue Laundry fascia sign (1024 x 256)
    im = Image.new("RGB", (1024, 256), (34, 72, 108))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 1023, 255], outline=(214, 218, 222), width=14)
    d.rectangle([20, 20, 1003, 235], outline=(62, 108, 148), width=3)
    # Stylized laundry drum emblem on left
    cx, cy = 128, 128
    d.ellipse([cx - 72, cy - 72, cx + 72, cy + 72], fill=(224, 230, 236), outline=(22, 46, 72), width=6)
    d.ellipse([cx - 48, cy - 48, cx + 48, cy + 48], fill=(54, 108, 152), outline=(30, 62, 92), width=4)
    # Water wave swirl inside emblem
    d.arc([cx - 34, cy - 18, cx + 10, cy + 22], start=0, end=180, fill=(235, 244, 250), width=5)
    d.arc([cx - 8, cy - 22, cx + 34, cy + 18], start=180, end=360, fill=(235, 244, 250), width=5)
    d.text((236, 48), "BLUE LAUNDRY", fill=(238, 240, 236), font=_font(74, bold=True))
    d.rectangle([236, 144, 962, 154], fill=(222, 96, 36))
    d.text((238, 168), "I-3  •  WASH & PRESS  •  AUXILIARY FEED", fill=(208, 222, 236), font=_font(28, bold=True))
    for rx in (14, 512, 1009):
        for ry in (14, 241):
            d.ellipse([rx - 5, ry - 5, rx + 5, ry + 5], fill=(130, 136, 142))
    _add_grime(im, 0.24, seed=31).save(T7 / "sign_blue_laundry.png")

    # 2. Wash-day calendar & clue board (512 x 640) — used in I3 & I02
    im = Image.new("RGB", (512, 640), (228, 224, 212))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 511, 96], fill=(42, 78, 112))
    d.text((34, 24), "WASH-DAY ROSTER", fill=(238, 242, 244), font=_font(40, bold=True))
    # Grid of days
    gx0, gy0, cw, ch = 30, 118, 64, 52
    for r in range(5):
        for c in range(7):
            x, y = gx0 + c * cw, gy0 + r * ch
            fill = (206, 220, 230) if (r == 2 and c == 3) else (238, 235, 226)
            d.rectangle([x, y, x + cw - 4, y + ch - 4], fill=fill, outline=(120, 126, 130), width=2)
            num = r * 7 + c + 1
            if num <= 30:
                d.text((x + 8, y + 8), str(num), fill=(44, 50, 56), font=_font(18, bold=True))
    # Red circle on day 18 (match clue!)
    d.ellipse([gx0 + 3 * cw + 2, gy0 + 2 * ch + 2, gx0 + 4 * cw - 6, gy0 + 3 * ch - 6], outline=(196, 52, 34), width=5)
    # Pinned polaroid portrait sketch
    d.rectangle([42, 408, 222, 598], fill=(242, 239, 232), outline=(92, 92, 88), width=3)
    d.rectangle([58, 424, 206, 552], fill=(78, 92, 102))
    # Simple head/coat silhouette
    d.ellipse([104, 444, 160, 504], fill=(198, 166, 140))
    d.polygon([(72, 552), (102, 506), (162, 506), (192, 552)], fill=(48, 86, 76))
    d.ellipse([126, 412, 138, 424], fill=(196, 52, 34))
    d.text((248, 426), "DRUM #2: KNOT", fill=(36, 42, 48), font=_font(24, bold=True))
    d.text((248, 466), "HEM TAG: 08", fill=(36, 42, 48), font=_font(24, bold=True))
    d.text((248, 514), "CLINIC DRIVER", fill=(166, 62, 34), font=_font(22, bold=True))
    d.text((248, 544), "COAT IN CAR", fill=(68, 74, 78), font=_font(20, bold=True))
    _add_grime(im, 0.22, seed=32).save(T7 / "poster_washday_calendar.png")

    # 3. I5 Garden Pump outpost sign (512 x 220)
    im = Image.new("RGB", (512, 220), (46, 72, 58))
    d = ImageDraw.Draw(im)
    d.rectangle([8, 8, 503, 211], outline=(222, 218, 206), width=8)
    d.text((42, 28), "I-5  GARDEN PUMP", fill=(238, 234, 222), font=_font(42, bold=True))
    d.rectangle([42, 92, 470, 100], fill=(224, 98, 36))
    d.text((44, 118), "CLEAN FILL  •  FLASK TAP", fill=(214, 222, 212), font=_font(26, bold=True))
    d.text((44, 156), "CLOSE VALVE AFTER USE", fill=(196, 206, 198), font=_font(20, bold=False))
    _add_grime(im, 0.26, seed=33).save(T7 / "sign_garden_pump_i5.png")

    # 4. I06 Retired Bus Driver route board (1024 x 512)
    im = Image.new("RGB", (1024, 512), (34, 40, 44))
    d = ImageDraw.Draw(im)
    d.rectangle([14, 14, 1009, 497], outline=(214, 206, 186), width=8)
    d.rectangle([28, 28, 995, 118], fill=(212, 96, 36))
    d.text((54, 46), "ROUTE 07  •  WEST ROAD — RAIL END", fill=(244, 240, 228), font=_font(44, bold=True))
    stops = [
        ("I-1 CLINIC", 120, 240),
        ("I-3 LAUNDRY", 330, 240),
        ("I-4 COTTAGE", 540, 240),
        ("J-1 RATION", 730, 240),
        ("K-1 TICKET", 900, 240),
    ]
    d.line([(120, 240), (900, 240)], fill=(238, 204, 108), width=10)
    for label, sx, sy in stops:
        d.ellipse([sx - 18, sy - 18, sx + 18, sy + 18], fill=(240, 238, 228), outline=(34, 40, 44), width=5)
        d.text((sx - 56, sy + 32), label, fill=(232, 228, 214), font=_font(20, bold=True))
    d.text((64, 382), "SAFE CROSSING BEHIND GARDEN WALL", fill=(238, 206, 116), font=_font(32, bold=True))
    d.text((64, 428), "DEPOT LAST SERVICE: 07:14", fill=(192, 196, 198), font=_font(24, bold=True))
    _add_grime(im, 0.28, seed=34).save(T7 / "poster_route_boards_i06.png")

    # 5. Enamel house number plaques for I02 - I06
    plaques = [
        ("plaque_home_i02.png", "I-02", "CLINIC DRIVER", (42, 68, 86)),
        ("plaque_home_i03.png", "I-03", "AIRFIELD CLEANER", (52, 74, 62)),
        ("plaque_home_i04.png", "I-04", "NIGHT NURSE", (38, 72, 66)),
        ("plaque_home_i05.png", "I-05", "PLASTERER  •  CONDEMNED", (94, 52, 42)),
        ("plaque_home_i06.png", "I-06", "BUS DEPOT  •  RETIRED", (68, 62, 54)),
    ]
    for idx, (fname, num, sub, rgb) in enumerate(plaques):
        im = Image.new("RGB", (512, 256), rgb)
        d = ImageDraw.Draw(im)
        d.rectangle([10, 10, 501, 245], outline=(222, 218, 204), width=8)
        d.text((168, 28), num, fill=(238, 234, 220), font=_font(82, bold=True))
        d.text((54, 152), sub, fill=(216, 210, 196), font=_font(30, bold=True))
        _add_grime(im, 0.28, seed=40 + idx).save(T7 / fname)

    print("[DONE] Generated West Road hero building textures in", T7)


if __name__ == "__main__":
    make_all_westroad_textures()
