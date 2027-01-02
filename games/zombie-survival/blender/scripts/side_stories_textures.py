#!/usr/bin/env python3
"""Generate crisp, cohesive 2D textures for Second Bell side story props (S01-S24).
Textures are embedded into the exported GLBs and packed into the master .blend files.
"""
from pathlib import Path
import math
from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[1] / "textures" / "side_stories"
OUT.mkdir(parents=True, exist_ok=True)


def font(size):
    for p in [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def save(img, name):
    p = OUT / name
    img.save(p)
    return p


def build_all():
    # S01: Pharmacy jar label
    im = Image.new("RGB", (512, 256), (235, 228, 206))
    d = ImageDraw.Draw(im)
    d.rectangle([12, 12, 500, 244], outline=(28, 72, 138), width=6)
    d.rectangle([12, 12, 500, 74], fill=(28, 72, 138))
    d.text((34, 24), "CLINIC I1 · PHARMACY", fill=(242, 236, 220), font=font(34))
    d.text((34, 96), "ANTISEPTIC / LAST JAR", fill=(32, 38, 44), font=font(30))
    d.text((34, 146), "STORE COLD · 2°C", fill=(166, 50, 40), font=font(26))
    d.line([34, 196, 470, 196], fill=(28, 72, 138), width=3)
    d.text((34, 206), "LOT 04-B   |   INEZ TAL", fill=(65, 72, 80), font=font(20))
    save(im, "s01_label.png")

    # S02: Dashboard visor portrait photo + checked sleeve
    im = Image.new("RGB", (384, 512), (222, 214, 198))
    d = ImageDraw.Draw(im)
    d.rectangle([18, 18, 366, 410], fill=(82, 102, 112))
    # Silhouette of house gable and checked shirt figure
    d.polygon([(50, 280), (192, 160), (334, 280)], fill=(54, 68, 76))
    d.rectangle([82, 280, 302, 410], fill=(168, 152, 126))
    d.ellipse([148, 190, 236, 292], fill=(214, 178, 148))
    d.arc([148, 180, 236, 250], 180, 360, fill=(48, 36, 28), width=18)
    d.rectangle([130, 295, 254, 410], fill=(64, 96, 128))
    for x in range(130, 254, 20):
        d.line([x, 295, x, 410], fill=(212, 206, 192), width=3)
    for y in range(295, 410, 20):
        d.line([130, y, 254, y], fill=(212, 206, 192), width=3)
    d.text((36, 434), "HOUSE I3 · LOFT KEY", fill=(42, 36, 30), font=font(26))
    d.text((36, 470), "DENI VALE", fill=(90, 82, 72), font=font(20))
    save(im, "s02_photo.png")

    im = Image.new("RGB", (256, 256), (52, 86, 118))
    d = ImageDraw.Draw(im)
    for k in range(0, 256, 32):
        d.rectangle([k, 0, k + 8, 256], fill=(216, 210, 194))
        d.rectangle([0, k, 256, k + 8], fill=(216, 210, 194))
    save(im, "s02_checked.png")

    # S03: Tin date wheel
    im = Image.new("RGB", (512, 512), (206, 202, 188))
    d = ImageDraw.Draw(im)
    d.ellipse([24, 24, 488, 488], fill=(182, 178, 166), outline=(52, 62, 68), width=12)
    d.ellipse([110, 110, 402, 402], fill=(224, 218, 202), outline=(52, 62, 68), width=6)
    for i, txt in enumerate(["12", "14", "18", "21", "24", "OK", "02", "07"]):
        ang = i * math.pi / 4
        tx = 256 + int(math.cos(ang) * 165) - 22
        ty = 256 + int(math.sin(ang) * 165) - 18
        d.text((tx, ty), txt, fill=(166, 48, 36) if txt == "OK" else (34, 42, 48), font=font(32))
    d.text((178, 232), "STAMP", fill=(40, 48, 54), font=font(42))
    save(im, "s03_date_wheel.png")

    # S04: Wet census sheet with blue ink runoff
    im = Image.new("RGB", (512, 640), (232, 224, 202))
    d = ImageDraw.Draw(im)
    d.rectangle([20, 20, 492, 620], outline=(88, 76, 62), width=4)
    d.text((40, 38), "CENSUS · SHELTER LIST", fill=(26, 44, 78), font=font(32))
    for i in range(12):
        y = 104 + i * 38
        d.line([36, y + 26, 476, y + 26], fill=(176, 170, 152), width=2)
        d.text((44, y), f"{i+1:02d}  UNIT {10+i} ·  PRESENT", fill=(36, 58, 108), font=font(21))
    # Narrow blue washed-ink vertical drips
    for x, depth in [(112, 540), (196, 480), (288, 590), (372, 440), (420, 560)]:
        for w in range(18):
            shade = max(0, 1 - abs(w - 9) / 10)
            col = (
                int(232 - shade * 176),
                int(224 - shade * 126),
                int(202 - shade * 16),
            )
            d.line([x + w - 9, 120, x + w - 9, depth], fill=col, width=2)
    save(im, "s04_census.png")

    # S05: Brass governor stamp plate
    im = Image.new("RGB", (512, 256), (196, 154, 72))
    d = ImageDraw.Draw(im)
    d.rectangle([10, 10, 502, 246], outline=(62, 44, 18), width=8)
    d.text((34, 34), "BO ENDER · BRAKE CERT", fill=(42, 30, 14), font=font(32))
    d.text((34, 96), "GAP: 5 FINGERS (95 mm)", fill=(140, 32, 24), font=font(30))
    d.text((34, 160), "GOVERNOR · K1 -> C4", fill=(42, 30, 14), font=font(28))
    save(im, "s05_governor.png")

    # S06: Signal cloth (green high / amber low)
    for name, base, stripe in [
        ("s06_flag_high.png", (42, 118, 86), (236, 228, 198)),
        ("s06_flag_low.png", (204, 112, 38), (42, 48, 52)),
    ]:
        im = Image.new("RGB", (256, 256), base)
        d = ImageDraw.Draw(im)
        d.rectangle([14, 14, 242, 242], outline=stripe, width=8)
        d.line([0, 128, 256, 128], fill=stripe, width=18)
        save(im, name)

    # S08: Red wax seal emblem
    im = Image.new("RGB", (256, 256), (156, 36, 32))
    d = ImageDraw.Draw(im)
    d.ellipse([20, 20, 236, 236], fill=(176, 44, 36), outline=(104, 20, 18), width=10)
    d.ellipse([48, 48, 208, 208], outline=(218, 134, 112), width=4)
    d.line([128, 66, 128, 190], fill=(92, 18, 16), width=12)
    d.line([82, 108, 174, 108], fill=(92, 18, 16), width=10)
    d.text((88, 152), "YARA", fill=(238, 192, 172), font=font(28))
    save(im, "s08_wax_seal.png")

    # S09: Winding tag faces
    for idx, (label, bg) in enumerate([
        ("W-1  RETURN", (222, 212, 182)),
        ("W-2  SPARE", (196, 206, 194)),
        ("W-3  CRANE", (214, 196, 178)),
    ]):
        im = Image.new("RGB", (256, 384), bg)
        d = ImageDraw.Draw(im)
        d.rectangle([10, 10, 246, 374], outline=(48, 42, 34), width=6)
        d.ellipse([104, 24, 152, 72], fill=(64, 58, 52))
        d.text((24, 120), label, fill=(36, 32, 28), font=font(28))
        d.text((24, 185), "BELA ILYAN", fill=(116, 48, 36), font=font(24))
        d.text((24, 250), f"TAG #{idx+1}", fill=(48, 42, 34), font=font(36))
        save(im, f"s09_tag_{idx+1}.png")

    # S10: Pay packet
    im = Image.new("RGB", (256, 192), (192, 158, 108))
    d = ImageDraw.Draw(im)
    d.rectangle([8, 8, 248, 184], outline=(98, 72, 42), width=4)
    d.text((22, 26), "NIGHT SHIFT PAY", fill=(48, 34, 20), font=font(22))
    d.text((22, 72), "H1 CREW · VIK LETO", fill=(72, 54, 34), font=font(18))
    d.line([22, 126, 232, 126], fill=(98, 72, 42), width=3)
    d.text((22, 138), "12 PACKETS · SEALED", fill=(138, 38, 28), font=font(18))
    save(im, "s10_packet.png")

    # S13: Cloakroom ticket charcoal profile
    im = Image.new("RGB", (384, 512), (232, 224, 204))
    d = ImageDraw.Draw(im)
    d.rectangle([16, 16, 368, 496], outline=(52, 48, 44), width=5)
    d.text((38, 36), "CLOAKROOM · #41", fill=(42, 38, 34), font=font(30))
    # Charcoal profile sketch
    d.ellipse([112, 118, 272, 290], fill=(214, 206, 188), outline=(42, 40, 38), width=7)
    d.arc([104, 104, 280, 238], 170, 370, fill=(38, 36, 34), width=16)
    d.arc([140, 178, 250, 254], 10, 170, fill=(42, 40, 38), width=4)
    d.ellipse([198, 198, 222, 222], outline=(42, 40, 38), width=5)  # ear/hearing aid hint
    d.arc([94, 288, 290, 408], 180, 360, fill=(46, 44, 40), width=10)
    d.text((40, 424), "GALLERY CLERK · SAL", fill=(116, 46, 38), font=font(24))
    save(im, "s13_ticket.png")

    # S14: Chipped stone impression tile
    im = Image.new("RGB", (512, 512), (168, 166, 158))
    d = ImageDraw.Draw(im)
    d.ellipse([76, 76, 436, 436], fill=(138, 136, 128), outline=(78, 76, 70), width=14)
    # Chipped upper-right notch
    d.polygon([(340, 74), (420, 110), (390, 175), (326, 132)], fill=(192, 190, 182))
    d.text((132, 210), "WITNESS", fill=(84, 80, 74), font=font(52))
    d.text((146, 276), "ORIGINAL", fill=(84, 80, 74), font=font(40))
    save(im, "s14_stone.png")

    # S15: Chalk pawprints vs square prints
    im = Image.new("RGB", (512, 512), (82, 88, 92))
    d = ImageDraw.Draw(im)
    # Left trail: clawed dog
    for y in [90, 210, 330, 430]:
        cx = 148 + (24 if (y // 120) % 2 else -24)
        d.ellipse([cx - 22, y - 16, cx + 22, y + 20], fill=(238, 234, 224))
        for dx, dy in [(-24, -26), (-8, -36), (8, -36), (24, -26)]:
            d.ellipse([cx + dx - 8, y + dy - 10, cx + dx + 8, y + dy + 10], fill=(238, 234, 224))
    # Right trail: square boot
    for y in [100, 220, 340, 440]:
        cx = 364 + (20 if (y // 120) % 2 else -20)
        d.rectangle([cx - 28, y - 34, cx + 28, y + 34], fill=(224, 218, 206))
        d.line([cx - 28, y + 8, cx + 28, y + 8], fill=(92, 96, 100), width=6)
    d.line([256, 24, 256, 488], fill=(140, 146, 150), width=4)
    save(im, "s15_prints.png")

    # S16: Range pole vernier stripes
    im = Image.new("RGB", (256, 512), (228, 192, 48))
    d = ImageDraw.Draw(im)
    for y in range(0, 512, 64):
        if (y // 64) % 2:
            d.rectangle([0, y, 256, y + 64], fill=(32, 34, 36))
    for y in range(0, 512, 16):
        d.rectangle([0, y, 42, y + 4], fill=(196, 48, 38))
    save(im, "s16_vernier.png")

    # S20: Waveform cards with identical bird marks
    im = Image.new("RGB", (512, 256), (236, 230, 212))
    d = ImageDraw.Draw(im)
    d.rectangle([8, 8, 504, 248], outline=(52, 64, 58), width=4)
    d.text((24, 20), "MINUTE TAPE · BIRD MARK", fill=(36, 48, 42), font=font(24))
    pts = []
    for x in range(28, 484, 4):
        t = (x - 28) / 456.0
        amp = 10 + 4 * math.sin(t * 90)
        if 0.24 < t < 0.30 or 0.66 < t < 0.72:
            amp = 74 * math.sin(((t - (0.24 if t < 0.5 else 0.66)) / 0.06) * math.pi)
        pts.append((x, 142 - amp))
        pts.append((x, 142 + amp))
    d.line(pts, fill=(38, 102, 82), width=3)
    d.ellipse([130, 56, 174, 226], outline=(182, 54, 40), width=4)
    d.ellipse([322, 56, 366, 226], outline=(182, 54, 40), width=4)
    save(im, "s20_waveform.png")

    # S21: Pool annex guest book page
    im = Image.new("RGB", (512, 384), (228, 222, 206))
    d = ImageDraw.Draw(im)
    d.rectangle([16, 16, 496, 368], outline=(62, 74, 82), width=4)
    d.text((34, 30), "POOL ANNEX · GUEST MAP", fill=(38, 54, 72), font=font(28))
    d.rectangle([48, 86, 464, 336], outline=(42, 118, 104), width=5)
    d.line([48, 212, 320, 212], fill=(42, 118, 104), width=4)
    d.line([256, 86, 256, 336], fill=(42, 118, 104), width=4)
    d.text((76, 130), "STAFF CORRIDOR", fill=(162, 48, 38), font=font(24))
    d.text((284, 256), "DRY EXIT →", fill=(28, 112, 74), font=font(26))
    save(im, "s21_guestbook.png")

    # S22: Eight-mark ballast scale
    im = Image.new("RGB", (512, 256), (222, 218, 204))
    d = ImageDraw.Draw(im)
    d.rectangle([10, 10, 502, 246], outline=(42, 50, 56), width=6)
    d.text((32, 24), "BALLAST SCALE · 8 MARKS", fill=(38, 44, 50), font=font(28))
    for i in range(8):
        x = 56 + i * 56
        d.line([x, 86, x, 178], fill=(168, 48, 38) if i == 7 else (36, 44, 50), width=6)
        d.text((x - 10, 188), str(i + 1), fill=(36, 44, 50), font=font(30))
    save(im, "s22_scale.png")

    # S23: Dirty vs wiped spillway window framing red stripe
    for name, wiped in [("s23_window_dirty.png", 0.25), ("s23_window_clean.png", 0.85)]:
        im = Image.new("RGB", (512, 384), (118, 126, 124))
        d = ImageDraw.Draw(im)
        # Distant red emergency stripe visible through clean zone
        cx = int(512 * wiped)
        d.rectangle([28, 28, 28 + max(40, cx - 28), 356], fill=(164, 194, 204))
        d.rectangle([28, 162, 28 + max(40, cx - 28), 220], fill=(192, 52, 42))
        d.rectangle([8, 8, 504, 376], outline=(44, 54, 58), width=14)
        save(im, name)

    # S24: Scratched speech cylinder
    im = Image.new("RGB", (512, 256), (48, 38, 34))
    d = ImageDraw.Draw(im)
    for y in range(6, 250, 6):
        d.line([0, y, 512, y], fill=(72, 58, 50), width=2)
    # Deep diagonal scratch across grooves
    d.line([40, 18, 468, 236], fill=(224, 198, 146), width=9)
    d.line([42, 20, 470, 238], fill=(118, 92, 58), width=3)
    save(im, "s24_cylinder.png")

    print(f"Generated {len(list(OUT.glob('*.png')))} side-story textures in {OUT}")


if __name__ == "__main__":
    build_all()
