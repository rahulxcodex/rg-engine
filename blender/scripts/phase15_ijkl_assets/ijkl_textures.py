#!/usr/bin/env python3
"""Procedural PBR texture and narrative decal generator for Phase 15 (Districts I, J, K, L).

Generates cohesive albedo/roughness/normal PBR texture sets and high-contrast signage decals
under blender/textures/phase15/ using numpy + Pillow.
"""
from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
TEX15_DIR = REPO_ROOT / "blender" / "textures" / "phase15"
TEX15_DIR.mkdir(parents=True, exist_ok=True)


def _font(size: int, bold: bool = True) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ]
    for c in candidates:
        if Path(c).exists():
            return ImageFont.truetype(c, size)
    return ImageFont.load_default()


def _fbm(res: int, seed: int = 1, octaves: int = 5, base_freq: int = 4) -> np.ndarray:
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
    Image.fromarray(np.clip(diff, 0, 255).astype(np.uint8), mode="RGB").save(TEX15_DIR / f"{prefix}_diff.png")
    Image.fromarray(np.clip(rough * 255.0, 0, 255).astype(np.uint8), mode="L").save(TEX15_DIR / f"{prefix}_rough.png")
    Image.fromarray(_height_to_normal(height, strength=strength), mode="RGB").save(TEX15_DIR / f"{prefix}_nor.png")


def _make_plaster(prefix: str, base_rgb: tuple[float, float, float], seed: int, res: int = 512, rough_base: float = 0.78) -> None:
    f1 = _fbm(res, seed=seed, octaves=5, base_freq=4)
    f2 = _fbm(res, seed=seed + 13, octaves=4, base_freq=10)
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    wear = np.clip((yy - 0.62) * 2.0 + (f2 - 0.5) * 0.45, 0.0, 1.0)
    diff = np.zeros((res, res, 3), dtype=np.float32)
    for c in range(3):
        diff[:, :, c] = base_rgb[c] * (0.80 + 0.34 * f1) * (1.0 - 0.18 * wear) + (f2 - 0.5) * 14.0
    rough = np.clip(rough_base + 0.16 * f2 + 0.06 * wear, 0.42, 0.98)
    _save_pbr_set(prefix, diff, rough, 0.6 * f1 + 0.4 * f2, strength=2.4)


def _make_striped_awning(prefix: str, c1: tuple[int, int, int], c2: tuple[int, int, int], seed: int, res: int = 512) -> None:
    f1 = _fbm(res, seed=seed, octaves=4, base_freq=6)
    xx = np.arange(res)[None, :]
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    stripe = ((xx // 32) % 2) == 0
    weave = 0.92 + 0.08 * np.sin(xx * 1.4) * np.sin(np.arange(res)[:, None] * 1.4)
    diff = np.zeros((res, res, 3), dtype=np.float32)
    for c in range(3):
        base = np.where(stripe, c1[c], c2[c]).astype(np.float32)
        diff[:, :, c] = base * weave * (0.86 + 0.24 * f1) * (1.0 - 0.14 * yy)
    rough = np.clip(0.84 + 0.10 * f1 - 0.06 * weave, 0.66, 0.98)
    _save_pbr_set(prefix, diff, rough, 0.5 * f1 + 0.5 * weave, strength=2.2)


def _make_district_i_textures(res: int = 512) -> None:
    f1 = _fbm(res, seed=501, octaves=5, base_freq=6)
    f2 = _fbm(res, seed=502, octaves=4, base_freq=14)
    # Wet slate asphalt
    wet = np.clip((f1 - 0.46) * 3.0, 0.0, 1.0)
    da = np.stack([56 + f2 * 28 - wet * 18, 60 + f2 * 28 - wet * 18, 66 + f2 * 30 - wet * 16], axis=-1)
    ra = np.clip(0.80 - wet * 0.52 + (f2 - 0.5) * 0.14, 0.14, 0.92)
    _save_pbr_set("wet_slate_asphalt", da, ra, f1 * 0.4 + f2 * 0.6, strength=3.0)
    _make_plaster("clinic_cream_render", (222, 214, 192), seed=511)
    _make_plaster("laundry_blue_plaster", (120, 152, 182), seed=521)
    _make_plaster("garden_plaster_warm", (196, 178, 152), seed=531)


def _make_district_j_textures(res: int = 512) -> None:
    _make_striped_awning("awning_dull_orange", (192, 102, 46), (222, 206, 176), seed=541, res=res)
    f1 = _fbm(res, seed=551, octaves=5, base_freq=5)
    f2 = _fbm(res, seed=552, octaves=4, base_freq=12)
    # Flour-dusted timber
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    grain = 0.5 + 0.5 * np.sin(yy * math.pi * 28.0 + f1 * 4.5)
    dust = np.clip((f2 - 0.52) * 2.4, 0.0, 0.65)
    dt = np.stack([
        (132 + grain * 36) * (1 - dust) + 232 * dust,
        (98 + grain * 28) * (1 - dust) + 224 * dust,
        (68 + grain * 20) * (1 - dust) + 206 * dust,
    ], axis=-1)
    _save_pbr_set("flour_dust_timber", dt, np.clip(0.76 + dust * 0.20, 0.55, 0.98), grain * 0.7 + f1 * 0.3, strength=2.6)
    # Frosted cold store steel
    frost = np.clip((f1 - 0.38) * 1.9, 0.0, 1.0)
    df = np.stack([168 + frost * 64, 182 + frost * 58, 198 + frost * 48], axis=-1)
    _save_pbr_set("freezer_frost_steel", df, np.clip(0.28 + frost * 0.56, 0.20, 0.92), frost * 0.6 + f2 * 0.4, strength=2.2)
    # Market brick soot
    gx = (np.arange(res)[None, :] % 64) < 3
    gy = (np.arange(res)[:, None] % 32) < 3
    row_shift = ((np.arange(res)[:, None] // 32) % 2) * 32
    gx_s = ((np.arange(res)[None, :] + row_shift) % 64) < 3
    mortar = gy | gx_s
    soot = np.clip((yy - 0.45) * 1.3 + (f1 - 0.5) * 0.4, 0.0, 0.6)
    db = np.stack([
        np.where(mortar, 118, (148 + f2 * 38) * (1.0 - soot)),
        np.where(mortar, 114, (78 + f2 * 24) * (1.0 - soot)),
        np.where(mortar, 108, (64 + f2 * 18) * (1.0 - soot)),
    ], axis=-1)
    _save_pbr_set("market_brick_soot", db, np.where(mortar, 0.92, 0.78 + soot * 0.14), np.where(mortar, 0.25, 0.80 + f2 * 0.12), strength=3.0)


def _make_district_k_textures(res: int = 512) -> None:
    f1 = _fbm(res, seed=561, octaves=5, base_freq=5)
    f2 = _fbm(res, seed=562, octaves=4, base_freq=14)
    xx = np.linspace(0, 1, res, dtype=np.float32)[None, :]
    rib = 0.5 + 0.5 * np.sin(xx * math.pi * 36.0)
    rust = np.clip((f1 - 0.56) * 2.8, 0.0, 0.65)
    # Galvanized corrugated shed steel
    dg = np.stack([
        (134 + rib * 34 + f2 * 22) * (1 - rust) + 124 * rust,
        (140 + rib * 34 + f2 * 22) * (1 - rust) + 64 * rust,
        (146 + rib * 34 + f2 * 22) * (1 - rust) + 46 * rust,
    ], axis=-1)
    _save_pbr_set("galvanized_corrugated", dg, np.clip(0.36 + rust * 0.52 + f2 * 0.14, 0.24, 0.94), rib * 0.75 + f2 * 0.25, strength=3.4)
    # Greasy ballast
    gr = _fbm(res, seed=571, octaves=5, base_freq=18)
    dbl = np.stack([48 + gr * 46 - f1 * 18, 46 + gr * 42 - f1 * 16, 44 + gr * 38 - f1 * 14], axis=-1)
    _save_pbr_set("greasy_ballast", dbl, np.clip(0.86 - (f1 - 0.5) * 0.5, 0.34, 0.96), gr, strength=3.6)
    # Red baggage & signal enamel
    _make_plaster("rail_painted_red", (172, 48, 42), seed=581, rough_base=0.44)
    # Varnished coach wood
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    wood = 0.5 + 0.5 * np.sin(yy * math.pi * 24.0 + f1 * 5.0)
    dw = np.stack([96 + wood * 44, 58 + wood * 28, 34 + wood * 16], axis=-1)
    _save_pbr_set("coach_varnish_wood", dw, np.clip(0.32 + f2 * 0.18, 0.22, 0.58), wood, strength=2.4)


def _make_district_l_textures(res: int = 512) -> None:
    f1 = _fbm(res, seed=591, octaves=5, base_freq=5)
    f2 = _fbm(res, seed=592, octaves=4, base_freq=12)
    yy = np.linspace(0, 1, res, dtype=np.float32)[:, None]
    # Faded yellow pontoon
    salt = np.clip((yy - 0.60) * 2.2 + (f2 - 0.5) * 0.35, 0.0, 0.7)
    dy = np.stack([
        (206 + f1 * 28) * (1 - salt * 0.35) + 128 * salt * 0.35,
        (174 + f1 * 24) * (1 - salt * 0.38) + 132 * salt * 0.38,
        (72 + f1 * 18) * (1 - salt * 0.25) + 112 * salt * 0.25,
    ], axis=-1)
    _save_pbr_set("pontoon_faded_yellow", dy, np.clip(0.56 + salt * 0.32, 0.38, 0.94), f1 * 0.6 + f2 * 0.4, strength=2.6)
    # Reed-mud weathered dock timber
    plank = (np.arange(res)[:, None] % 64) < 3
    grain = 0.5 + 0.5 * np.sin(np.linspace(0, 1, res, dtype=np.float32)[None, :] * math.pi * 22.0 + f1 * 3.8)
    algae = np.clip((f2 - 0.55) * 2.2, 0.0, 0.65)
    dt = np.stack([
        np.where(plank, 34, (108 + grain * 34) * (1 - algae) + 64 * algae),
        np.where(plank, 36, (94 + grain * 28) * (1 - algae) + 92 * algae),
        np.where(plank, 32, (74 + grain * 22) * (1 - algae) + 58 * algae),
    ], axis=-1)
    _save_pbr_set("reed_mud_timber", dt, np.clip(0.72 - algae * 0.25 + f1 * 0.14, 0.32, 0.94), np.where(plank, 0.2, 0.72 + grain * 0.2), strength=3.0)
    # Weathered tug steel hull
    waterline = np.clip((yy - 0.54) * 3.0, 0.0, 1.0)
    dh = np.stack([
        (64 + f1 * 28) * (1 - waterline) + (128 + f2 * 30) * waterline,
        (78 + f1 * 28) * (1 - waterline) + (58 + f2 * 18) * waterline,
        (86 + f1 * 26) * (1 - waterline) + (44 + f2 * 14) * waterline,
    ], axis=-1)
    _save_pbr_set("tug_hull_weathered", dh, np.clip(0.46 + waterline * 0.36 + f2 * 0.12, 0.26, 0.94), f1 * 0.5 + f2 * 0.5, strength=2.8)
    # Tide-paint stripe wall
    stripe_band = ((np.arange(res)[:, None] // 48) % 2) == 0
    dtp = np.stack([
        np.where(stripe_band, 218 + f1 * 20, 62 + f1 * 18),
        np.where(stripe_band, 214 + f1 * 20, 86 + f1 * 20),
        np.where(stripe_band, 198 + f1 * 18, 92 + f1 * 20),
    ], axis=-1)
    _save_pbr_set("tide_paint_stripes", dtp, np.clip(0.68 + f2 * 0.22, 0.44, 0.94), f1 * 0.6 + f2 * 0.4, strength=2.2)


def _make_sign_decal(filename: str, bg: tuple[int, int, int], fg: tuple[int, int, int], border: tuple[int, int, int], lines: list[str], res: tuple[int, int] = (512, 256)) -> None:
    im = Image.new("RGBA", res, (*bg, 255))
    d = ImageDraw.Draw(im)
    d.rectangle([10, 10, res[0] - 10, res[1] - 10], outline=(*border, 255), width=8)
    font_big = _font(42, bold=True)
    font_sm = _font(25, bold=False)
    y = 44 if len(lines) == 2 else 28
    for i, line in enumerate(lines):
        f = font_big if i == 0 else font_sm
        bbox = d.textbbox((0, 0), line, font=f)
        tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
        d.text(((res[0] - tw) * 0.5, y), line, fill=(*fg, 255), font=f)
        y += th + 18
    im.save(TEX15_DIR / filename)


def _make_helipad_decal() -> None:
    im = Image.new("RGBA", (512, 512), (62, 66, 72, 255))
    d = ImageDraw.Draw(im)
    d.ellipse([26, 26, 486, 486], outline=(232, 198, 56, 255), width=22)
    # Crisp painted H
    d.rectangle([156, 118, 206, 394], fill=(240, 236, 224, 255))
    d.rectangle([306, 118, 356, 394], fill=(240, 236, 224, 255))
    d.rectangle([196, 232, 316, 280], fill=(240, 236, 224, 255))
    im.save(TEX15_DIR / "decal_i2_sector07_h.png")


def _make_equipment_pbr_textures(res: int = 256) -> None:
    f1 = _fbm(res, seed=611, octaves=5, base_freq=6)
    f2 = _fbm(res, seed=612, octaves=4, base_freq=14)
    xx = np.arange(res)[None, :]
    yy = np.arange(res)[:, None]
    weave = 0.5 + 0.5 * np.sin(xx * 1.1) * np.sin(yy * 1.1)
    brush = _fbm(res, seed=621, octaves=4, base_freq=8)
    streak_h = (brush + np.roll(brush, 1, axis=1) + np.roll(brush, 2, axis=1) + np.roll(brush, 3, axis=1)) * 0.25

    # Olive canvas weave
    oc = np.stack([
        64 + f1 * 22 + weave * 10,
        74 + f1 * 24 + weave * 10,
        50 + f1 * 16 + weave * 8,
    ], axis=-1)
    _save_pbr_set("olive_canvas_weave", oc, np.clip(0.78 + 0.14 * f2 - 0.06 * weave, 0.58, 0.96), 0.55 * weave + 0.45 * f1, strength=2.6)

    # Brushed dark iron with light edge wear
    wear = np.clip((f2 - 0.62) * 2.5, 0.0, 0.7)
    di = np.stack([
        34 + streak_h * 20 + wear * 46,
        36 + streak_h * 22 + wear * 46,
        40 + streak_h * 24 + wear * 48,
    ], axis=-1)
    _save_pbr_set("brushed_dark_iron", di, np.clip(0.46 - wear * 0.18 + 0.16 * f1, 0.24, 0.72), 0.6 * streak_h + 0.4 * f2, strength=2.4)

    # Aged brass with subtle patina
    patina = np.clip((f1 - 0.68) * 2.4, 0.0, 0.6)
    ab = np.stack([
        (194 + streak_h * 28) * (1 - patina * 0.4) + 112 * patina * 0.4,
        (148 + streak_h * 22) * (1 - patina * 0.2) + 132 * patina * 0.2,
        (60 + streak_h * 16) * (1 - patina * 0.1) + 96 * patina * 0.1,
    ], axis=-1)
    _save_pbr_set("aged_brass_metal", ab, np.clip(0.28 + patina * 0.34 + 0.10 * f2, 0.18, 0.72), 0.55 * streak_h + 0.45 * patina, strength=2.2)

    # Matte rubber black with molded micro-grain
    rb = np.stack([
        22 + f2 * 16 + weave * 5,
        22 + f2 * 16 + weave * 5,
        24 + f2 * 16 + weave * 5,
    ], axis=-1)
    _save_pbr_set("matte_rubber_black", rb, np.clip(0.62 + 0.18 * f1, 0.44, 0.88), 0.6 * f2 + 0.4 * weave, strength=2.0)

    # Teal waterproof rain shell ripstop
    rip = ((xx % 16) == 0) | ((yy % 16) == 0)
    ts = np.stack([
        34 + f1 * 18 + np.where(rip, 10, 0),
        104 + f1 * 24 + np.where(rip, 14, 0),
        118 + f1 * 26 + np.where(rip, 16, 0),
    ], axis=-1)
    _save_pbr_set("teal_rain_shell", ts, np.clip(0.38 + 0.16 * f2 - np.where(rip, 0.06, 0.0), 0.24, 0.68), 0.5 * f1 + np.where(rip, 0.35, 0.0), strength=2.4)

    # Wader rubber blue with scuff marks
    scuff = np.clip((f1 - 0.58) * 2.2, 0.0, 0.6)
    wb = np.stack([
        34 + f2 * 18 + scuff * 32,
        74 + f2 * 22 + scuff * 34,
        118 + f2 * 26 + scuff * 36,
    ], axis=-1)
    _save_pbr_set("wader_rubber_blue", wb, np.clip(0.36 + scuff * 0.28 + 0.10 * f2, 0.24, 0.78), 0.55 * f2 + 0.45 * scuff, strength=2.1)

    # Oxidized copper
    ox = np.clip((f1 - 0.66) * 2.6, 0.0, 0.65)
    cp = np.stack([
        (188 + streak_h * 24) * (1 - ox * 0.45) + 86 * ox * 0.45,
        (98 + streak_h * 18) * (1 - ox * 0.15) + 148 * ox * 0.15,
        (54 + streak_h * 12) * (1 - ox * 0.15) + 132 * ox * 0.15,
    ], axis=-1)
    _save_pbr_set("oxidized_copper", cp, np.clip(0.30 + ox * 0.36 + 0.08 * f2, 0.20, 0.78), 0.5 * streak_h + 0.5 * ox, strength=2.2)

    # Cream paper grain
    pg = np.stack([
        224 + (f1 - 0.5) * 20,
        214 + (f1 - 0.5) * 20,
        188 + (f1 - 0.5) * 22,
    ], axis=-1)
    _save_pbr_set("cream_paper_grain", pg, np.clip(0.84 + 0.10 * f2, 0.68, 0.98), 0.6 * f1 + 0.4 * f2, strength=1.6)


def generate_all() -> None:
    _make_district_i_textures()
    _make_district_j_textures()
    _make_district_k_textures()
    _make_district_l_textures()
    _make_equipment_pbr_textures()
    _make_helipad_decal()

    _make_sign_decal("decal_i1_intake.png", (28, 86, 62), (244, 240, 226), (196, 212, 194), ["WEST ROAD CLINIC", "INTAKE I1 · R01"])
    _make_sign_decal("decal_i2_weather_board.png", (38, 46, 42), (236, 242, 238), (186, 194, 182), ["CHALK WEATHER", "3 LINES · DEAD AIR"])
    _make_sign_decal("decal_i3_laundry_drum.png", (42, 74, 112), (238, 234, 222), (178, 204, 224), ["BLUE LAUNDRY I3", "DRUM HEM SECRET"])

    _make_sign_decal("decal_j1_ration_72.png", (118, 58, 28), (246, 236, 212), (226, 178, 92), ["RATION HALL J1", "72 MEALS · 48 SEATS"])
    _make_sign_decal("decal_j2_bottle_score.png", (234, 224, 198), (38, 42, 36), (72, 118, 78), ["SORTED GLASS", "SCORE: 0 -> 1"])
    _make_sign_decal("decal_j3_cold_store.png", (36, 62, 86), (224, 242, 255), (112, 184, 232), ["COLD STORE J3", "BLUE PILOT LIVE"])
    _make_sign_decal("decal_j4_feed_symbols.png", (44, 48, 52), (246, 212, 76), (218, 128, 42), ["FEED PADDLES J4", "CLINIC / MARKET"])

    _make_sign_decal("decal_k1_ticket_schedule.png", (34, 38, 46), (242, 232, 198), (192, 62, 52), ["TICKET OFFICE K1", "COAL CHUTE BEHIND"])
    _make_sign_decal("decal_k2_48_seats.png", (46, 52, 48), (248, 224, 118), (186, 168, 92), ["COACH SHED K2", "6 BAYS x 8 = 48"])
    _make_sign_decal("decal_k3_baggage_spur.png", (128, 36, 36), (248, 242, 228), (226, 192, 108), ["BAGGAGE K3", "DOTTED SPUR"])
    _make_sign_decal("decal_k4_dispatch_points.png", (32, 36, 40), (255, 206, 62), (212, 64, 52), ["DISPATCH K4", "MIND THE GAP"])

    _make_sign_decal("decal_l1_knot_board.png", (96, 72, 48), (242, 234, 214), (214, 188, 112), ["BOATHOUSE L1", "SHORTEST CROSSING"])
    _make_sign_decal("decal_l2_mooring_rings.png", (184, 148, 44), (28, 34, 38), (244, 242, 234), ["FERRY MARKET L2", "MOORINGS 1-4"])
    _make_sign_decal("decal_l3_compass_drawer.png", (42, 54, 62), (236, 208, 128), (176, 86, 68), ["GROUNDED TUG L3", "R03 · COMPASS"])
    _make_sign_decal("decal_l4_tide_clock.png", (38, 62, 72), (248, 214, 68), (234, 234, 224), ["EEL LOCK L4", "YELLOW TOOTH TIDE"])
    print(f"[Phase 15 Textures] Generated PBR sets & decals in {TEX15_DIR}")


if __name__ == "__main__":
    generate_all()
