"""Generate seamless periodic PBR textures for Phase 1 & Phase 2 (hands only).

Produces original tileable maps using numpy + Pillow:
- `blender/textures/phase01/skin_{color,normal,roughness}.png` (1024x1024)
- `blender/textures/phase01/water_{normal,roughness}.png` (1024x1024)
- `blender/textures/phase01/rain_glass_{normal,roughness}.png` (1024x1024)
- `blender/textures/phase01/puddle_mask.png` (1024x1024)
- `blender/textures/phase01/foliage_cluster.png` (1024x1024 RGBA)
- `blender/textures/phase01/plastic_micro_{normal,roughness}.png` (1024x1024)
- `blender/textures/phase02/stitch_{normal,color,roughness}.png` (512x512)
- `blender/textures/phase02/watch_dial.png` (512x512)
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[2]
P1_DIR = REPO_ROOT / "blender" / "textures" / "phase01"
P2_DIR = REPO_ROOT / "blender" / "textures" / "phase02"
P1_DIR.mkdir(parents=True, exist_ok=True)
P2_DIR.mkdir(parents=True, exist_ok=True)


def _periodic_noise(size: int, freq: int, seed: int) -> np.ndarray:
    """Bilinearly upsampled periodic value noise in [0, 1]."""
    rng = np.random.default_rng(seed)
    grid = rng.random((freq, freq), dtype=np.float32)
    coords = np.linspace(0, freq, size, endpoint=False, dtype=np.float32)
    i0 = np.floor(coords).astype(np.int32) % freq
    i1 = (i0 + 1) % freq
    t = coords - np.floor(coords)
    t = t * t * (3.0 - 2.0 * t)  # smoothstep

    tx = t[None, :]
    ty = t[:, None]
    a = grid[np.ix_(i0, i0)]
    b = grid[np.ix_(i0, i1)]
    c = grid[np.ix_(i1, i0)]
    d = grid[np.ix_(i1, i1)]
    return (a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + d * tx) * ty


def _fbm_periodic(size: int, octaves: list[tuple[int, float]], seed: int = 42) -> np.ndarray:
    out = np.zeros((size, size), dtype=np.float32)
    wsum = 0.0
    for idx, (freq, weight) in enumerate(octaves):
        out += weight * _periodic_noise(size, freq, seed + idx * 97)
        wsum += weight
    out /= max(wsum, 1e-6)
    mn, mx = float(out.min()), float(out.max())
    return (out - mn) / max(mx - mn, 1e-6)


def _height_to_normal(height: np.ndarray, strength: float = 3.0) -> np.ndarray:
    """Convert periodic heightfield [0,1] into tangent-space OpenGL normal map uint8 RGB."""
    dx = (np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)) * 0.5 * strength
    nx = -dx
    ny = dy  # OpenGL +Y up
    nz = np.ones_like(height)
    length = np.sqrt(nx * nx + ny * ny + nz * nz) + 1e-8
    rgb = np.stack([(nx / length) * 0.5 + 0.5, (ny / length) * 0.5 + 0.5, (nz / length) * 0.5 + 0.5], axis=-1)
    return np.clip(rgb * 255.0, 0, 255).astype(np.uint8)


def _save_rgb(path: Path, arr: np.ndarray) -> None:
    Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), mode="RGB").save(path)


def _save_gray(path: Path, arr: np.ndarray) -> None:
    Image.fromarray(np.clip(arr * 255.0, 0, 255).astype(np.uint8), mode="L").save(path)


def make_skin_maps(size: int = 1024) -> None:
    base = _fbm_periodic(size, [(4, 0.45), (8, 0.30), (16, 0.15), (32, 0.10)], seed=101)
    pores = _fbm_periodic(size, [(64, 0.35), (128, 0.40), (256, 0.25)], seed=202)
    veins_raw = _fbm_periodic(size, [(5, 0.6), (10, 0.3), (20, 0.1)], seed=303)
    vein_mask = np.clip(1.0 - np.abs(veins_raw - 0.5) * 14.0, 0.0, 1.0) ** 2.0

    # Natural desaturated warm-olive skin base (zero plastic saturation)
    r = 0.68 + (base - 0.5) * 0.10 - pores * 0.05 - vein_mask * 0.06
    g = 0.53 + (base - 0.5) * 0.09 - pores * 0.05 - vein_mask * 0.03
    b = 0.43 + (base - 0.5) * 0.08 - pores * 0.04 + vein_mask * 0.02

    # Micro freckles / weather specks
    rng = np.random.default_rng(404)
    freck = (rng.random((size, size)) > 0.9992).astype(np.float32)
    # Soften freckles via neighbor average
    for _ in range(2):
        freck = 0.2 * (freck + np.roll(freck, 1, 0) + np.roll(freck, -1, 0) + np.roll(freck, 1, 1) + np.roll(freck, -1, 1))
    r -= freck * 0.18
    g -= freck * 0.20
    b -= freck * 0.16

    rgb = np.stack([r, g, b], axis=-1) * 255.0
    _save_rgb(P1_DIR / "skin_color.png", rgb)

    # Normal height = pores + subtle crease lines
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32) / size
    crease = 0.5 + 0.5 * np.sin((xx * 24.0 + base * 1.4) * 2.0 * math.pi)
    height = 0.65 * (1.0 - pores) + 0.25 * base + 0.10 * crease
    _save_rgb(P1_DIR / "skin_normal.png", _height_to_normal(height, strength=4.5))

    rough = np.clip(0.46 + pores * 0.18 + (base - 0.5) * 0.10, 0.34, 0.72)
    _save_gray(P1_DIR / "skin_roughness.png", rough)


def make_water_maps(size: int = 1024) -> None:
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32) / size
    # Superposition of periodic directional waves + capillary fbm
    h = np.zeros((size, size), dtype=np.float32)
    waves = [
        (2, 3, 0.25, 0.3),
        (-3, 2, 0.22, 1.1),
        (5, -4, 0.14, 2.0),
        (7, 6, 0.10, 0.7),
        (-9, -5, 0.07, 1.8),
        (13, 11, 0.05, 0.4),
        (-17, 13, 0.04, 2.5),
    ]
    for fx, fy, amp, phase in waves:
        h += amp * np.sin((xx * fx + yy * fy) * 2.0 * math.pi + phase)
    cap = _fbm_periodic(size, [(24, 0.5), (48, 0.3), (96, 0.2)], seed=505)
    h = (h - h.min()) / max(h.max() - h.min(), 1e-6)
    height = 0.72 * h + 0.28 * cap
    _save_rgb(P1_DIR / "water_normal.png", _height_to_normal(height, strength=5.0))
    rough = np.clip(0.03 + 0.07 * cap, 0.02, 0.14)
    _save_gray(P1_DIR / "water_roughness.png", rough)


def make_rain_glass_maps(size: int = 1024) -> None:
    rng = np.random.default_rng(606)
    height = _fbm_periodic(size, [(8, 0.4), (16, 0.35), (32, 0.25)], seed=607) * 0.12
    mask = np.zeros((size, size), dtype=np.float32)
    # Periodic raindrop beads + faint vertical streaks
    for _ in range(420):
        cx = int(rng.integers(0, size))
        cy = int(rng.integers(0, size))
        rad = float(rng.uniform(4.0, 13.0))
        r_int = int(math.ceil(rad))
        ys = np.arange(-r_int, r_int + 1)
        xs = np.arange(-r_int, r_int + 1)
        gy, gx = np.meshgrid(ys, xs, indexing="ij")
        dist = np.sqrt(gx * gx + (gy * 0.85) ** 2)
        bead = np.clip(1.0 - (dist / rad) ** 2, 0.0, 1.0)
        iy = (cy + gy) % size
        ix = (cx + gx) % size
        height[iy, ix] = np.maximum(height[iy, ix], bead * 0.95)
        mask[iy, ix] = np.maximum(mask[iy, ix], (bead > 0.05).astype(np.float32))
    # Subtle downward streaks
    for _ in range(55):
        cx = int(rng.integers(0, size))
        cy = int(rng.integers(0, size))
        slen = int(rng.integers(60, 220))
        sw = float(rng.uniform(1.8, 3.6))
        for s in range(slen):
            y = (cy + s) % size
            wob = int(round(math.sin(s * 0.09) * 1.4))
            for dx in range(-3, 4):
                x = (cx + wob + dx) % size
                v = max(0.0, 1.0 - (abs(dx) / sw) ** 2) * (1.0 - s / slen) * 0.48
                if v > height[y, x]:
                    height[y, x] = v
                if v > 0.05:
                    mask[y, x] = max(mask[y, x], 0.75)
    _save_rgb(P1_DIR / "rain_glass_normal.png", _height_to_normal(height, strength=7.5))
    rough = np.clip(0.18 * (1.0 - mask) + 0.02 * mask, 0.02, 0.25)
    _save_gray(P1_DIR / "rain_glass_roughness.png", rough)


def make_puddle_mask(size: int = 1024) -> None:
    fbm = _fbm_periodic(size, [(2, 0.42), (4, 0.30), (8, 0.16), (16, 0.08), (32, 0.04)], seed=707)
    puddle = np.clip((fbm - 0.50) * 6.5, 0.0, 1.0)
    puddle = puddle * puddle * (3.0 - 2.0 * puddle)
    _save_gray(P1_DIR / "puddle_mask.png", puddle)


def make_plastic_micro_maps(size: int = 1024) -> None:
    pebble = _fbm_periodic(size, [(64, 0.45), (128, 0.35), (256, 0.20)], seed=808)
    scuff = _fbm_periodic(size, [(6, 0.5), (12, 0.3), (24, 0.2)], seed=809)
    _save_rgb(P1_DIR / "plastic_micro_normal.png", _height_to_normal(pebble, strength=2.6))
    rough = np.clip(0.32 + 0.18 * scuff + 0.08 * pebble, 0.22, 0.62)
    _save_gray(P1_DIR / "plastic_micro_roughness.png", rough)


def make_foliage_cluster(size: int = 1024) -> None:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    rng = np.random.default_rng(909)
    # Central twig
    draw.line([(size // 2, size - 20), (size // 2, size // 6)], fill=(66, 52, 34, 255), width=14)
    for _ in range(95):
        angle = rng.uniform(-math.pi * 0.9, -math.pi * 0.1)
        dist = rng.uniform(30, size * 0.40)
        cx = int(size * 0.5 + math.cos(angle) * dist * 1.08)
        cy = int(size * 0.55 + math.sin(angle) * dist * 0.95)
        lw = int(rng.uniform(22, 42))
        lh = int(rng.uniform(55, 110))
        g_col = (
            int(rng.integers(48, 86)),
            int(rng.integers(76, 122)),
            int(rng.integers(38, 62)),
            255,
        )
        leaf = Image.new("RGBA", (lw * 2 + 4, lh * 2 + 4), (0, 0, 0, 0))
        ld = ImageDraw.Draw(leaf)
        ld.polygon([(lw + 2, 2), (lw * 2, lh), (lw + 2, lh * 2), (4, lh)], fill=g_col)
        ld.line([(lw + 2, 6), (lw + 2, lh * 2 - 4)], fill=(g_col[0] + 18, g_col[1] + 22, g_col[2] + 10, 255), width=2)
        rot = leaf.rotate(float(rng.uniform(-75, 75)), expand=True)
        img.alpha_composite(rot, (cx - rot.width // 2, cy - rot.height // 2))
    img.save(P1_DIR / "foliage_cluster.png")


def make_stitch_maps(size: int = 512) -> None:
    """Periodic leather seam cross-stitch normal/color/roughness maps for Phase 2 gloves."""
    h = _fbm_periodic(size, [(16, 0.4), (32, 0.35), (64, 0.25)], seed=1010) * 0.22
    c = np.zeros((size, size, 3), dtype=np.float32)
    c[..., 0] = 0.27
    c[..., 1] = 0.19
    c[..., 2] = 0.13
    r = np.full((size, size), 0.58, dtype=np.float32)
    # Central seam groove + alternating saddle stitches
    cx = size // 2
    for dx in range(-4, 5):
        h[:, cx + dx] *= 0.25
        c[:, cx + dx] *= 0.55
    for y in range(12, size, 32):
        # Stitch left & right of seam
        for s_off in (-16, 16):
            for dy in range(0, 18):
                yy = (y + dy) % size
                for dx in range(-3, 4):
                    xx = cx + s_off + dx
                    bump = max(0.0, 1.0 - (abs(dx) / 3.5) ** 2) * max(0.0, 1.0 - ((dy - 9) / 10.0) ** 2)
                    if bump > 0.08:
                        h[yy, xx] = max(h[yy, xx], 0.4 + bump * 0.55)
                        c[yy, xx] = np.array([0.74, 0.64, 0.44]) * (0.85 + 0.15 * bump)
                        r[yy, xx] = 0.78
    _save_rgb(P2_DIR / "stitch_color.png", c * 255.0)
    _save_rgb(P2_DIR / "stitch_normal.png", _height_to_normal(h, strength=6.0))
    _save_gray(P2_DIR / "stitch_roughness.png", r)


def make_watch_dial(size: int = 512) -> None:
    img = Image.new("RGB", (size, size), (18, 22, 24))
    draw = ImageDraw.Draw(img)
    cx = cy = size // 2
    rad = int(size * 0.46)
    draw.ellipse((cx - rad, cy - rad, cx + rad, cy + rad), fill=(20, 24, 26), outline=(140, 148, 152), width=6)
    for i in range(60):
        ang = math.radians(i * 6 - 90)
        is_hr = (i % 5 == 0)
        r0 = rad * (0.76 if is_hr else 0.87)
        r1 = rad * 0.94
        x0, y0 = cx + math.cos(ang) * r0, cy + math.sin(ang) * r0
        x1, y1 = cx + math.cos(ang) * r1, cy + math.sin(ang) * r1
        col = (224, 232, 210) if is_hr else (120, 130, 128)
        draw.line([(x0, y0), (x1, y1)], fill=col, width=7 if is_hr else 2)
    # Cardinal rescue-orange 12 o'clock triangle
    draw.polygon([(cx, cy - int(rad * 0.72)), (cx - 14, cy - int(rad * 0.90)), (cx + 14, cy - int(rad * 0.90))], fill=(217, 92, 34))
    # Tiny compass / label text ticks
    draw.line([(cx, cy), (cx + int(rad * 0.35), cy - int(rad * 0.48))], fill=(228, 236, 220), width=10)
    draw.line([(cx, cy), (cx - int(rad * 0.48), cy + int(rad * 0.14))], fill=(212, 222, 206), width=6)
    draw.line([(cx, cy), (cx + int(rad * 0.12), cy + int(rad * 0.66))], fill=(217, 92, 34), width=3)
    draw.ellipse((cx - 12, cy - 12, cx + 12, cy + 12), fill=(195, 202, 205))
    img.save(P2_DIR / "watch_dial.png")


def main() -> None:
    make_skin_maps(1024)
    make_water_maps(1024)
    make_rain_glass_maps(1024)
    make_puddle_mask(1024)
    make_plastic_micro_maps(1024)
    make_foliage_cluster(1024)
    make_stitch_maps(512)
    make_watch_dial(512)
    print(f"Generated seamless procedural maps in {P1_DIR} and {P2_DIR}")


if __name__ == "__main__":
    main()
