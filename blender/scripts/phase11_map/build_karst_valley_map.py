#!/usr/bin/env python3
"""Unified 8x6 km Karst Valley Master Map Builder (All 12 Districts A-L).

Benchmark-grade assembly matching DISTRICT_BENCHMARK.md and PR #39 / B-E / F-H / I-J-K-L:
- Single source of truth: games/zombie-survival/story-mode/data/karst_valley_layout.json
  (merged from Rust-emitted districts_ab/cde/fgh/ijkl_layout.json + 18 cross-district edges)
- Extent: 8,000 x 6,000 m (48 km^2 = 768 cells of 250 m = 4,800 tiles of 100 m, 80x60 grid)
- Continuous C^1 blended elevation field across all 5 internal block boundaries
  (x=2000, 4000, 6000; y=2000, 4000) with 0.000000 m shared-edge seam error
- All 7 continuous CC0 ground masks (Ballast, Road, Drainage, Moss, Litter, Apron, Dust)
- 3 concentric ridged alpine mountain horizon layers (KarstRim 0..2)
- Zero placeholders (MISSING_ = 0, PAD_ = 0, PULLOUT_ = 0):
    * 61 BLDG_ (60 anchors A1..L5 + BLDG_D_Arrival_Hut_8Lamps)
    * 72 HOME_ (all 12 districts x 6 homes)
    * 111 VEH_ (all real GLBs; 6 F/G/H GenericStandIn reuse p6_art10_west_road_hatchback.glb)
    * Cast NPCs, 10 Bosses (B01-B10), Wildlife, Infected, District Props & Equipment
- Hero water & civil structures: Lake Vela (152 m), D1-D2 curved gravity dam + spillway,
  E4 sump, Reed Port lagoon/channel (0 m datum)
- Cycles CPU, AgX - Medium High Contrast, 1920x1080, 96 samples ceiling, Nishita sky + SUN
  + 4 regional fog volumes

Usage:
  blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_karst_valley_map.py -- [--build-only] [--samples 96]
"""
from __future__ import annotations

import argparse
import json
import math
import sys
import time
from pathlib import Path
from types import SimpleNamespace

import bmesh
import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))
from blender.scripts.phase11_map import landscape  # noqa: E402

LAYOUT_JSON = ROOT / "games/zombie-survival/story-mode/data/karst_valley_layout.json"
EXPORTS = ROOT / "blender/exports"
CC0_TEX = ROOT / "blender/textures/cc0"
OUT_BLEND = ROOT / "blender/masters/phase11_map/Karst_Valley_8x6km.blend"
OUT_RENDERS = ROOT / "blender/renders/phase11_map/karst_valley"
STATS_JSON = OUT_RENDERS / "valley_scene_stats.json"

LAYOUT = json.loads(LAYOUT_JSON.read_text(encoding="utf-8"))
ANCHORS = {
    a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"], a["asset_status"])
    for a in LAYOUT["anchors"]
}
AB_ANCHORS = {k: v for k, v in ANCHORS.items() if k[0] in ("A", "B")}
CD_ANCHORS = {k: v for k, v in ANCHORS.items() if k[0] in ("C", "D")}
E_ANCHORS = {k: v for k, v in ANCHORS.items() if k[0] == "E"}
FGH_ANCHORS = {k: v for k, v in ANCHORS.items() if k[0] in ("F", "G", "H")}

HOMES_DATA = LAYOUT["homes"]
VEHICLES_DATA = LAYOUT["vehicles"]
ROUTES_DATA = LAYOUT["routes"]
ENCOUNTERS_DATA = LAYOUT["encounters"]
FEATURES = LAYOUT["features"]

# Landmark / basin constants matching the individual district builders
BOWL_CENTER = (3820.0, 4520.0)
BOWL_RADIUS = 195.0
LAKE_CX, LAKE_CY = FEATURES["lake_center_m"]
LAKE_RX, LAKE_RY = FEATURES["lake_radii_m"]
LAKE_Z = float(FEATURES["lake_surface_m"])
ARRIVAL_HUT = tuple(FEATURES["arrival_hut_pos"])
PIT_CENTER = (1640.0, 2480.0)
PIT_RADIUS = 230.0
PLUNGE_CENTER = (6860.0, 5020.0)
PLUNGE_RADIUS = 210.0
DAM_CREST_PTS = [(6330.0, 5320.0), (6580.0, 5520.0), (6870.0, 5620.0), (7140.0, 5650.0)]
BRIDGE_CROSS_XY = (1046.1, 3011.8)
CIVIC_SQUARE_CENTER = (2980.0, 3020.0)

INF_GLBS = {
    "INF01": "p5_inf01_walker.glb",
    "INF02": "p5_inf02_runner.glb",
    "INF03": "p5_inf03_breaker.glb",
    "INF04": "p5_inf04_brute.glb",
    "INF05": "p5_inf05_wader.glb",
    "INF06": "p5_inf06_listener.glb",
    "INF07": "p5_inf07_sleeper.glb",
    "INF08": "p5_inf08_clinger.glb",
    "INF09": "p5_inf09_bellcarrier.glb",
    "INF10": "p5_inf10_shadow.glb",
}

CAST_NPCS = [
    ("NPC_Ana_Orra_A2", "phase04/P4_Ana_Orra.glb", 1236.0, 4602.0, 1.57),
    ("NPC_Tavi_Moss_A3", "phase04/P4_Tavi_Moss.glb", 914.0, 5286.0, -0.6),
    ("NPC_Deni_B2", "phase04/P4_Deni.glb", 2608.0, 4546.0, 0.4),
    ("NPC_Sal_Mendel_B3", "phase04/P4_Sal_Mendel.glb", 3168.0, 5572.0, -1.2),
    ("NPC_Eda_Noll_C2", "phase04/P4_Eda_Noll.glb", 4648.0, 5294.0, -0.8),
    ("NPC_Rafi_Pell_C4", "phase04/P4_Rafi_Pell.glb", 5732.0, 5604.0, 0.5),
    ("NPC_Oren_Saye_D1", "phase04/P4_Oren_Saye.glb", 6338.0, 5316.0, -0.6),
    ("NPC_Mira_Kale_D3", "phase04/P4_Mira_Kale.glb", 7602.0, 4428.0, 1.4),
    ("NPC_Inez_D4", "phase04/P4_Inez.glb", 6630.0, 4642.0, 0.9),
    ("NPC_Kim_Quill_E1", "phase04/P4_Kim_Quill.glb", 678.0, 2456.0, 0.2),
    ("NPC_Yun_Bale_E2", "phase04/P4_Yun_Bale.glb", 1402.0, 3134.0, -0.5),
    ("NPC_Sal_Mendel_F1", "phase04/P4_Sal_Mendel.glb", 3530.0, 2674.0, 0.4),
    ("NPC_Pavel_Din_F2", "phase04/P4_Pavel_Din.glb", 2902.0, 3402.0, -0.5),
    ("NPC_Ana_Orra_F4", "phase04/P4_Ana_Orra.glb", 2316.0, 2945.0, 1.3),
    ("NPC_Min_Roe_G1", "phase04/P4_Min_Roe.glb", 5672.0, 3042.0, -0.7),
    ("NPC_Eda_Noll_G3", "phase04/P4_Eda_Noll.glb", 4358.0, 3652.0, 0.9),
    ("NPC_Vik_Leto_H1", "phase04/P4_Vik_Leto.glb", 6572.0, 2452.0, 0.3),
    ("NPC_Bela_Ilyan_H4", "phase04/P4_Bela_Ilyan.glb", 7650.0, 3732.0, -1.0),
    ("NPC_Lev_Orra_I1", "phase04/P4_Lev_Orra.glb", 946.0, 966.0, 0.4),
    ("NPC_Inez_I1", "phase04/P4_Inez.glb", 955.0, 962.0, -0.3),
    ("NPC_Deni_I4", "phase04/P4_Deni.glb", 1684.0, 1396.0, 0.8),
    ("NPC_Nara_Pham_J1", "phase04/P4_Nara_Pham.glb", 2354.0, 1184.0, -0.5),
    ("NPC_Pavel_Din_J4", "phase04/P4_Pavel_Din.glb", 3692.0, 886.0, 0.2),
    ("NPC_Bo_Ender_K2", "phase04/P4_Bo_Ender.glb", 4882.0, 1184.0, 0.6),
    ("NPC_Mira_Kale_K3", "phase04/P4_Mira_Kale.glb", 5212.0, 1654.0, -0.4),
    ("NPC_Oren_Saye_K4", "phase04/P4_Oren_Saye.glb", 5624.0, 948.0, 1.1),
    ("NPC_Ota_Fen_L1", "phase04/P4_Ota_Fen.glb", 6226.0, 946.0, -0.7),
    ("NPC_Yara_Severn_L2", "phase04/P4_Yara_Severn.glb", 6844.0, 1494.0, 0.5),
]

BOSSES = [
    ("BOSS_B01_Conductor_K4", "p5_boss_b01_conductor.glb", 5642.0, 956.0, -0.5),
    ("BOSS_B02_NetMother_L2", "p5_boss_b02_netmother.glb", 6862.0, 1490.0, 0.2),
    ("BOSS_B03_Usher_F4", "p5_boss_b03_usher.glb", 2308.0, 2936.0, 1.1),
    ("BOSS_B04_Rigger_A4", "p5_boss_b04_rigger.glb", 1712.0, 5604.0, -0.8),
    ("BOSS_B05_Bathers_C3", "p5_boss_b05_bathers.glb", 5294.0, 5004.0, 0.3),
    ("BOSS_B06_Apron_H3", "p5_boss_b06_apron.glb", 7406.0, 2708.0, -0.6),
    ("BOSS_B07_Coupled_K1", "p5_boss_b07_coupled.glb", 4312.0, 694.0, 0.4),
    ("BOSS_B08_Choir_D4", "p5_boss_b08_choir.glb", 6628.0, 4633.0, 0.9),
    ("BOSS_B09_WhiteDog_E3", "p5_boss_b09_whitedog.glb", 1672.0, 2418.0, -0.3),
    ("BOSS_B10_WaxKeeper_L3", "p5_boss_b10_waxkeeper.glb", 7404.0, 568.0, -0.8),
]

EXTRA_PROPS = [
    ("HERO_I_Dispatch_Booth_5x4", "phase15_ijkl_assets/district_i/BLDG_I_Dispatch_Booth_5x4.glb", 974.0, 968.0),
    ("PROP_C_B05_Pool_Arena_Rig", "phase13_cde_assets/district_c/PROP_C_B05_Pool_Arena_Rig.glb", 5294.2, 5004.2),
    ("PROP_C_S21_Vacancy", "phase13_cde_assets/district_c/PROP_C_S21_Vacancy.glb", 4318.0, 4558.0),
    ("PROP_C_S22_No_Ballast", "phase13_cde_assets/district_c/PROP_C_S22_No_Ballast.glb", 5736.0, 5604.0),
    ("PROP_D_B08_Choir_Gantry_Rig", "phase13_cde_assets/district_d/PROP_D_B08_Choir_Gantry_Rig.glb", 6628.0, 4633.0),
    ("PROP_D_R07_Contrary_Flag", "phase13_cde_assets/district_d/PROP_D_R07_Contrary_Flag.glb", 7134.0, 5642.0),
    ("PROP_D_S23_Red_Stripe", "phase13_cde_assets/district_d/PROP_D_S23_Red_Stripe.glb", 6336.0, 5312.0),
    ("PROP_D_S24_Spare_Voice", "phase13_cde_assets/district_d/PROP_D_S24_Spare_Voice.glb", 7604.0, 4416.0),
    ("PROP_E_B09_Pit_Rig_And_Clasps", "phase13_cde_assets/district_e/PROP_E_B09_Pit_Rig_And_Clasps.glb", 1672.0, 2418.0),
    ("PROP_E_Overhead_Rock_Cradle", "phase13_cde_assets/district_e/PROP_E_Overhead_Rock_Cradle.glb", 1418.0, 3132.0),
    ("PROP_E_R05_Mirror_Glint_Stone", "phase13_cde_assets/district_e/PROP_E_R05_Mirror_Glint_Stone.glb", 1404.0, 3126.0),
    ("PROP_E_Rim_Bridge_Trestle", "phase13_cde_assets/district_e/PROP_E_Rim_Bridge_Trestle.glb", BRIDGE_CROSS_XY[0], BRIDGE_CROSS_XY[1]),
    ("PROP_E_S15_White_Dog", "phase13_cde_assets/district_e/PROP_E_S15_White_Dog.glb", 1666.0, 2426.0),
    ("PROP_E_S16_Measure_Twice", "phase13_cde_assets/district_e/PROP_E_S16_Measure_Twice.glb", 1664.0, 2566.0),
    ("EQ_IC31_Survey_Lens_E2", "phase13_cde_assets/equipment/IC31_Survey_Lens.glb", 1412.0, 3142.0),
    ("EQ_IC32_Descent_Kit_C4", "phase13_cde_assets/equipment/IC32_Descent_Kit.glb", 5744.0, 5612.0),
    ("EQ_IC36_Door_Brace_D3", "phase13_cde_assets/equipment/IC36_Door_Brace.glb", 7614.0, 4422.0),
    ("EQ_IC51_Climber_Gloves_E2", "phase13_cde_assets/equipment/IC51_Climber_Gloves.glb", 1414.0, 3138.0),
    ("EQ_IC53_Chalk_Pouch_E5", "phase13_cde_assets/equipment/IC53_Chalk_Pouch.glb", 1674.0, 2572.0),
    ("PROP_A_B04_Arena_Rig_And_Net", "phase12_ab_assets/district_a/PROP_A_B04_Arena_Rig_And_Net.glb", 1712.0, 5604.0),
    ("PROP_A_R06_Short_Caster_Chair", "phase12_ab_assets/district_a/PROP_A_R06_Short_Caster_Chair.glb", 924.0, 5278.0),
    ("PROP_H2_PrintBlock", "phase12_ab_assets/p10_split/P10_SPLIT_H2_PrintBlock.glb", 6402.0, 3268.0),
    # Phase 14 F/G/H authored props, arena rigs & civil kits
    ("PROP_F_S13_All_Rise", "phase14_fgh_assets/district_f/PROP_F_S13_All_Rise.glb", 2318.0, 2934.0),
    ("PROP_F_S14_Stamp_Duty", "phase14_fgh_assets/district_f/PROP_F_S14_Stamp_Duty.glb", 2902.0, 3234.0),
    ("PROP_F_B03_Hearing_Hall_Arena_Rig", "phase14_fgh_assets/district_f/PROP_F_B03_Hearing_Hall_Arena_Rig.glb", 2310.0, 2942.0),
    ("PROP_F_Civic_Steps_Laundry_Lift_Kit", "phase14_fgh_assets/district_f/PROP_F_Civic_Steps_Laundry_Lift_Kit.glb", 3528.0, 2672.0),
    ("PROP_G_S11_Wrong_Number", "phase14_fgh_assets/district_g/PROP_G_S11_Wrong_Number.glb", 4646.0, 2462.0),
    ("PROP_G_S12_Wall_Between_Us", "phase14_fgh_assets/district_g/PROP_G_S12_Wall_Between_Us.glb", 4294.0, 3604.0),
    ("PROP_G_R08_Insulator_Housing", "phase14_fgh_assets/district_g/PROP_G_R08_Insulator_Housing.glb", 5246.0, 3582.0),
    ("PROP_G_Figure_Eight_Balcony_Truss", "phase14_fgh_assets/district_g/PROP_G_Figure_Eight_Balcony_Truss.glb", 4972.0, 3103.0),
    ("PROP_H_S09_Copper_Saints", "phase14_fgh_assets/district_h/PROP_H_S09_Copper_Saints.glb", 7652.0, 3732.0),
    ("PROP_H_S10_Night_Wages", "phase14_fgh_assets/district_h/PROP_H_S10_Night_Wages.glb", 6438.0, 3282.0),
    ("PROP_H_R04_Inspection_Drum", "phase14_fgh_assets/district_h/PROP_H_R04_Inspection_Drum.glb", 6426.0, 3294.0),
    ("PROP_H_B06_Casting_Floor_Arena_Rig", "phase14_fgh_assets/district_h/PROP_H_B06_Casting_Floor_Arena_Rig.glb", 7390.0, 2736.0),
    ("PROP_H_Industrial_Lane_Underpass_Kit", "phase14_fgh_assets/district_h/PROP_H_Industrial_Lane_Underpass_Kit.glb", 6921.0, 2583.0),
    # Phase 14 F/G/H equipment pickups
    ("EQ_IC40_Low_Optic_F2", "phase14_fgh_assets/equipment/IC40_Low_Optic.glb", 2916.0, 3404.0),
    ("EQ_IC48_Quiet_Soles_F1", "phase14_fgh_assets/equipment/IC48_Quiet_Soles.glb", 3534.0, 2684.0),
    ("EQ_IC58_Coffee_F3", "phase14_fgh_assets/equipment/IC58_Coffee.glb", 3674.0, 3664.0),
    ("EQ_IC41_Reflector_G2", "phase14_fgh_assets/equipment/IC41_Reflector.glb", 4634.0, 2474.0),
    ("EQ_IC55_Paint_Pot_G3", "phase14_fgh_assets/equipment/IC55_Paint_Pot.glb", 4356.0, 3654.0),
    ("EQ_IC62_Rainline_R18_G1", "phase14_fgh_assets/equipment/IC62_Rainline_R18.glb", 5674.0, 3054.0),
    ("EQ_IC42_Muzzle_Brake_H3", "phase14_fgh_assets/equipment/IC42_Muzzle_Brake.glb", 7384.0, 2746.0),
    ("EQ_IC50_Mechanic_Gloves_H4", "phase14_fgh_assets/equipment/IC50_Mechanic_Gloves.glb", 7654.0, 3746.0),
    ("EQ_IC63_Kiln_Bell_K4_H3", "phase14_fgh_assets/equipment/IC63_Kiln_Bell_K4.glb", 7396.0, 2746.0),
]

PA_MASTS = [
    ("PA_A3", 926.0, 5274.0),
    ("PA_B2", 2614.0, 4542.0),
    ("PA_C2", 4656.0, 5288.0),
    ("PA_D1", 6346.0, 5312.0),
    ("PA_E1", 684.0, 2462.0),
    ("PA_F1", 3536.0, 2678.0),
    ("PA_G2", 4610.0, 2456.0),
    ("PA_H1", 6578.0, 2458.0),
    ("PA_I1", 968.0, 962.0),
    ("PA_J1", 2362.0, 1188.0),
    ("PA_K2", 4896.0, 1188.0),
    ("PA_L2", 6856.0, 1506.0),
]


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def point_to_seg_dist(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    vx, vy = bx - ax, by - ay
    denom = vx * vx + vy * vy
    if denom < 1e-9:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * vx + (py - ay) * vy) / denom))
    return math.hypot(px - (ax + t * vx), py - (ay + t * vy))


def point_to_poly_dist(px: float, py: float, pts) -> float:
    return min(point_to_seg_dist(px, py, pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1]) for i in range(len(pts) - 1))


def _gauss2(x: float, y: float, cx: float, cy: float, rx: float, ry: float) -> float:
    dx, dy = (x - cx) / rx, (y - cy) / ry
    return math.exp(-(dx * dx + dy * dy))


def lake_vela_dist(x: float, y: float) -> float:
    dx = (x - LAKE_CX) / LAKE_RX
    dy = (y - LAKE_CY) / LAKE_RY
    ang = math.atan2(dy, dx)
    wobble = 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
    return math.hypot(dx, dy) + wobble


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


# ---- Five regional elevation samplers (matching each district's authored field) ----

def _elev_ab(x: float, y: float) -> float:
    num = den = 0.0
    for aid, (ax, ay, az, _, _) in AB_ANCHORS.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 540.0 if aid in ("A2", "A3") else 680.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.2
        num += w * az
        den += w
    base = num / den if den > 0 else 190.0
    near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in AB_ANCHORS.items()), key=lambda t: t[1])
    und = (math.sin(x * 0.0042) * math.cos(y * 0.0045) * 9.0 + math.sin(x * 0.011 + y * 0.008) * 3.0) * smoothstep((near_d - 36.0) / 95.0)
    db = math.hypot(x - BOWL_CENTER[0], y - BOWL_CENTER[1])
    bowl = ((1.0 - db / BOWL_RADIUS) ** 2 * 24.0) if db < BOWL_RADIUS else 0.0
    d_tun = point_to_seg_dist(x, y, 550.0, 4310.0, 1230.0, 4600.0)
    tunnel_cut = ((1.0 - d_tun / 70.0) ** 2 * 6.5) if (d_tun < 70.0 and 580.0 < x < 1200.0) else 0.0
    h = base + und - bowl - tunnel_cut
    if near_d < 78.0:
        pad_z = AB_ANCHORS[near_id][2]
        h = pad_z + (h - pad_z) * smoothstep((near_d - 40.0) / 38.0)
    return h


def _elev_cd(x: float, y: float) -> float:
    num = den = 0.0
    for aid, (ax, ay, az, _, _) in CD_ANCHORS.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 520.0 if aid in ("C3", "D4") else 680.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.1
        num += w * az
        den += w
    base = num / den if den > 0 else 154.0
    near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in CD_ANCHORS.items()), key=lambda t: t[1])
    und = (math.sin(x * 0.0046) * math.cos(y * 0.0043) * 5.2 + math.sin(x * 0.011 - y * 0.009) * 1.8) * smoothstep((near_d - 38.0) / 95.0)
    h = base + und
    ld = lake_vela_dist(x, y)
    if ld < 1.18:
        t = smoothstep(1.0 - ld / 1.18)
        target_bed = LAKE_Z - 1.4 - 9.5 * (max(0.0, 1.0 - ld / 1.02) ** 1.15)
        h = min(h, target_bed) if ld < 1.02 else (h * (1.0 - t * 0.85) + (LAKE_Z + 1.2) * (t * 0.85))
    d_hut = math.hypot(x - ARRIVAL_HUT[0], y - ARRIVAL_HUT[1])
    if d_hut < 260.0:
        wh = smoothstep(1.0 - d_hut / 260.0)
        h = h * (1.0 - wh) + ARRIVAL_HUT[2] * wh
    d_crest = point_to_poly_dist(x, y, DAM_CREST_PTS)
    if d_crest < 110.0:
        wc = smoothstep(1.0 - d_crest / 110.0)
        h = h * (1.0 - wc * 0.72) + 163.5 * (wc * 0.72)
    dp = math.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1])
    if dp < PLUNGE_RADIUS:
        h -= (smoothstep(1.0 - dp / PLUNGE_RADIUS) ** 1.25) * 28.0
    if near_d < 72.0:
        pad_z = CD_ANCHORS[near_id][2]
        h = pad_z + (h - pad_z) * smoothstep((near_d - 38.0) / 34.0)
    return h


def _elev_e(x: float, y: float) -> float:
    num = den = 0.0
    for aid, (ax, ay, az, _, _) in E_ANCHORS.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 520.0 if aid == "E3" else 680.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.1
        num += w * az
        den += w
    base = num / den if den > 0 else 100.0
    near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in E_ANCHORS.items()), key=lambda t: t[1])
    und = (math.sin(x * 0.0046) * math.cos(y * 0.0043) * 5.0 + math.sin(x * 0.011 - y * 0.009) * 1.6) * smoothstep((near_d - 38.0) / 95.0)
    h = base + und
    dpit = math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1])
    if dpit < PIT_RADIUS:
        t = 1.0 - (dpit / PIT_RADIUS)
        h -= (math.floor(t * 4.0) * 0.25 * 0.55 + t * 0.45) * 22.0
    d_br = math.hypot(x - BRIDGE_CROSS_XY[0], y - BRIDGE_CROSS_XY[1])
    if d_br < 130.0:
        wb = smoothstep(1.0 - d_br / 130.0)
        h = h * (1.0 - wb * 0.85) + 84.4 * (wb * 0.85)
    if near_d < 70.0:
        pad_z = E_ANCHORS[near_id][2]
        h = pad_z + (h - pad_z) * smoothstep((near_d - 34.0) / 36.0)
    return h


def _elev_fgh(x: float, y: float) -> float:
    num = den = 0.0
    for aid, (ax, ay, az, _, _) in FGH_ANCHORS.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 640.0 if aid in ("F1", "F4", "G1", "G4") else 560.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.2
        num += w * az
        den += w
    base = num / den if den > 0 else 44.0
    near_id, near_d = min(((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in FGH_ANCHORS.items()), key=lambda t: t[1])
    h_flat = 1.0 - 0.72 * smoothstep((x - 5950.0) / 450.0)
    und = (math.sin(x * 0.0044) * math.cos(y * 0.0042) * 4.2 + (ridge_fbm(x * 1.4, y * 1.4) - 0.9) * 3.8) * h_flat * smoothstep((near_d - 38.0) / 90.0)
    h = base + und
    if x < 4100.0:
        d_sq = math.hypot(x - CIVIC_SQUARE_CENTER[0], y - CIVIC_SQUARE_CENTER[1])
        if d_sq < 620.0:
            wf = smoothstep(1.0 - d_sq / 620.0) * 0.52
            h = h * (1.0 - wf) + round(h / 4.5) * 4.5 * wf
    d_up = point_to_seg_dist(x, y, 6755.0, 2521.0, 7095.0, 2648.0)
    if d_up < 24.0:
        wu = smoothstep(1.0 - d_up / 24.0)
        h = h * (1.0 - wu) + 25.5 * wu
    if near_d < 72.0:
        pad_z = FGH_ANCHORS[near_id][2]
        h = pad_z + (h - pad_z) * smoothstep((near_d - 36.0) / 36.0)
    return h


def _elev_ijkl(x: float, y: float) -> float:
    if x < 2000.0:
        base = 18.0
    elif x < 4000.0:
        base = 18.0 - 3.0 * smoothstep((x - 2000.0) / 2000.0)
    elif x < 6000.0:
        base = 15.0 - 6.0 * smoothstep((x - 4000.0) / 2000.0)
    else:
        base = 9.0 - 6.6 * smoothstep((x - 6000.0) / 620.0)
    ridge = math.sin(x * 0.0038 + y * 0.0031) * math.cos(y * 0.0044 - x * 0.0019) * 1.15 + math.sin(x * 0.010 - y * 0.008) * 0.35
    min_d = min(math.hypot(x - ax, y - ay) for ax, ay, *_ in ANCHORS.values())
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


def _row_north(x: float, y: float) -> float:
    t = smoothstep((x - 3840.0) / 320.0)
    return _elev_ab(x, y) * (1.0 - t) + _elev_cd(x, y) * t


def _row_mid(x: float, y: float) -> float:
    t = smoothstep((x - 1840.0) / 320.0)
    return _elev_e(x, y) * (1.0 - t) + _elev_fgh(x, y) * t


def sample_elevation(x: float, y: float) -> float:
    """Single continuous C^1 elevation field spanning the full 8x6 km Karst Valley."""
    if y <= 1840.0:
        return _elev_ijkl(x, y)
    if y >= 4160.0:
        return _row_north(x, y)
    if 2160.0 <= y <= 3840.0:
        return _row_mid(x, y)
    if y < 2160.0:
        t = smoothstep((y - 1840.0) / 320.0)
        return _elev_ijkl(x, y) * (1.0 - t) + _row_mid(x, y) * t
    t = smoothstep((y - 3840.0) / 320.0)
    return _row_mid(x, y) * (1.0 - t) + _row_north(x, y) * t


def valley_void_preserve(x: np.ndarray, y: np.ndarray, z: np.ndarray) -> np.ndarray:
    """Keep sculpted water beds, dam plunge basin, quarry pit, and underpass untouched by micro-noise."""
    mask = np.ones_like(x, dtype=float)
    # Reed Port lagoon (x > 6020, y < 2000, z < 0.8)
    mask = np.where((x > 6020.0) & (y < 2050.0) & (z < 0.8), 0.0, mask)
    # Lake Vela interior
    dx = (x - LAKE_CX) / LAKE_RX
    dy = (y - LAKE_CY) / LAKE_RY
    mask = np.where((dx * dx + dy * dy) < 1.15, 0.0, mask)
    # Plunge basin
    mask = np.where(np.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1]) < PLUNGE_RADIUS * 0.85, 0.0, mask)
    # Chalk Step White Pit
    mask = np.where(np.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1]) < PIT_RADIUS * 0.65, 0.0, mask)
    return mask


# ---- Helper utilities & linked GLB cache ----

_MESH_CACHE: dict[str, bpy.types.Mesh] = {}


def make_mat(name: str, rgba, roughness: float = 0.72, metallic: float = 0.0):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
    return mat


MAX_IMPORT_TEX = 512


def _downscale_new_images(before_imgs, max_dim: int) -> None:
    if max_dim <= 0:
        return
    for img in list(bpy.data.images):
        if img in before_imgs:
            continue
        w, h = img.size[0], img.size[1]
        if w > max_dim or h > max_dim:
            ratio = max_dim / max(w, h)
            nw = max(1, round(w * ratio))
            nh = max(1, round(h * ratio))
            try:
                img.scale(nw, nh)
                img.pack()
            except Exception:
                pass


def import_glb_mesh(glb_path: Path, proto_name: str, preserve_origin: bool = False):
    key = str(glb_path)
    if key in _MESH_CACHE:
        return _MESH_CACHE[key]
    if not glb_path.exists():
        print(f"[VALLEY WARN] missing GLB: {glb_path}")
        return None
    before = set(bpy.data.objects)
    before_imgs = set(bpy.data.images)
    print(f"[GLB #{len(_MESH_CACHE) + 1}] {glb_path.name}", flush=True)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    _downscale_new_images(before_imgs, MAX_IMPORT_TEX)
    added = [o for o in bpy.data.objects if o not in before]
    meshes = [o for o in added if o.type == "MESH" and not o.name.startswith("COL_")]
    if not meshes:
        for o in added:
            bpy.data.objects.remove(o, do_unlink=True)
        return None
    bpy.ops.object.select_all(action="DESELECT")
    for o in meshes:
        o.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM")
    if len(meshes) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if not preserve_origin:
        bbox = [Vector(c) for c in obj.bound_box]
        min_z = min(v.z for v in bbox)
        cx = sum(v.x for v in bbox) / 8.0
        cy = sum(v.y for v in bbox) / 8.0
        for v in obj.data.vertices:
            v.co.x -= cx
            v.co.y -= cy
            v.co.z -= min_z
        obj.data.update()
    mesh = obj.data
    mesh.name = f"{proto_name}_Mesh"
    mesh.use_fake_user = True
    for o in list(bpy.data.objects):
        if o not in before:
            bpy.data.objects.remove(o, do_unlink=True)
    _MESH_CACHE[key] = mesh
    return mesh


def import_split_karst_boulders(glb_path: Path):
    if not glb_path.exists():
        return []
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    added = [o for o in bpy.data.objects if o not in before]
    results = []
    for i, o in enumerate([a for a in added if a.type == "MESH"]):
        bbox = [Vector(c) for c in o.bound_box]
        min_z = min(v.z for v in bbox)
        cx = sum(v.x for v in bbox) / 8.0
        cy = sum(v.y for v in bbox) / 8.0
        r = max(0.25, max(max(v.x for v in bbox) - min(v.x for v in bbox), max(v.y for v in bbox) - min(v.y for v in bbox)) * 0.5)
        h = max(0.2, max(v.z for v in bbox) - min_z)
        m = o.data.copy()
        m.name = f"KarstBoulder_{i}"
        m.use_fake_user = True
        for v in m.vertices:
            v.co.x -= cx
            v.co.y -= cy
            v.co.z -= min_z
        m.update()
        results.append((m, r, h))
    for o in added:
        bpy.data.objects.remove(o, do_unlink=True)
    return results


def place_mesh(name: str, mesh, x: float, y: float, z: float, col, rot_z: float = 0.0, scale: float = 1.0):
    if mesh is None:
        return None
    obj = bpy.data.objects.new(name, mesh)
    obj.location = (x, y, z)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    obj.scale = (scale, scale, scale)
    col.objects.link(obj)
    return obj


def place_glb(rel_or_path, name: str, x: float, y: float, z_override, rot_z: float, col, preserve_origin: bool = False):
    p = rel_or_path if isinstance(rel_or_path, Path) else (ROOT / rel_or_path if rel_or_path.startswith("blender/") else EXPORTS / rel_or_path)
    mesh = import_glb_mesh(p, p.stem, preserve_origin=preserve_origin)
    if mesh is None:
        return None
    z = sample_elevation(x, y) if z_override is None else z_override
    return place_mesh(name, mesh, x, y, z, col, rot_z=rot_z)


def build_organic_water(name: str, cx: float, cy: float, z: float, rx: float, ry: float, col, mat, segs: int = 64):
    verts = [(cx, cy, z)]
    for i in range(segs):
        ang = 2.0 * math.pi * i / segs
        wob = 1.0 + 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
        verts.append((cx + math.cos(ang) * rx * wob, cy + math.sin(ang) * ry * wob, z))
    faces = [(0, i + 1, (i + 1) % segs + 1) for i in range(segs)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    col.objects.link(bpy.data.objects.new(name, me))


def build_water_and_dam(col_water):
    wmat = make_mat("MAT_Valley_Water", (0.06, 0.22, 0.30, 0.92), roughness=0.06, metallic=0.12)
    # Lake Vela at 152.0 m
    build_organic_water("WATER_C_LakeVela", LAKE_CX, LAKE_CY, LAKE_Z, LAKE_RX * 1.02, LAKE_RY * 1.02, col_water, wmat)
    # Reed Port lagoon & channel at 0.0 m tide datum
    me = bpy.data.meshes.new("WATER_L_ReedPort")
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=2, y_segments=2, size=1.0)
    for v in bm.verts:
        v.co.x = 7020.0 + v.co.x * 1020.0
        v.co.y = 1020.0 + v.co.y * 1020.0
        v.co.z = 0.0
    bm.to_mesh(me)
    bm.free()
    me.materials.append(wmat)
    col_water.objects.link(bpy.data.objects.new("WATER_L_ReedPort", me))
    # E4 sump pond
    build_organic_water("WATER_E4_Sump", 510.0, 3680.0, 53.0, 80.0, 65.0, col_water, wmat, segs=36)
    # D1-D2 curved concrete gravity dam wall
    dam_mat = make_mat("MAT_D_DamConcrete", (0.42, 0.43, 0.41, 1.0), roughness=0.82)
    verts, faces = [], []
    for i, (dx, dy) in enumerate(DAM_CREST_PTS):
        verts.append((dx, dy, 165.0))
        verts.append((dx, dy, 134.0))
        verts.append((dx + 14.0, dy - 18.0, 134.0))
        verts.append((dx + 8.0, dy - 10.0, 165.0))
        if i > 0:
            b = (i - 1) * 4
            c = i * 4
            faces.extend([
                (b, c, c + 3, b + 3),
                (b, b + 1, c + 1, c),
                (b + 3, c + 3, c + 2, b + 2),
                (b + 1, b + 2, c + 2, c + 1),
            ])
    dm = bpy.data.meshes.new("STRUCT_D_Gravity_Dam")
    dm.from_pydata(verts, [], faces)
    dm.materials.append(dam_mat)
    col_water.objects.link(bpy.data.objects.new("STRUCT_D_Gravity_Dam", dm))
    # Real P9 water systems spillway
    place_glb("phase09_water_vfx/P9_Water_Systems.glb", "STRUCT_D3_P9_Spillway", 6860.0, 5020.0, None, 0.0, col_water)


def add_fog_volume(name: str, cx: float, cy: float, cz: float, sx: float, sy: float, sz: float, density: float, color, col):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.location = (cx, cy, cz)
    obj.scale = (sx, sy, sz)
    mat = bpy.data.materials.new(f"MAT_{name}")
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    vol = nt.nodes.new("ShaderNodeVolumePrincipled")
    vol.inputs["Color"].default_value = (*color, 1.0)
    vol.inputs["Density"].default_value = density
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(vol.outputs["Volume"], out.inputs["Volume"])
    obj.data.materials.append(mat)
    col.objects.link(obj)


def setup_world_and_lighting(scene, col_env, samples: int):
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.055
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 2
    scene.cycles.volume_bounces = 0
    scene.cycles.use_denoising = False
    scene.render.use_persistent_data = True
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.cycles.texture_limit_render = "1024"
    scene.view_settings.view_transform = "AgX"
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except Exception:
        pass
    scene.view_settings.exposure = -0.25

    world = bpy.data.worlds.new("KarstValley_World")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    sky = nt.nodes.new("ShaderNodeTexSky")
    sky.sky_type = "NISHITA"
    sky.sun_disc = False
    sky.sun_elevation = math.radians(18.0)
    sky.sun_rotation = math.radians(225.0)
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = 0.62
    out = nt.nodes.new("ShaderNodeOutputWorld")
    nt.links.new(sky.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])

    sun_data = bpy.data.lights.new("SUN_KarstValley", "SUN")
    sun_data.energy = 3.1
    sun_data.angle = math.radians(2.0)
    sun_obj = bpy.data.objects.new("SUN_KarstValley", sun_data)
    sun_obj.rotation_euler = (math.radians(66.0), math.radians(12.0), math.radians(225.0))
    col_env.objects.link(sun_obj)

    # 4 regional biome fog volumes
    add_fog_volume("FOG_Highland_AB", 2000.0, 5000.0, 220.0, 4200.0, 2200.0, 260.0, 0.00028, (0.74, 0.80, 0.86), col_env)
    add_fog_volume("FOG_LakeDam_CDE", 4400.0, 4400.0, 175.0, 8200.0, 3200.0, 220.0, 0.00024, (0.70, 0.79, 0.84), col_env)
    add_fog_volume("FOG_CivicFoundry_FGH", 5000.0, 3000.0, 75.0, 6200.0, 2200.0, 160.0, 0.00026, (0.72, 0.73, 0.71), col_env)
    add_fog_volume("FOG_LowlandSea_IJKL", 4000.0, 1000.0, 45.0, 8200.0, 2200.0, 140.0, 0.00030, (0.73, 0.81, 0.85), col_env)


def make_camera(name: str, loc, target, col, lens: float = 35.0):
    cd = bpy.data.cameras.new(name)
    cd.lens = lens
    cd.clip_start = 0.5
    cd.clip_end = 30000.0
    co = bpy.data.objects.new(name, cd)
    co.location = loc
    direction = Vector(target) - Vector(loc)
    co.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    col.objects.link(co)
    return co


def ground_anchor_z(aid: str, x: float, y: float, fallback_z: float) -> float:
    """Keep L2 dock deck above the 0 m tide datum; ground every other anchor flush on terrain."""
    if aid == "L2":
        return 0.35
    if aid[0] in ("J", "K", "L"):
        return sample_elevation(x, y)
    return fallback_z


def spawn_encounters(col_cast) -> int:
    """Place all 49 infected encounters around their canonical site anchors."""
    spawned = 0
    for e_idx, enc in enumerate(ENCOUNTERS_DATA):
        site = enc["site"]
        if site not in ANCHORS:
            continue
        ax, ay, *_ = ANCHORS[site]
        unit_idx = 0
        for inf_id, count in enc.get("units", []):
            glb = INF_GLBS.get(inf_id)
            if not glb:
                continue
            for _ in range(int(count)):
                ang = (e_idx * 1.17 + unit_idx * 1.41) % math.tau
                rad = 14.0 + (unit_idx % 4) * 5.5
                ix = ax + math.cos(ang) * rad
                iy = ay + math.sin(ang) * rad
                iz = sample_elevation(ix, iy)
                if inf_id == "INF05" and site[0] == "C":
                    iz = max(iz, LAKE_Z - 0.35)
                elif inf_id == "INF05" and site[0] == "L":
                    iz = max(iz, -0.35)
                name = f"INF_{site}_{enc.get('beat', 'E')}_{inf_id}_{unit_idx}"
                if name not in bpy.data.objects:
                    place_glb(glb, name, ix, iy, iz, ang, col_cast)
                    spawned += 1
                unit_idx += 1
    return spawned


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    ap = argparse.ArgumentParser()
    ap.add_argument("--build-only", action="store_true")
    ap.add_argument("--samples", type=int, default=96)
    ap.add_argument("--dense-scatter", type=int, default=120)
    ap.add_argument("--coarse-scatter", type=int, default=38)
    ap.add_argument("--stage", choices=("all", "assets", "terrain", "patch"), default="all")
    args = ap.parse_args(argv)

    t0 = time.time()
    if args.stage in ("terrain", "patch"):
        bpy.ops.wm.open_mainfile(filepath=str(OUT_BLEND))
        scene = bpy.context.scene
        c_terrain = bpy.data.collections["01_Terrain_4800_Tiles"]
        c_bldg = bpy.data.collections["03_Landmarks_61"]
        c_cast = bpy.data.collections["06_Cast_Bosses_Wildlife"]
        c_props = bpy.data.collections["07_Props_Equipment_PA"]
        c_scatter = bpy.data.collections["08_Linked_Scatter"]
        if args.stage == "terrain":
            for col in (c_terrain, c_scatter):
                for o in list(col.objects):
                    bpy.data.objects.remove(o, do_unlink=True)
        else:
            # Patch: re-ground J/K/L1/L4/L5 anchors, add missing props/equipment, spawn all 49 infected encounters
            regrounded = 0
            for a in LAYOUT["anchors"]:
                aid = a["id"]
                if aid[0] not in ("J", "K", "L"):
                    continue
                target_name = f"BLDG_{aid}_{a['name'].replace(' ', '_')}"
                obj = bpy.data.objects.get(target_name)
                if obj is not None:
                    new_z = ground_anchor_z(aid, a["east_m"], a["north_m"], a["elev_m"])
                    obj.location.z = new_z
                    regrounded += 1
            added_props = 0
            for name, rel, x, y in EXTRA_PROPS:
                if name not in bpy.data.objects:
                    place_glb(rel, name, x, y, None, 0.0, c_props)
                    added_props += 1
            inf_count = spawn_encounters(c_cast)
            bpy.ops.file.pack_all()
            bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND), compress=True)
            placeholders = sum(
                o.name.startswith(("MISSING_", "PAD_", "PULLOUT_")) for o in bpy.data.objects
            )
            stats = json.loads(STATS_JSON.read_text(encoding="utf-8")) if STATS_JSON.exists() else {}
            stats.update({
                "regrounded_jkl_anchors": regrounded,
                "extra_props_count": len(EXTRA_PROPS),
                "infected_count": sum(o.name.startswith("INF_") for o in c_cast.objects),
                "encounters_covered": len(ENCOUNTERS_DATA),
                "placeholder_count": placeholders,
                "patch_seconds": round(time.time() - t0, 1),
            })
            STATS_JSON.write_text(json.dumps(stats, indent=2) + "\n", encoding="utf-8")
            print(
                f"[VALLEY PATCH] regrounded={regrounded} added_props={added_props} "
                f"spawned_inf={inf_count} placeholders={placeholders} in {time.time() - t0:.1f}s",
                flush=True,
            )
            return
    else:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene

        def new_col(name: str):
            c = bpy.data.collections.new(name)
            scene.collection.children.link(c)
            return c

        c_terrain = new_col("01_Terrain_4800_Tiles")
        c_water = new_col("02_Water_And_Dam")
        c_bldg = new_col("03_Landmarks_61")
        c_homes = new_col("04_Homes_72")
        c_veh = new_col("05_Vehicles_111")
        c_cast = new_col("06_Cast_Bosses_Wildlife")
        c_props = new_col("07_Props_Equipment_PA")
        c_scatter = new_col("08_Linked_Scatter")
        c_env = new_col("09_Lighting_Fog_Env")
        c_cams = new_col("10_Review_Cameras")

        setup_world_and_lighting(scene, c_env, args.samples)

    # Namespace expected by landscape.py
    w = SimpleNamespace(
        CC0_TEX=CC0_TEX,
        EXPORTS=EXPORTS,
        ANCHORS=ANCHORS,
        ROUTES_DATA=ROUTES_DATA,
        VEHICLES_DATA=VEHICLES_DATA,
        X_MAX=8000.0,
        sample_elevation=sample_elevation,
        point_to_seg_dist=point_to_seg_dist,
        make_mat=make_mat,
        import_glb_mesh=import_glb_mesh,
        import_split_karst_boulders=import_split_karst_boulders,
        place_mesh=place_mesh,
        homes=lambda: [(h["id"], h["east_m"], h["north_m"]) for h in HOMES_DATA],
    )

    # Fast route segment list for exclusions
    all_segs = []
    for r in ROUTES_DATA:
        if r["kind"] == "overhead":
            continue
        pts = [(p["east_m"], p["north_m"]) for p in r["points"]]
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            all_segs.append((ax, ay, bx, by))

    def min_route_dist(x: float, y: float) -> float:
        return min((point_to_seg_dist(x, y, a, b, c, d) for a, b, c, d in all_segs), default=999.0)

    w.min_route_dist = min_route_dist

    if args.stage in ("all", "assets"):
        print("[VALLEY] Pre-importing & placing 61 BLDG_, 72 HOME_, 111 VEH_, NPCs, Bosses, Props (empty-scene fast path)...", flush=True)
        # 60 numbered anchors (A1..L5)
        for a in LAYOUT["anchors"]:
            aid = a["id"]
            az = ground_anchor_z(aid, a["east_m"], a["north_m"], a["elev_m"])
            place_glb(a["glb_rel_path"], f"BLDG_{aid}_{a['name'].replace(' ', '_')}", a["east_m"], a["north_m"], az, 0.0, c_bldg)
        # + 1 extra D Arrival Hut 8 Lamps = 61 BLDG_ total
        for es in LAYOUT["extra_structures"]:
            place_glb(es["glb_rel_path"], es["id"], es["east_m"], es["north_m"], es["elev_m"], 0.0, c_bldg)

        # 72 Homes
        for h in HOMES_DATA:
            place_glb(h["glb_rel_path"], f"HOME_{h['id']}", h["east_m"], h["north_m"], None, 0.0, c_homes)

        # 111 Vehicles
        for v in VEHICLES_DATA:
            vz = 0.05 if ("pontoon_mooring" in v["glb_rel_path"] or "rowable_skiff" in v["glb_rel_path"]) else None
            place_glb(v["glb_rel_path"], v["id"], v["east_m"], v["north_m"], vz, v["rot_rad"], c_veh)

        # Cast NPCs, 10 Bosses, Wildlife
        for name, rel, x, y, rot in CAST_NPCS:
            place_glb(rel, name, x, y, None, rot, c_cast)
        for name, rel, x, y, rot in BOSSES:
            bz = 0.35 if "L2" in name else None
            place_glb(rel, name, x, y, bz, rot, c_cast)
        place_glb("phase08_nature/ANIM_RescueDog_E1.glb", "WILDLIFE_E1_RescueDog", FEATURES["e1_dog_pos"][0], FEATURES["e1_dog_pos"][1], None, 0.2, c_cast)
        deer_stag, deer_hind = FEATURES["deer_pair"]
        place_glb("phase08_nature/ANIM_ValleyDeer_B04.glb", "WILDLIFE_B04_ValleyDeer_Stag", deer_stag[0], deer_stag[1], None, 0.4, c_cast)
        place_glb("phase12_ab_assets/vehicles_wildlife/ANIM_ValleyDeer_B04_Hind.glb", "WILDLIFE_B04_ValleyDeer_Hind", deer_hind[0], deer_hind[1], None, -0.3, c_cast)
        place_glb("phase08_nature/ANIM_RiverTrout.glb", "WILDLIFE_C1_RiverTrout", 4565.0, 4795.0, LAKE_Z - 0.6, 0.5, c_cast)
        place_glb("phase08_nature/ANIM_RiverEel_L4.glb", "WILDLIFE_L4_RiverEel", FEATURES["l4_eel_pos"][0], FEATURES["l4_eel_pos"][1], -0.4, 0.9, c_cast)
        for label, pos in [("F4", FEATURES["f4_crow_pos"]), ("H1", FEATURES["h1_crow_pos"]), ("K2", FEATURES["k2_crow_pos"])]:
            place_glb("phase08_nature/ANIM_CarrionCrow.glb", f"WILDLIFE_{label}_CarrionCrow", pos[0], pos[1], None, 0.3, c_cast)
        inf_spawned = spawn_encounters(c_cast)
        print(f"[VALLEY] Spawned {inf_spawned} infected encounter units across {len(ENCOUNTERS_DATA)} encounters", flush=True)

        # Extra Props & Equipment + PA Masts
        for name, rel, x, y in EXTRA_PROPS:
            place_glb(rel, name, x, y, None, 0.0, c_props)
        for name, x, y in PA_MASTS:
            place_glb("phase12_ab_assets/shared_valley/P10_PA_Outdoor_Horn_Mast_Plinth.glb", name, x, y, None, 0.0, c_props)

        build_water_and_dam(c_water)

        # Review cameras
        cam_overview = make_camera("CAM_Valley_Overview", (4000.0, -3200.0, 4600.0), (4000.0, 3000.0, 60.0), c_cams, lens=28.0)
        make_camera("CAM_A1_CrownMine", (430.0, 4190.0, 200.0), (550.0, 4310.0, 165.0), c_cams, lens=38.0)
        make_camera("CAM_C_LakeVela_Dam", (5800.0, 4500.0, 240.0), (6600.0, 5400.0, 155.0), c_cams, lens=32.0)
        make_camera("CAM_I1_WestRoad", (910.0, 910.0, 28.0), (959.0, 959.0, 20.0), c_cams, lens=35.0)
        make_camera("CAM_L2_ReedPort", (6550.0, 1150.0, 45.0), (6850.0, 1500.0, 2.0), c_cams, lens=35.0)
        scene.camera = cam_overview
        print(f"[VALLEY] All GLB assets imported & placed ({len(_MESH_CACHE)} unique GLBs) in {time.time() - t0:.1f}s", flush=True)

        if args.stage == "assets":
            print("[VALLEY] Packing images & saving Stage A checkpoint...", flush=True)
            bpy.ops.file.pack_all()
            OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
            bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND), compress=True)
            print(f"[VALLEY] Stage A checkpoint saved: {OUT_BLEND} ({time.time() - t0:.1f}s)", flush=True)
            return

    print("[VALLEY] Generating 4,800 seamless 100 m tiles (8x6 km)...", flush=True)
    landscape.terrain(
        w,
        c_terrain,
        width=8000,
        x_min=0,
        y_min=0,
        y_max=6000,
        sample_fn=sample_elevation,
        routes_data=ROUTES_DATA,
        forest_fn=lambda x, y, z, p: np.clip(
            np.where(
                ((x >= 1850) & (y >= 4000)) | ((x < 3900) & (y < 4000)),
                0.72 + 0.14 * p,
                0.28 + 0.12 * p,
            ),
            0.0,
            1.0,
        ),
        drainage_fn=lambda x, y, z, p: np.where(
            ((x > 6050) & (y < 2050) & (z < 1.2)) | ((x > 4200) & (x < 5700) & (y > 4400) & (y < 5600) & (z < 153.5)),
            0.90,
            0.0,
        ),
        dust_fn=lambda x, y, z, p: np.where(
            (x < 2000) & (y >= 2000) & (y < 4000),
            0.42,
            np.where((x >= 4000) & (x < 6000) & (y < 2000), 0.16, 0.05),
        ),
        tile_prefix="KarstValley",
        point_to_seg_fn=point_to_seg_dist,
        flatten_sites=False,
        preserve_void_fn=valley_void_preserve,
    )
    landscape.mountains(
        w, c_terrain, 8000, x_min=0, y_min=0, y_max=6000, name_prefix="KarstRim", base_z=30
    )
    print(f"[VALLEY] Terrain + 3 mountain rings done in {time.time() - t0:.1f}s", flush=True)

    # Spatial bucket grids for fast O(1) scatter exclusions
    anchor_pts = (
        [(ax, ay) for ax, ay, *_ in ANCHORS.values()]
        + [(ARRIVAL_HUT[0], ARRIVAL_HUT[1])]
        + [(x, y) for _, _, x, y in EXTRA_PROPS]
        + [(x, y) for _, x, y in PA_MASTS]
    )
    home_pts = [(h["east_m"], h["north_m"]) for h in HOMES_DATA]
    veh_pts = (
        [(v["east_m"], v["north_m"]) for v in VEHICLES_DATA]
        + [(x, y) for _, _, x, y, _ in CAST_NPCS]
        + [(x, y) for _, _, x, y, _ in BOSSES]
    )

    def _bucket(pts, cell=200.0):
        grid = {}
        for px, py in pts:
            grid.setdefault((int(px // cell), int(py // cell)), []).append((px, py))
        return grid

    b_anc = _bucket(anchor_pts)
    b_hom = _bucket(home_pts)
    b_veh = _bucket(veh_pts)

    def _near(grid, x, y, r, cell=200.0):
        cx, cy = int(x // cell), int(y // cell)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for px, py in grid.get((cx + dx, cy + dy), ()):
                    if (x - px) ** 2 + (y - py) ** 2 < r * r:
                        return True
        return False

    def exclude_pt(x: float, y: float) -> bool:
        if x > 6020 and y < 2050 and sample_elevation(x, y) < 0.25:
            return True
        if y > 4400 and lake_vela_dist(x, y) < 1.08:
            return True
        if point_to_poly_dist(x, y, DAM_CREST_PTS) < 32.0:
            return True
        if math.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1]) < PLUNGE_RADIUS * 0.78:
            return True
        if math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1]) < PIT_RADIUS * 0.58:
            return True
        if math.hypot(x - CIVIC_SQUARE_CENTER[0], y - CIVIC_SQUARE_CENTER[1]) < 70.0:
            return True
        if _near(b_anc, x, y, 28.0) or _near(b_hom, x, y, 14.0) or _near(b_veh, x, y, 12.0):
            return True
        return False

    print("[VALLEY] Scattering linked vegetation, rocks & debris...", flush=True)
    total_inst, scatter_counts = landscape.scatter(
        w,
        c_terrain,
        c_scatter,
        forest_fn=lambda x, y: (x >= 2000 and y >= 4000) or (x < 3900 and y < 4000),
        exclude_fn=exclude_pt,
        route_dist_fn=min_route_dist,
        anchor_filter=lambda aid, x, y: False,
        tile_prefix="KarstValley",
        seed=2026,
        dense_samples=(args.dense_scatter, max(18, args.dense_scatter // 3)),
        coarse_samples=(args.coarse_scatter, max(8, args.coarse_scatter // 3)),
        return_counts=True,
    )

    # Pack images & save master blend
    print("[VALLEY] Packing images and saving master blend...", flush=True)
    bpy.ops.file.pack_all()
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND), compress=True)

    tiles_by_lod = {"1m": 0, "2m": 0, "5m": 0}
    for obj in c_terrain.objects:
        if obj.name.startswith("KarstValley_"):
            lod = obj.name.rsplit("_", 1)[-1]
            if lod in tiles_by_lod:
                tiles_by_lod[lod] += 1

    placeholders = sum(
        o.name.startswith(("MISSING_", "PAD_", "PULLOUT_")) for o in bpy.data.objects
    )
    stats = {
        "map": "Karst Valley (A-L)",
        "extent_m": [8000, 6000],
        "area_km2": 48.0,
        "tiles": sum(tiles_by_lod.values()),
        "tiles_by_lod": tiles_by_lod,
        "mountain_layers": 3,
        "fog_volumes": 4,
        "samples": scene.cycles.samples,
        "resolution": [scene.render.resolution_x, scene.render.resolution_y],
        "scatter_seed": 2026,
        "bldg_count": sum(o.name.startswith("BLDG_") for o in c_bldg.objects),
        "home_count": len(HOMES_DATA),
        "veh_count": len(VEHICLES_DATA),
        "standin_veh_count": len(LAYOUT["standin_vehicles"]),
        "extra_props_count": len(EXTRA_PROPS),
        "infected_count": sum(o.name.startswith("INF_") for o in c_cast.objects),
        "encounters_covered": len(ENCOUNTERS_DATA),
        "cross_district_edges": len(LAYOUT["cross_district_edges"]),
        "placeholder_count": placeholders,
        "scatter_counts": scatter_counts,
        "total_instances": total_inst,
        "build_seconds": round(time.time() - t0, 1),
        "master_blend": str(OUT_BLEND.relative_to(ROOT)),
    }
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    STATS_JSON.write_text(json.dumps(stats, indent=2) + "\n", encoding="utf-8")
    print(f"[VALLEY] Saved {OUT_BLEND} | stats={json.dumps(stats)}", flush=True)


if __name__ == "__main__":
    main()
