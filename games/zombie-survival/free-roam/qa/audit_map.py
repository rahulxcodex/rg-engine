#!/usr/bin/env python3
"""Geometry, seam, route clearance, and grounding audit for Karst Valley.

Run with:
  /home/antigravity/tools/blender -b --factory-startup --python-exit-code 1 -P games/zombie-survival/free-roam/qa/audit_map.py
OR plain Python 3 (automatically extracts pure-math functions without bpy).
"""
from __future__ import annotations

import csv
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
LAYOUT_PATH = ROOT / "games/zombie-survival/story-mode/data/karst_valley_layout.json"
OUT_DIR = Path(__file__).resolve().parent / "audit"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def point_to_seg_dist(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    dx, dy = bx - ax, by - ay
    denom = dx * dx + dy * dy
    if denom < 1e-12:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / denom))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def point_to_poly_dist(px: float, py: float, pts) -> float:
    return min(point_to_seg_dist(px, py, a[0], a[1], b[0], b[1]) for a, b in zip(pts, pts[1:]))


def _gauss2(x: float, y: float, cx: float, cy: float, sx: float, sy: float) -> float:
    return math.exp(-(((x - cx) / sx) ** 2 + ((y - cy) / sy) ** 2))


def _hash2(ix: int, iy: int) -> float:
    n = math.sin(ix * 127.1 + iy * 311.7) * 43758.5453123
    return n - math.floor(n)


def _vnoise(x: float, y: float) -> float:
    ix, iy = math.floor(x), math.floor(y)
    fx, fy = x - ix, y - iy
    ux, uy = fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy)
    a, b = _hash2(ix, iy), _hash2(ix + 1, iy)
    c, d = _hash2(ix, iy + 1), _hash2(ix + 1, iy + 1)
    return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy


def ridge_fbm(x: float, y: float) -> float:
    val = 0.0
    amp = 1.0
    freq = 0.00085
    ang = 0.42
    for oct_i in range(5):
        ca, sa = math.cos(ang), math.sin(ang)
        rx = (x * ca - y * sa) * freq + oct_i * 17.3
        ry = (x * sa + y * ca) * freq - oct_i * 11.7
        n = math.sin(rx + math.sin(ry * 1.13)) * math.cos(ry * 0.91 - math.cos(rx * 0.87))
        val += (1.0 - abs(n)) * amp
        amp *= 0.5
        freq *= 2.05
        ang += 0.53
    return val


def load_sampler(layout: dict):
    anchors = {a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"], a["asset_status"]) for a in layout["anchors"]}
    ab = {k: v for k, v in anchors.items() if k[0] in ("A", "B")}
    cd = {k: v for k, v in anchors.items() if k[0] in ("C", "D")}
    ea = {k: v for k, v in anchors.items() if k[0] == "E"}
    fgh = {k: v for k, v in anchors.items() if k[0] in ("F", "G", "H")}
    features = layout["features"]
    lake_cx, lake_cy = features["lake_center_m"]
    lake_rx, lake_ry = features["lake_radii_m"]
    lake_z = float(features["lake_surface_m"])
    arrival_hut = tuple(features["arrival_hut_pos"])
    dam_pts = [(6330.0, 5320.0), (6580.0, 5520.0), (6870.0, 5620.0), (7140.0, 5650.0)]

    def lake_dist(x, y):
        dx, dy = (x - lake_cx) / lake_rx, (y - lake_cy) / lake_ry
        ang = math.atan2(dy, dx)
        wobble = 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
        return math.hypot(dx, dy) + wobble

    def elev_ab(x, y):
        num = den = 0.0
        for aid, (ax, ay, az, _, _) in ab.items():
            d2 = (x - ax) ** 2 + (y - ay) ** 2
            if d2 < 4.0:
                return az
            rad = 540.0 if aid in ("A2", "A3") else 680.0
            w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.2
            num += w * az
            den += w
        base = num / den if den > 0 else 190.0
        near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in ab.items()), key=lambda t: t[1])
        und = (math.sin(x * 0.0042) * math.cos(y * 0.0045) * 9.0 + math.sin(x * 0.011 + y * 0.008) * 3.0) * smoothstep((near_d - 36.0) / 95.0)
        db = math.hypot(x - 3820.0, y - 4520.0)
        bowl = ((1.0 - db / 195.0) ** 2 * 24.0) if db < 195.0 else 0.0
        d_tun = point_to_seg_dist(x, y, 550.0, 4310.0, 1230.0, 4600.0)
        tunnel_cut = ((1.0 - d_tun / 70.0) ** 2 * 6.5) if (d_tun < 70.0 and 580.0 < x < 1200.0) else 0.0
        h = base + und - bowl - tunnel_cut
        if near_d < 78.0:
            pad_z = ab[near_id][2]
            h = pad_z + (h - pad_z) * smoothstep((near_d - 40.0) / 38.0)
        return h

    def elev_cd(x, y):
        num = den = 0.0
        for aid, (ax, ay, az, _, _) in cd.items():
            d2 = (x - ax) ** 2 + (y - ay) ** 2
            if d2 < 4.0:
                return az
            rad = 520.0 if aid in ("C3", "D4") else 680.0
            w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.1
            num += w * az
            den += w
        base = num / den if den > 0 else 154.0
        near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in cd.items()), key=lambda t: t[1])
        und = (math.sin(x * 0.0046) * math.cos(y * 0.0043) * 5.2 + math.sin(x * 0.011 - y * 0.009) * 1.8) * smoothstep((near_d - 38.0) / 95.0)
        h = base + und
        ld = lake_dist(x, y)
        if ld < 1.18:
            t = smoothstep(1.0 - ld / 1.18)
            target_bed = lake_z - 1.4 - 9.5 * (max(0.0, 1.0 - ld / 1.02) ** 1.15)
            h = min(h, target_bed) if ld < 1.02 else (h * (1.0 - t * 0.85) + (lake_z + 1.2) * (t * 0.85))
        d_hut = math.hypot(x - arrival_hut[0], y - arrival_hut[1])
        if d_hut < 260.0:
            wh = smoothstep(1.0 - d_hut / 260.0)
            h = h * (1.0 - wh) + arrival_hut[2] * wh
        d_crest = point_to_poly_dist(x, y, dam_pts)
        if d_crest < 110.0:
            wc = smoothstep(1.0 - d_crest / 110.0)
            h = h * (1.0 - wc * 0.72) + 163.5 * (wc * 0.72)
        dp = math.hypot(x - 6860.0, y - 5020.0)
        if dp < 210.0:
            h -= (smoothstep(1.0 - dp / 210.0) ** 1.25) * 28.0
        if near_d < 72.0:
            pad_z = cd[near_id][2]
            h = pad_z + (h - pad_z) * smoothstep((near_d - 38.0) / 34.0)
        return h

    def elev_e(x, y):
        num = den = 0.0
        for aid, (ax, ay, az, _, _) in ea.items():
            d2 = (x - ax) ** 2 + (y - ay) ** 2
            if d2 < 4.0:
                return az
            rad = 520.0 if aid == "E3" else 680.0
            w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.1
            num += w * az
            den += w
        base = num / den if den > 0 else 100.0
        near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in ea.items()), key=lambda t: t[1])
        und = (math.sin(x * 0.0046) * math.cos(y * 0.0043) * 5.0 + math.sin(x * 0.011 - y * 0.009) * 1.6) * smoothstep((near_d - 38.0) / 95.0)
        h = base + und
        dpit = math.hypot(x - 1640.0, y - 2480.0)
        if dpit < 230.0:
            t = 1.0 - (dpit / 230.0)
            h -= (math.floor(t * 4.0) * 0.25 * 0.55 + t * 0.45) * 22.0
        d_br = math.hypot(x - 1046.1, y - 3011.8)
        if d_br < 130.0:
            wb = smoothstep(1.0 - d_br / 130.0)
            h = h * (1.0 - wb * 0.85) + 84.4 * (wb * 0.85)
        if near_d < 70.0:
            pad_z = ea[near_id][2]
            h = pad_z + (h - pad_z) * smoothstep((near_d - 34.0) / 36.0)
        return h

    def elev_fgh(x, y):
        num = den = 0.0
        for aid, (ax, ay, az, _, _) in fgh.items():
            d2 = (x - ax) ** 2 + (y - ay) ** 2
            if d2 < 4.0:
                return az
            rad = 640.0 if aid in ("F1", "F4", "G1", "G4") else 560.0
            w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.2
            num += w * az
            den += w
        base = num / den if den > 0 else 44.0
        near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in fgh.items()), key=lambda t: t[1])
        h_flat = 1.0 - 0.72 * smoothstep((x - 5950.0) / 450.0)
        und = (math.sin(x * 0.0044) * math.cos(y * 0.0042) * 4.2 + (ridge_fbm(x * 1.4, y * 1.4) - 0.9) * 3.8) * h_flat * smoothstep((near_d - 38.0) / 90.0)
        h = base + und
        if x < 4100.0:
            d_sq = math.hypot(x - 2980.0, y - 3020.0)
            if d_sq < 620.0:
                wf = smoothstep(1.0 - d_sq / 620.0) * 0.52
                h = h * (1.0 - wf) + round(h / 4.5) * 4.5 * wf
        d_up = point_to_seg_dist(x, y, 6755.0, 2521.0, 7095.0, 2648.0)
        if d_up < 24.0:
            wu = smoothstep(1.0 - d_up / 24.0)
            h = h * (1.0 - wu) + 25.5 * wu
        if near_d < 72.0:
            pad_z = fgh[near_id][2]
            h = pad_z + (h - pad_z) * smoothstep((near_d - 36.0) / 36.0)
        return h

    def elev_ijkl(x, y):
        if x < 2000.0:
            base = 18.0
        elif x < 4000.0:
            base = 18.0 - 3.0 * smoothstep((x - 2000.0) / 2000.0)
        elif x < 6000.0:
            base = 15.0 - 6.0 * smoothstep((x - 4000.0) / 2000.0)
        else:
            base = 9.0 - 6.6 * smoothstep((x - 6000.0) / 620.0)
        ridge = math.sin(x * 0.0038 + y * 0.0031) * math.cos(y * 0.0044 - x * 0.0019) * 1.15 + math.sin(x * 0.010 - y * 0.008) * 0.35
        min_d = min(math.hypot(x - ax, y - ay) for ax, ay, *_ in anchors.values())
        z = base + ridge * smoothstep((min_d - 32.0) / 95.0)
        if x > 6020.0 and y < 2100.0:
            basin = _gauss2(x, y, 6850.0, 1460.0, 260.0, 210.0)
            d_ch = min(
                point_to_seg_dist(x, y, 6240.0, 880.0, 6850.0, 1280.0),
                point_to_seg_dist(x, y, 6850.0, 1280.0, 7420.0, 560.0),
                point_to_seg_dist(x, y, 7420.0, 560.0, 7730.0, 1220.0),
            )
            if d_ch < 155.0:
                basin = max(basin, smoothstep(1.0 - d_ch / 155.0))
            z -= basin * 4.8
            for sx, sy, sr in [(6220.0, 950.0, 38.0), (6675.0, 1500.0, 32.0), (7710.0, 1280.0, 42.0)]:
                ds = math.hypot(x - sx, y - sy)
                if ds < sr:
                    z = max(z, 0.35 + (1.0 - ds / sr) * 0.25)
        return z

    def row_north(x, y):
        t = smoothstep((x - 3840.0) / 320.0)
        return elev_ab(x, y) * (1.0 - t) + elev_cd(x, y) * t

    def row_mid(x, y):
        t = smoothstep((x - 1840.0) / 320.0)
        return elev_e(x, y) * (1.0 - t) + elev_fgh(x, y) * t

    def sample(x, y):
        if y <= 1840.0:
            return elev_ijkl(x, y)
        if y >= 4160.0:
            return row_north(x, y)
        if 2160.0 <= y <= 3840.0:
            return row_mid(x, y)
        if y < 2160.0:
            t = smoothstep((y - 1840.0) / 320.0)
            return elev_ijkl(x, y) * (1.0 - t) + row_mid(x, y) * t
        t = smoothstep((y - 3840.0) / 320.0)
        return row_mid(x, y) * (1.0 - t) + row_north(x, y) * t

    return sample, lake_dist, lake_z


def main():
    layout = json.loads(LAYOUT_PATH.read_text(encoding="utf-8"))
    sample, lake_dist, lake_z = load_sampler(layout)

    # 1. Validate 4,800 tile grid shared edges
    max_seam = 0.0
    eps = 1e-6
    non_finite = 0
    tile_count = 0
    for ox in range(0, 8000, 100):
        for oy in range(0, 6000, 100):
            tile_count += 1
            for s in (0, 25, 50, 75, 100):
                z_a = sample(ox + 100, oy + s)
                z_b = sample(ox + 100 + eps, oy + s)
                z_c = sample(ox + s, oy + 100)
                z_d = sample(ox + s, oy + 100 + eps)
                if not all(map(math.isfinite, (z_a, z_b, z_c, z_d))):
                    non_finite += 1
                max_seam = max(max_seam, abs(z_a - z_b), abs(z_c - z_d))

    # 2. Check block boundaries x=2000,4000,6000; y=2000,4000 at 10 m intervals
    max_block_jump = 0.0
    worst_block = None
    for bx in (2000, 4000, 6000):
        for y in range(0, 6001, 10):
            d = abs(sample(bx - 0.01, y) - sample(bx + 0.01, y))
            if d > max_block_jump:
                max_block_jump = d
                worst_block = (bx, y, "x")
    for by in (2000, 4000):
        for x in range(0, 8001, 10):
            d = abs(sample(x, by - 0.01) - sample(x, by + 0.01))
            if d > max_block_jump:
                max_block_jump = d
                worst_block = (x, by, "y")

    # 3. Sample every ground route at <= 2 m interval (center + left/right edges)
    # Compare 10 m bilinear height (old preview) vs exact continuous height
    def old_10m_height(x, y):
        x0 = max(0, min(7990, int(x // 10) * 10))
        y0 = max(0, min(5990, int(y // 10) * 10))
        u = max(0.0, min(1.0, (x - x0) / 10.0))
        v = max(0.0, min(1.0, (y - y0) / 10.0))
        z00, z10 = sample(x0, y0), sample(x0 + 10, y0)
        z01, z11 = sample(x0, y0 + 10), sample(x0 + 10, y0 + 10)
        if u + v <= 1.0:
            return z00 * (1 - u - v) + z10 * u + z01 * v
        return z11 * (u + v - 1) + z10 * (1 - v) + z01 * (1 - u)

    route_findings = []
    max_10m_err_global = 0.0
    for r in layout["routes"]:
        if r["kind"] in ("lift", "overhead"):
            continue
        pts = r["points"]
        hw = r["width_m"] * 0.5
        max_err = 0.0
        submerged = 0
        steep = 0
        samples = 0
        for a, b in zip(pts, pts[1:]):
            ax, ay, bx, by = a["east_m"], a["north_m"], b["east_m"], b["north_m"]
            seg_len = math.hypot(bx - ax, by - ay)
            if seg_len < 1e-6:
                continue
            steps = max(1, int(math.ceil(seg_len / 2.0)))
            nx, ny = -(by - ay) / seg_len, (bx - ax) / seg_len
            prev_z = None
            for i in range(steps + 1):
                t = i / steps
                cx, cy = ax + (bx - ax) * t, ay + (by - ay) * t
                for off in (-hw, 0.0, hw):
                    px, py = cx + nx * off, cy + ny * off
                    ze = sample(px, py)
                    z10 = old_10m_height(px, py)
                    err = abs(ze - z10)
                    max_err = max(max_err, err)
                    max_10m_err_global = max(max_10m_err_global, err)
                    samples += 1
                    if off == 0.0:
                        if (px > 6020 and py < 2050 and ze < -0.15) or (py > 4400 and lake_dist(px, py) < 0.98 and ze < lake_z - 0.15):
                            submerged += 1
                        if prev_z is not None:
                            ds = seg_len / steps
                            if ds > 0.1 and abs(ze - prev_z) / ds > 0.7:
                                steep += 1
                        prev_z = ze
        if max_err > 0.05 or submerged > 0 or steep > 0:
            route_findings.append({
                "id": r["id"],
                "kind": r["kind"],
                "samples": samples,
                "max_10m_grid_err_m": round(max_err, 4),
                "submerged_pts": submerged,
                "steep_pts": steep,
            })

    # 4. Check anchor, home, vehicle footprint slopes
    slope_findings = []
    for cat, radius in (("anchors", 6.0), ("homes", 5.0), ("vehicles", 2.0)):
        for item in layout[cat]:
            x, y = item["east_m"], item["north_m"]
            zs = [sample(x + dx, y + dy) for dx, dy in [(-radius, -radius), (radius, -radius), (-radius, radius), (radius, radius)]]
            drop = max(zs) - min(zs)
            zc = sample(x, y)
            elev = item.get("elev_m")
            anchor_mismatch = abs(zc - elev) if (cat == "anchors" and elev is not None) else 0.0
            if drop > 0.25 or anchor_mismatch > 0.25:
                slope_findings.append({
                    "category": cat,
                    "id": item["id"],
                    "x": x,
                    "y": y,
                    "corner_drop_m": round(drop, 3),
                    "ground_z": round(zc, 3),
                    "layout_elev_m": elev,
                    "elev_diff_m": round(anchor_mismatch, 3),
                })

    # 5. Check trout position and water depths
    features = layout["features"]
    trout_canon = features["c1_trout_pos"]
    trout_old = (4565.0, 4795.0)
    water_checks = {
        "c1_trout_canon_xy": trout_canon,
        "c1_trout_canon_bed_z": round(sample(*trout_canon), 3),
        "c1_trout_canon_depth_m": round(lake_z - sample(*trout_canon), 3),
        "c1_trout_old_xy": list(trout_old),
        "c1_trout_old_bed_z": round(sample(*trout_old), 3),
        "c1_trout_old_depth_m": round(lake_z - sample(*trout_old), 3),
        "l4_eel_xy": features["l4_eel_pos"],
        "l4_eel_bed_z": round(sample(*features["l4_eel_pos"]), 3),
        "l2_dock_ground_z": round(sample(6850.0, 1500.0), 3),
        "e4_sump_ground_z": round(sample(510.0, 3680.0), 3),
    }

    report = {
        "tile_count": tile_count,
        "non_finite_samples": non_finite,
        "max_tile_edge_seam_m": round(max_seam, 8),
        "max_block_boundary_jump_m": round(max_block_jump, 8),
        "worst_block_boundary": worst_block,
        "max_10m_vs_exact_route_err_m": round(max_10m_err_global, 4),
        "route_findings_count": len(route_findings),
        "route_findings": sorted(route_findings, key=lambda r: (-r["submerged_pts"], -r["max_10m_grid_err_m"]))[:40],
        "slope_findings_count": len(slope_findings),
        "slope_findings": sorted(slope_findings, key=lambda s: (-s["elev_diff_m"], -s["corner_drop_m"]))[:40],
        "water_checks": water_checks,
        "separated_crossings": layout.get("separated_crossings", []),
    }
    out_file = OUT_DIR / "map_audit.json"
    out_file.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {out_file}")
    print(f"  Tiles: {tile_count}, max seam: {max_seam:.8f} m, max block jump: {max_block_jump:.8f} m")
    print(f"  Max 10m vs exact route error: {max_10m_err_global:.4f} m ({len(route_findings)} routes > 5 cm / submerged / steep)")
    print(f"  Slope/elev findings: {len(slope_findings)}")
    print(f"  Water checks: {json.dumps(water_checks)}")
    for rf in report["route_findings"][:10]:
        print("  ROUTE:", rf)
    for sf in report["slope_findings"][:10]:
        print("  SLOPE:", sf)


if __name__ == "__main__":
    main()
