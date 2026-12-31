#!/usr/bin/env python3
"""Automated CI Asset Quality Gate for Second Bell / rg-engine.

Checks:
1. Duplicate MD5 hashes across icon sets (legacy & phase10 studio icons).
2. Extreme >90% black or >90% white renders across contact sheets & hero PNGs.
3. Blank (near-constant) quadrant panels inside 2x2 contact sheets.
4. Missing/blank frames (especially frame 16) in 4x4 VFX flipbook atlases.
5. Oversized single building GLBs (>5 MB threshold, warning/error toggle).
"""
from __future__ import annotations

import argparse
import glob
import hashlib
import json
import sys
from collections import defaultdict
from pathlib import Path
from typing import List, Tuple

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parents[2]


def check_duplicate_icons(dirs: List[Path]) -> List[str]:
    errors: List[str] = []
    for d in dirs:
        if not d.is_dir():
            continue
        by_hash = defaultdict(list)
        for p in sorted(d.glob("IC*.png")):
            h = hashlib.md5(p.read_bytes()).hexdigest()
            by_hash[h].append(p.name)
        for h, names in by_hash.items():
            if len(names) > 1:
                errors.append(f"DUPLICATE_ICON_MD5 in {d.relative_to(REPO_ROOT)}: {names} (md5={h[:8]})")
    return errors


def check_vfx_flipbooks(patterns: List[str]) -> List[str]:
    errors: List[str] = []
    for pat in patterns:
        for fp in sorted(glob.glob(str(REPO_ROOT / pat), recursive=True)):
            p = Path(fp)
            try:
                im = Image.open(p).convert("RGBA")
            except Exception as exc:
                errors.append(f"CORRUPT_FLIPBOOK {p.relative_to(REPO_ROOT)}: {exc}")
                continue
            arr = np.array(im)
            h, w, _ = arr.shape
            cw, ch = w // 4, h // 4
            if cw == 0 or ch == 0:
                continue
            for idx in range(16):
                r, c = divmod(idx, 4)
                cell = arr[r * ch : (r + 1) * ch, c * cw : (c + 1) * cw, 3]
                if int(cell.max()) < 8:
                    errors.append(
                        f"BLANK_FLIPBOOK_FRAME {p.relative_to(REPO_ROOT)}: frame {idx + 1}/16 max_alpha={int(cell.max())}"
                    )
    return errors


def check_renders_black_white_and_panels(patterns: List[str], strict_panels: bool = True) -> List[str]:
    errors: List[str] = []
    for pat in patterns:
        for fp in sorted(glob.glob(str(REPO_ROOT / pat), recursive=True)):
            p = Path(fp)
            if p.stat().st_size < 1024:
                continue  # skip unpulled LFS pointers
            try:
                im = Image.open(p).convert("RGBA")
            except Exception:
                continue
            rgba = np.asarray(im, dtype=np.uint8)
            arr = rgba[..., :3]
            alpha = rgba[..., 3]
            opaque = alpha > 16
            if int(opaque.sum()) == 0:
                errors.append(f"BLANK_TRANSPARENT_RENDER {p.relative_to(REPO_ROOT)}")
                continue
            lum = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]
            frac_black = float((lum[opaque] < 6.0).mean())
            frac_white = float((lum[opaque] > 249.0).mean())
            if frac_black > 0.90:
                errors.append(f"BLACK_RENDER {p.relative_to(REPO_ROOT)}: {frac_black * 100:.1f}% black")
            if frac_white > 0.90:
                errors.append(f"WHITE_RENDER {p.relative_to(REPO_ROOT)}: {frac_white * 100:.1f}% white")
            if strict_panels and ("review_sheet" in p.name or "contact_sheet" in p.name):
                h, w, _ = arr.shape
                # Crop inner 75% of each 2x2 quadrant (ignore header bars & title banners)
                hy, hx = h // 2, w // 2
                for qname, (y0, y1, x0, x1) in [
                    ("TL", (int(h * 0.12), int(hy * 0.95), int(w * 0.05), int(hx * 0.95))),
                    ("TR", (int(h * 0.12), int(hy * 0.95), int(hx + w * 0.05), int(w * 0.95))),
                    ("BL", (int(hy + h * 0.05), int(h * 0.95), int(w * 0.05), int(hx * 0.95))),
                    ("BR", (int(hy + h * 0.05), int(h * 0.95), int(hx + w * 0.05), int(w * 0.95))),
                ]:
                    quad = arr[y0:y1, x0:x1]
                    if quad.size == 0:
                        continue
                    std = float(quad.std())
                    if std < 6.0:
                        errors.append(f"BLANK_PANEL {p.relative_to(REPO_ROOT)} [{qname}]: rgb_std={std:.2f}")
    return errors


def check_building_glb_sizes(max_mb: float = 5.0) -> Tuple[List[str], int]:
    warnings: List[str] = []
    checked = 0
    for phase_dir in [
        "blender/exports/phase12_ab_assets",
        "blender/exports/phase13_cde_assets",
        "blender/exports/phase14_fgh_assets",
        "blender/exports/phase15_ijkl_assets",
    ]:
        root = REPO_ROOT / phase_dir
        if not root.is_dir():
            continue
        for p in sorted(root.rglob("*.glb")):
            if not (p.name.startswith("BLDG_") or p.name.startswith("HOME_")):
                continue
            sz = p.stat().st_size
            if sz < 1024:
                continue  # unpulled LFS pointer
            checked += 1
            mb = sz / (1024.0 * 1024.0)
            if mb > max_mb:
                warnings.append(f"OVERSIZED_BUILDING_GLB {p.relative_to(REPO_ROOT)}: {mb:.2f} MB > {max_mb:.1f} MB")
    return warnings, checked


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--fail-on-oversized-glb", action="store_true", help="Exit nonzero if any building/home GLB exceeds --max-glb-mb")
    ap.add_argument("--max-glb-mb", type=float, default=5.0)
    ap.add_argument("--json-out", type=str, default="", help="Optional JSON report path")
    args = ap.parse_args()

    dup_errs = check_duplicate_icons([
        REPO_ROOT / "games/zombie-survival/blender/renders/icons",
        REPO_ROOT / "blender/renders/phase10/icons",
    ])
    vfx_errs = check_vfx_flipbooks([
        "blender/exports/phase12_ab_assets/vfx_textures/*4x4*.png",
        "blender/exports/phase13_cde_assets/vfx_textures/*4x4*.png",
        "blender/exports/phase14_fgh_assets/vfx_textures/*4x4*.png",
        "blender/exports/phase15_ijkl_assets/vfx_textures/*4x4*.png",
    ])
    render_errs = check_renders_black_white_and_panels([
        "blender/renders/phase02_hands/**/*.png",
        "blender/renders/phase09/**/*.png",
        "blender/renders/phase12_ab_assets/**/contact_sheet.png",
        "blender/renders/phase13_cde_assets/**/contact_sheet.png",
        "blender/renders/phase14_fgh_assets/**/contact_sheet.png",
        "blender/renders/phase15_ijkl_assets/**/contact_sheet.png",
        "games/zombie-survival/blender/renders/second_bell_phase1/*/*.png",
    ])
    glb_warns, glb_checked = check_building_glb_sizes(max_mb=args.max_glb_mb)

    all_errors = dup_errs + vfx_errs + render_errs + (glb_warns if args.fail_on_oversized_glb else [])
    report = {
        "duplicate_icon_errors": dup_errs,
        "vfx_flipbook_errors": vfx_errs,
        "render_errors": render_errs,
        "oversized_building_glbs": glb_warns,
        "building_glbs_checked": glb_checked,
        "total_errors": len(all_errors),
    }
    if args.json_out:
        Path(args.json_out).write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(f"CI Asset QA Summary:")
    print(f"  Duplicate icon MD5 errors : {len(dup_errs)}")
    print(f"  VFX flipbook blank frames : {len(vfx_errs)}")
    print(f"  Render/panel errors       : {len(render_errs)}")
    print(f"  Oversized building GLBs   : {len(glb_warns)} / {glb_checked} checked (limit {args.max_glb_mb:.1f} MB)")
    for item in (dup_errs + vfx_errs + render_errs + glb_warns[:20]):
        print("  -", item)
    if len(glb_warns) > 20:
        print(f"  ... and {len(glb_warns) - 20} more oversized building GLBs")
    return 1 if all_errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
