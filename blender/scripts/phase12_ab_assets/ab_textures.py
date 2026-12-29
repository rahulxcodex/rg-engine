#!/usr/bin/env python3
"""Generate custom high-res PBR image textures, decals, signs & VFX flipbooks for Phase 12 (Districts A & B).

All generated images are stored under blender/textures/phase12/ and referenced by GLB exports
so every material complies with the ART_BIBLE.md image-backed PBR contract.
"""
from __future__ import annotations

import math
import random
from pathlib import Path
from typing import Tuple

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
OUT_DIR = REPO_ROOT / "blender" / "textures" / "phase12"
VFX_DIR = REPO_ROOT / "blender" / "exports" / "phase12_ab_assets" / "vfx_textures"
OUT_DIR.mkdir(parents=True, exist_ok=True)
VFX_DIR.mkdir(parents=True, exist_ok=True)


def _font(size: int, bold: bool = False) -> ImageFont.ImageFont:
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
    ]
    for c in candidates:
        if Path(c).exists():
            return ImageFont.truetype(c, size)
    return ImageFont.load_default()


def _noise(h: int, w: int, seed: int = 1, blur: float = 2.0) -> np.ndarray:
    rng = np.random.default_rng(seed)
    arr = rng.random((h, w), dtype=np.float32)
    img = Image.fromarray((arr * 255).astype(np.uint8), mode="L")
    if blur > 0:
        img = img.filter(ImageFilter.GaussianBlur(blur))
    out = np.asarray(img, dtype=np.float32) / 255.0
    mn, mx = float(out.min()), float(out.max())
    if mx > mn:
        out = (out - mn) / (mx - mn)
    return out


def _height_to_normal(height: np.ndarray, strength: float = 3.0) -> Image.Image:
    dy = np.gradient(height, axis=0) * strength
    dx = np.gradient(height, axis=1) * strength
    nz = np.ones_like(height)
    norm = np.sqrt(dx * dx + dy * dy + nz * nz) + 1e-8
    nx = (-dx / norm) * 0.5 + 0.5
    ny = (dy / norm) * 0.5 + 0.5
    nz = (nz / norm) * 0.5 + 0.5
    rgb = np.stack([nx, ny, nz], axis=-1)
    return Image.fromarray(np.clip(rgb * 255.0, 0, 255).astype(np.uint8), mode="RGB")


def _save_pbr_pair(name: str, color: Image.Image, rough: np.ndarray, height: np.ndarray, normal_strength: float = 2.8) -> None:
    color.save(OUT_DIR / f"{name}_diff.png")
    Image.fromarray(np.clip(rough * 255.0, 0, 255).astype(np.uint8), mode="L").save(OUT_DIR / f"{name}_rough.png")
    _height_to_normal(height, strength=normal_strength).save(OUT_DIR / f"{name}_nor.png")


def make_hazard_stripe() -> None:
    w, h = 512, 512
    img = Image.new("RGB", (w, h), (195, 148, 36))
    dr = ImageDraw.Draw(img)
    stripe = 64
    for x in range(-h, w + h, stripe * 2):
        dr.polygon([(x, 0), (x + stripe, 0), (x + stripe - h, h), (x - h, h)], fill=(34, 36, 38))
    n = _noise(h, w, 10, 1.5)
    n_fine = _noise(h, w, 11, 0.4)
    arr = np.asarray(img, dtype=np.float32) / 255.0
    chip = np.clip((n * 0.7 + n_fine * 0.3 - 0.58) * 3.5, 0.0, 1.0)
    steel = np.array([0.36, 0.37, 0.38], dtype=np.float32)
    arr = arr * (1.0 - 0.55 * chip[..., None]) + steel * (0.55 * chip[..., None])
    arr *= (0.82 + 0.25 * n[..., None])
    rough = 0.55 + 0.28 * n - 0.25 * chip
    _save_pbr_pair("hazard_stripe", Image.fromarray(np.clip(arr * 255, 0, 255).astype(np.uint8)), np.clip(rough, 0.25, 0.92), 1.0 - chip * 0.6, 3.0)


def make_snow_frost() -> None:
    w, h = 512, 512
    n1 = _noise(h, w, 20, 6.0)
    n2 = _noise(h, w, 21, 1.5)
    n3 = _noise(h, w, 22, 0.3)
    ht = n1 * 0.6 + n2 * 0.3 + n3 * 0.1
    r = 0.80 + 0.14 * ht
    g = 0.83 + 0.13 * ht
    b = 0.88 + 0.11 * ht
    rgb = np.stack([r, g, b], axis=-1)
    rough = 0.68 + 0.24 * (1.0 - n3)
    _save_pbr_pair("snow_frost", Image.fromarray(np.clip(rgb * 255, 0, 255).astype(np.uint8)), np.clip(rough, 0.4, 0.95), ht, 2.2)


def make_charred_wood_bark() -> None:
    w, h = 512, 512
    n1 = _noise(h, w, 30, 3.0)
    yy, xx = np.mgrid[0:h, 0:w]
    fissure = (np.sin(xx * 0.18 + n1 * 5.0) * 0.5 + 0.5) ** 2.2
    n2 = _noise(h, w, 31, 0.7)
    ht = fissure * 0.72 + n2 * 0.28
    # Charred black-brown ridges with subtle ash grey highlights
    ash = np.clip((n1 - 0.65) * 3.0, 0.0, 1.0)
    c = np.zeros((h, w, 3), dtype=np.float32)
    c[..., 0] = 0.08 + 0.10 * ht + 0.18 * ash
    c[..., 1] = 0.07 + 0.08 * ht + 0.17 * ash
    c[..., 2] = 0.06 + 0.07 * ht + 0.16 * ash
    rough = 0.84 + 0.12 * n2
    _save_pbr_pair("charred_bark", Image.fromarray(np.clip(c * 255, 0, 255).astype(np.uint8)), np.clip(rough, 0.7, 0.98), ht, 5.5)


def make_scorched_ash_ground() -> None:
    w, h = 512, 512
    n1 = _noise(h, w, 40, 5.0)
    n2 = _noise(h, w, 41, 1.0)
    ht = n1 * 0.55 + n2 * 0.45
    c = np.zeros((h, w, 3), dtype=np.float32)
    c[..., 0] = 0.14 + 0.18 * ht
    c[..., 1] = 0.13 + 0.16 * ht
    c[..., 2] = 0.12 + 0.14 * ht
    ember = np.clip((n2 - 0.90) * 8.0, 0.0, 1.0)
    c[..., 0] += ember * 0.35
    c[..., 1] += ember * 0.12
    rough = 0.88 + 0.10 * (1.0 - n2)
    _save_pbr_pair("scorched_ash", Image.fromarray(np.clip(c * 255, 0, 255).astype(np.uint8)), np.clip(rough, 0.75, 0.99), ht, 4.0)


def make_plum_quilted_fabric() -> None:
    """For IC47 Quilted Jacket — plum diamond panels with subtle stitch grooves."""
    w, h = 512, 512
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    period = 64.0
    u = ((xx + yy) % period) / period
    v = ((xx - yy + 4096.0) % period) / period
    du = np.minimum(u, 1.0 - u) * 2.0
    dv = np.minimum(v, 1.0 - v) * 2.0
    puff = np.sqrt(np.clip(du * dv, 0.0, 1.0))
    seam = np.clip(1.0 - np.minimum(du, dv) * 9.0, 0.0, 1.0)
    n = _noise(h, w, 50, 0.6)
    ht = puff * 0.85 + n * 0.15
    c = np.zeros((h, w, 3), dtype=np.float32)
    c[..., 0] = (0.37 + 0.07 * puff) * (1.0 - 0.35 * seam) + 0.03 * n
    c[..., 1] = (0.20 + 0.05 * puff) * (1.0 - 0.35 * seam) + 0.02 * n
    c[..., 2] = (0.26 + 0.06 * puff) * (1.0 - 0.35 * seam) + 0.02 * n
    rough = 0.78 + 0.14 * n
    _save_pbr_pair("plum_quilted", Image.fromarray(np.clip(c * 255, 0, 255).astype(np.uint8)), np.clip(rough, 0.65, 0.95), ht, 5.0)


def make_brass_copper_steel_pbr() -> None:
    """Image-backed subtle brushed metallic maps so even metals carry real textures."""
    specs = [
        ("brass_aged", (0.76, 0.60, 0.28), 0.30, 0.18, 61),
        ("copper_aged", (0.69, 0.41, 0.25), 0.34, 0.20, 62),
        ("copper_patina", (0.44, 0.48, 0.38), 0.56, 0.22, 63),
        ("gunmetal_dark", (0.20, 0.22, 0.24), 0.38, 0.18, 64),
        ("amber_resin", (0.74, 0.42, 0.10), 0.18, 0.12, 65),
        ("felt_faded_green", (0.34, 0.42, 0.33), 0.90, 0.08, 66),
        ("cream_lining", (0.82, 0.78, 0.70), 0.86, 0.10, 67),
        ("chalk_dust_floor", (0.78, 0.77, 0.72), 0.92, 0.08, 68),
        ("ochre_fin", (0.76, 0.56, 0.20), 0.58, 0.14, 69),
    ]
    for name, base, rbase, rvar, seed in specs:
        w, h = 512, 512
        n1 = _noise(h, w, seed, 3.0)
        n2 = _noise(h, w, seed + 100, 0.5)
        yy, xx = np.mgrid[0:h, 0:w]
        brush = np.sin(yy * 0.6 + n1 * 4.0) * 0.5 + 0.5
        ht = n1 * 0.5 + n2 * 0.35 + brush * 0.15
        rgb = np.zeros((h, w, 3), dtype=np.float32)
        for i in range(3):
            rgb[..., i] = base[i] * (0.80 + 0.34 * ht)
        rough = np.clip(rbase + (n2 - 0.5) * rvar + (1.0 - n1) * 0.08, 0.08, 0.98)
        _save_pbr_pair(name, Image.fromarray(np.clip(rgb * 255, 0, 255).astype(np.uint8)), rough, ht, 2.2)


def make_story_signs_and_decals() -> None:
    # 1. Wayfinding signboards & painted arrows
    signs = [
        ("sign_a1_extractor", "A1 · EXTRACTOR STAIRS", "↑ RIDGE LIFT  |  ← E4 DRY SHAFT", (42, 54, 48), (228, 224, 210), (226, 91, 32)),
        ("sign_a2_gallery", "A2 · GALLERY GRILLE", "TOKEN SLOT · 160m LIFT BASE", (36, 40, 44), (230, 226, 214), (200, 156, 72)),
        ("sign_a3_shelter", "A3 · RIDGE SHELTER", "225m · 24-BED ANNEX · SAFE", (44, 62, 56), (232, 228, 218), (226, 91, 32)),
        ("sign_a4_listening", "A4 · LISTENING POST", "SERVICE CABIN → B1 HIGH PATH", (48, 52, 56), (228, 224, 214), (226, 91, 32)),
        ("sign_a5_fan_hut", "A5 · FAN HUT", "SPARE FILTER · OUTPOST", (60, 44, 38), (228, 222, 210), (226, 91, 32)),
        ("sign_b1_chair", "B1 · CHAIR STATION", "LOADING BAY  ↑ B2 LOOKOUT", (46, 52, 46), (228, 224, 212), (226, 91, 32)),
        ("sign_b2_lookout", "B2 · LOOKOUT TOWER", "FIRE STAIRS · SIGNAL BEACON", (46, 56, 48), (232, 228, 216), (226, 91, 32)),
        ("sign_b3_studio", "B3 · RADIO STUDIO", "DOUBLE GLASS · ON AIR", (58, 42, 34), (232, 226, 212), (220, 148, 48)),
        ("sign_b4_firebreak", "B4 · FIREBREAK", "HORNS 1–3 · LIMESTONE BOWL", (48, 42, 38), (232, 224, 208), (226, 91, 32)),
        ("sign_b5_needle_hut", "B5 · NEEDLE HUT", "BOLTS · PINE SHELF · OUTPOST", (52, 56, 44), (228, 224, 212), (226, 91, 32)),
        ("sign_return_arrow", "RETURN ⟶", "A3 / B2 REFUGE", (34, 36, 38), (234, 230, 220), (226, 91, 32)),
    ]
    f_big = _font(38, bold=True)
    f_sm = _font(24, bold=False)
    for name, title, sub, bg, fg, accent in signs:
        img = Image.new("RGB", (640, 256), bg)
        dr = ImageDraw.Draw(img)
        dr.rectangle([10, 10, 630, 246], outline=accent, width=6)
        dr.rectangle([10, 10, 630, 34], fill=accent)
        dr.text((34, 66), title, fill=fg, font=f_big)
        dr.text((34, 142), sub, fill=(204, 198, 184), font=f_sm)
        dr.polygon([(550, 148), (595, 168), (550, 188)], fill=accent)
        n = _noise(256, 640, hash(name) & 0xFFFF, 1.2)
        arr = np.asarray(img, dtype=np.float32) * (0.76 + 0.30 * n[..., None])
        Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8)).save(OUT_DIR / f"{name}.png")

    # 2. PA Horn Number Cards (1, 2, 3, A4, B3)
    for lbl in ("1", "2", "3", "A4", "B3"):
        img = Image.new("RGB", (256, 256), (216, 210, 196))
        dr = ImageDraw.Draw(img)
        dr.rectangle([12, 12, 244, 244], outline=(226, 91, 32), width=10)
        dr.text((76 if len(lbl) == 1 else 44, 62), lbl, fill=(28, 30, 32), font=_font(118, bold=True))
        img.save(OUT_DIR / f"horn_num_{lbl}.png")

    # 3. Organic dusty chalk scuff decal (transparent RGBA for R06 short-caster chair)
    img = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    dr = ImageDraw.Draw(img)
    rng_ch = random.Random(305)
    for seg in range(42):
        a0 = 0.2 + seg * 0.12 + rng_ch.uniform(-0.04, 0.04)
        a1 = a0 + rng_ch.uniform(0.06, 0.14)
        rr = 175 + rng_ch.gauss(0, 14)
        if rng_ch.random() < 0.78:
            pts = [(256 + math.cos(a) * rr, 256 + math.sin(a) * rr) for a in (a0, (a0 + a1) * 0.5, a1)]
            al = rng_ch.randint(55, 165)
            dr.line(pts, fill=(224, 220, 208, al), width=rng_ch.randint(4, 13))
    # Dusty chatter flecks & scuff tail toward recess
    for _ in range(260):
        ang = rng_ch.uniform(0.1, 5.2)
        rr = 175 + rng_ch.gauss(0, 26)
        px = 256 + math.cos(ang) * rr
        py = 256 + math.sin(ang) * rr
        r_d = rng_ch.uniform(1.0, 3.8)
        dr.ellipse([px - r_d, py - r_d, px + r_d, py + r_d], fill=(228, 224, 212, rng_ch.randint(40, 150)))
    img.filter(ImageFilter.GaussianBlur(1.1)).save(OUT_DIR / "decal_chalk_scuff.png")

    # 3b. Empty Recess decal (for R06 & R09)
    rec = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    drr = ImageDraw.Draw(rec)
    drr.ellipse([116, 116, 396, 396], fill=(28, 28, 30, 235), outline=(182, 174, 156, 220), width=14)
    drr.ellipse([148, 148, 364, 364], fill=(16, 16, 18, 245), outline=(226, 91, 32, 190), width=6)
    # Angular wedge notch matching R00 shard profile
    drr.polygon([(256, 178), (328, 298), (184, 298)], fill=(42, 44, 46, 255), outline=(196, 188, 170, 200))
    rec.filter(ImageFilter.GaussianBlur(0.8)).save(OUT_DIR / "decal_empty_recess.png")

    # 4. Roofer's apology note (B2 Lookout local joke)
    img = Image.new("RGB", (512, 640), (222, 212, 186))
    dr = ImageDraw.Draw(img)
    dr.rectangle([16, 16, 496, 624], outline=(120, 108, 86), width=4)
    lines = [
        "ROOFER'S NOTE",
        "----------------",
        "Sorry about the 3rd",
        "weather vane.",
        "Bolt sheared in the",
        "October squall.",
        "It points down at",
        "this note now.",
        "Leave a tin if you",
        "brought a wrench.",
        "",
        "   - M. K.",
    ]
    y = 48
    for i, ln in enumerate(lines):
        dr.text((48, y), ln, fill=(38, 34, 30), font=_font(36 if i == 0 else 28, bold=(i == 0)))
        y += 44
    img.save(OUT_DIR / "note_roofer_apology.png")

    # 5. S20 Waveform cards with identical bird marks
    for idx, label in ((1, "S20 · REF 00:60"), (2, "S20 · ALT 00:60")):
        img = Image.new("RGB", (640, 320), (226, 220, 204))
        dr = ImageDraw.Draw(img)
        dr.rectangle([8, 8, 632, 312], outline=(52, 56, 58), width=4)
        dr.text((24, 18), label, fill=(36, 38, 42), font=_font(26, bold=True))
        mid = 180
        dr.line([(24, mid), (616, mid)], fill=(120, 120, 110), width=2)
        rng = random.Random(100 if idx == 1 else 101)
        pts = []
        for x in range(28, 612, 4):
            t = (x - 28) / 584.0
            amp = 16.0 + rng.random() * 24.0
            if 0.34 < t < 0.39 or 0.66 < t < 0.71:
                amp = 76.0  # identical bird marks!
            elif idx == 2 and 0.48 < t < 0.56:
                amp = 62.0  # subtle altered horn phrase
            pts.append((x, mid + math.sin(x * 0.35) * amp))
        dr.line(pts, fill=(32, 44, 52), width=3)
        # Highlight identical bird marks in rescue orange
        for bx in (225, 412):
            dr.ellipse([bx - 16, mid - 92, bx + 16, mid - 62], outline=(226, 91, 32), width=4)
        img.save(OUT_DIR / f"s20_waveform_card_{idx}.png")

    # 6. B04 Deer Canvas painting (wildlife painter cabin)
    img = Image.new("RGB", (512, 640), (192, 178, 152))
    dr = ImageDraw.Draw(img)
    dr.rectangle([0, 0, 512, 260], fill=(122, 134, 144))
    dr.polygon([(0, 260), (140, 180), (290, 240), (410, 160), (512, 230), (512, 340), (0, 340)], fill=(72, 82, 74))
    dr.rectangle([0, 340, 512, 640], fill=(64, 56, 48))
    dr.polygon([(180, 640), (245, 340), (295, 340), (410, 640)], fill=(96, 88, 76))
    # Stylized standing deer silhouette
    dr.ellipse([210, 355, 320, 410], fill=(116, 86, 58))
    dr.polygon([(295, 365), (328, 305), (346, 312), (322, 382)], fill=(116, 86, 58))
    for lx in (226, 248, 290, 308):
        dr.line([(lx, 405), (lx - 4, 495)], fill=(86, 62, 42), width=8)
    dr.line([(332, 306), (350, 268)], fill=(210, 198, 170), width=5)
    dr.line([(332, 306), (318, 272)], fill=(210, 198, 170), width=5)
    img.filter(ImageFilter.GaussianBlur(1.2)).save(OUT_DIR / "canvas_b04_deer.png")

    # 7. B06 Scorched Slate
    img = Image.new("RGB", (512, 384), (36, 38, 40))
    dr = ImageDraw.Draw(img)
    dr.rectangle([14, 14, 498, 370], outline=(102, 92, 78), width=12)
    for y in range(44, 90, 14):
        dr.line([(20, y), (492, y - 16)], fill=(212, 208, 198), width=5)
    dr.text((48, 130), "B3 · ALT ENTRY", fill=(218, 214, 204), font=_font(44, bold=True))
    dr.text((48, 200), "REAR BOOTH HATCH", fill=(200, 190, 172), font=_font(32, bold=False))
    dr.text((48, 265), "TAKE 04 · ROOM TONE", fill=(226, 91, 32), font=_font(28, bold=True))
    img.save(OUT_DIR / "b06_scorched_slate.png")

    # 8. B2 Map case top (Karst contours)
    img = Image.new("RGB", (640, 480), (206, 198, 178))
    dr = ImageDraw.Draw(img)
    for r in range(30, 320, 28):
        dr.ellipse([320 - r, 240 - int(r * 0.65), 320 + r, 240 + int(r * 0.65)], outline=(124, 114, 92), width=2)
    dr.line([(80, 120), (540, 360)], fill=(226, 91, 32), width=5)
    dr.text((34, 26), "PINE LINE · B1–B4 TOPO", fill=(36, 40, 38), font=_font(28, bold=True))
    for lx, ly, nm in ((120, 140, "B1"), (270, 220, "B2"), (420, 180, "B3"), (510, 335, "B4")):
        dr.ellipse([lx - 8, ly - 8, lx + 8, ly + 8], fill=(226, 91, 32))
        dr.text((lx + 12, ly - 14), nm, fill=(28, 30, 32), font=_font(24, bold=True))
    img.save(OUT_DIR / "b2_map_case.png")

    # 9. IC64 Brass range plate (3 frost-white steps)
    img = Image.new("RGB", (256, 256), (192, 152, 72))
    dr = ImageDraw.Draw(img)
    dr.rectangle([16, 16, 240, 240], outline=(84, 62, 24), width=8)
    for i, (y, lbl) in enumerate(((46, "50m"), (108, "98m"), (170, "128m"))):
        dr.rectangle([38, y, 218, y + 40], fill=(230, 236, 240))
        dr.text((78, y + 4), lbl, fill=(32, 36, 40), font=_font(28, bold=True))
    img.save(OUT_DIR / "ic64_range_plate.png")

    # 10. Pale-ear hind coat variant derived from coat_deer.png
    deer_src = REPO_ROOT / "blender" / "textures" / "phase08" / "coat_deer.png"
    if deer_src.exists():
        im = Image.open(deer_src).convert("RGB")
        arr = np.asarray(im, dtype=np.float32) / 255.0
        # Slightly softer lighter tawny coat + pale frost-white ear tip accent zone
        h, w, _ = arr.shape
        arr = np.clip(arr * np.array([1.06, 1.05, 1.02], dtype=np.float32) + 0.03, 0.0, 1.0)
        # Pale ear tips mapped in upper corner bands
        yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
        mask = np.exp(-((yy / h - 0.10) ** 2 / 0.008)) * np.exp(-((xx / w - 0.85) ** 2 / 0.02))
        arr = arr * (1.0 - 0.72 * mask[..., None]) + np.array([0.92, 0.90, 0.85]) * (0.72 * mask[..., None])
        Image.fromarray((arr * 255).astype(np.uint8)).save(OUT_DIR / "coat_deer_hind_pale_ear.png")


def make_equipment_pbr_maps() -> None:
    """Dedicated seamless PBR textures for high-craft Phase 12 equipment Iteration 2."""
    w, h = 512, 512
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)

    # 1. Smooth continuous walnut/birch gunstock grain (NO deck planks!)
    n1 = _noise(h, w, 501, 6.0)
    n2 = _noise(h, w, 502, 1.2)
    rings = np.sin(xx * 0.055 + n1 * 7.5 + np.sin(yy * 0.015) * 2.2) * 0.5 + 0.5
    fine_grain = np.sin(xx * 0.42 + n2 * 3.0) * 0.5 + 0.5
    ht_w = rings * 0.62 + fine_grain * 0.23 + n2 * 0.15
    wal = np.zeros((h, w, 3), dtype=np.float32)
    wal[..., 0] = 0.24 + 0.17 * ht_w
    wal[..., 1] = 0.14 + 0.11 * ht_w
    wal[..., 2] = 0.08 + 0.07 * ht_w
    _save_pbr_pair("stock_walnut", Image.fromarray(np.clip(wal * 255, 0, 255).astype(np.uint8)), np.clip(0.42 + 0.16 * (1.0 - ht_w), 0.28, 0.72), ht_w, 1.4)

    # 2. Tight olive woven military webbing strap
    warp = (np.sin(xx * 0.78) * 0.5 + 0.5)
    weft = (np.sin(yy * 0.95 + ((xx // 8) % 2) * math.pi) * 0.5 + 0.5)
    n_wb = _noise(h, w, 503, 0.6)
    ht_wb = 0.55 * np.maximum(warp, weft * 0.85) + 0.25 * (warp * weft) + 0.20 * n_wb
    web = np.zeros((h, w, 3), dtype=np.float32)
    web[..., 0] = 0.22 + 0.13 * ht_wb
    web[..., 1] = 0.26 + 0.14 * ht_wb
    web[..., 2] = 0.16 + 0.10 * ht_wb
    _save_pbr_pair("webbing_olive", Image.fromarray(np.clip(web * 255, 0, 255).astype(np.uint8)), np.clip(0.84 + 0.12 * n_wb, 0.70, 0.96), ht_wb, 3.2)

    # 3. Muted slate-plum/brown corduroy collar ribs (IC47)
    rib = (np.sin(xx * 0.52) * 0.5 + 0.5) ** 1.4
    n_cd = _noise(h, w, 504, 0.7)
    ht_cd = rib * 0.78 + n_cd * 0.22
    cord = np.zeros((h, w, 3), dtype=np.float32)
    cord[..., 0] = 0.20 + 0.12 * ht_cd
    cord[..., 1] = 0.16 + 0.09 * ht_cd
    cord[..., 2] = 0.15 + 0.08 * ht_cd
    _save_pbr_pair("corduroy_muted", Image.fromarray(np.clip(cord * 255, 0, 255).astype(np.uint8)), np.clip(0.86 + 0.10 * (1.0 - rib), 0.74, 0.98), ht_cd, 4.0)

    # 4. Crisp rich saddle leather with subtle grain & edge darkening (IC45/IC43)
    nl1 = _noise(h, w, 505, 4.0)
    nl2 = _noise(h, w, 506, 0.8)
    pebble = (np.sin(xx * 0.45 + nl2 * 6.0) * np.sin(yy * 0.45 + nl1 * 5.0)) * 0.5 + 0.5
    ht_l = nl1 * 0.40 + nl2 * 0.30 + pebble * 0.30
    lth = np.zeros((h, w, 3), dtype=np.float32)
    lth[..., 0] = 0.26 + 0.14 * ht_l
    lth[..., 1] = 0.15 + 0.09 * ht_l
    lth[..., 2] = 0.09 + 0.06 * ht_l
    _save_pbr_pair("leather_saddle", Image.fromarray(np.clip(lth * 255, 0, 255).astype(np.uint8)), np.clip(0.56 + 0.22 * (1.0 - nl2), 0.34, 0.84), ht_l, 2.2)

    # 5. Crisp brushed matte olive-grey painted horn steel (P10 PA horns, less bright copper!)
    nh1 = _noise(h, w, 507, 3.0)
    nh2 = _noise(h, w, 508, 0.6)
    ht_h = nh1 * 0.55 + nh2 * 0.45
    horn = np.zeros((h, w, 3), dtype=np.float32)
    horn[..., 0] = 0.38 + 0.14 * ht_h
    horn[..., 1] = 0.35 + 0.12 * ht_h
    horn[..., 2] = 0.29 + 0.10 * ht_h
    _save_pbr_pair("pa_horn_enamel", Image.fromarray(np.clip(horn * 255, 0, 255).astype(np.uint8)), np.clip(0.46 + 0.20 * (1.0 - nh1), 0.28, 0.72), ht_h, 1.4)

    # 6. Soft gunmetal (low-stipple brushed receiver steel for IC64)
    ng1 = _noise(h, w, 509, 5.0)
    brush_g = np.sin(yy * 0.35 + ng1 * 2.5) * 0.5 + 0.5
    ht_g = ng1 * 0.65 + brush_g * 0.35
    gm = np.zeros((h, w, 3), dtype=np.float32)
    gm[..., 0] = 0.18 + 0.08 * ht_g
    gm[..., 1] = 0.20 + 0.08 * ht_g
    gm[..., 2] = 0.22 + 0.09 * ht_g
    _save_pbr_pair("gunmetal_brushed", Image.fromarray(np.clip(gm * 255, 0, 255).astype(np.uint8)), np.clip(0.32 + 0.14 * (1.0 - brush_g), 0.20, 0.52), ht_g, 0.7)


def make_vegetation_cards() -> None:
    """Alpha-cutout textures for Reeds/Cattails & G07 Alt Vegetation with >=15% transparent headroom."""
    # Reeds & Cattails (graceful curved blades, >=16% headroom at top & >=8% margins at sides)
    w, h = 512, 512
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    dr = ImageDraw.Draw(img)
    rng = random.Random(77)
    for i in range(17):
        bx = 74 + i * 22 + rng.randint(-6, 6)
        top_x = max(48, min(w - 48, bx + rng.randint(-42, 42)))
        top_y = rng.randint(86, 210)  # >= 86px (~17%) transparent headroom
        ctrl_x = (bx + top_x) * 0.5 + rng.randint(-28, 28)
        ctrl_y = (h + top_y) * 0.52
        col = (rng.randint(76, 112), rng.randint(92, 124), rng.randint(46, 70), 255)
        steps = 16
        left_pts, right_pts = [], []
        for s in range(steps + 1):
            t = s / steps
            px = (1 - t) ** 2 * bx + 2 * (1 - t) * t * ctrl_x + t ** 2 * top_x
            py = (1 - t) ** 2 * (h - 2) + 2 * (1 - t) * t * ctrl_y + t ** 2 * top_y
            hw = 5.5 * (1.0 - t * 0.88)
            left_pts.append((px - hw, py))
            right_pts.append((px + hw, py))
        dr.polygon(left_pts + list(reversed(right_pts)), fill=col)
        if i % 3 == 1:
            t_c = 0.72
            cx = (1 - t_c) ** 2 * bx + 2 * (1 - t_c) * t_c * ctrl_x + t_c ** 2 * top_x
            cy = (1 - t_c) ** 2 * (h - 2) + 2 * (1 - t_c) * t_c * ctrl_y + t_c ** 2 * top_y
            dr.rounded_rectangle([cx - 8, cy - 32, cx + 8, cy + 28], radius=7, fill=(78, 46, 26, 255))
    img.save(OUT_DIR / "reeds_cattails_card.png")

    # G07 Alt Vegetation (frost-tipped hardy shrub with pointed leaflets & ~17% top headroom)
    img2 = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    dr2 = ImageDraw.Draw(img2)
    for i in range(28):
        ang = rng.uniform(-0.82, 0.82)
        length = rng.uniform(195, 365)
        x0, y0 = 256 + rng.randint(-38, 38), 500
        x1 = max(72, min(w - 72, x0 + math.sin(ang) * length))
        y1 = max(90, y0 - math.cos(ang) * length)
        dr2.line([(x0, y0), (x1, y1)], fill=(66, 52, 38, 255), width=4)
        for s in (0.24, 0.42, 0.58, 0.74, 0.89):
            lx = x0 + (x1 - x0) * s
            ly = y0 + (y1 - y0) * s
            for side in (-1, 1):
                la = ang + side * rng.uniform(0.65, 1.15)
                ll = rng.uniform(22, 38) * (1.0 - s * 0.25)
                lw = ll * 0.34
                dx, dy = math.sin(la), -math.cos(la)
                px, py = -dy, dx
                poly = [
                    (lx, ly),
                    (lx + dx * ll * 0.42 + px * lw, ly + dy * ll * 0.42 + py * lw),
                    (lx + dx * ll, ly + dy * ll),
                    (lx + dx * ll * 0.42 - px * lw, ly + dy * ll * 0.42 - py * lw),
                ]
                c = (rng.randint(72, 110), rng.randint(88, 118), rng.randint(52, 74), 255)
                if s > 0.72:
                    c = (rng.randint(152, 174), rng.randint(164, 180), rng.randint(148, 166), 255)
                dr2.polygon(poly, fill=c)
    img2.save(OUT_DIR / "g07_alt_vegetation_card.png")


def _fbm_3d_slice(size: int, z_t: float, seed: int = 10, octaves: int = 4) -> np.ndarray:
    """Smooth coherent tile-space multi-octave noise interpolated over time z_t in [0, 1]."""
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32) / float(size)
    acc = np.zeros((size, size), dtype=np.float32)
    amp = 0.55
    norm = 0.0
    for o in range(octaves):
        freq = 3.0 * (2.0 ** o)
        # Deterministic smooth trigonometric lattice advected smoothly by z_t
        px = xx * freq * math.tau + z_t * 2.4 * (o + 1) + rng.uniform(0, 6.28)
        py = yy * freq * math.tau - z_t * 1.8 * (o + 1) + rng.uniform(0, 6.28)
        ang = rng.uniform(0, math.pi)
        rx = px * math.cos(ang) - py * math.sin(ang)
        ry = px * math.sin(ang) + py * math.cos(ang)
        layer = (np.sin(rx + 0.65 * np.sin(ry * 0.9)) * np.cos(ry + 0.55 * np.cos(rx * 0.8))) * 0.5 + 0.5
        acc += layer * amp
        norm += amp
        amp *= 0.52
    return np.clip(acc / max(norm, 1e-6), 0.0, 1.0)


def _save_vfx_with_stats(img: Image.Image, out_path: Path, grid: Tuple[int, int]) -> None:
    import json
    img.save(out_path)
    arr = np.asarray(img)
    alpha = arr[..., 3] if arr.shape[-1] == 4 else np.full(arr.shape[:2], 255, dtype=np.uint8)
    gx, gy = grid
    cw, ch = arr.shape[1] // gx, arr.shape[0] // gy
    border_max = 0
    for r in range(gy):
        for c in range(gx):
            tile = alpha[r * ch : (r + 1) * ch, c * cw : (c + 1) * cw]
            border_max = max(border_max, int(tile[0, :].max()), int(tile[-1, :].max()), int(tile[:, 0].max()), int(tile[:, -1].max()))
    stats = {
        "file": out_path.name,
        "resolution": [arr.shape[1], arr.shape[0]],
        "mode": img.mode,
        "grid": list(grid),
        "alpha_min": int(alpha.min()),
        "alpha_max": int(alpha.max()),
        "tile_border_max_alpha": border_max,
        "size_kb": round(out_path.stat().st_size / 1024.0, 1),
    }
    out_path.with_suffix(".stats.json").write_text(json.dumps(stats, indent=2), encoding="utf-8")


def make_vfx_flipbooks() -> None:
    """Section 6 VFX textures (Iteration 2): smooth coherent FBM advection, zero border bleed, SDF waves, stats JSON."""
    sz = 1024
    cell = sz // 4
    yy, xx = np.mgrid[0:cell, 0:cell].astype(np.float32) / float(cell)
    # Safe tile-edge vignette: strictly 0.0 within 7% of every cell edge!
    edge_d = np.minimum(np.minimum(xx, 1.0 - xx), np.minimum(yy, 1.0 - yy))
    safe_mask = np.clip((edge_d - 0.07) / 0.14, 0.0, 1.0) ** 1.6

    # 1. 4x4 Limestone Dust / Falling Grit Flipbook (1024x1024, unpremultiplied RGBA)
    fb = np.zeros((sz, sz, 4), dtype=np.uint8)
    rng_grit = random.Random(205)
    # Persistent falling angular chips tracked smoothly across frames 0..15!
    chips = [
        (rng_grit.uniform(0.32, 0.68), rng_grit.uniform(0.16, 0.34), rng_grit.uniform(-0.22, 0.22), rng_grit.uniform(0.32, 0.56), rng_grit.uniform(0.008, 0.017), rng_grit.uniform(0, 6.28))
        for _ in range(34)
    ]
    for fy in range(4):
        for fx in range(4):
            idx = fy * 4 + fx
            t = idx / 15.0
            env_t = math.sin(t * math.pi) ** 0.72 if t > 0.0 else 0.0
            if idx == 0:
                env_t = 0.28
            elif idx == 15:
                env_t = 0.0
            # Coherent expanding billowing cloud advected downward
            cy = 0.30 + 0.32 * t
            rx = 0.16 + 0.22 * (t ** 0.75)
            ry = 0.14 + 0.24 * (t ** 0.78)
            dist = np.sqrt(((xx - 0.50) / rx) ** 2 + ((yy - cy) / ry) ** 2)
            cloud_env = np.clip(1.0 - dist, 0.0, 1.0) ** 1.5
            fbm = _fbm_3d_slice(cell, t * 0.85, seed=210, octaves=5)
            billow = np.clip((fbm - 0.22) * 1.45, 0.0, 1.0)
            alpha_f = np.clip(cloud_env * billow * env_t * 1.35 * safe_mask, 0.0, 0.92)
            # Soft directional self-shadowing (top-lit warm limestone chalk)
            shade = np.clip(0.76 + 0.24 * (1.0 - yy) + 0.16 * (fbm - 0.5), 0.58, 1.0)
            r_ch = np.clip(228.0 * shade, 0, 255)
            g_ch = np.clip(222.0 * shade, 0, 255)
            b_ch = np.clip(208.0 * shade, 0, 255)
            # Overlay sharp angular falling limestone chips with subtle vertical motion trail
            chip_img = Image.new("RGBA", (cell, cell), (0, 0, 0, 0))
            dr = ImageDraw.Draw(chip_img)
            if idx < 15:
                chip_a = int(235 * (1.0 - max(0.0, (t - 0.55) / 0.45)))
                for x0, y0, vx, vy, cr, rot0 in chips:
                    px = (x0 + vx * t) * cell
                    py = (y0 + vy * t) * cell
                    if not (cell * 0.09 < px < cell * 0.91 and cell * 0.09 < py < cell * 0.91):
                        continue
                    r_px = cr * cell
                    rot = rot0 + t * 5.0
                    poly = [
                        (px + math.cos(rot + k * 1.57 + 0.2 * (k % 2)) * r_px, py + math.sin(rot + k * 1.57) * r_px * 1.35)
                        for k in range(4)
                    ]
                    dr.polygon(poly, fill=(242, 238, 226, chip_a))
            ca = np.asarray(chip_img, dtype=np.float32) / 255.0
            out_a = np.clip(alpha_f + ca[..., 3] * (1.0 - alpha_f), 0.0, 1.0) * safe_mask
            # Unpremultiplied clean chalk RGB (never dark fringe!)
            tile_rgba = np.zeros((cell, cell, 4), dtype=np.uint8)
            tile_rgba[..., 0] = r_ch.astype(np.uint8)
            tile_rgba[..., 1] = g_ch.astype(np.uint8)
            tile_rgba[..., 2] = b_ch.astype(np.uint8)
            tile_rgba[..., 3] = np.clip(out_a * 255.0, 0, 255).astype(np.uint8)
            fb[fy * cell : (fy + 1) * cell, fx * cell : (fx + 1) * cell] = tile_rgba
    _save_vfx_with_stats(Image.fromarray(fb, mode="RGBA"), VFX_DIR / "VFX_Limestone_Dust_Grit_4x4.png", (4, 4))

    # 2. 4x4 Frost / Cold Breath Mist Flipbook (1024x1024, high dynamic range, coherent wispy tendrils)
    fb2 = np.zeros((sz, sz, 4), dtype=np.uint8)
    for fy in range(4):
        for fx in range(4):
            idx = fy * 4 + fx
            t = idx / 15.0
            # Monotonic smooth fade-in -> bright peak -> clean fade-out to zero at frame 15
            env_t = (math.sin(t * math.pi) ** 0.65) if idx < 15 else 0.0
            if idx == 0:
                env_t = 0.42
            rad_scale = 0.24 + 0.16 * (t ** 0.72)
            # Subtle asymmetric breath drift rightward
            dx = (xx - (0.46 + 0.08 * t)) / (rad_scale * 1.12)
            dy = (yy - (0.52 - 0.04 * t)) / (rad_scale * 0.92)
            dist = np.sqrt(dx * dx + dy * dy)
            env = np.clip(1.0 - dist, 0.0, 1.0) ** 1.45
            n1 = _fbm_3d_slice(cell, t * 0.75, seed=310, octaves=5)
            n2 = _fbm_3d_slice(cell, t * 0.95 + 0.2, seed=320, octaves=4)
            wisps = np.clip((n1 * 0.62 + n2 * 0.38 - 0.18) * 1.65, 0.0, 1.0)
            alpha_f = np.clip(env * wisps * env_t * 1.15 * safe_mask, 0.0, 0.92)
            tile_rgba = np.zeros((cell, cell, 4), dtype=np.uint8)
            tile_rgba[..., 0] = 224
            tile_rgba[..., 1] = 236
            tile_rgba[..., 2] = 250
            tile_rgba[..., 3] = np.clip(alpha_f * 255.0, 0, 255).astype(np.uint8)
            fb2[fy * cell : (fy + 1) * cell, fx * cell : (fx + 1) * cell] = tile_rgba
    _save_vfx_with_stats(Image.fromarray(fb2, mode="RGBA"), VFX_DIR / "VFX_Frost_Breath_Mist_4x4.png", (4, 4))

    # 3. Sound Pulse Visualization: 1024x512 pure black additive mask w/ SDF anti-aliased constructive waves!
    w_s, h_s = 1024, 512
    sy, sx = np.mgrid[0:h_s, 0:w_s].astype(np.float32)
    # Left half: harsh industrial crimson-white rectilinear square broadcast pulse (centered at 256, 256)
    qx = np.abs(sx - 256.0)
    qy = np.abs(sy - 256.0)
    sq_d = np.maximum(qx, qy)
    sq_val = np.zeros((h_s, w_s), dtype=np.float32)
    for r, amp, sig in ((70.0, 1.0, 4.5), (112.0, 0.78, 5.0), (154.0, 0.56, 5.5), (196.0, 0.34, 6.0)):
        band = np.exp(-((sq_d - r) ** 2) / (2.0 * sig * sig))
        halo = 0.25 * np.exp(-((sq_d - r) ** 2) / (2.0 * (sig * 3.0) ** 2))
        sq_val += (band + halo) * amp
    # Mask strictly inside left half [0..490] with soft fade
    left_mask = np.clip((488.0 - sx) / 24.0, 0.0, 1.0) * (sx < 508.0)
    sq_val = np.clip(sq_val * left_mask, 0.0, 1.0)

    # Right half: TWO warm golden/amber living-reply ripples (centered cleanly inside [512..1024]!)
    w_add = np.zeros((h_s, w_s), dtype=np.float32)
    for cx, cy in ((706.0, 224.0), (836.0, 294.0)):
        rd = np.sqrt((sx - cx) ** 2 + (sy - cy) ** 2)
        for r, amp, sig in ((28.0, 0.95, 4.2), (62.0, 0.76, 4.8), (96.0, 0.56, 5.2), (130.0, 0.34, 5.8)):
            band = np.exp(-((rd - r) ** 2) / (2.0 * sig * sig))
            halo = 0.28 * np.exp(-((rd - r) ** 2) / (2.0 * (sig * 2.8) ** 2))
            w_add += (band + halo) * amp
    right_mask = np.clip((sx - 536.0) / 24.0, 0.0, 1.0) * np.clip((998.0 - sx) / 28.0, 0.0, 1.0) * np.clip((sy - 24.0) / 24.0, 0.0, 1.0) * np.clip((488.0 - sy) / 24.0, 0.0, 1.0)
    w_add = np.clip(w_add * right_mask, 0.0, 1.0)

    sp_rgb = np.zeros((h_s, w_s, 4), dtype=np.uint8)
    # Harsh industrial cold-white/crimson left vs warm amber-gold living reply right on pure #000000!
    r_o = np.clip(sq_val * 238.0 + w_add * 255.0, 0, 255)
    g_o = np.clip(sq_val * 92.0 + w_add * 198.0, 0, 255)
    b_o = np.clip(sq_val * 98.0 + w_add * 96.0, 0, 255)
    a_o = np.clip(np.maximum(sq_val, w_add) * 255.0, 0, 255)
    sp_rgb[..., 0] = r_o.astype(np.uint8)
    sp_rgb[..., 1] = g_o.astype(np.uint8)
    sp_rgb[..., 2] = b_o.astype(np.uint8)
    sp_rgb[..., 3] = a_o.astype(np.uint8)
    _save_vfx_with_stats(Image.fromarray(sp_rgb, mode="RGBA"), VFX_DIR / "VFX_SoundPulse_Square_vs_Round.png", (2, 1))

    # 4. Magnetic Shard Dust (coherent swirling iron filings + warm amber resonance sparks)
    ms = np.zeros((sz, sz, 4), dtype=np.uint8)
    rng_m = random.Random(410)
    particles = [
        (rng_m.uniform(0, math.tau), rng_m.uniform(0.06, 0.24), rng_m.uniform(1.0, 2.6), rng_m.uniform(0.008, 0.018), (i % 4 == 0))
        for i in range(68)
    ]
    for fy in range(4):
        for fx in range(4):
            idx = fy * 4 + fx
            t = idx / 15.0
            c = Image.new("RGBA", (cell, cell), (0, 0, 0, 0))
            dr = ImageDraw.Draw(c)
            # Soft metallic-amber core glow bloom
            env_t = math.sin(t * math.pi) ** 0.65 if idx < 15 else 0.0
            if idx == 0:
                env_t = 0.45
            dist_c = np.sqrt((xx - 0.5) ** 2 + (yy - 0.5) ** 2)
            glow = np.clip(1.0 - dist_c / 0.34, 0.0, 1.0) ** 2.2 * 0.42 * env_t * safe_mask
            if idx < 15:
                for ang0, r0, spd, sz_p, is_amber in particles:
                    ang = ang0 + t * spd
                    rr = r0 + 0.16 * math.sin(t * math.pi * 0.68)
                    px = (0.5 + math.cos(ang) * rr) * cell
                    py = (0.5 + math.sin(ang) * rr) * cell
                    if not (cell * 0.09 < px < cell * 0.91 and cell * 0.09 < py < cell * 0.91):
                        continue
                    lp = sz_p * cell
                    a_p = int(242 * env_t)
                    col = (242, 158, 56, a_p) if is_amber else (72, 82, 92, a_p)
                    # Sharp magnetized sliver aligned tangentially to field line!
                    tx_d, ty_d = -math.sin(ang), math.cos(ang)
                    nx_d, ny_d = math.cos(ang) * 0.35, math.sin(ang) * 0.35
                    poly = [
                        (px + tx_d * lp, py + ty_d * lp),
                        (px + nx_d * lp, py + ny_d * lp),
                        (px - tx_d * lp, py - ty_d * lp),
                        (px - nx_d * lp, py - ny_d * lp),
                    ]
                    dr.polygon(poly, fill=col)
            ca = np.asarray(c, dtype=np.float32)
            tile_rgba = np.zeros((cell, cell, 4), dtype=np.uint8)
            ga = glow * 255.0
            tile_rgba[..., 0] = np.clip(np.where(ca[..., 3] > 20, ca[..., 0], 112), 0, 255).astype(np.uint8)
            tile_rgba[..., 1] = np.clip(np.where(ca[..., 3] > 20, ca[..., 1], 92), 0, 255).astype(np.uint8)
            tile_rgba[..., 2] = np.clip(np.where(ca[..., 3] > 20, ca[..., 2], 78), 0, 255).astype(np.uint8)
            tile_rgba[..., 3] = np.clip(np.maximum(ca[..., 3], ga) * safe_mask, 0, 255).astype(np.uint8)
            ms[fy * cell : (fy + 1) * cell, fx * cell : (fx + 1) * cell] = tile_rgba
    _save_vfx_with_stats(Image.fromarray(ms, mode="RGBA"), VFX_DIR / "VFX_Magnetic_Shard_Dust_4x4.png", (4, 4))


def generate_all() -> None:
    make_hazard_stripe()
    make_snow_frost()
    make_charred_wood_bark()
    make_scorched_ash_ground()
    make_plum_quilted_fabric()
    make_brass_copper_steel_pbr()
    make_story_signs_and_decals()
    make_equipment_pbr_maps()
    make_vegetation_cards()
    make_vfx_flipbooks()
    print(f"Generated textures in {OUT_DIR} and VFX flipbooks in {VFX_DIR}")


if __name__ == "__main__":
    generate_all()
