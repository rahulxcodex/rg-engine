"""Reusable review rendering & contact-sheet helpers for Phase 1 & Phase 2."""

from __future__ import annotations

from pathlib import Path
from typing import Sequence

import bpy
from PIL import Image, ImageDraw, ImageFont

from p12_core import configure_cycles, create_camera, setup_lookdev


def render_view(
    scene: bpy.types.Scene,
    out_path: Path,
    cam_loc: tuple[float, float, float],
    target: tuple[float, float, float],
    lens: float = 50.0,
    width: int = 1024,
    height: int = 768,
    samples: int = 28,
) -> Path:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    configure_cycles(scene, samples=samples, width=width, height=height)
    cam = create_camera("CAM_ReviewTmp", cam_loc, target, lens=lens)
    scene.camera = cam
    scene.render.filepath = str(out_path)
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(cam, do_unlink=True)
    return out_path


def render_under_looks(
    scene: bpy.types.Scene,
    out_dir: Path,
    stem: str,
    cam_loc: tuple[float, float, float],
    target: tuple[float, float, float],
    looks: Sequence[str] = ("overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"),
    lens: float = 42.0,
    width: int = 1280,
    height: int = 720,
    samples: int = 32,
) -> list[Path]:
    paths: list[Path] = []
    for look in looks:
        setup_lookdev(scene, look)
        out_path = out_dir / f"{stem}_{look}.png"
        render_view(scene, out_path, cam_loc, target, lens=lens, width=width, height=height, samples=samples)
        paths.append(out_path)
    return paths


def make_contact_sheet(
    images: Sequence[tuple[str, Path]],
    out_path: Path,
    cols: int = 2,
    tile_w: int = 640,
    tile_h: int = 360,
    title: str = "",
) -> Path:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    rows = max(1, (len(images) + cols - 1) // cols)
    header_h = 44 if title else 0
    canvas = Image.new("RGB", (cols * tile_w, rows * tile_h + header_h), (18, 20, 22))
    draw = ImageDraw.Draw(canvas)
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 20)
        font_sm = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 15)
    except Exception:
        font = ImageFont.load_default()
        font_sm = font

    if title:
        draw.text((16, 11), title, fill=(235, 238, 240), font=font)

    for idx, (label, p) in enumerate(images):
        r, c = divmod(idx, cols)
        x0, y0 = c * tile_w, r * tile_h + header_h
        if p.exists():
            im = Image.open(p).convert("RGB").resize((tile_w, tile_h), Image.Resampling.LANCZOS)
            canvas.paste(im, (x0, y0))
        bbox = draw.textbbox((0, 0), label, font=font_sm)
        tw = bbox[2] - bbox[0]
        th = bbox[3] - bbox[1]
        draw.rectangle((x0 + 8, y0 + 8, x0 + 8 + tw + 20, y0 + 8 + th + 14), fill=(12, 14, 16))
        draw.text((x0 + 18, y0 + 13), label, fill=(235, 225, 195), font=font_sm)

    canvas.save(out_path)
    return out_path
