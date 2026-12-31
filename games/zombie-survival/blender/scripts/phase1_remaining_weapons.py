"""DEADZONE · Second Bell — Phase 1 Remaining New Weapons (IC61, IC63, IC64, IC65 + Resonance Reader).

Upgraded to full Rainline R18 benchmark standard:
- 18k–26k first-person triangles via authentic hard-surface detail (beveled ribs, cooling louvers,
  rail lugs, slotted brass screws, bezels, grip grooves, recoil pads, hinge pins, sight guards).
- Articulated armature (`root`, `moving_cover`, `feed_prop`, `accessory`) with exact world-space
  bone-parenting (zero floating parts).
- All 13 weapon-specific animation clips (`draw`, `idle`, `aim_in`, `aim_out`, `fire`,
  `last_round`, `empty_press`, `reload_partial`, `reload_empty`, `interrupt`, `sprint`,
  `lower`, `inspect`) plus timeline markers.
- All 6 required sockets (`GripSocket`, `SupportSocket`, `ADSAnchor`, `Muzzle`, `Eject`,
  `MagazineSocket`) preserved at exact authored positions.
- Optional `--skip-renders` / `--skip-videos` flags for fast asset iteration; full renders
  (including previously missing `icon_512_matte.png` for IC61/63/64/65) run by default.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy
from mathutils import Vector

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
import phase1_rainline_benchmark as rlb

GAME_BLENDER = SCRIPT_DIR.parent
MASTERS_DIR = GAME_BLENDER / "masters" / "second_bell_phase1"
EXPORTS_DIR = GAME_BLENDER / "exports" / "second_bell_phase1"
RENDERS_ROOT = GAME_BLENDER / "renders" / "second_bell_phase1"
SUMMARY_OUT = GAME_BLENDER / "manifests" / "second_bell_phase1_blender_batch_report.json"

for d in (MASTERS_DIR, EXPORTS_DIR, RENDERS_ROOT):
    d.mkdir(parents=True, exist_ok=True)


# Local metres, +Y down the barrel. Ferryman uses the centre of the twin ports.
SOCKETS = {
    "ic61_tram_clerk_t6": {
        "SupportSocket": (-0.020, 0.070, 0.010),
        "ADSAnchor": (0, -0.042, 0.086),
        "Muzzle": (0, 0.210, 0.055),
        "Eject": (0.020, 0.055, 0.052),
        "MagazineSocket": (-0.028, 0.055, 0.032),
    },
    "ic63_kiln_bell_k4": {
        "SupportSocket": (0, 0.300, -0.037),
        "ADSAnchor": (0, -0.040, 0.135),
        "Muzzle": (0, 0.510, 0.062),
        "Eject": (0.053, 0.130, 0.062),
        "MagazineSocket": (0, 0.130, -0.044),
    },
    "ic64_snowglass_s3": {
        "SupportSocket": (0, 0.420, 0.032),
        "ADSAnchor": (0, 0.149, 0.112),
        "Muzzle": (0, 0.930, 0.056),
        "Eject": (0.026, 0.090, 0.052),
        "MagazineSocket": (-0.012, 0.090, 0.032),
    },
    "ic65_ferryman_f2": {
        "SupportSocket": (0, 0.190, 0),
        "ADSAnchor": (0, -0.042, 0.096),
        "Muzzle": (0, 0.386, 0.052),
        "Eject": (0, 0.085, 0.052),
        "MagazineSocket": (0, 0.230, 0.052),
    },
}


def parse_args() -> Tuple[bool, bool]:
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    skip_renders = "--skip-renders" in args
    skip_videos = "--skip-videos" in args or skip_renders
    return skip_renders, skip_videos


def build_ic61(pal):
    """IC61 · Tram Clerk T6 — 29 × 6 × 17 cm, ~18k–24k tris, side-stripper 6-round service pistol."""
    mats = [pal["steel"], pal["steel_dark"], pal["enamel"], pal["ochre"], pal["brass"], pal["rubber"], pal["ceramic_blue"]]
    bm = bmesh.new()
    # Octagonal upper barrel/shroud with stepped ribs and muzzle collar
    rlb.add_cyl(bm, 0.021, 0.24, (0.0, 0.09, 0.055), segs=16, bevel_w=0.0022, mat_idx=0)
    rlb.add_cyl(bm, 0.0235, 0.022, (0.0, 0.196, 0.055), segs=24, bevel_w=0.0016, mat_idx=1)
    rlb.add_cyl(bm, 0.012, 0.016, (0.0, 0.207, 0.055), segs=20, bevel_w=0.001, mat_idx=1)
    # Lower frame & dust cover rail with cross-slots
    rlb.add_box(bm, (0.040, 0.135, 0.046), (0.0, 0.015, 0.052), bevel_w=0.0028, bevel_segs=5, mat_idx=1)
    rlb.add_box(bm, (0.036, 0.100, 0.020), (0.0, 0.115, 0.032), bevel_w=0.0022, bevel_segs=4, mat_idx=1)
    for i in range(6):
        ry = 0.080 + i * 0.015
        rlb.add_box(bm, (0.030, 0.008, 0.006), (0.0, ry, 0.021), bevel_w=0.0008, bevel_segs=3, mat_idx=0)
    # Top sight rib notches
    for i in range(8):
        ny = -0.015 + i * 0.024
        rlb.add_box(bm, (0.018, 0.012, 0.005), (0.0, ny, 0.075), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    # Centered brass rear notch sight with protective ears + ochre front post on dovetail
    rlb.add_box(bm, (0.026, 0.018, 0.014), (0.0, -0.042, 0.078), bevel_w=0.0014, bevel_segs=4, mat_idx=4)
    for sx in (-0.010, 0.010):
        rlb.add_box(bm, (0.005, 0.016, 0.012), (sx, -0.042, 0.086), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.018, 0.018, 0.008), (0.0, 0.194, 0.074), bevel_w=0.001, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.008, 0.014, 0.014), (0.0, 0.198, 0.080), bevel_w=0.001, bevel_segs=4, mat_idx=3)
    # Cooling fins along barrel flanks
    for sx in (-0.021, 0.021):
        for i in range(5):
            fy = 0.088 + i * 0.020
            rlb.add_box(bm, (0.004, 0.012, 0.016), (sx, fy, 0.056), bevel_w=0.0007, bevel_segs=3, mat_idx=1)
    # Swept brown-rubber handle with finger grooves & backstrap ribs
    rlb.add_box(bm, (0.036, 0.050, 0.125), (0.0, -0.020, -0.024), rot_deg=(16, 0, 0), bevel_w=0.0045, bevel_segs=5, mat_idx=5)
    for g in range(5):
        rlb.add_box(bm, (0.039, 0.010, 0.007), (0.0, 0.003 - g * 0.005, 0.002 - g * 0.019), bevel_w=0.0012, bevel_segs=3, mat_idx=1)
        rlb.add_box(bm, (0.035, 0.009, 0.007), (0.0, -0.044 - g * 0.005, 0.004 - g * 0.019), bevel_w=0.001, bevel_segs=3, mat_idx=5)
    # Grip heel cap + lanyard loop
    rlb.add_box(bm, (0.038, 0.052, 0.012), (0.0, -0.037, -0.082), rot_deg=(16, 0, 0), bevel_w=0.0018, bevel_segs=4, mat_idx=1)
    rlb.add_cyl(bm, 0.007, 0.020, (0.0, -0.056, -0.090), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0008, mat_idx=4)
    # Trigger guard with undercut bevel + curved brass trigger + controls
    rlb.add_box(bm, (0.015, 0.058, 0.009), (0.0, 0.038, 0.002), bevel_w=0.0014, bevel_segs=4, mat_idx=1)
    rlb.add_box(bm, (0.013, 0.009, 0.032), (0.0, 0.064, 0.018), bevel_w=0.0012, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.006, 0.008, 0.024), (0.0, 0.036, 0.018), rot_deg=(-18, 0, 0), bevel_w=0.0009, bevel_segs=3, mat_idx=4)
    # Safety lever, takedown pin, slide stop
    rlb.add_box(bm, (0.008, 0.020, 0.010), (-0.023, -0.034, 0.044), bevel_w=0.001, bevel_segs=3, mat_idx=4)
    rlb.add_cyl(bm, 0.005, 0.046, (0.0, 0.068, 0.040), rot_deg=(0, 90, 0), segs=16, bevel_w=0.0007, mat_idx=0)
    # Six ivory/enamel counter windows inside dark steel bezels; last marked ochre punch
    for i in range(6):
        wy = -0.024 + i * 0.024
        rlb.add_box(bm, (0.004, 0.018, 0.015), (-0.021, wy, 0.052), bevel_w=0.0007, bevel_segs=3, mat_idx=1)
        rlb.add_box(bm, (0.005, 0.014, 0.011), (-0.0225, wy, 0.052), bevel_w=0.0006, bevel_segs=3, mat_idx=3 if i == 5 else 2)
    # Slotted brass screws on both flanks
    for sy in (-0.032, 0.016, 0.062):
        rlb.add_slotted_screw(bm, (-0.021, sy, 0.035), "X", 4)
        rlb.add_slotted_screw(bm, (0.021, sy, 0.035), "X", 4)
    # Ejection port bezel on right side
    rlb.add_box(bm, (0.006, 0.048, 0.022), (0.020, 0.055, 0.052), bevel_w=0.0009, bevel_segs=3, mat_idx=1)

    # Moving slide / charging cover with cocking serrations
    cbm = bmesh.new()
    rlb.add_box(cbm, (0.042, 0.088, 0.022), (0.0, 0.004, 0.066), bevel_w=0.0022, bevel_segs=4, mat_idx=0)
    for i in range(6):
        sy = -0.032 + i * 0.009
        for sx in (-0.0215, 0.0215):
            rlb.add_box(cbm, (0.003, 0.004, 0.018), (sx, sy, 0.066), bevel_w=0.0005, bevel_segs=2, mat_idx=1)

    # Moving side-stripper clip feed with 6 brass rims & roller pin
    fbm = bmesh.new()
    rlb.add_box(fbm, (0.016, 0.098, 0.038), (-0.028, 0.055, 0.032), bevel_w=0.002, bevel_segs=4, mat_idx=2)
    rlb.add_box(fbm, (0.018, 0.088, 0.006), (-0.028, 0.055, 0.014), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    for i in range(6):
        ry = 0.018 + i * 0.0148
        rlb.add_cyl(fbm, 0.0055, 0.016, (-0.028, ry, 0.032), rot_deg=(0, 90, 0), segs=16, bevel_w=0.0006, mat_idx=4)
    rlb.add_cyl(fbm, 0.011, 0.019, (-0.028, 0.006, 0.032), rot_deg=(0, 90, 0), segs=24, bevel_w=0.0012, mat_idx=0)

    # Ceramic blue transit badge accessory on left grip flank
    abm = bmesh.new()
    rlb.add_box(abm, (0.006, 0.030, 0.044), (-0.019, -0.020, -0.028), rot_deg=(16, 0, 0), bevel_w=0.0012, bevel_segs=4, mat_idx=6)
    rlb.add_box(abm, (0.003, 0.022, 0.006), (-0.022, -0.020, -0.028), rot_deg=(16, 0, 0), bevel_w=0.0005, bevel_segs=2, mat_idx=4)

    return bm, fbm, cbm, abm, mats, (0.29, 0.06, 0.17), "IC61 · TRAM CLERK T6"


def build_ic63(pal):
    """IC63 · Kiln Bell K4 — 82 × 12 × 27 cm, ~19k–25k tris, squat thermal-shroud scattergun."""
    mats = [pal["ochre"], pal["enamel"], pal["steel"], pal["steel_dark"], pal["rubber"], pal["ceramic_black"], pal["brass"]]
    bm = bmesh.new()
    # Squat oval hood with broad flat underside & stepped thermal ribs
    rlb.add_box(bm, (0.106, 0.36, 0.115), (0.0, 0.14, 0.062), bevel_w=0.014, bevel_segs=6, mat_idx=0)
    rlb.add_box(bm, (0.114, 0.42, 0.044), (0.0, 0.18, 0.006), bevel_w=0.0045, bevel_segs=5, mat_idx=3)
    # Recessed side cooling louvers
    for sx in (-0.054, 0.054):
        for i in range(6):
            ly = 0.00 + i * 0.048
            rlb.add_box(bm, (0.008, 0.028, 0.022), (sx, ly, 0.042), bevel_w=0.0012, bevel_segs=3, mat_idx=3)
    # Four deep flutes with cream ceramic heat tile + bezel + corner screws
    for i in range(4):
        fy = 0.01 + i * 0.078
        rlb.add_box(bm, (0.098, 0.054, 0.016), (0.0, fy, 0.118), bevel_w=0.0022, bevel_segs=4, mat_idx=3)
        rlb.add_box(bm, (0.090, 0.044, 0.020), (0.0, fy, 0.123), bevel_w=0.0028, bevel_segs=4, mat_idx=1)
        rlb.add_slotted_screw(bm, (-0.044, fy - 0.016, 0.124), "X", 6)
        rlb.add_slotted_screw(bm, (0.044, fy + 0.016, 0.124), "X", 6)
    # Heavy bore + fluted muzzle collar + ported vents
    rlb.add_cyl(bm, 0.028, 0.24, (0.0, 0.39, 0.062), segs=36, bevel_w=0.0022, mat_idx=2)
    rlb.add_cyl(bm, 0.032, 0.038, (0.0, 0.492, 0.062), segs=32, bevel_w=0.002, mat_idx=3)
    for py in (0.482, 0.498):
        rlb.add_box(bm, (0.068, 0.008, 0.012), (0.0, py, 0.062), bevel_w=0.001, bevel_segs=3, mat_idx=2)
    # Broad ribbed palm shelf + underside rail lugs
    rlb.add_box(bm, (0.100, 0.150, 0.030), (0.0, 0.30, -0.022), bevel_w=0.0042, bevel_segs=5, mat_idx=2)
    for i in range(6):
        ry = 0.242 + i * 0.022
        rlb.add_box(bm, (0.094, 0.010, 0.008), (0.0, ry, -0.039), bevel_w=0.0012, bevel_segs=3, mat_idx=4)
    # Hooked rubber shoulder stock with twin steel tie struts & ribbed buttpad
    rlb.add_box(bm, (0.062, 0.27, 0.096), (0.0, -0.16, 0.026), rot_deg=(12, 0, 0), bevel_w=0.008, bevel_segs=5, mat_idx=4)
    rlb.add_box(bm, (0.070, 0.046, 0.150), (0.0, -0.29, -0.008), bevel_w=0.006, bevel_segs=5, mat_idx=4)
    for r in range(6):
        rlb.add_box(bm, (0.066, 0.008, 0.010), (0.0, -0.314, -0.056 + r * 0.020), bevel_w=0.0012, bevel_segs=2, mat_idx=3)
    # Sling swivel + mounting bracket
    rlb.add_cyl(bm, 0.011, 0.036, (-0.034, -0.240, 0.018), rot_deg=(0, 90, 0), segs=20, bevel_w=0.001, mat_idx=6)
    # Pistol grip + finger ribs + trigger guard + curved brass trigger
    rlb.add_box(bm, (0.042, 0.056, 0.120), (0.0, -0.01, -0.046), rot_deg=(15, 0, 0), bevel_w=0.0045, bevel_segs=5, mat_idx=4)
    for g in range(4):
        rlb.add_box(bm, (0.045, 0.012, 0.008), (0.0, 0.014 - g * 0.005, -0.020 - g * 0.022), bevel_w=0.0012, bevel_segs=3, mat_idx=3)
    rlb.add_box(bm, (0.018, 0.068, 0.010), (0.0, 0.032, -0.026), bevel_w=0.0014, bevel_segs=3, mat_idx=3)
    rlb.add_box(bm, (0.010, 0.010, 0.028), (0.0, 0.026, -0.008), rot_deg=(-18, 0, 0), bevel_w=0.001, bevel_segs=3, mat_idx=6)
    # Front iron post & rear notch sight wings
    rlb.add_box(bm, (0.036, 0.026, 0.018), (0.0, -0.040, 0.126), bevel_w=0.0016, bevel_segs=4, mat_idx=3)
    rlb.add_box(bm, (0.012, 0.020, 0.024), (0.0, 0.455, 0.100), bevel_w=0.0012, bevel_segs=3, mat_idx=0)
    # Slotted brass receiver screws
    for sy in (-0.012, 0.095, 0.210, 0.290):
        rlb.add_slotted_screw(bm, (-0.056, sy, 0.006), "X", 6)
        rlb.add_slotted_screw(bm, (0.056, sy, 0.006), "X", 6)

    # Moving charging handle / ejection cover on right side
    cbm = bmesh.new()
    rlb.add_box(cbm, (0.014, 0.090, 0.028), (0.054, 0.130, 0.062), bevel_w=0.002, bevel_segs=4, mat_idx=2)
    rlb.add_cyl(cbm, 0.011, 0.024, (0.066, 0.096, 0.062), rot_deg=(0, 90, 0), segs=20, bevel_w=0.0012, mat_idx=4)

    # Moving 4-shell box magazine with witness ribs & floorplate bezel
    fbm = bmesh.new()
    rlb.add_box(fbm, (0.084, 0.145, 0.074), (0.0, 0.13, -0.044), bevel_w=0.004, bevel_segs=5, mat_idx=2)
    for r in range(3):
        rlb.add_box(fbm, (0.088, 0.136, 0.007), (0.0, 0.13, -0.068 + r * 0.020), bevel_w=0.001, bevel_segs=3, mat_idx=3)
    rlb.add_box(fbm, (0.026, 0.075, 0.016), (0.0, 0.13, -0.086), bevel_w=0.0022, bevel_segs=4, mat_idx=1)

    # Recoil reader on camera side (accessory bone)
    abm = bmesh.new()
    rlb.add_box(abm, (0.008, 0.055, 0.032), (-0.058, 0.095, 0.062), bevel_w=0.0016, bevel_segs=4, mat_idx=5)
    rlb.add_box(abm, (0.0024, 0.050, 0.027), (-0.0625, 0.095, 0.062), bevel_w=0.0007, bevel_segs=3, mat_idx=1)
    for k in (-0.006, 0.0, 0.006):
        rlb.add_box(abm, (0.0016, 0.024, 0.0025), (-0.064, 0.095, 0.062 + k), bevel_w=0.0004, bevel_segs=2, mat_idx=6)
    rlb.add_cyl(abm, 0.006, 0.008, (-0.060, 0.120, 0.062), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0006, mat_idx=6)

    return bm, fbm, cbm, abm, mats, (0.82, 0.12, 0.27), "IC63 · KILN BELL K4"


def build_ic64(pal):
    """IC64 · Snowglass S3 — 112 × 7 × 23 cm, ~19k–25k tris, long precision bolt/stripper rifle."""
    mats = [pal["steel"], pal["steel_dark"], pal["cloth_tan"], pal["enamel"], pal["brass"], pal["rubber"], pal["ceramic_black"]]
    bm = bmesh.new()
    # Narrow tapered receiver shroud & long precision barrel with flutes and muzzle brake
    rlb.add_box(bm, (0.052, 0.44, 0.072), (0.0, 0.16, 0.052), bevel_w=0.0032, bevel_segs=5, mat_idx=0)
    rlb.add_box(bm, (0.036, 0.36, 0.048), (0.0, 0.54, 0.056), bevel_w=0.0028, bevel_segs=5, mat_idx=0)
    rlb.add_cyl(bm, 0.011, 0.26, (0.0, 0.80, 0.056), segs=36, bevel_w=0.0016, mat_idx=1)
    # Barrel collar & ported precision brake
    rlb.add_cyl(bm, 0.016, 0.044, (0.0, 0.908, 0.056), segs=28, bevel_w=0.0016, mat_idx=0)
    for py in (0.896, 0.910, 0.922):
        rlb.add_box(bm, (0.035, 0.006, 0.010), (0.0, py, 0.056), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    # Top Picatinny rail notches spanning receiver and fore-end
    for i in range(16):
        ry = -0.02 + i * 0.042
        rlb.add_box(bm, (0.024, 0.016, 0.006), (0.0, ry, 0.089 if ry < 0.36 else 0.082), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    # Side cooling slots along tapered shroud
    for sx in (-0.019, 0.019):
        for i in range(5):
            sy = 0.40 + i * 0.062
            rlb.add_box(bm, (0.005, 0.036, 0.014), (sx, sy, 0.056), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    # High comb stock wrapped in two stitched felt bands + ribbed buttpad
    rlb.add_box(bm, (0.044, 0.24, 0.096), (0.0, -0.15, 0.032), bevel_w=0.0045, bevel_segs=5, mat_idx=0)
    for by in (-0.10, -0.19):
        rlb.add_box(bm, (0.051, 0.058, 0.048), (0.0, by, 0.068), bevel_w=0.0036, bevel_segs=4, mat_idx=2)
        rlb.add_box(bm, (0.053, 0.012, 0.050), (0.0, by, 0.068), bevel_w=0.0012, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.046, 0.026, 0.118), (0.0, -0.275, 0.028), bevel_w=0.004, bevel_segs=5, mat_idx=5)
    for r in range(5):
        rlb.add_box(bm, (0.044, 0.007, 0.010), (0.0, -0.289, -0.012 + r * 0.020), bevel_w=0.001, bevel_segs=2, mat_idx=1)
    # Sling swivel studs
    rlb.add_cyl(bm, 0.007, 0.024, (0.0, -0.26, -0.022), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0008, mat_idx=4)
    rlb.add_cyl(bm, 0.007, 0.024, (0.0, 0.56, 0.026), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0008, mat_idx=4)
    # Bridge sight housing with rectangular aperture + brass adjustment drums
    rlb.add_box(bm, (0.010, 0.062, 0.046), (-0.024, 0.18, 0.112), bevel_w=0.0016, bevel_segs=4, mat_idx=1)
    rlb.add_box(bm, (0.010, 0.062, 0.046), (0.024, 0.18, 0.112), bevel_w=0.0016, bevel_segs=4, mat_idx=1)
    rlb.add_box(bm, (0.058, 0.062, 0.010), (0.0, 0.18, 0.132), bevel_w=0.0016, bevel_segs=4, mat_idx=1)
    rlb.add_cyl(bm, 0.011, 0.014, (0.0, 0.18, 0.143), rot_deg=(0, 0, 0), segs=22, bevel_w=0.001, mat_idx=4)
    rlb.add_cyl(bm, 0.011, 0.014, (0.034, 0.18, 0.112), rot_deg=(0, 90, 0), segs=22, bevel_w=0.001, mat_idx=4)
    # Split brass range plate + three frost-white raised steps + screws
    for s in range(3):
        rlb.add_box(bm, (0.006, 0.028, 0.014 + s * 0.006), (-0.029, 0.02 + s * 0.034, 0.056), bevel_w=0.0008, bevel_segs=3, mat_idx=3 if s > 0 else 4)
    for sy in (-0.025, 0.052, 0.148, 0.245, 0.340):
        rlb.add_slotted_screw(bm, (-0.027, sy, 0.032), "X", 4)
        rlb.add_slotted_screw(bm, (0.027, sy, 0.032), "X", 4)
    # Ergonomic pistol grip with finger ribs + trigger guard + curved brass trigger
    rlb.add_box(bm, (0.034, 0.048, 0.118), (0.0, -0.01, -0.036), rot_deg=(15, 0, 0), bevel_w=0.0044, bevel_segs=5, mat_idx=5)
    for g in range(4):
        rlb.add_box(bm, (0.036, 0.010, 0.007), (0.0, 0.010 - g * 0.005, -0.012 - g * 0.020), bevel_w=0.001, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.014, 0.060, 0.008), (0.0, 0.036, -0.016), bevel_w=0.0012, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.007, 0.008, 0.024), (0.0, 0.028, -0.002), rot_deg=(-18, 0, 0), bevel_w=0.0008, bevel_segs=3, mat_idx=4)

    # Moving bolt handle / breech carrier on right side
    cbm = bmesh.new()
    rlb.add_cyl(cbm, 0.010, 0.095, (0.022, 0.062, 0.058), segs=20, bevel_w=0.0012, mat_idx=1)
    rlb.add_box(cbm, (0.026, 0.010, 0.010), (0.038, 0.028, 0.056), rot_deg=(0, 18, 0), bevel_w=0.0012, bevel_segs=3, mat_idx=0)
    rlb.add_cyl(cbm, 0.011, 0.016, (0.052, 0.028, 0.050), rot_deg=(0, 90, 0), segs=20, bevel_w=0.0016, mat_idx=4)

    # Moving side stripper box magazine
    fbm = bmesh.new()
    rlb.add_box(fbm, (0.026, 0.135, 0.028), (-0.012, 0.09, 0.032), bevel_w=0.002, bevel_segs=4, mat_idx=4)
    for i in range(3):
        rlb.add_cyl(fbm, 0.007, 0.030, (-0.012, 0.045 + i * 0.045, 0.032), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0008, mat_idx=1)

    # Hush ceramic reader on left flank (accessory bone)
    abm = bmesh.new()
    rlb.add_box(abm, (0.008, 0.055, 0.032), (-0.031, 0.13, 0.052), bevel_w=0.0016, bevel_segs=4, mat_idx=6)
    rlb.add_box(abm, (0.0024, 0.050, 0.027), (-0.0355, 0.13, 0.052), bevel_w=0.0007, bevel_segs=3, mat_idx=3)
    for k in (-0.006, 0.0, 0.006):
        rlb.add_box(abm, (0.0016, 0.024, 0.0025), (-0.037, 0.13, 0.052 + k), bevel_w=0.0004, bevel_segs=2, mat_idx=4)
    rlb.add_cyl(abm, 0.006, 0.008, (-0.033, 0.155, 0.052), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0006, mat_idx=4)

    return bm, fbm, cbm, abm, mats, (1.12, 0.07, 0.23), "IC64 · SNOWGLASS S3"


def build_ic65(pal):
    """IC65 · Ferryman F2 — 48 × 10 × 19 cm, ~18k–24k tris, break-action twin flare launcher."""
    mats = [pal["ochre"], pal["steel"], pal["steel_dark"], pal["enamel"], pal["rubber"], pal["ceramic_blue"]]
    bm = bmesh.new()
    # Heavy slate cast yoke with chamfered side reinforcement ribs & gussets
    rlb.add_box(bm, (0.100, 0.185, 0.092), (0.0, 0.05, 0.048), bevel_w=0.0065, bevel_segs=6, mat_idx=2)
    rlb.add_box(bm, (0.094, 0.24, 0.012), (0.0, 0.14, 0.004), bevel_w=0.0018, bevel_segs=4, mat_idx=3)
    for sx in (-0.052, 0.052):
        rlb.add_box(bm, (0.008, 0.140, 0.026), (sx, 0.05, 0.068), bevel_w=0.0014, bevel_segs=4, mat_idx=1)
        rlb.add_box(bm, (0.008, 0.120, 0.020), (sx, 0.05, 0.026), bevel_w=0.0014, bevel_segs=4, mat_idx=1)
        for sy in (-0.01, 0.03, 0.07, 0.11):
            rlb.add_slotted_screw(bm, (sx * 1.04, sy, 0.048), "X", 1)
            rlb.add_box(bm, (0.005, 0.014, 0.016), (sx * 1.02, sy, 0.068), bevel_w=0.0008, bevel_segs=3, mat_idx=2)
    # Hinge knuckle & pivot pin connecting yoke to carrier
    rlb.add_cyl(bm, 0.015, 0.108, (0.0, 0.142, 0.014), rot_deg=(0, 90, 0), segs=28, bevel_w=0.0016, mat_idx=1)
    rlb.add_cyl(bm, 0.008, 0.116, (0.0, 0.142, 0.014), rot_deg=(0, 90, 0), segs=20, bevel_w=0.001, mat_idx=0)
    # Salt-line retention rivets along underside trim bead
    for i in range(6):
        ry = 0.045 + i * 0.038
        for sx in (-0.038, 0.038):
            rlb.add_cyl(bm, 0.004, 0.006, (sx, ry, 0.001), rot_deg=(0, 0, 0), segs=12, bevel_w=0.0006, mat_idx=1)
    # Top sight rail notches + rear sight ramp + protective wings + luminous bead
    for i in range(6):
        ry = -0.010 + i * 0.024
        rlb.add_box(bm, (0.036, 0.012, 0.006), (0.0, ry, 0.094), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    rlb.add_box(bm, (0.044, 0.026, 0.016), (0.0, -0.042, 0.096), bevel_w=0.0016, bevel_segs=4, mat_idx=1)
    for sx in (-0.018, 0.018):
        rlb.add_box(bm, (0.006, 0.022, 0.016), (sx, -0.042, 0.104), bevel_w=0.001, bevel_segs=3, mat_idx=2)
    rlb.add_box(bm, (0.010, 0.014, 0.014), (0.0, 0.132, 0.099), bevel_w=0.0012, bevel_segs=3, mat_idx=0)
    # Ergonomic rubber grip with front finger ribs + backstrap ribs + heel cap
    rlb.add_box(bm, (0.038, 0.054, 0.120), (0.0, -0.02, -0.032), rot_deg=(16, 0, 0), bevel_w=0.0048, bevel_segs=5, mat_idx=4)
    for g in range(5):
        rlb.add_box(bm, (0.041, 0.010, 0.008), (0.0, 0.004 - g * 0.005, -0.008 - g * 0.019), bevel_w=0.0012, bevel_segs=3, mat_idx=2)
        rlb.add_box(bm, (0.036, 0.009, 0.007), (0.0, -0.045 - g * 0.005, -0.006 - g * 0.019), bevel_w=0.001, bevel_segs=3, mat_idx=4)
    rlb.add_box(bm, (0.040, 0.056, 0.012), (0.0, -0.038, -0.088), rot_deg=(16, 0, 0), bevel_w=0.0018, bevel_segs=4, mat_idx=2)
    # Twin curved triggers inside wide guard
    rlb.add_box(bm, (0.032, 0.072, 0.010), (0.0, 0.038, -0.014), bevel_w=0.0014, bevel_segs=4, mat_idx=2)
    rlb.add_box(bm, (0.028, 0.010, 0.030), (0.0, 0.070, 0.002), bevel_w=0.0012, bevel_segs=3, mat_idx=2)
    for tx in (-0.008, 0.008):
        rlb.add_box(bm, (0.006, 0.008, 0.026), (tx, 0.032, 0.002), rot_deg=(-18, 0, 0), bevel_w=0.0009, bevel_segs=3, mat_idx=0)
    # Knotted ceramic-blue keeper loop & twin cord ferrules
    rlb.add_cyl(bm, 0.013, 0.058, (-0.038, -0.03, -0.035), rot_deg=(0, 30, 0), segs=24, bevel_w=0.0014, mat_idx=5)
    rlb.add_cyl(bm, 0.015, 0.014, (-0.048, -0.03, -0.052), rot_deg=(0, 30, 0), segs=20, bevel_w=0.001, mat_idx=3)
    rlb.add_cyl(bm, 0.015, 0.012, (-0.028, -0.03, -0.018), rot_deg=(0, 30, 0), segs=20, bevel_w=0.001, mat_idx=3)

    # Moving break-action top locking lever / hood with thumb serrations
    cbm = bmesh.new()
    rlb.add_box(cbm, (0.022, 0.068, 0.014), (0.0, -0.010, 0.098), bevel_w=0.0018, bevel_segs=4, mat_idx=1)
    rlb.add_cyl(cbm, 0.010, 0.022, (0.0, 0.026, 0.098), rot_deg=(0, 0, 0), segs=20, bevel_w=0.0012, mat_idx=2)
    for i in range(4):
        rlb.add_box(cbm, (0.024, 0.005, 0.006), (0.0, -0.032 + i * 0.010, 0.105), bevel_w=0.0006, bevel_segs=2, mat_idx=2)

    # Double-lobed yellow/ochre flare tubes inside hinged carrier with steel collars & primer rims
    fbm = bmesh.new()
    rlb.add_box(fbm, (0.106, 0.046, 0.066), (0.0, 0.145, 0.052), bevel_w=0.0032, bevel_segs=5, mat_idx=2)
    rlb.add_box(fbm, (0.102, 0.018, 0.060), (0.0, 0.305, 0.052), bevel_w=0.0024, bevel_segs=4, mat_idx=1)
    rlb.add_box(fbm, (0.102, 0.018, 0.060), (0.0, 0.230, 0.052), bevel_w=0.0024, bevel_segs=4, mat_idx=1)
    for lx in (-0.027, 0.027):
        rlb.add_cyl(fbm, 0.025, 0.29, (lx, 0.23, 0.052), segs=36, bevel_w=0.0022, mat_idx=0)
        rlb.add_cyl(fbm, 0.027, 0.018, (lx, 0.100, 0.052), segs=28, bevel_w=0.0016, mat_idx=1)
        rlb.add_cyl(fbm, 0.0265, 0.014, (lx, 0.175, 0.052), segs=28, bevel_w=0.0014, mat_idx=3)
        rlb.add_cyl(fbm, 0.0265, 0.014, (lx, 0.285, 0.052), segs=28, bevel_w=0.0014, mat_idx=3)
        rlb.add_cyl(fbm, 0.019, 0.026, (lx, 0.375, 0.052), segs=28, bevel_w=0.0018, mat_idx=1)
        # Breech extractor rim + flanking structural ribs
        rlb.add_box(fbm, (0.008, 0.180, 0.010), (lx * 1.9, 0.230, 0.052), bevel_w=0.0012, bevel_segs=3, mat_idx=2)
        rlb.add_box(fbm, (0.008, 0.140, 0.008), (lx * 1.9, 0.230, 0.032), bevel_w=0.001, bevel_segs=3, mat_idx=1)

    # Salt-gauge / brass lanyard accessory mounted left of yoke
    abm = bmesh.new()
    rlb.add_box(abm, (0.008, 0.044, 0.028), (-0.056, 0.068, 0.048), bevel_w=0.0014, bevel_segs=4, mat_idx=3)
    rlb.add_box(abm, (0.004, 0.032, 0.014), (-0.060, 0.068, 0.048), bevel_w=0.0006, bevel_segs=2, mat_idx=5)
    rlb.add_cyl(abm, 0.006, 0.010, (-0.058, 0.088, 0.048), rot_deg=(0, 90, 0), segs=18, bevel_w=0.0006, mat_idx=1)
    rlb.add_slotted_screw(abm, (-0.060, 0.050, 0.048), "X", 1)
    rlb.add_slotted_screw(abm, (-0.060, 0.084, 0.048), "X", 1)

    return bm, fbm, cbm, abm, mats, (0.48, 0.10, 0.19), "IC65 · FERRYMAN F2"


def build_reader(pal):
    """Shared Resonance Ceramic Reader — 55 × 32 × 8 mm (clean outward normals, seated brass pin, no floating shard)."""
    mats = [pal["steel_dark"], pal["enamel"], pal["brass"], pal["copper"]]
    bm = bmesh.new()
    # Main chamfered ceramic body housing (satin dark slate with crisp edge bevels)
    rlb.add_box(bm, (0.0085, 0.055, 0.032), (0.0, 0.0, 0.0), bevel_w=0.0018, bevel_segs=4, mat_idx=0)
    # Recessed cream/enamel insulator face plate (proud on -X front face)
    rlb.add_box(bm, (0.0024, 0.049, 0.026), (-0.0040, 0.0, 0.0), bevel_w=0.0008, bevel_segs=3, mat_idx=1)
    # 3 crisp brass resonance read bars seated cleanly on the front enamel plate
    for k in (-0.006, 0.0, 0.006):
        rlb.add_box(bm, (0.0016, 0.026, 0.0028), (-0.0052, -0.004, k), bevel_w=0.0004, bevel_segs=2, mat_idx=2)
    # Copper edge contact tab flush along upper corner
    rlb.add_box(bm, (0.0032, 0.018, 0.0044), (-0.0032, 0.016, 0.0135), bevel_w=0.0005, bevel_segs=2, mat_idx=3)
    # Seated brass alignment screw/stud embedded cleanly into back face (NO floating shard!)
    rlb.add_cyl(bm, 0.0034, 0.0032, (0.0042, 0.0, 0.0), rot_deg=(0, 90, 0), segs=18, mat_idx=2)
    rlb.add_box(bm, (0.0012, 0.0052, 0.0012), (0.0058, 0.0, 0.0), bevel_w=0.0002, bevel_segs=1, mat_idx=0)
    # Ensure strictly outward normals across all beveled faces
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    fbm = bmesh.new()
    # Keep feed/lock pin seated directly flush inside the ceramic housing socket
    rlb.add_cyl(fbm, 0.0026, 0.0030, (0.0015, 0.021, 0.0), rot_deg=(0, 90, 0), segs=16, mat_idx=2)
    bmesh.ops.recalc_face_normals(fbm, faces=fbm.faces)
    return bm, fbm, None, None, mats, (0.055, 0.010, 0.032), "RESONANCE CERAMIC READER"


def weapon_clips(asset_id: str) -> dict:
    """Return all 13 benchmark clips tuned to each weapon's mechanical action."""
    if asset_id == "ic65_ferryman_f2":
        # Break-action twin flare carrier hinges forward during reloads.
        reload_partial = {
            "feed_prop": ((0.0, 0.025, -0.055), (-0.65, 0.0, 0.0)),
            "moving_cover": ((0.0, 0.0, 0.0), (0.0, 0.0, -0.35)),
            "root": ((0.018, 0.0, -0.012), (0.10, -0.14, 0.08)),
        }
        reload_empty = {
            "feed_prop": ((0.0, 0.035, -0.085), (-0.88, 0.0, 0.0)),
            "moving_cover": ((0.0, 0.0, 0.0), (0.0, 0.0, -0.45)),
            "root": ((0.022, 0.0, -0.016), (0.12, -0.18, 0.12)),
        }
    elif asset_id == "ic61_tram_clerk_t6":
        # Side stripper clip drops laterally and slide locks back.
        reload_partial = {
            "feed_prop": ((-0.065, 0.0, -0.020), (0.0, 0.0, 0.12)),
            "root": ((0.012, 0.0, -0.008), (0.06, -0.16, 0.18)),
        }
        reload_empty = {
            "feed_prop": ((-0.095, 0.0, -0.032), (0.0, 0.0, 0.18)),
            "moving_cover": ((0.0, -0.032, 0.0), (0.0, 0.0, 0.0)),
            "root": ((0.016, 0.0, -0.012), (0.09, -0.20, 0.22)),
        }
    elif asset_id == "ic64_snowglass_s3":
        # Side stripper clip + bolt handle cycle.
        reload_partial = {
            "feed_prop": ((-0.048, 0.0, -0.080), (0.0, 0.0, 0.10)),
            "moving_cover": ((0.0, -0.035, 0.0), (0.0, 0.35, 0.0)),
            "root": ((0.016, 0.0, -0.010), (0.08, -0.15, 0.14)),
        }
        reload_empty = {
            "feed_prop": ((-0.065, 0.0, -0.115), (0.0, 0.0, 0.14)),
            "moving_cover": ((0.0, -0.055, 0.0), (0.0, 0.52, 0.0)),
            "root": ((0.020, 0.0, -0.015), (0.10, -0.18, 0.16)),
        }
    else:
        # Kiln Bell drop-box magazine & side charging handle.
        reload_partial = {
            "feed_prop": ((0.0, 0.0, -0.105), (0.0, 0.0, 0.0)),
            "root": ((0.015, 0.0, -0.010), (0.08, -0.18, 0.12)),
        }
        reload_empty = {
            "feed_prop": ((0.0, 0.0, -0.135), (0.0, 0.0, 0.0)),
            "moving_cover": ((0.0, -0.048, 0.0), (0.0, 0.0, 0.0)),
            "root": ((0.020, 0.0, -0.015), (0.10, -0.20, 0.12)),
        }

    return {
        "draw": (1, 18, {"root": ((0.0, 0.0, -0.09), (0.38, 0.0, 0.0))}),
        "idle": (1, 60, {"root": ((0.0, 0.0, 0.004), (0.0, 0.0, 0.0))}),
        "aim_in": (1, 12, {"root": ((-0.05, 0.04, 0.03), (0.0, 0.0, 0.0))}),
        "aim_out": (1, 12, {"root": ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0))}),
        "fire": (1, 12, {"root": ((0.0, -0.024, 0.008), (0.08, 0.0, 0.0)), "moving_cover": ((0.0, -0.032, 0.0), (0.0, 0.0, 0.0))}),
        "last_round": (1, 14, {"moving_cover": ((0.0, -0.042, 0.0), (0.0, 0.0, 0.0))}),
        "empty_press": (1, 8, {"root": ((0.0, -0.006, 0.0), (0.02, 0.0, 0.0))}),
        "reload_partial": (1, 60, reload_partial),
        "reload_empty": (1, 84, reload_empty),
        "interrupt": (1, 10, {"root": ((0.0, 0.0, -0.05), (0.20, 0.0, 0.0))}),
        "sprint": (1, 24, {"root": ((0.05, -0.02, -0.04), (-0.28, 0.25, -0.32))}),
        "lower": (1, 16, {"root": ((0.0, 0.0, -0.13), (-0.52, 0.0, 0.0))}),
        "inspect": (1, 72, {"root": ((-0.02, 0.04, 0.03), (0.14, -0.52, 0.28)), "accessory": ((0.0, 0.010, 0.0), (0.0, 0.30, 0.0))}),
    }


def run_asset(asset_id: str, builder_fn, skip_renders: bool = False, skip_videos: bool = False) -> dict:
    scene = rlb.clear_scene()
    rdir = RENDERS_ROOT / asset_id
    rdir.mkdir(parents=True, exist_ok=True)
    col_fp = bpy.data.collections.new("FP")
    col_lod = bpy.data.collections.new("LODs")
    scene.collection.children.link(col_fp)
    scene.collection.children.link(col_lod)

    pal = rlb.make_palette()
    bm, fbm, cbm, abm, mats, target_dims, label = builder_fn(pal)
    body = rlb.finalize_mesh(f"{asset_id}_Body", bm, mats, col_fp)
    feed = rlb.finalize_mesh(f"{asset_id}_Feed", fbm, mats, col_fp)
    hero_objs = [body, feed]
    parts = [(body, "root"), (feed, "feed_prop")]

    bone_specs = [
        ("root", (0, 0, 0), (0, 0.06, 0), None),
        ("feed_prop", (0, 0.04, 0), (0, 0.09, 0), "root"),
    ]
    if cbm is not None:
        cover = rlb.finalize_mesh(f"{asset_id}_Cover", cbm, mats, col_fp)
        hero_objs.append(cover)
        parts.append((cover, "moving_cover"))
        bone_specs.append(("moving_cover", (0, 0.05, 0.06), (0, 0.12, 0.06), "root"))
    if abm is not None:
        acc = rlb.finalize_mesh(f"{asset_id}_Accessory", abm, mats, col_fp)
        hero_objs.append(acc)
        parts.append((acc, "accessory"))
        bone_specs.append(("accessory", (-0.04, 0.08, 0.05), (-0.04, 0.14, 0.05), "root"))

    # Armature & exact world-space bone parenting
    arm_data = bpy.data.armatures.new(f"{asset_id}_Rig")
    arm = bpy.data.objects.new(f"{asset_id}_Armature", arm_data)
    col_fp.objects.link(arm)
    bpy.ops.object.select_all(action="DESELECT")
    arm.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    for bn, h, t, p in bone_specs:
        eb = arm_data.edit_bones.new(bn)
        eb.head = h
        eb.tail = t
        if p:
            eb.parent = arm_data.edit_bones[p]
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.view_layer.update()

    rlb.bind_rigid_parts(arm, parts)
    sockets = []
    if asset_id in SOCKETS:
        sockets = rlb.add_sockets(body, col_fp, {"GripSocket": (0, 0, 0), **SOCKETS[asset_id]})

    arm.animation_data_create()
    actions = {}
    if asset_id in SOCKETS:
        clip_defs = weapon_clips(asset_id)
        pb = arm.pose.bones
        for cname, (f0, f1, moves) in clip_defs.items():
            act = bpy.data.actions.new(f"{asset_id}_{cname}")
            act.use_fake_user = True
            arm.animation_data.action = act
            mid = (f0 + f1) // 2
            for bn, (lo, ro) in moves.items():
                if bn not in pb:
                    continue
                b = pb[bn]
                b.rotation_mode = "XYZ"
                for fr, lv, rv in [(f0, (0, 0, 0), (0, 0, 0)), (mid, lo, ro), (f1, (0, 0, 0), (0, 0, 0))]:
                    b.location = lv
                    b.rotation_euler = rv
                    b.keyframe_insert("location", frame=fr)
                    b.keyframe_insert("rotation_euler", frame=fr)
            actions[cname] = (act, f0, f1)
        arm.animation_data.action = actions["idle"][0]
        scene.timeline_markers.clear()
        for mn, fr in [("release", 18), ("seat", 61), ("ready", 84), ("flash", 3), ("return", 10)]:
            scene.timeline_markers.new(mn, frame=fr)
    else:
        act = bpy.data.actions.new(f"{asset_id}_fire")
        act.use_fake_user = True
        arm.animation_data.action = act
        b = arm.pose.bones["root"]
        b.rotation_mode = "XYZ"
        for fr, lv, rv in [(1, (0, 0, 0), (0, 0, 0)), (6, (0, -0.02, 0.008), (0.06, 0, 0)), (12, (0, 0, 0), (0, 0, 0))]:
            b.location = lv
            b.rotation_euler = rv
            b.keyframe_insert("location", frame=fr)
            b.keyframe_insert("rotation_euler", frame=fr)
        actions["fire"] = (act, 1, 12)
    scene.frame_set(1)

    bpy.context.view_layer.update()
    fp_tris = sum(rlb.tri_count(o) for o in hero_objs)
    pickup = rlb.make_lod(body, f"{asset_id}_Pickup", min(6000, rlb.tri_count(body)), col_lod)
    distant = rlb.make_lod(body, f"{asset_id}_Distant", min(1500, rlb.tri_count(body)), col_lod)
    pickup.hide_render = True
    distant.hide_render = True

    blend_path = MASTERS_DIR / f"{asset_id}.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))
    glb_path = EXPORTS_DIR / f"{asset_id}.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in [arm] + hero_objs + list(body.children):
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_animations=True,
    )

    pts = [o.matrix_world @ Vector(c) for o in hero_objs for c in o.bound_box]
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    center = (mn + mx) * 0.5
    dims = (mx.y - mn.y, mx.x - mn.x, mx.z - mn.z)
    span = max(dims)

    if not skip_renders:
        cam_data = bpy.data.cameras.new("Cam")
        cam_data.lens = 50.0
        cam_data.clip_start = 0.001
        cam_data.clip_end = 100.0
        cam = bpy.data.objects.new("Cam", cam_data)
        scene.collection.objects.link(cam)
        scene.camera = cam

        rlb.configure_cycles(scene, samples=12, w=800, h=500)
        rlb.set_hdri(scene, "overcast.hdr", 1.15)
        shots = {
            "front": center + Vector((0.0, span * 1.65, span * 0.08)),
            "side": center + Vector((-span * 1.68, 0.0, span * 0.04)),
            "back": center + Vector((0.0, -span * 1.65, span * 0.08)),
            "three_quarter": center + Vector((-span * 1.28, span * 1.05, span * 0.42)),
        }
        for name, loc in shots.items():
            cam.location = loc
            rlb.look_at(cam, center)
            scene.render.filepath = str(rdir / f"{name}.png")
            bpy.ops.render.render(write_still=True)

        # Wireframe with material_index preservation
        wf_mat = bpy.data.materials.new("WireMat")
        wf_mat.use_nodes = True
        nt = wf_mat.node_tree
        nt.nodes.clear()
        out = nt.nodes.new("ShaderNodeOutputMaterial")
        emit = nt.nodes.new("ShaderNodeEmission")
        wf = nt.nodes.new("ShaderNodeWireframe")
        wf.inputs["Size"].default_value = 0.0010
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.inputs["A"].default_value = (0.12, 0.14, 0.16, 1.0)
        mix.inputs["B"].default_value = (0.35, 0.85, 1.0, 1.0)
        nt.links.new(wf.outputs["Fac"], mix.inputs["Factor"])
        nt.links.new(mix.outputs["Result"], emit.inputs["Color"])
        nt.links.new(emit.outputs["Emission"], out.inputs["Surface"])
        saved_mats = [[m for m in o.data.materials] for o in hero_objs]
        saved_idxs = [[p.material_index for p in o.data.polygons] for o in hero_objs]
        for o in hero_objs:
            o.data.materials.clear()
            o.data.materials.append(wf_mat)
        cam.location = shots["three_quarter"]
        rlb.look_at(cam, center)
        scene.render.filepath = str(rdir / "wireframe.png")
        bpy.ops.render.render(write_still=True)
        for o, sm, idxs in zip(hero_objs, saved_mats, saved_idxs):
            o.data.materials.clear()
            for m in sm:
                o.data.materials.append(m)
            for p, idx in zip(o.data.polygons, idxs):
                p.material_index = idx

        rlb.render_uv_layout(hero_objs, rdir / "uv_layout.png")

        # 3 lighting setups (with cool key fill for moonlit_rain)
        cam.location = shots["three_quarter"]
        rlb.look_at(cam, center)
        for hdri, fname, strg in [
            ("overcast.hdr", "lighting_overcast.png", 1.15),
            ("sodium_dusk.hdr", "lighting_sodium_dusk.png", 1.35),
            ("moonlit_rain.hdr", "lighting_moonlit_rain.png", 3.5),
        ]:
            rlb.set_hdri(scene, hdri, strg)
            temp_light = None
            if hdri == "moonlit_rain.hdr":
                ld = bpy.data.lights.new("MoonKey", type="AREA")
                ld.energy = 65.0
                ld.color = (0.68, 0.80, 1.0)
                ld.size = 1.4
                temp_light = bpy.data.objects.new("MoonKey", ld)
                temp_light.location = center + Vector((-1.1, 0.7, 1.1))
                rlb.look_at(temp_light, center)
                scene.collection.objects.link(temp_light)
            scene.render.filepath = str(rdir / fname)
            bpy.ops.render.render(write_still=True)
            if temp_light is not None:
                ld_data = temp_light.data
                bpy.data.objects.remove(temp_light, do_unlink=True)
                bpy.data.lights.remove(ld_data)

        # 512 px transparent icon + matte icon
        rlb.set_hdri(scene, "overcast.hdr", 1.15)
        scene.render.resolution_x = 512
        scene.render.resolution_y = 512
        scene.render.film_transparent = True
        cam.location = center + Vector((-span * 1.75, span * 1.15, span * 0.45))
        rlb.look_at(cam, center)
        scene.render.filepath = str(rdir / "icon_512.png")
        bpy.ops.render.render(write_still=True)
        scene.render.film_transparent = False
        scene.render.filepath = str(rdir / "icon_512_matte.png")
        bpy.ops.render.render(write_still=True)

        if not skip_videos and "reload_empty" in actions:
            scene.render.resolution_x = 640
            scene.render.resolution_y = 360
            scene.cycles.samples = 8
            scene.render.image_settings.file_format = "FFMPEG"
            scene.render.ffmpeg.format = "MPEG4"
            scene.render.ffmpeg.codec = "H264"
            scene.render.ffmpeg.constant_rate_factor = "MEDIUM"
            cam.location = center + Vector((-span * 0.85, -span * 1.0, span * 0.35))
            rlb.look_at(cam, center)
            for cname in ["fire", "reload_empty", "inspect"]:
                act, f0, f1 = actions[cname]
                arm.animation_data.action = act
                scene.frame_start = f0
                scene.frame_end = f1
                scene.frame_step = 2
                scene.render.filepath = str(rdir / f"anim_{cname}.mp4")
                bpy.ops.render.render(animation=True)

    return {
        "asset_id": asset_id,
        "label": label,
        "blend": str(blend_path),
        "glb": str(glb_path),
        "glb_bytes": glb_path.stat().st_size,
        "fp_tris": fp_tris,
        "pickup_tris": rlb.tri_count(pickup),
        "distant_tris": rlb.tri_count(distant),
        "sockets": sockets,
        "clips": list(actions.keys()),
        "measured_dims_cm_lwh": [round(dims[0] * 100, 1), round(dims[1] * 100, 1), round(dims[2] * 100, 1)],
        "target_dims_cm_lwh": [round(d * 100, 1) for d in target_dims],
    }


def build_contact_sheet(asset_ids: List[str], out_path: Path) -> None:
    from PIL import Image, ImageDraw

    tw, th = 480, 300
    cols = 3
    rows = math.ceil(len(asset_ids) / cols)
    sheet = Image.new("RGBA", (tw * cols, th * rows), (18, 21, 25, 255))
    draw = ImageDraw.Draw(sheet)
    for i, aid in enumerate(asset_ids):
        p = RENDERS_ROOT / aid / "three_quarter.png"
        if not p.exists():
            continue
        im = Image.open(p).convert("RGBA").resize((tw, th), Image.Resampling.LANCZOS)
        x = (i % cols) * tw
        y = (i // cols) * th
        sheet.paste(im, (x, y))
        draw.rectangle([x, y, x + tw - 1, y + th - 1], outline=(80, 92, 104, 255), width=2)
        draw.rectangle([x + 6, y + 6, x + 230, y + 30], fill=(15, 18, 22, 210))
        draw.text((x + 12, y + 12), aid.upper(), fill=(235, 228, 210, 255))
    sheet.save(out_path)


def main() -> None:
    skip_renders, skip_videos = parse_args()
    items = []
    for aid, fn in [
        ("ic61_tram_clerk_t6", build_ic61),
        ("ic63_kiln_bell_k4", build_ic63),
        ("ic64_snowglass_s3", build_ic64),
        ("ic65_ferryman_f2", build_ic65),
        ("resonance_ceramic_reader", build_reader),
    ]:
        info = run_asset(aid, fn, skip_renders=skip_renders, skip_videos=skip_videos)
        items.append(info)
        print(
            f"BUILT {aid}: tris={info['fp_tris']} clips={len(info['clips'])} "
            f"dims={info['measured_dims_cm_lwh']} cm glb={info['glb_bytes']} bytes"
        )

    if not skip_renders:
        build_contact_sheet(
            [
                "ic61_tram_clerk_t6",
                "ic62_rainline_r18",
                "ic63_kiln_bell_k4",
                "ic64_snowglass_s3",
                "ic65_ferryman_f2",
                "resonance_ceramic_reader",
            ],
            RENDERS_ROOT / "phase1_contact_sheet.png",
        )
    SUMMARY_OUT.write_text(json.dumps({"blender_version": bpy.app.version_string, "items": items}, indent=2), encoding="utf-8")
    print(f"ALL DONE -> {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
