#!/usr/bin/env python3
"""Procedural PBR texture and narrative decal generator for Phase 14 (Districts F, G, H).

Generates crisp albedo/roughness/normal sets and high-contrast signage/decals
under blender/textures/phase14/ using numpy + Pillow.
"""
from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
TEX14_DIR = REPO_ROOT / "blender" / "textures" / "phase14"
TEX14_DIR.mkdir(parents=True, exist_ok=True)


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


def _height_to_normal(h: np.ndarray, strength: float = 2.6) -> np.ndarray:
    dx = (np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)) * 0.5 * strength
    nx, ny, nz = -dx, -dy, np.ones_like(h)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    rgb = np.stack([(nx * inv_len * 0.5 + 0.5), (ny * inv_len * 0.5 + 0.5), (nz * inv_len * 0.5 + 0.5)], axis=-1)
    return np.clip(rgb * 255.0, 0, 255).astype(np.uint8)


def _save_pbr_set(prefix: str, diff: np.ndarray, rough: np.ndarray, height: np.ndarray, strength: float = 2.8) -> None:
    Image.fromarray(np.clip(diff, 0, 255).astype(np.uint8), mode="RGB").save(TEX14_DIR / f"{prefix}_diff.png")
    Image.fromarray(np.clip(rough * 255.0, 0, 255).astype(np.uint8), mode="L").save(TEX14_DIR / f"{prefix}_rough.png")
    Image.fromarray(_height_to_normal(height, strength=strength), mode="RGB").save(TEX14_DIR / f"{prefix}_nor.png")


def _make_solid_plaster(prefix: str, base_rgb: tuple[float, float, float], seed: int, res: int = 512) -> None:
    f1 = _fbm(res, seed=seed, octaves=5, base_freq=4)
    f2 = _fbm(res, seed=seed + 7, octaves=4, base_freq=10)
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    wear = np.clip((yy - 0.65) * 2.1 + (f2 - 0.5) * 0.45, 0.0, 1.0)
    diff = np.zeros((res, res, 3), dtype=np.float32)
    for c in range(3):
        diff[:, :, c] = base_rgb[c] * (0.82 + 0.30 * f1) * (1.0 - 0.16 * wear) + (f2 - 0.5) * 14.0
    rough = np.clip(0.76 + 0.18 * f2 + 0.08 * wear, 0.55, 0.98)
    h = np.clip(0.6 * f1 + 0.4 * f2, 0.0, 1.0)
    _save_pbr_set(prefix, diff, rough, h, strength=2.4)


def _make_bath_green_tile(res: int = 512) -> None:
    n_tiles = 8
    step = res // n_tiles
    f1 = _fbm(res, seed=401, octaves=4, base_freq=6)
    grime = _fbm(res, seed=402, octaves=5, base_freq=8)
    gx_m = (np.arange(res)[None, :] % step) < 3
    gy_m = (np.arange(res)[:, None] % step) < 3
    grout = gx_m | gy_m
    diff = np.zeros((res, res, 3), dtype=np.float32)
    diff[:, :, 0] = np.where(grout, 76, 86 + f1 * 28)
    diff[:, :, 1] = np.where(grout, 88, 146 + f1 * 32)
    diff[:, :, 2] = np.where(grout, 78, 122 + f1 * 24)
    rough = np.where(grout, 0.88, 0.22 + grime * 0.22)
    h = np.where(grout, 0.25, 0.84 + f1 * 0.08)
    _save_pbr_set("bath_tile_green", diff, rough, h, strength=2.8)


def _make_velvet_and_canvas(res: int = 512) -> None:
    f1 = _fbm(res, seed=411, octaves=4, base_freq=6)
    xx = np.linspace(0, 1, res, dtype=np.float32)[None, :]
    fold = 0.5 + 0.5 * np.sin(xx * math.pi * 12.0 + f1 * 1.1)
    # Velvet crimson for F4 Hearing Hall curtains
    dv = np.stack([128 + fold * 42, 32 + fold * 16, 40 + fold * 18], axis=-1)
    _save_pbr_set("velvet_crimson", dv, np.clip(0.86 - 0.16 * fold, 0.6, 0.96), fold, strength=3.0)
    # Cream canvas for F1 colonnade awnings
    dc = np.stack([220 + f1 * 22, 208 + f1 * 20, 182 + f1 * 18], axis=-1)
    _save_pbr_set("canvas_cream", dc, np.clip(0.82 + 0.12 * f1, 0.65, 0.96), f1, strength=2.0)


def _make_industrial_materials(res: int = 512) -> None:
    f1 = _fbm(res, seed=421, octaves=5, base_freq=4)
    f2 = _fbm(res, seed=422, octaves=4, base_freq=10)
    # Ceramic insulator blue
    db = np.stack([52 + f1 * 26, 114 + f1 * 42, 168 + f1 * 48], axis=-1)
    _save_pbr_set("ceramic_blue", db, np.clip(0.16 + 0.14 * f2, 0.08, 0.45), 0.75 + f1 * 0.15, strength=2.0)
    # Oxide red gantry steel
    do = np.stack([142 + f1 * 34 - f2 * 20, 54 + f1 * 16, 44 + f1 * 12], axis=-1)
    _save_pbr_set("oxide_red_steel", do, np.clip(0.56 + 0.28 * f2, 0.35, 0.92), f1 * 0.7 + f2 * 0.3, strength=2.8)
    # Copper winding
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    wire = 0.5 + 0.5 * np.sin(yy * math.pi * 64.0)
    dcp = np.stack([186 + wire * 46, 108 + wire * 32, 62 + wire * 18], axis=-1)
    _save_pbr_set("copper_winding", dcp, np.clip(0.24 + 0.18 * f2, 0.16, 0.52), wire, strength=3.4)
    # Glowing foundry slag
    vein = np.abs(f1 * 0.65 + f2 * 0.35 - 0.5) * 2.0
    hot = np.clip(1.0 - vein * 2.0, 0.0, 1.0)
    dsl = np.stack([42 + hot * 212, 34 + hot * 145, 30 + hot * 48], axis=-1)
    _save_pbr_set("foundry_slag", dsl, np.clip(0.88 - hot * 0.48, 0.32, 0.94), 0.5 + 0.5 * (1.0 - hot), strength=3.2)
    # Pressed paper stack
    pp = 0.5 + 0.5 * np.sin(yy * math.pi * 96.0 + f1 * 0.8)
    dpp = np.stack([208 + pp * 26 - f2 * 18, 198 + pp * 24 - f2 * 18, 174 + pp * 22 - f2 * 16], axis=-1)
    _save_pbr_set("pressed_paper", dpp, np.clip(0.84 + 0.12 * f2, 0.68, 0.98), pp, strength=2.6)
    # Wet industrial concrete
    yy2 = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    wet = np.clip((yy2 - 0.5) * 2.0 + (f1 - 0.5) * 0.4, 0.0, 1.0)
    dc = np.stack([118 + f1 * 32 - wet * 36, 116 + f1 * 30 - wet * 34, 112 + f1 * 28 - wet * 30], axis=-1)
    _save_pbr_set("foundry_concrete", dc, np.clip(0.78 - wet * 0.42, 0.28, 0.92), f1 * 0.6 + f2 * 0.4, strength=3.0)


def _make_sign_decal(filename: str, bg: tuple[int, int, int], fg: tuple[int, int, int], border: tuple[int, int, int], lines: list[str], res: tuple[int, int] = (512, 256)) -> None:
    im = Image.new("RGBA", res, (*bg, 255))
    d = ImageDraw.Draw(im)
    d.rectangle([10, 10, res[0] - 10, res[1] - 10], outline=(*border, 255), width=8)
    font_big = _font(44, bold=True)
    font_sm = _font(26, bold=False)
    y = 44 if len(lines) == 2 else 28
    for i, line in enumerate(lines):
        f = font_big if i == 0 else font_sm
        bbox = d.textbbox((0, 0), line, font=f)
        tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
        d.text(((res[0] - tw) * 0.5, y), line, fill=(*fg, 255), font=f)
        y += th + 18
    im.save(TEX14_DIR / filename)


def generate_all() -> None:
    _make_solid_plaster("plaster_plum", (142, 102, 118), seed=301)
    _make_solid_plaster("plaster_peach", (218, 174, 146), seed=309)
    _make_solid_plaster("plaster_civic_cream", (214, 206, 188), seed=317)
    _make_bath_green_tile()
    _make_velvet_and_canvas()
    _make_industrial_materials()

    _make_sign_decal("decal_f1_hooks.png", (76, 52, 64), (242, 232, 214), (210, 178, 128), ["SHELTER HOOKS", "GROUPS 1-6 / 48"])
    _make_sign_decal("decal_f2_registry_tag.png", (236, 228, 206), (34, 42, 38), (82, 112, 92), ["TAG 49", "DISPUTED ENTRY"])
    _make_sign_decal("decal_f4_seat_b12.png", (52, 28, 32), (246, 212, 134), (192, 146, 72), ["SEAT B12", "HEARING HALL"])
    _make_sign_decal("decal_f5_stamp.png", (112, 74, 128), (245, 238, 248), (222, 198, 232), ["COPY BOOTH F5", "STAMP ISSUED"])
    _make_sign_decal("decal_g2_phone_patch.png", (38, 48, 56), (236, 210, 124), (118, 168, 206), ["PATCH LINES 1-3", "PARTY INTERCEPT"])
    _make_sign_decal("decal_g3_doorbell.png", (234, 224, 198), (44, 38, 36), (178, 92, 64), ["INTERMITTENT", "PRESS TWICE"])
    _make_sign_decal("decal_h1_convoy.png", (36, 42, 48), (244, 198, 68), (208, 162, 48), ["CONVOY GATE H1", "PEDESTRIAN BYPASS"])
    _make_sign_decal("decal_h2_press.png", (236, 230, 212), (48, 36, 36), (168, 56, 48), ["PRESS H2 / R04", "SPOILED FORMS"])
    _make_sign_decal("decal_h4_voltage.png", (42, 44, 48), (255, 194, 58), (218, 72, 42), ["COIL STORE H4", "EXCHANGE LEVER"])
    print(f"[Phase 14 Textures] Generated PBR sets & decals in {TEX14_DIR}")


if __name__ == "__main__":
    generate_all()
