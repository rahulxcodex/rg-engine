"""Generate 8 seamless 4x4 RGBA game-ready VFX flipbook atlases (1024x1024, 256px/cell).

Saved to blender/textures/phase09/flipbooks/:
- fx_fire_flipbook.png
- fx_smoke_flipbook.png
- fx_sparks_flipbook.png
- fx_dust_flipbook.png
- fx_muzzle_flipbook.png
- fx_explosion_flipbook.png
- fx_splash_flipbook.png
- fx_ripple_foam_flipbook.png

Also builds a dark-backed contact sheet:
- blender/renders/phase09/vfx_flipbooks/flipbooks_sheet.png
"""

from __future__ import annotations

import math
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
OUT_DIR = REPO_ROOT / "blender" / "textures" / "phase09" / "flipbooks"
SHEET_DIR = REPO_ROOT / "blender" / "renders" / "phase09" / "vfx_flipbooks"
OUT_DIR.mkdir(parents=True, exist_ok=True)
SHEET_DIR.mkdir(parents=True, exist_ok=True)

CELL = 256
GRID = 4
ATLAS = CELL * GRID


def _hash2(ix: np.ndarray, iy: np.ndarray, seed: int) -> np.ndarray:
    n = (ix * 374761393 + iy * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    n = n ^ (n >> 16)
    return n.astype(np.float32) / 4294967295.0


def value_noise(x: np.ndarray, y: np.ndarray, period: int = 8, seed: int = 1) -> np.ndarray:
    ix = np.floor(x).astype(np.int64)
    iy = np.floor(y).astype(np.int64)
    fx = x - ix
    fy = y - iy
    ux = fx * fx * (3.0 - 2.0 * fx)
    uy = fy * fy * (3.0 - 2.0 * fy)
    ix0 = np.mod(ix, period)
    iy0 = np.mod(iy, period)
    ix1 = np.mod(ix + 1, period)
    iy1 = np.mod(iy + 1, period)
    a = _hash2(ix0, iy0, seed)
    b = _hash2(ix1, iy0, seed)
    c = _hash2(ix0, iy1, seed)
    d = _hash2(ix1, iy1, seed)
    return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy


def fbm(u: np.ndarray, v: np.ndarray, octaves: int = 5, base_freq: int = 4, seed: int = 1) -> np.ndarray:
    val = np.zeros_like(u, dtype=np.float32)
    amp = 0.5
    norm = 0.0
    freq = base_freq
    for o in range(octaves):
        val += amp * value_noise(u * freq, v * freq, period=freq, seed=seed + o * 37)
        norm += amp
        amp *= 0.5
        freq *= 2
    return val / max(norm, 1e-6)


def make_grid():
    lin = np.linspace(0.0, 1.0, CELL, endpoint=False, dtype=np.float32)
    u, v = np.meshgrid(lin, lin)
    return u, v


def _save_atlas(frames: list[np.ndarray], out_path: Path) -> None:
    atlas = np.zeros((ATLAS, ATLAS, 4), dtype=np.uint8)
    for idx, fr in enumerate(frames):
        r = idx // GRID
        c = idx % GRID
        atlas[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL] = fr
    Image.fromarray(atlas, mode="RGBA").save(out_path)


def _clamp01(x: np.ndarray) -> np.ndarray:
    return np.clip(x, 0.0, 1.0)


def _to_u8(rgba: np.ndarray) -> np.ndarray:
    return np.clip(rgba * 255.0, 0, 255).astype(np.uint8)


def gen_fire() -> list[np.ndarray]:
    u, v = make_grid()
    frames = []
    # v=0 top, v=1 bottom
    for i in range(16):
        ph = i / 16.0
        # Seamless upward scroll + gentle periodic sway
        sway = 0.06 * np.sin(2.0 * math.pi * (ph + v * 0.6))
        nv = (v + ph * 1.0) % 1.0
        n1 = fbm(u + sway, nv, octaves=5, base_freq=4, seed=11)
        n2 = fbm(u - sway * 0.7, (v + ph * 2.0) % 1.0, octaves=4, base_freq=6, seed=73)
        turb = 0.65 * n1 + 0.35 * n2
        # Teardrop flame mask anchored near bottom
        dx = (u - 0.5 + sway * (1.0 - v)) / (0.28 * (0.22 + 0.95 * np.power(v, 0.55)))
        dy = (v - 0.68) / 0.42
        dist = np.sqrt(dx * dx + np.maximum(0.0, dy) ** 2 * 0.8 + np.maximum(0.0, -dy) ** 2 * 0.55)
        height_fade = _clamp01(v * 1.35) * _clamp01((1.0 - v) * 4.5 + 0.1)
        density = _clamp01((1.12 - dist + (turb - 0.5) * 0.95) * (0.45 + 0.9 * v)) * height_fade
        alpha = _clamp01((density - 0.14) * 2.4)
        # Blackbody ramp: dark soot -> deep crimson -> orange -> golden -> white-yellow core
        t = _clamp01(density * 1.15)
        r = _clamp01(t * 2.8)
        g = _clamp01((t - 0.22) * 2.1)
        b = _clamp01((t - 0.62) * 2.5)
        # Multiply edge glow slightly so additive/alpha both pop
        rgba = np.stack([r, g, b, alpha], axis=-1)
        frames.append(_to_u8(rgba))
    return frames


def gen_smoke() -> list[np.ndarray]:
    u, v = make_grid()
    frames = []
    for i in range(16):
        ph = i / 16.0
        # Seamless curl drift
        dx = (u - 0.5)
        dy = (v - 0.55)
        ang = 2.0 * math.pi * ph
        n1 = fbm((u + 0.15 * math.cos(ang)) % 1.0, (v + ph) % 1.0, octaves=5, base_freq=4, seed=29)
        n2 = fbm((u + 0.12 * math.sin(ang)) % 1.0, (v + ph * 0.5) % 1.0, octaves=4, base_freq=8, seed=97)
        rad = np.sqrt(dx * dx + dy * dy) / 0.44
        billow = _clamp01(1.05 - rad + (n1 - 0.48) * 0.85)
        alpha = _clamp01((billow - 0.22) * 1.65) * 0.88
        # Directional top-left sunlit shading + deep cool underside
        shade = _clamp01(0.28 + 0.45 * (1.0 - v) + 0.42 * (n2 - 0.35))
        r = shade * 0.80
        g = shade * 0.82
        b = shade * 0.86
        frames.append(_to_u8(np.stack([r, g, b, alpha], axis=-1)))
    return frames


def gen_sparks() -> list[np.ndarray]:
    frames = []
    rng_base = np.random.default_rng(42)
    n_sparks = 52
    angles = rng_base.uniform(-0.95, 0.95, n_sparks) - math.pi * 0.5
    speeds = rng_base.uniform(0.45, 1.35, n_sparks)
    starts = rng_base.uniform(0.0, 0.28, n_sparks)
    for i in range(16):
        t_glob = i / 15.0
        img = Image.new("RGBA", (CELL, CELL), (0, 0, 0, 0))
        dr = ImageDraw.Draw(img)
        for s in range(n_sparks):
            age = (t_glob - starts[s])
            if age < 0.0 or age > 0.85:
                continue
            life = age / 0.85
            vx = math.cos(angles[s]) * speeds[s] * 0.62
            vy = math.sin(angles[s]) * speeds[s] * 0.72
            g = 0.88
            px = 0.5 + vx * age
            py = 0.84 + vy * age + 0.5 * g * age * age
            prev_age = max(0.0, age - 0.085)
            ox = 0.5 + vx * prev_age
            oy = 0.84 + vy * prev_age + 0.5 * g * prev_age * prev_age
            fade = (1.0 - life) ** 1.15
            col_halo = (255, int(95 + 75 * fade), 10, int(130 * fade))
            col_outer = (255, int(145 + 75 * fade), 28, int(230 * fade))
            col_core = (255, int(238 + 17 * fade), int(185 * fade), int(255 * fade))
            w = max(2, int(4.0 * fade + 1))
            dr.line([(ox * CELL, oy * CELL), (px * CELL, py * CELL)], fill=col_halo, width=w + 6)
            dr.line([(ox * CELL, oy * CELL), (px * CELL, py * CELL)], fill=col_outer, width=w + 2)
            dr.line([(ox * CELL, oy * CELL), (px * CELL, py * CELL)], fill=col_core, width=w)
        frames.append(np.array(img, dtype=np.uint8))
    return frames


def gen_dust() -> list[np.ndarray]:
    u, v = make_grid()
    frames = []
    for i in range(16):
        t = i / 15.0
        expand = 0.16 + 0.34 * math.sqrt(t)
        fade = math.sin(math.pi * min(1.0, t * 0.96 + 0.02)) ** 0.75
        n = fbm(u, (v + t * 0.25) % 1.0, octaves=5, base_freq=5, seed=131)
        dx = (u - 0.5) / (expand * 1.15)
        dy = (v - 0.54) / (expand * 0.85)
        rad = np.sqrt(dx * dx + dy * dy)
        cloud = _clamp01(1.05 - rad + (n - 0.48) * 0.9)
        alpha = _clamp01((cloud - 0.24) * 1.55) * fade * 0.82
        # Warm wet limestone dust palette
        lit = _clamp01(0.42 + 0.35 * (1.0 - v) + 0.28 * (n - 0.4))
        rgba = np.stack([lit * 0.90, lit * 0.86, lit * 0.78, alpha], axis=-1)
        frames.append(_to_u8(rgba))
    return frames


def gen_muzzle() -> list[np.ndarray]:
    u, v = make_grid()
    frames = []
    for i in range(16):
        t = i / 15.0
        dx = u - 0.5
        dy = v - 0.5
        rad = np.sqrt(dx * dx + dy * dy)
        ang = np.arctan2(dy, dx)
        n1 = fbm((u + t * 0.15) % 1.0, (v - t * 0.12) % 1.0, octaves=5, base_freq=6, seed=205)
        n2 = fbm((u - t * 0.2) % 1.0, (v + t * 0.1) % 1.0, octaves=4, base_freq=10, seed=277)
        turb = 0.62 * n1 + 0.38 * n2
        # Asymmetric vented gas lobes + expanding turbulent smoke cloud across all 16 frames
        vent = 0.55 + 0.45 * np.power(0.5 + 0.5 * np.cos(ang * 3.0 + turb * 2.4), 2.0)
        blast_r = 0.18 + 0.24 * (t ** 0.45)
        density = _clamp01((blast_r * vent - rad + (turb - 0.48) * 0.28) * 6.5)
        heat = _clamp01((1.0 - t * 1.18) * 1.35 * density)
        # Early bright hot flash -> late wispy gunsmoke
        smoke_col = 0.22 + 0.32 * (1.0 - t) + 0.18 * (n2 - 0.5)
        r = np.maximum(smoke_col, _clamp01(heat * 2.7))
        g = np.maximum(smoke_col * 0.98, _clamp01((heat - 0.20) * 2.15))
        b = np.maximum(smoke_col * 0.95, _clamp01((heat - 0.56) * 2.5))
        alpha = _clamp01(density * (1.0 - 0.72 * (t ** 1.45)) * 1.35)
        frames.append(_to_u8(np.stack([r, g, b, alpha], axis=-1)))
    return frames


def gen_explosion() -> list[np.ndarray]:
    u, v = make_grid()
    frames = []
    for i in range(16):
        t = i / 15.0
        radius = 0.14 + 0.34 * (t ** 0.55)
        n = fbm((u + t * 0.2) % 1.0, (v - t * 0.15) % 1.0, octaves=5, base_freq=5, seed=313)
        dx = u - 0.5
        dy = v - 0.52
        rad = np.sqrt(dx * dx + dy * dy) / max(radius, 0.05)
        density = _clamp01(1.12 - rad + (n - 0.48) * 0.95)
        alpha = _clamp01((density - 0.18) * 2.2) * (1.0 - 0.65 * (t ** 2.2))
        # Cool from blinding white-yellow fireball -> orange -> dark soot smoke
        heat = _clamp01(density * (1.35 - t * 1.15) + 0.18 * (n - 0.5))
        soot = 0.14 + 0.22 * (1.0 - v)
        r = np.maximum(soot, _clamp01(heat * 2.6))
        g = np.maximum(soot * 0.96, _clamp01((heat - 0.25) * 2.0))
        b = np.maximum(soot * 0.92, _clamp01((heat - 0.62) * 2.4))
        frames.append(_to_u8(np.stack([r, g, b, alpha], axis=-1)))
    return frames


def gen_splash() -> list[np.ndarray]:
    u, v = make_grid()
    frames = []
    rng = np.random.default_rng(77)
    n_drops = 52
    angs = rng.uniform(-1.18, 1.18, n_drops) - math.pi * 0.5
    spds = rng.uniform(0.32, 1.05, n_drops)
    rads = rng.uniform(1.8, 5.2, n_drops)
    for i in range(16):
        t = i / 15.0
        # Soft mist plume eroded by curl fBm
        n = fbm(u, (v + t * 0.3) % 1.0, octaves=5, base_freq=6, seed=419)
        plume_h = max(0.08, math.sin(math.pi * min(1.0, t * 1.05)) * 0.54)
        plume_w = 0.12 + 0.30 * (t ** 0.65)
        dx = (u - 0.5) / plume_w
        dy = (v - (0.86 - plume_h * 0.45)) / (plume_h * 0.65)
        rad = np.sqrt(dx * dx + dy * dy)
        spray = _clamp01(1.05 - rad + (n - 0.48) * 1.05) * _clamp01((0.90 - v) * 6.0)
        alpha = _clamp01((spray - 0.25) * 1.65) * (1.0 - 0.62 * (t ** 1.6)) * 0.78
        lit = _clamp01(0.76 + 0.24 * (1.0 - v) + 0.18 * (n - 0.5))
        base = Image.fromarray(_to_u8(np.stack([lit * 0.88, lit * 0.94, lit * 1.0, alpha], axis=-1)), mode="RGBA")
        dr = ImageDraw.Draw(base)
        for s in range(n_drops):
            vx = math.cos(angs[s]) * spds[s] * 0.55
            vy = math.sin(angs[s]) * spds[s] * 0.78
            px = 0.5 + vx * t
            py = 0.84 + vy * t + 0.5 * 1.15 * t * t
            fade = max(0.0, 1.0 - t * 1.02)
            a = int(235 * fade)
            r = rads[s] * (0.55 + 0.55 * fade)
            if a > 6:
                dr.ellipse((px * CELL - r, py * CELL - r, px * CELL + r, py * CELL + r), fill=(228, 244, 255, a))
        frames.append(np.array(base, dtype=np.uint8))
    return frames


def gen_ripple_foam() -> list[np.ndarray]:
    u, v = make_grid()
    dx = u - 0.5
    dy = v - 0.5
    rad = np.sqrt(dx * dx + dy * dy)
    frames = []
    for i in range(16):
        ph = i / 16.0
        n_warp = fbm(u, (v + ph * 0.5) % 1.0, octaves=4, base_freq=5, seed=505)
        n_fine = fbm((u + ph * 0.3) % 1.0, v, octaves=5, base_freq=10, seed=617)
        rad_w = rad + (n_warp - 0.5) * 0.085
        r1 = (rad_w - ph * 0.44)
        r2 = (rad_w - ((ph + 0.48) % 1.0) * 0.44)
        r3 = (rad_w - ((ph + 0.24) % 1.0) * 0.44)
        ring1 = np.exp(-(r1 / 0.036) ** 2) * _clamp01(1.0 - rad / 0.46)
        ring2 = np.exp(-(r2 / 0.044) ** 2) * _clamp01(1.0 - rad / 0.46) * 0.72
        ring3 = np.exp(-(r3 / 0.024) ** 2) * _clamp01(1.0 - rad / 0.46) * 0.45
        foam = _clamp01((ring1 + ring2 + ring3) * (0.28 + 1.15 * (n_fine ** 1.4)))
        alpha = _clamp01((foam - 0.08) * 1.45) * 0.88
        r = _clamp01(0.76 + 0.22 * foam)
        g = _clamp01(0.87 + 0.11 * foam)
        b = _clamp01(0.92 + 0.06 * foam)
        frames.append(_to_u8(np.stack([r, g, b, alpha], axis=-1)))
    return frames


def build_contact_sheet(atlases: dict[str, Path], out_png: Path) -> None:
    cols, rows = 4, 2
    tw, th = 320, 344
    sheet = Image.new("RGB", (cols * tw + 20, rows * th + 20), (14, 17, 22))
    dr = ImageDraw.Draw(sheet)
    for idx, (label, path) in enumerate(atlases.items()):
        c = idx % cols
        r = idx // cols
        x0 = 10 + c * tw
        y0 = 10 + r * th
        im = Image.open(path).convert("RGBA").resize((308, 308), Image.Resampling.LANCZOS)
        bg = Image.new("RGBA", (308, 308), (22, 26, 34, 255))
        bg.alpha_composite(im)
        sheet.paste(bg.convert("RGB"), (x0 + 6, y0 + 6))
        dr.rectangle((x0 + 5, y0 + 5, x0 + 314, y0 + 314), outline=(72, 82, 98), width=1)
        dr.text((x0 + 10, y0 + 320), f"{label} (4x4 RGBA 1024px)", fill=(225, 232, 240))
    sheet.save(out_png)


def main() -> None:
    specs = {
        "fx_fire_flipbook": gen_fire,
        "fx_smoke_flipbook": gen_smoke,
        "fx_sparks_flipbook": gen_sparks,
        "fx_dust_flipbook": gen_dust,
        "fx_muzzle_flipbook": gen_muzzle,
        "fx_explosion_flipbook": gen_explosion,
        "fx_splash_flipbook": gen_splash,
        "fx_ripple_foam_flipbook": gen_ripple_foam,
    }
    paths = {}
    for name, fn in specs.items():
        p = OUT_DIR / f"{name}.png"
        _save_atlas(fn(), p)
        paths[name] = p
        print(f"Generated {p} ({p.stat().st_size // 1024} KB)")
    sheet_p = SHEET_DIR / "flipbooks_sheet.png"
    build_contact_sheet(paths, sheet_p)
    print(f"Saved contact sheet: {sheet_p}")


if __name__ == "__main__":
    main()
