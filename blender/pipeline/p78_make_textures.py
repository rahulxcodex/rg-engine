"""Generate crisp botanical alpha-cutout foliage atlases, architectural signage, posters,
helipad markings, and realistic creature coat/feather/scale textures via PIL + NumPy.

All outputs are original artwork authored for rg-engine (DEADZONE / Second Bell).
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[2]
T7 = REPO_ROOT / "blender" / "textures" / "phase07"
T8 = REPO_ROOT / "blender" / "textures" / "phase08"
T7.mkdir(parents=True, exist_ok=True)
T8.mkdir(parents=True, exist_ok=True)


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
    # Multi-scale vertical rain-streak + blotch weathering
    low = rng.normal(0.0, 1.0, (max(4, h // 16), max(4, w // 16))).astype(np.float32)
    low_im = Image.fromarray(((low * 0.2 + 0.5).clip(0, 1) * 255).astype(np.uint8)).resize((w, h), Image.BILINEAR)
    streak = rng.normal(0.0, 1.0, (max(4, h // 48), w)).astype(np.float32)
    streak_im = Image.fromarray(((streak * 0.18 + 0.5).clip(0, 1) * 255).astype(np.uint8)).resize((w, h), Image.BILINEAR)
    g = (np.asarray(low_im, dtype=np.float32) / 255.0 * 0.6 + np.asarray(streak_im, dtype=np.float32) / 255.0 * 0.4)
    # Darken slightly toward top/bottom edges for realistic mounting grime
    yy = np.linspace(0, 1, h)[:, None]
    edge = (np.exp(-yy * 8.0) + np.exp(-(1.0 - yy) * 7.0)) * 0.25
    mult = (1.0 - strength * (g * 0.9 + edge)).clip(0.55, 1.05)
    if arr.shape[2] == 4:
        arr[:, :, :3] = (arr[:, :, :3] * mult[:, :, None]).clip(0, 255)
    else:
        arr = (arr * mult[:, :, None]).clip(0, 255)
    return Image.fromarray(arr.astype(np.uint8))


def make_p7_signage():
    # 1. West Road Clinic illuminated fascia lightbox (1024 x 280)
    im = Image.new("RGB", (1024, 280), (222, 220, 212))
    d = ImageDraw.Draw(im)
    # Enamel green frame border + mounting rivets
    d.rectangle([0, 0, 1023, 279], outline=(44, 82, 68), width=22)
    d.rectangle([28, 28, 995, 251], outline=(58, 98, 82), width=3)
    # Crisp medical cross inside dark emerald circle on left
    cx, cy = 148, 140
    d.ellipse([cx - 82, cy - 82, cx + 82, cy + 82], fill=(42, 108, 80), outline=(28, 68, 52), width=5)
    d.rectangle([cx - 52, cy - 19, cx + 52, cy + 19], fill=(238, 240, 234))
    d.rectangle([cx - 19, cy - 52, cx + 19, cy + 52], fill=(238, 240, 234))
    # Typography
    d.text((262, 62), "WEST ROAD CLINIC", fill=(32, 46, 40), font=_font(64, bold=True))
    d.rectangle([262, 148, 946, 156], fill=(208, 92, 34))  # rescue orange accent stripe
    d.text((264, 170), "SECTOR 07  •  TRIAGE & INTAKE  •  OPEN", fill=(68, 78, 72), font=_font(28, bold=True))
    # Rivet dots
    for rx in (18, 512, 1005):
        for ry in (18, 261):
            d.ellipse([rx - 5, ry - 5, rx + 5, ry + 5], fill=(95, 98, 96))
    _add_grime(im, 0.24, seed=11).save(T7 / "sign_clinic.png")

    # 2. Illuminated green EXIT sign (512 x 192)
    im = Image.new("RGB", (512, 192), (24, 96, 62))
    d = ImageDraw.Draw(im)
    d.rectangle([8, 8, 503, 183], outline=(18, 40, 30), width=10)
    d.text((76, 44), "EXIT", fill=(224, 248, 232), font=_font(104, bold=True))
    # Double stripe rescue arrow
    d.polygon([(388, 60), (446, 96), (388, 132), (388, 110), (350, 110), (350, 82), (388, 82)], fill=(230, 248, 235))
    _add_grime(im, 0.14, seed=12).save(T7 / "sign_exit.png")

    # 3. Cottage enamel house number plaque (512 x 256)
    im = Image.new("RGB", (512, 256), (42, 62, 76))
    d = ImageDraw.Draw(im)
    d.rectangle([10, 10, 501, 245], outline=(218, 214, 200), width=8)
    d.text((196, 28), "I-4", fill=(234, 230, 216), font=_font(82, bold=True))
    d.text((92, 146), "LINE COTTAGE  •  14", fill=(214, 208, 194), font=_font(32, bold=True))
    _add_grime(im, 0.30, seed=13).save(T7 / "sign_cottage.png")

    # 4. Clinic waiting room poster / triage notice board (512 x 640)
    im = Image.new("RGB", (512, 640), (226, 220, 206))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 511, 105], fill=(42, 92, 72))
    d.text((34, 26), "BELL PROTOCOL", fill=(240, 240, 232), font=_font(46, bold=True))
    d.text((34, 132), "1. FIRST BELL — STAY INDOORS", fill=(36, 40, 38), font=_font(24, bold=True))
    d.text((34, 174), "2. SECOND BELL — REPORT TO", fill=(36, 40, 38), font=_font(24, bold=True))
    d.text((62, 206), "NORTH OR SOUTH GATE", fill=(36, 40, 38), font=_font(24, bold=True))
    d.rectangle([34, 266, 478, 282], fill=(208, 92, 34))
    d.text((34, 304), "EVACUATION ROUTE: DOUBLE", fill=(36, 40, 38), font=_font(22, bold=True))
    d.text((34, 336), "ORANGE STRIPE TO PAD 07", fill=(36, 40, 38), font=_font(22, bold=True))
    # Simple schematic map lines
    d.rectangle([42, 392, 470, 594], fill=(208, 204, 192), outline=(88, 92, 86), width=3)
    d.line([(80, 560), (240, 460), (420, 430)], fill=(208, 92, 34), width=8)
    d.ellipse([226, 446, 254, 474], fill=(42, 108, 80))
    _add_grime(im, 0.25, seed=14).save(T7 / "poster_clinic.png")

    # 5. Helipad I2 surface texture (1024 x 1024)
    im = Image.new("RGB", (1024, 1024), (66, 70, 72))
    d = ImageDraw.Draw(im)
    # Concrete seam grid
    for k in range(0, 1024, 256):
        d.line([(k, 0), (k, 1024)], fill=(46, 48, 50), width=4)
        d.line([(0, k), (1024, k)], fill=(46, 48, 50), width=4)
    # Yellow weathered circle + white H
    d.ellipse([112, 112, 912, 912], outline=(212, 174, 52), width=38)
    d.rectangle([330, 260, 412, 764], fill=(224, 222, 214))
    d.rectangle([612, 260, 694, 764], fill=(224, 222, 214))
    d.rectangle([412, 470, 612, 554], fill=(224, 222, 214))
    # Sector 07 stencil
    d.text((406, 804), "SEC 07", fill=(214, 176, 54), font=_font(54, bold=True))
    _add_grime(im, 0.35, seed=15).save(T7 / "helipad_surface.png")

    # 6. Clinic analog wall clock face (512 x 512) stopped at 07:14 (Second Bell!)
    im = Image.new("RGB", (512, 512), (232, 228, 214))
    d = ImageDraw.Draw(im)
    d.ellipse([12, 12, 500, 500], fill=(236, 232, 218), outline=(38, 42, 44), width=18)
    for m in range(60):
        a = math.radians(m * 6 - 90)
        r0 = 200 if m % 5 == 0 else 214
        r1 = 228
        d.line([(256 + math.cos(a) * r0, 256 + math.sin(a) * r0), (256 + math.cos(a) * r1, 256 + math.sin(a) * r1)],
               fill=(28, 30, 32), width=6 if m % 5 == 0 else 2)
    f_clk = _font(36, bold=True)
    for hr in range(1, 13):
        a = math.radians(hr * 30 - 90)
        tx = 256 + math.cos(a) * 165 - (18 if hr >= 10 else 10)
        ty = 256 + math.sin(a) * 165 - 18
        d.text((tx, ty), str(hr), fill=(26, 28, 30), font=f_clk)
    # Hands stopped at 07:14 + red second hand
    for ang_d, ln, w, col in ((217 - 90, 120, 12, (24, 26, 28)), (84 - 90, 168, 8, (24, 26, 28)), (210 - 90, 185, 4, (176, 40, 34))):
        a = math.radians(ang_d)
        d.line([(256, 256), (256 + math.cos(a) * ln, 256 + math.sin(a) * ln)], fill=col, width=w)
    d.ellipse([244, 244, 268, 268], fill=(32, 34, 36))
    _add_grime(im, 0.14, seed=19).save(T7 / "clock_face.png")


def make_pine_needle_spray(path: Path):
    """Realistic RGBA Scots pine branching needle-fascicle spray (1024x1024 alpha cutout)."""
    S = 1024
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    rng = random.Random(201)

    def draw_fascicle_cluster(cx, cy, base_ang, n_needles, length, spread, col_base):
        for _ in range(n_needles):
            a = base_ang + rng.uniform(-spread, spread)
            ln = length * rng.uniform(0.68, 1.18)
            ex = cx + math.cos(a) * ln
            ey = cy + math.sin(a) * ln
            shade = rng.uniform(0.75, 1.25)
            r = int(min(255, col_base[0] * shade))
            g = int(min(255, col_base[1] * shade))
            b = int(min(255, col_base[2] * shade))
            # Slightly lighter needle tips for crisp sunlit silhouette
            w = rng.choice([3, 4, 5])
            d.line([(cx, cy), (ex, ey)], fill=(r, g, b, 255), width=w)
            d.line([(cx + (ex - cx) * 0.65, cy + (ey - cy) * 0.65), (ex, ey)],
                   fill=(min(255, r + 14), min(255, g + 22), min(255, b + 8), 255), width=max(2, w - 1))

    # Central woody twig curving up from bottom-center (0,0 UV = bottom)
    pts_main = [(S * 0.5, S * 0.96), (S * 0.49, S * 0.72), (S * 0.51, S * 0.46), (S * 0.50, S * 0.16)]
    d.line(pts_main, fill=(64, 42, 28, 255), width=22)

    sub_twigs = [
        ((S * 0.50, S * 0.84), (S * 0.16, S * 0.66)),
        ((S * 0.50, S * 0.80), (S * 0.84, S * 0.62)),
        ((S * 0.50, S * 0.64), (S * 0.12, S * 0.44)),
        ((S * 0.51, S * 0.58), (S * 0.88, S * 0.38)),
        ((S * 0.50, S * 0.44), (S * 0.18, S * 0.22)),
        ((S * 0.50, S * 0.40), (S * 0.82, S * 0.20)),
        ((S * 0.50, S * 0.28), (S * 0.32, S * 0.08)),
        ((S * 0.50, S * 0.26), (S * 0.68, S * 0.08)),
    ]
    for p0, p1 in sub_twigs:
        d.line([p0, p1], fill=(72, 48, 32, 255), width=13)
        ang = math.atan2(p1[1] - p0[1], p1[0] - p0[0])
        for step in (0.18, 0.36, 0.54, 0.72, 0.88, 1.0):
            cx = p0[0] + (p1[0] - p0[0]) * step
            cy = p0[1] + (p1[1] - p0[1]) * step
            c = (24, 46, 22) if step < 0.50 else (38, 66, 30)
            draw_fascicle_cluster(cx, cy, ang, n_needles=44, length=132 * (0.78 + 0.32 * step), spread=1.55, col_base=c)
    for step in (0.18, 0.38, 0.58, 0.78, 0.90):
        cy = S * (0.88 - step * 0.72)
        draw_fascicle_cluster(S * 0.50, cy, -math.pi / 2, n_needles=52, length=142, spread=1.85, col_base=(30, 56, 28))
    # Thick lush inner bough core needles so zero bald gaps!
    for _ in range(180):
        cx = S * rng.uniform(0.24, 0.76)
        cy = S * rng.uniform(0.18, 0.78)
        draw_fascicle_cluster(cx, cy, rng.uniform(-math.pi, 0), n_needles=7, length=92, spread=0.9, col_base=(28, 52, 26))
    im.save(path)


def make_birch_leaf_spray(path: Path, tint_autumn: bool = False):
    """Realistic RGBA serrated birch/alder leaf twig spray (1024x1024 alpha cutout)."""
    S = 1024
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    rng = random.Random(305 if not tint_autumn else 309)

    def draw_leaf(cx, cy, ang, size):
        pts = []
        n = 28
        for i in range(n):
            t = i / n * 2.0 * math.pi  # 0 = apex tip, pi = petiole base
            # Pointed birch heart-ovate profile with crisp double serration
            serr = 1.0 + (0.09 if i % 2 == 0 else -0.04) * (0.25 < abs(math.sin(t)))
            width_env = math.sin(t) * (0.58 + 0.28 * math.sin(t * 0.5)) * serr
            lx = width_env * (0.62 if t < math.pi else 0.62)
            ly = -0.58 * math.cos(t) + 0.14 * (math.sin(t) ** 2)
            rx = cx + (lx * math.cos(ang) - ly * math.sin(ang)) * size
            ry = cy + (lx * math.sin(ang) + ly * math.cos(ang)) * size
            pts.append((rx, ry))
        if tint_autumn and rng.random() < 0.36:
            col = (rng.randint(128, 178), rng.randint(114, 152), rng.randint(32, 52), 255)
        else:
            col = (rng.randint(44, 82), rng.randint(84, 128), rng.randint(28, 52), 255)
        d.polygon(pts, fill=col)
        # Midrib strictly inside blade (from base ly=+0.48 to near tip ly=-0.46)
        def _pt(lx, ly):
            return (cx + (lx * math.cos(ang) - ly * math.sin(ang)) * size,
                    cy + (lx * math.sin(ang) + ly * math.cos(ang)) * size)
        vein_c = (min(255, col[0] + 32), min(255, col[1] + 30), min(255, col[2] + 18), 255)
        d.line([_pt(0.0, 0.50), _pt(0.0, -0.44)], fill=vein_c, width=3)
        for vy in (0.28, 0.08, -0.10, -0.26):
            vw = 0.28 * (1.0 - max(0.0, -vy) * 1.4)
            d.line([_pt(0.0, vy + 0.06), _pt(-vw, vy - 0.10)], fill=vein_c, width=2)
            d.line([_pt(0.0, vy + 0.06), _pt(vw, vy - 0.10)], fill=vein_c, width=2)

    d.line([(S * 0.5, S * 0.96), (S * 0.48, S * 0.60), (S * 0.52, S * 0.14)], fill=(68, 52, 40, 255), width=12)
    branches = [
        ((S * 0.50, S * 0.78), (S * 0.20, S * 0.56)),
        ((S * 0.49, S * 0.72), (S * 0.80, S * 0.50)),
        ((S * 0.49, S * 0.50), (S * 0.18, S * 0.28)),
        ((S * 0.51, S * 0.44), (S * 0.82, S * 0.26)),
        ((S * 0.52, S * 0.26), (S * 0.34, S * 0.10)),
        ((S * 0.52, S * 0.24), (S * 0.68, S * 0.10)),
    ]
    for p0, p1 in branches:
        d.line([p0, p1], fill=(74, 56, 42, 255), width=7)
        for st in np.linspace(0.22, 1.0, 5):
            cx = p0[0] + (p1[0] - p0[0]) * st
            cy = p0[1] + (p1[1] - p0[1]) * st
            for side in (-1, 1):
                ang = math.atan2(p1[1] - p0[1], p1[0] - p0[0]) + math.pi / 2 + side * rng.uniform(0.35, 1.05)
                draw_leaf(cx + rng.uniform(-18, 18), cy + rng.uniform(-18, 18), ang, rng.uniform(86, 134))
    # Crown tip leaves
    for _ in range(10):
        draw_leaf(S * 0.5 + rng.uniform(-110, 110), S * rng.uniform(0.14, 0.58), rng.uniform(-1.8, 1.8), rng.uniform(90, 132))
    im.save(path)


def make_fern_frond(path: Path):
    """Pinnate woodland fern frond alpha cutout (512 x 1024)."""
    W, H = 512, 1024
    im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    rng = random.Random(401)
    d.line([(W * 0.5, H * 0.98), (W * 0.5, H * 0.04)], fill=(48, 72, 32, 255), width=8)
    n_pairs = 22
    for i in range(n_pairs):
        t = i / (n_pairs - 1)
        y = H * (0.90 - t * 0.84)
        span = math.sin(min(1.0, t * 1.08 + 0.1) * math.pi) * 215.0 + 18.0
        for s in (-1, 1):
            c = (rng.randint(46, 74), rng.randint(86, 118), rng.randint(30, 48), 255)
            tip_x = W * 0.5 + s * span
            tip_y = y - 16 - t * 12
            poly = [
                (W * 0.5, y - 10),
                (W * 0.5 + s * span * 0.45, y - 22 - t * 6),
                (tip_x, tip_y),
                (W * 0.5 + s * span * 0.55, y + 6 - t * 4),
                (W * 0.5, y + 10),
            ]
            d.polygon(poly, fill=c)
    im.save(path)


def make_grass_gradient(path: Path, base_rgb, mid_rgb, tip_rgb):
    W, H = 128, 512
    arr = np.zeros((H, W, 3), dtype=np.uint8)
    rng = np.random.default_rng(501)
    for y in range(H):
        t = 1.0 - y / (H - 1)  # 0 at bottom root, 1 at top tip
        if t < 0.55:
            u = t / 0.55
            col = [base_rgb[i] * (1 - u) + mid_rgb[i] * u for i in range(3)]
        else:
            u = (t - 0.55) / 0.45
            col = [mid_rgb[i] * (1 - u) + tip_rgb[i] * u for i in range(3)]
        arr[y, :, :] = col
    # Subtle lengthwise grass rib striations
    ribs = (np.sin(np.linspace(0, 12 * np.pi, W)) * 8 + rng.normal(0, 4, W))[None, :, None]
    arr = (arr.astype(np.float32) + ribs).clip(0, 255).astype(np.uint8)
    Image.fromarray(arr).save(path)


def make_animal_textures():
    rng = np.random.default_rng(701)

    def _fur_tex(path: Path, c_dark, c_light, streak_axis="vertical", speck=False):
        S = 512
        noise = rng.normal(0.5, 0.22, (S, S)).clip(0, 1)
        im_n = Image.fromarray((noise * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(radius=1.0))
        arr_n = np.asarray(im_n, dtype=np.float32) / 255.0
        # Stretch for fur directional hairs
        hair = rng.normal(0.5, 0.28, (S // 8, S)).clip(0, 1) if streak_axis == "vertical" else rng.normal(0.5, 0.28, (S, S // 8)).clip(0, 1)
        hair_im = Image.fromarray((hair * 255).astype(np.uint8)).resize((S, S), Image.BILINEAR)
        arr_h = np.asarray(hair_im, dtype=np.float32) / 255.0
        f = (arr_n * 0.4 + arr_h * 0.6)
        rgb = np.zeros((S, S, 3), dtype=np.float32)
        for c in range(3):
            rgb[:, :, c] = c_dark[c] * (1 - f) + c_light[c] * f
        if speck:
            for _ in range(180):
                cx, cy = int(rng.integers(0, S)), int(rng.integers(0, S))
                rad = int(rng.integers(3, 8))
                yy, xx = np.ogrid[:S, :S]
                mask = (xx - cx) ** 2 + (yy - cy) ** 2 <= rad ** 2
                rgb[mask] = [215, 204, 182]
        Image.fromarray(rgb.clip(0, 255).astype(np.uint8)).save(path)

    # Rescue shepherd coat (warm tan-brown + dark guard hairs)
    _fur_tex(T8 / "coat_dog.png", (62, 42, 26), (146, 108, 66), "vertical")
    # Valley stag coat (warm russet-taupe)
    _fur_tex(T8 / "coat_deer.png", (92, 68, 46), (168, 134, 96), "vertical", speck=False)
    # Crow iridescent black-blue plumage
    _fur_tex(T8 / "feather_crow.png", (14, 16, 22), (42, 48, 62), "horizontal")
    # River eel olive-bronze mottled slimy skin
    _fur_tex(T8 / "skin_eel.png", (28, 34, 24), (84, 92, 62), "horizontal")
    # River trout silvery speckled skin
    _fur_tex(T8 / "skin_trout.png", (52, 68, 66), (176, 188, 182), "horizontal", speck=True)

    # Crow SOLID overlapping layered wing plumage (coverts + secondaries + fingered primary tips — ZERO piano-key comb!)
    W, H = 1024, 512
    im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    # Solid sculpted upper covert sheet bridging entire leading edge down to mid-wing
    d.polygon([(0, 0), (W, 0), (W, 255), (820, 315), (420, 325), (120, 285), (0, 210)], fill=(18, 20, 26, 255))
    # Overlapping broad secondary & primary feather blades with subtle iridescent rachis lines
    n_f = 13
    for i in range(n_f):
        t = i / (n_f - 1)
        x0 = 15 + t * 940
        fl = 420 - abs(t - 0.58) * 185
        ang = -0.18 + t * 0.36
        ex = x0 + math.sin(ang) * fl
        ey = 40 + math.cos(ang) * fl
        # Broad overlapping feather vane narrowing cleanly ONLY near tip!
        poly = [
            (x0 - 62, 18), (x0 + 62, 18),
            (x0 + (ex - x0) * 0.72 + 44, 18 + (ey - 18) * 0.72),
            (ex + 16, ey - 24), (ex, ey), (ex - 18, ey - 22),
            (x0 + (ex - x0) * 0.72 - 48, 18 + (ey - 18) * 0.72),
        ]
        shade = 16 + (i % 3) * 5
        d.polygon(poly, fill=(shade, shade + 2, shade + 7, 255))
        d.line([(x0, 20), (ex, ey - 4)], fill=(42, 46, 58, 255), width=3)
    # Secondary overlapping upper covert scallop row
    for i in range(11):
        cx = 40 + i * 92
        d.ellipse([cx - 64, 90, cx + 64, 240], fill=(24 + (i % 2) * 4, 26 + (i % 2) * 4, 34, 255))
    im.save(T8 / "crow_wing_feathers.png")


def main():
    make_p7_signage()
    make_pine_needle_spray(T8 / "pine_needle_spray.png")
    make_birch_leaf_spray(T8 / "birch_leaf_spray.png", tint_autumn=False)
    make_birch_leaf_spray(T8 / "shrub_spray.png", tint_autumn=True)
    make_fern_frond(T8 / "fern_frond.png")
    make_grass_gradient(T8 / "grass_gradient.png", (30, 44, 18), (64, 96, 36), (118, 136, 56))
    make_grass_gradient(T8 / "grass_sedge.png", (28, 42, 22), (56, 82, 42), (108, 118, 62))
    make_grass_gradient(T8 / "grass_dry.png", (62, 50, 28), (116, 98, 56), (168, 148, 92))
    make_animal_textures()
    print("GENERATED_TEXTURES_OK:", len(list(T7.glob("*.png"))), "p7,", len(list(T8.glob("*.png"))), "p8")


if __name__ == "__main__":
    main()
