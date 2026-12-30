#!/usr/bin/env python3
"""Generate side-by-side before/after comparisons and a 12-district contact sheet."""
from __future__ import annotations

import argparse
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


def get_font(size=20):
    for p in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ):
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def label_bar(img: Image.Image, text: str, bg=(16, 27, 25)):
    out = img.copy()
    draw = ImageDraw.Draw(out)
    font = get_font(18)
    draw.rectangle([0, 0, out.width, 32], fill=bg)
    draw.text((10, 6), text, fill=(235, 195, 119), font=font)
    return out


def make_pairs(before_dir: Path, after_dir: Path, out_dir: Path):
    out_dir.mkdir(parents=True, exist_ok=True)
    pairs = []
    for bf in sorted(before_dir.glob("*.png")):
        af = after_dir / bf.name
        if not af.exists():
            continue
        im_b = Image.open(bf).convert("RGB")
        im_a = Image.open(af).convert("RGB")
        h = 540
        wb = round(im_b.width * h / im_b.height)
        wa = round(im_a.width * h / im_a.height)
        im_b = label_bar(im_b.resize((wb, h), Image.Resampling.LANCZOS), f"BEFORE (a90bdb9) • {bf.stem}")
        im_a = label_bar(im_a.resize((wa, h), Image.Resampling.LANCZOS), f"AFTER (upgraded) • {af.stem}")
        combo = Image.new("RGB", (wb + wa + 6, h), (40, 55, 51))
        combo.paste(im_b, (0, 0))
        combo.paste(im_a, (wb + 6, 0))
        out = out_dir / f"pair_{bf.name}"
        combo.save(out)
        pairs.append(out)
    print(f"Created {len(pairs)} before/after pairs in {out_dir}")


def make_sheet(img_dir: Path, out_path: Path, glob_pat: str, cols: int = 3, title: str = "Karst Valley"):
    files = sorted(img_dir.glob(glob_pat))
    if not files:
        print(f"No files matched {glob_pat} in {img_dir}")
        return
    tw, th = 480, 270
    pad = 8
    header = 44
    rows = (len(files) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * pad, header + rows * (th + 26) + (rows + 1) * pad), (16, 25, 23))
    draw = ImageDraw.Draw(sheet)
    draw.text((pad + 4, 10), title, fill=(235, 195, 119), font=get_font(22))
    font = get_font(15)
    for i, f in enumerate(files):
        r, c = divmod(i, cols)
        x = pad + c * (tw + pad)
        y = header + pad + r * (th + 26 + pad)
        im = Image.open(f).convert("RGB").resize((tw, th), Image.Resampling.LANCZOS)
        sheet.paste(im, (x, y))
        draw.rectangle([x, y + th, x + tw, y + th + 24], fill=(24, 38, 35))
        draw.text((x + 8, y + th + 4), f.stem, fill=(240, 236, 224), font=font)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)
    print(f"Saved contact sheet {out_path} ({len(files)} images)")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--before", type=Path)
    ap.add_argument("--after", type=Path)
    ap.add_argument("--sheet-dir", type=Path)
    ap.add_argument("--glob", default="*.png")
    ap.add_argument("--cols", type=int, default=3)
    ap.add_argument("--title", default="Karst Valley")
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    if args.before and args.after:
        make_pairs(args.before, args.after, args.out)
    elif args.sheet_dir:
        make_sheet(args.sheet_dir, args.out, args.glob, args.cols, args.title)


if __name__ == "__main__":
    main()
