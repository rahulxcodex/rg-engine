#!/usr/bin/env python3
"""Procedural PBR texture and narrative decal generator for Phase 13 (Districts C, D, E).

Generates crisp, domain-authentic albedo/roughness/normal sets and high-contrast signage/decals
under blender/textures/phase13/. All textures are generated deterministically with numpy + Pillow.
"""
from __future__ import annotations

import math
from pathlib import Path
from typing import Tuple

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
TEX13_DIR = REPO_ROOT / "blender" / "textures" / "phase13"
TEX13_DIR.mkdir(parents=True, exist_ok=True)


def _font(size: int, bold: bool = True) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ]
    for c in candidates:
        if Path(c).exists():
            return ImageFont.truetype(c, size)
    return ImageFont.load_default()


def _fbm(res: int, seed: int = 1, octaves: int = 4, base_freq: int = 4) -> np.ndarray:
    rng = np.random.default_rng(seed)
    acc = np.zeros((res, res), dtype=np.float32)
    amp = 0.5
    norm = 0.0
    for o in range(octaves):
        f = base_freq * (2 ** o)
        grid = rng.random((f, f), dtype=np.float32)
        im = Image.fromarray((grid * 255).astype(np.uint8), mode="L").resize((res, res), resample=Image.BICUBIC)
        acc += (np.asarray(im, dtype=np.float32) / 255.0) * amp
        norm += amp
        amp *= 0.5
    return np.clip(acc / max(norm, 1e-6), 0.0, 1.0)


def _height_to_normal(h: np.ndarray, strength: float = 2.5) -> np.ndarray:
    dx = (np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)) * 0.5 * strength
    nx = -dx
    ny = -dy
    nz = np.ones_like(h)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    rgb = np.stack([(nx * inv_len * 0.5 + 0.5), (ny * inv_len * 0.5 + 0.5), (nz * inv_len * 0.5 + 0.5)], axis=-1)
    return np.clip(rgb * 255.0, 0, 255).astype(np.uint8)


def _save_pbr_set(prefix: str, diff: np.ndarray, rough: np.ndarray, height: np.ndarray, strength: float = 2.8) -> None:
    Image.fromarray(np.clip(diff, 0, 255).astype(np.uint8), mode="RGB").save(TEX13_DIR / f"{prefix}_diff.png")
    Image.fromarray(np.clip(rough * 255.0, 0, 255).astype(np.uint8), mode="L").save(TEX13_DIR / f"{prefix}_rough.png")
    Image.fromarray(_height_to_normal(height, strength=strength), mode="RGB").save(TEX13_DIR / f"{prefix}_nor.png")


def _make_pool_tile(res: int = 512) -> None:
    h = np.ones((res, res), dtype=np.float32) * 0.85
    diff = np.zeros((res, res, 3), dtype=np.float32)
    rough = np.ones((res, res), dtype=np.float32) * 0.22
    n_tiles = 8
    step = res // n_tiles
    fbm = _fbm(res, seed=101, octaves=4, base_freq=6)
    grime = _fbm(res, seed=102, octaves=5, base_freq=8)
    for y in range(res):
        for x in range(res):
            gy = y % step
            gx = x % step
            grout = (gx < 3) or (gy < 3)
            if grout:
                h[y, x] = 0.25 + grime[y, x] * 0.1
                diff[y, x] = [88, 92, 86] - grime[y, x] * 24
                rough[y, x] = 0.88
            else:
                v = fbm[y, x]
                diff[y, x] = [148 + v * 28, 192 + v * 22, 196 + v * 18]
                rough[y, x] = 0.18 + grime[y, x] * 0.18
                h[y, x] = 0.82 + v * 0.08
    # Red chipped lane tile variant
    diff_r = diff.copy()
    mask_red = (np.arange(res)[:, None] // step % 2 == 0)
    chip = grime > 0.68
    diff_r[:, :, 0] = np.where(chip, 170 + fbm * 20, 168 + fbm * 34)
    diff_r[:, :, 1] = np.where(chip, 170 + fbm * 20, 52 + fbm * 18)
    diff_r[:, :, 2] = np.where(chip, 168 + fbm * 20, 46 + fbm * 18)
    gx_m = (np.arange(res)[None, :] % step) < 3
    gy_m = (np.arange(res)[:, None] % step) < 3
    grout_m = gx_m | gy_m
    diff_r[grout_m] = [74, 72, 68]
    _save_pbr_set("pool_tile_aqua", diff, rough, h, strength=2.6)
    _save_pbr_set("pool_tile_red_chipped", diff_r, np.where(chip, 0.72, rough), np.where(chip, 0.55, h), strength=3.0)


def _make_chalk_limestone(res: int = 512) -> None:
    f1 = _fbm(res, seed=201, octaves=5, base_freq=4)
    f2 = _fbm(res, seed=202, octaves=4, base_freq=10)
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    strata = 0.5 + 0.5 * np.sin((yy * 14.0 + f1 * 1.8) * math.pi * 2.0)
    h = np.clip(0.55 * f1 + 0.25 * strata + 0.20 * f2, 0, 1)
    base = 198 + h * 42
    diff = np.stack([base, base - 3 + f2 * 6, base - 10 + f2 * 4], axis=-1)
    rough = np.clip(0.84 + 0.14 * f2, 0.7, 0.98)
    _save_pbr_set("chalk_limestone", diff, rough, h, strength=3.4)


def _make_dam_concrete_wet(res: int = 512) -> None:
    f1 = _fbm(res, seed=301, octaves=5, base_freq=4)
    f2 = _fbm(res, seed=302, octaves=4, base_freq=12)
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    streak = _fbm(res, seed=303, octaves=3, base_freq=16)
    streak = np.repeat(streak[:1, :], res, axis=0) * 0.6 + f1 * 0.4
    wet_band = np.clip((yy - 0.45) * 2.2 + (streak - 0.5) * 0.4, 0, 1)
    base = (128 + f1 * 34 - f2 * 18) * (1.0 - 0.34 * wet_band)
    diff = np.stack([base - 3, base + 1, base + 4], axis=-1)
    # Moss tint in wet lower band
    diff[:, :, 1] += wet_band * 14 * (streak > 0.52)
    rough = np.clip((0.78 + 0.16 * f2) * (1.0 - 0.55 * wet_band), 0.22, 0.96)
    h = np.clip(f1 * 0.6 + f2 * 0.4, 0, 1)
    _save_pbr_set("dam_concrete_wet", diff, rough, h, strength=3.2)


def _make_hazard_yellow(res: int = 512) -> None:
    f = _fbm(res, seed=401, octaves=4, base_freq=6)
    scuff = _fbm(res, seed=402, octaves=5, base_freq=12)
    yy, xx = np.mgrid[0:res, 0:res]
    stripe = ((xx + yy) // 48) % 2 == 0
    diff = np.zeros((res, res, 3), dtype=np.float32)
    diff[:, :, 0] = np.where(stripe, 224 - f * 24, 34 + f * 16)
    diff[:, :, 1] = np.where(stripe, 178 - f * 24, 34 + f * 16)
    diff[:, :, 2] = np.where(stripe, 32 + f * 12, 32 + f * 14)
    wear = scuff > 0.72
    diff[wear] = [96, 94, 90]
    rough = np.where(wear, 0.85, 0.44 + f * 0.2)
    _save_pbr_set("hazard_yellow_stripe", diff, rough, 0.6 + 0.25 * f - 0.2 * wear, strength=2.0)


def _make_canvas_slate_orange(res: int = 512) -> None:
    f = _fbm(res, seed=501, octaves=4, base_freq=8)
    yy, xx = np.mgrid[0:res, 0:res]
    weave = (np.sin(xx * 1.1) * np.sin(yy * 1.1)) * 0.5 + 0.5
    diff = np.stack([72 + f * 18 + weave * 8, 82 + f * 18 + weave * 8, 94 + f * 20 + weave * 8], axis=-1)
    rough = np.clip(0.76 + f * 0.16, 0.65, 0.95)
    _save_pbr_set("canvas_slate", diff, rough, 0.4 + 0.35 * weave + 0.25 * f, strength=1.8)
    diff_o = np.stack([220 + f * 20 - weave * 10, 96 + f * 16 - weave * 8, 28 + f * 10], axis=-1)
    _save_pbr_set("rope_orange", diff_o, np.clip(0.72 + f * 0.2, 0.6, 0.95), 0.5 + 0.4 * weave, strength=2.4)


def _make_lemon_paint_and_blue_flood(res: int = 512) -> None:
    f = _fbm(res, seed=601, octaves=4, base_freq=8)
    diff_l = np.stack([228 + f * 18, 212 + f * 20, 62 + f * 18], axis=-1)
    _save_pbr_set("lemon_survey_paint", diff_l, np.clip(0.42 + f * 0.22, 0.3, 0.72), f * 0.5, strength=1.4)
    diff_b = np.stack([36 + f * 16, 108 + f * 24, 174 + f * 28], axis=-1)
    _save_pbr_set("lake_blue_painted", diff_b, np.clip(0.46 + f * 0.22, 0.3, 0.78), f * 0.55, strength=1.6)
    diff_p = np.stack([186 + f * 24, 34 + f * 16, 36 + f * 16], axis=-1)
    _save_pbr_set("resort_red_canvas", diff_p, np.clip(0.74 + f * 0.18, 0.6, 0.95), f * 0.6, strength=1.8)


def _make_decals() -> None:
    # 1. Gauge board with climbing blue flood ticks (C1)
    im = Image.new("RGB", (512, 1024), (218, 214, 200))
    d = ImageDraw.Draw(im)
    f_big = _font(44)
    f_sm = _font(28)
    d.rectangle([18, 18, 494, 1006], outline=(40, 52, 64), width=8)
    d.text((70, 38), "LAKE VELA", fill=(28, 66, 118), font=f_big)
    d.text((88, 92), "FLOOD GAUGE", fill=(40, 48, 56), font=f_sm)
    for i in range(0, 11):
        y = 940 - i * 74
        is_major = i % 2 == 0
        col = (26, 98, 178) if i < 7 else (188, 44, 38)
        d.line([48, y, 220 if is_major else 150, y], fill=col, width=10 if is_major else 5)
        if is_major:
            d.text((240, y - 22), f"{148 + i} m", fill=col, font=f_big)
    im.save(TEX13_DIR / "decal_c1_flood_gauge.png")

    # 2. Rotating room digit 6 / 9 (C2)
    im = Image.new("RGB", (512, 512), (232, 224, 204))
    d = ImageDraw.Draw(im)
    d.rectangle([16, 16, 496, 496], outline=(54, 48, 42), width=14)
    d.text((150, 62), "6", fill=(26, 32, 38), font=_font(330))
    d.line([160, 430, 352, 430], fill=(176, 48, 38), width=14)
    im.save(TEX13_DIR / "decal_c2_room_digit_69.png")

    # 3. "STILL EIGHT" test board (D1)
    im = Image.new("RGB", (1024, 512), (46, 52, 50))
    d = ImageDraw.Draw(im)
    d.rectangle([16, 16, 1008, 496], outline=(206, 186, 128), width=10)
    d.text((112, 86), "STILL EIGHT", fill=(236, 228, 202), font=_font(112))
    for i in range(8):
        cx = 128 + i * 110
        d.ellipse([cx - 28, 300, cx + 28, 356], fill=(224, 182, 42) if i < 4 else (218, 212, 198), outline=(22, 24, 22), width=4)
    d.text((178, 392), "TEST DRUMS 4 + 4  //  RETURN BELL INDEPENDENT", fill=(196, 206, 194), font=_font(28))
    im.save(TEX13_DIR / "decal_d1_still_eight.png")

    # 4. Red emergency stripe wipe-mask (S23)
    im = Image.new("RGB", (1024, 512), (208, 216, 218))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 170, 1024, 340], fill=(196, 36, 34))
    d.rectangle([0, 170, 1024, 182], fill=(242, 236, 228))
    d.rectangle([0, 328, 1024, 340], fill=(242, 236, 228))
    d.text((140, 212), "SPILL EMERGENCY  //  RETREAT LINE", fill=(248, 242, 232), font=_font(44))
    im.save(TEX13_DIR / "decal_s23_red_stripe.png")

    # 5. Painted frog decal (E4)
    im = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    g = (62, 168, 88, 235)
    gd = (34, 98, 48, 245)
    d.ellipse([156, 180, 356, 340], fill=g, outline=gd, width=8)
    d.ellipse([172, 130, 238, 196], fill=g, outline=gd, width=6)
    d.ellipse([274, 130, 340, 196], fill=g, outline=gd, width=6)
    d.ellipse([194, 150, 218, 174], fill=(240, 244, 212, 255))
    d.ellipse([296, 150, 320, 174], fill=(240, 244, 212, 255))
    d.ellipse([202, 156, 212, 166], fill=(18, 24, 18, 255))
    d.ellipse([304, 156, 314, 166], fill=(18, 24, 18, 255))
    d.arc([110, 260, 210, 390], 110, 290, fill=gd, width=18)
    d.arc([302, 260, 402, 390], 250, 70, fill=gd, width=18)
    im.save(TEX13_DIR / "decal_e4_painted_frog.png")

    # 6. Fresh white handprint decal (B09 hopper lip)
    im = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    w = (242, 244, 240, 230)
    d.ellipse([178, 230, 336, 410], fill=w)
    for fx, fy, rx, ry in [(166, 118, 24, 74), (218, 86, 24, 86), (272, 92, 24, 84), (324, 128, 22, 68), (118, 246, 32, 62)]:
        d.ellipse([fx - rx, fy - ry // 2, fx + rx, fy + ry], fill=w)
    im = im.filter(ImageFilter.GaussianBlur(radius=1.2))
    im.save(TEX13_DIR / "decal_b09_white_handprint.png")

    # 7. Depth tile numbers 1..4 (B05)
    for lane in range(1, 5):
        im = Image.new("RGB", (512, 512), (222, 226, 224))
        d = ImageDraw.Draw(im)
        d.rectangle([20, 20, 492, 492], outline=(176, 42, 38), width=18)
        d.text((178, 68), str(lane), fill=(176, 42, 38), font=_font(270))
        d.text((92, 386), f"DEPTH {1.2 + lane * 0.4:.1f} M", fill=(36, 52, 62), font=_font(46))
        im.save(TEX13_DIR / f"decal_b05_lane_{lane}.png")

    # 8. Relief / Survey map overlay (E02 / C3)
    im = Image.new("RGB", (512, 512), (228, 218, 192))
    d = ImageDraw.Draw(im)
    for r in range(40, 240, 32):
        d.ellipse([256 - r, 256 - int(r * 0.72), 256 + r, 256 + int(r * 0.72)], outline=(96, 84, 62), width=3)
    d.line([60, 420, 440, 120], fill=(184, 46, 38), width=6)
    d.text((40, 26), "SURVEY // LONG NOON", fill=(48, 42, 32), font=_font(32))
    im.save(TEX13_DIR / "decal_survey_map.png")

    # 9. Muster / Certificate board (D1 / M38D)
    im = Image.new("RGB", (512, 512), (214, 210, 198))
    d = ImageDraw.Draw(im)
    d.rectangle([18, 18, 494, 494], outline=(42, 48, 52), width=10)
    d.text((52, 44), "MUSTER PLAN", fill=(28, 34, 38), font=_font(48))
    for i in range(6):
        y = 136 + i * 54
        d.rectangle([48, y, 464, y + 36], fill=(186, 192, 186), outline=(72, 78, 72), width=2)
        d.text((64, y + 4), f"GROUP {i + 1}:  8  /  8  VERIFIED", fill=(32, 38, 34), font=_font(24))
    im.save(TEX13_DIR / "decal_d1_muster_board.png")

    # 10. Long Noon stone inscription (E2)
    im = Image.new("RGB", (512, 256), (206, 204, 196))
    d = ImageDraw.Draw(im)
    d.rectangle([12, 12, 500, 244], outline=(84, 82, 76), width=8)
    d.text((56, 72), "LONG NOON", fill=(54, 52, 48), font=_font(64))
    d.text((104, 158), "ZERO SHADOW  //  R05", fill=(78, 76, 68), font=_font(28))
    im.save(TEX13_DIR / "decal_e2_long_noon.png")

    # 11. Choir falling red needle / white bars face (B08)
    im = Image.new("RGB", (512, 512), (26, 28, 30))
    d = ImageDraw.Draw(im)
    for i in range(8):
        x = 56 + i * 54
        d.rectangle([x, 96, x + 28, 416], fill=(238, 240, 236))
    d.line([64, 140, 448, 360], fill=(224, 42, 38), width=20)
    d.ellipse([236, 230, 276, 270], fill=(224, 42, 38))
    im.save(TEX13_DIR / "decal_b08_choir_bars.png")


def generate_all() -> None:
    _make_pool_tile(512)
    _make_chalk_limestone(512)
    _make_dam_concrete_wet(512)
    _make_hazard_yellow(512)
    _make_canvas_slate_orange(512)
    _make_lemon_paint_and_blue_flood(512)
    _make_decals()
    print(f"Generated Phase 13 textures in {TEX13_DIR}")


if __name__ == "__main__":
    generate_all()
