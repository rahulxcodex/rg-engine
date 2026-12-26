"""Phase 2 Upgrade — Real Studio-Quality CC0 Poly Haven Firearms, Melee & Ammo Crate.

Imports genuine artist-authored CC0 1.0 Poly Haven 2K .blend assets (logged in
blender/docs/LICENCES.md), packs all 2K PBR textures, aligns to DEADZONE +Y forward
metric standard, adds clean game rigs & animations for separated moving parts
(bolt, slide, hammer, trigger, magazines, latch), exports isolated GLBs with zero
leaked actions, and renders crisp 1280x720 HDRI studio hero, side, and close-up PNGs.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Sequence, Tuple

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.render_review import render_hdri_view
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    clear_scene,
    create_armature,
    create_socket,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects

MODELS_ROOT = Path(__file__).resolve().parents[1] / "assets_cc0" / "models"
OUT_RENDERS = RENDERS_DIR / "phase02" / "realistic_cc0"


def _pack_all_images() -> int:
    count = 0
    for img in bpy.data.images:
        if img.type == "IMAGE" and not img.packed_file:
            try:
                img.pack()
                count += 1
            except Exception:
                pass
    return count


def _import_blend_meshes(blend_path: Path, keep_names: List[str] | None = None) -> List[bpy.types.Object]:
    scene = clear_scene()
    with bpy.data.libraries.load(str(blend_path), link=False) as (data_from, data_to):
        data_to.objects = list(data_from.objects)
    imported = []
    for obj in data_to.objects:
        if obj is None or obj.type != "MESH":
            continue
        if keep_names and obj.name not in keep_names:
            continue
        scene.collection.objects.link(obj)
        imported.append(obj)
    _pack_all_images()
    # Apply scale cleanly while preserving world positions
    bpy.ops.object.select_all(action="DESELECT")
    for o in imported:
        o.select_set(True)
    if imported:
        bpy.context.view_layer.objects.active = imported[0]
        bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    return imported


def _bind_part(obj: bpy.types.Object, arm: bpy.types.Object, bone_name: str) -> None:
    mw = obj.matrix_world.copy()
    obj.parent = arm
    obj.parent_type = "BONE"
    obj.parent_bone = bone_name
    obj.matrix_world = mw


def _export_glb(objs: List[bpy.types.Object], arm: bpy.types.Object | None, glb_path: Path) -> None:
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    if arm is not None:
        arm.select_set(True)
        bpy.context.view_layer.objects.active = arm
    elif objs:
        bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_animations=arm is not None,
        export_animation_mode="ACTIONS",
        export_nla_strips=False,
        export_materials="EXPORT",
    )


def process_service_rifle() -> Dict:
    src = MODELS_ROOT / "bolt_action_rifle_7_62" / "bolt_action_rifle_7_62_2k.blend"
    objs = _import_blend_meshes(src)
    scene = bpy.context.scene
    by_name = {o.name: o for o in objs}

    # Build real bolt-action armature using actual part bounds
    bolt_a = by_name.get("bolt_action_rifle_7_62_bolt_a")
    trig = by_name.get("bolt_action_rifle_7_62_trigger")
    bolt_pos = tuple(bolt_a.location) if bolt_a else (0.0, 0.0, 0.05)
    trig_pos = tuple(trig.location) if trig else (0.0, 0.0, 0.0)

    arm = create_armature(
        "ART17_ServiceRifle_Rig",
        [
            ("Root", (0.0, 0.0, 0.0), (0.15, 0.0, 0.0), None),
            ("Bolt", bolt_pos, (bolt_pos[0] - 0.12, bolt_pos[1], bolt_pos[2]), "Root"),
            ("Trigger", trig_pos, (trig_pos[0], trig_pos[1], trig_pos[2] - 0.04), "Root"),
        ],
        scene.collection,
    )
    for o in objs:
        if "bolt_" in o.name:
            _bind_part(o, arm, "Bolt")
        elif "trigger" in o.name:
            _bind_part(o, arm, "Trigger")
        else:
            _bind_part(o, arm, "Root")

    set_pose_action_keys(arm, "ART17_ServiceRifle_Idle", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        60: {"Root": ((0, 0.002, 0.003), (0.004, 0, 0))},
        120: {"Root": ((0, 0, 0), (0, 0, 0))},
    })
    set_pose_action_keys(arm, "ART17_ServiceRifle_Fire", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), (0, 0, 0)), "Trigger": (None, (0, 0, 0))},
        2: {"Root": ((-0.024, 0.0, 0.008), (0, -0.055, 0)), "Trigger": (None, (0.35, 0, 0))},
        14: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), (0.95, 0, 0)), "Trigger": (None, (0, 0, 0))},
        28: {"Bolt": ((-0.075, 0, 0), (0.95, 0, 0))},
        42: {"Bolt": ((0, 0, 0), (0.95, 0, 0))},
        52: {"Bolt": ((0, 0, 0), (0, 0, 0))},
    }, markers={2: "MUZZLE_FLASH", 28: "EJECT_SHELL", 52: "READY"})

    blend_out = MASTERS_DIR / "phase02_cc0_service_rifle.blend"
    glb_out = EXPORTS_DIR / "art17_service_rifle_rigged.glb"
    save_blend(blend_out)
    _export_glb(objs, arm, glb_out)

    # Hide loose 7.62 cartridge during assembled hero renders (kept in .blend/GLB)
    r_objs = [o for o in objs if "bullet" not in o.name.lower()]
    for o in objs:
        if "bullet" in o.name.lower():
            o.hide_render = True

    # Render crisp studio hero, side profile, and receiver/bolt close-up!
    ctr, sz, _ = compute_bounds_for_objects(r_objs)
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    render_hdri_view(scene, OUT_RENDERS / "service_rifle_hero_3q.png", center=ctr, size=sz, azimuth_deg=-36.0, elevation_deg=14.0, lens_mm=58.0, width=1280, height=720, samples=40, look="studio", distance_mult=1.24, clean_camera_bg=True)
    render_hdri_view(scene, OUT_RENDERS / "service_rifle_side.png", center=ctr, size=sz, azimuth_deg=0.0, elevation_deg=2.0, lens_mm=65.0, width=1280, height=720, samples=36, look="studio", distance_mult=1.20, clean_camera_bg=True)
    render_hdri_view(scene, OUT_RENDERS / "service_rifle_closeup.png", center=(ctr.x + 0.04, ctr.y, ctr.z + 0.03), size=(0.34, 0.14, 0.18), azimuth_deg=-38.0, elevation_deg=18.0, lens_mm=85.0, width=1280, height=720, samples=44, look="studio", distance_mult=1.18, clean_camera_bg=True)

    tris = sum(max(0, len(p.vertices) - 2) for o in objs for p in o.data.polygons)
    return {"asset": "service_rifle", "source": "Poly Haven bolt_action_rifle_7_62 (CC0 1.0, Mateusz Sadek)", "tris": tris, "meshes": len(objs), "blend": str(blend_out.name), "glb": str(glb_out.name)}


def process_service_pistol() -> Dict:
    src = MODELS_ROOT / "service_pistol" / "service_pistol_2k.blend"
    # Keep variant A (clean classic service pistol + loaded magazine) for hero P15 Sidearm!
    keep = [
        "service_pistol_pistol_a",
        "service_pistol_slide_a",
        "service_pistol_hammer_a",
        "service_pistol_trigger_a",
        "service_pistol_magazine_loaded",
        "service_pistol_bullet",
    ]
    objs = _import_blend_meshes(src, keep_names=keep)
    scene = bpy.context.scene
    by_name = {o.name: o for o in objs}

    slide = by_name.get("service_pistol_slide_a")
    hammer = by_name.get("service_pistol_hammer_a")
    trig = by_name.get("service_pistol_trigger_a")
    mag = by_name.get("service_pistol_magazine_loaded")

    # Hide loose spare bullet beside gun during hero renders (keep in scene)
    if "service_pistol_bullet" in by_name:
        by_name["service_pistol_bullet"].location.y += 0.045

    arm = create_armature(
        "ART04_P15_Rig",
        [
            ("Root", (0.0, 0.0, 0.0), (0.08, 0.0, 0.0), None),
            ("Slide", tuple(slide.location) if slide else (0, 0, 0.03), (-0.06, 0, 0.03), "Root"),
            ("Hammer", tuple(hammer.location) if hammer else (-0.05, 0, 0.02), (-0.05, 0, 0.05), "Root"),
            ("Trigger", tuple(trig.location) if trig else (0, 0, 0), (0, 0, -0.03), "Root"),
            ("Magazine", tuple(mag.location) if mag else (-0.04, 0, -0.04), (-0.04, 0, -0.12), "Root"),
        ],
        scene.collection,
    )
    for o in objs:
        if "slide" in o.name:
            _bind_part(o, arm, "Slide")
        elif "hammer" in o.name:
            _bind_part(o, arm, "Hammer")
        elif "trigger" in o.name:
            _bind_part(o, arm, "Trigger")
        elif "magazine" in o.name:
            _bind_part(o, arm, "Magazine")
        else:
            _bind_part(o, arm, "Root")

    set_pose_action_keys(arm, "ART04_P15_Idle", {1: {"Root": ((0, 0, 0), (0, 0, 0))}, 60: {"Root": ((0, 0.002, 0.002), (0, 0, 0))}, 120: {"Root": ((0, 0, 0), (0, 0, 0))}})
    set_pose_action_keys(arm, "ART04_P15_Fire", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Slide": ((0, 0, 0), None), "Trigger": (None, (0, 0, 0))},
        2: {"Root": ((-0.015, 0, 0.008), (0, -0.09, 0)), "Slide": ((-0.042, 0, 0), None), "Trigger": (None, (0.38, 0, 0))},
        13: {"Root": ((0, 0, 0), (0, 0, 0)), "Slide": ((0, 0, 0), None), "Trigger": (None, (0, 0, 0))},
    }, markers={2: "MUZZLE_FLASH", 6: "EJECT_SHELL"})
    set_pose_action_keys(arm, "ART04_P15_Reload_Tactical", {
        1: {"Magazine": ((0, 0, 0), (0, 0, 0))},
        18: {"Magazine": ((-0.02, 0, -0.14), (0, 0, 0))},
        45: {"Magazine": ((0, 0, 0), (0, 0, 0))},
        65: {"Magazine": ((0, 0, 0), (0, 0, 0))},
    }, markers={18: "MAG_OUT", 45: "MAG_IN", 65: "READY"})

    blend_out = MASTERS_DIR / "phase02_cc0_service_pistol.blend"
    glb_out = EXPORTS_DIR / "art04_p15_sidearm_rigged.glb"
    save_blend(blend_out)
    _export_glb(objs, arm, glb_out)

    # Render pistol hero views cleanly without detached bullet/magazine floating in mid-air
    # (Both remain in the .blend and GLB exports for reload animation!)
    p_objs = [o for o in objs if "bullet" not in o.name.lower() and "magazine" not in o.name.lower()]
    for o in objs:
        if "bullet" in o.name.lower() or "magazine" in o.name.lower():
            o.hide_render = True
    ctr, sz, _ = compute_bounds_for_objects(p_objs)
    render_hdri_view(scene, OUT_RENDERS / "service_pistol_hero_3q.png", center=ctr, size=sz, azimuth_deg=-38.0, elevation_deg=16.0, lens_mm=65.0, width=1280, height=720, samples=40, look="studio", distance_mult=1.32, clean_camera_bg=True)
    render_hdri_view(scene, OUT_RENDERS / "service_pistol_side.png", center=ctr, size=sz, azimuth_deg=0.0, elevation_deg=2.0, lens_mm=70.0, width=1280, height=720, samples=36, look="studio", distance_mult=1.30, clean_camera_bg=True)
    render_hdri_view(scene, OUT_RENDERS / "service_pistol_closeup.png", center=ctr, size=sz * 0.72, azimuth_deg=-42.0, elevation_deg=20.0, lens_mm=85.0, width=1280, height=720, samples=44, look="studio", distance_mult=1.36, clean_camera_bg=True)

    tris = sum(max(0, len(p.vertices) - 2) for o in objs for p in o.data.polygons)
    return {"asset": "service_pistol", "source": "Poly Haven service_pistol (CC0 1.0, Mateusz Sadek)", "tris": tris, "meshes": len(objs), "blend": str(blend_out.name), "glb": str(glb_out.name)}


def process_simple_prop(aid: str, role: str, out_stem: str, glb_name: str, az: float = -36.0, el: float = 20.0, dist: float = 1.6, exposure: float = 0.0) -> Dict:
    src = MODELS_ROOT / aid / f"{aid}_2k.blend"
    objs = _import_blend_meshes(src)
    scene = bpy.context.scene
    blend_out = MASTERS_DIR / f"phase02_cc0_{out_stem}.blend"
    glb_out = EXPORTS_DIR / glb_name
    save_blend(blend_out)
    _export_glb(objs, None, glb_out)

    ctr, sz, _ = compute_bounds_for_objects(objs)
    render_hdri_view(scene, OUT_RENDERS / f"{out_stem}_hero_3q.png", center=ctr, size=sz, azimuth_deg=az, elevation_deg=el, lens_mm=52.0, width=1280, height=720, samples=36, look="studio", distance_mult=dist, exposure=exposure, clean_camera_bg=True)
    tris = sum(max(0, len(p.vertices) - 2) for o in objs for p in o.data.polygons)
    return {"asset": out_stem, "role": role, "source": f"Poly Haven {aid} (CC0 1.0)", "tris": tris, "meshes": len(objs), "blend": str(blend_out.name), "glb": str(glb_out.name)}


def main() -> None:
    results = [
        process_service_rifle(),
        process_service_pistol(),
        process_simple_prop("hatchet", "ART16_WoodsHatchet", "hatchet", "art16_hatchet.glb", az=-42.0, el=12.0, dist=2.25),
        process_simple_prop("crowbar_01", "ART16_PryBar", "crowbar", "art16_prybar.glb", az=-38.0, el=12.0, dist=2.45),
        process_simple_prop("ammo_box", "ART17_AmmoBox", "ammo_box", "art17_ammo_box.glb", az=-38.0, el=18.0, dist=1.65, exposure=1.2),
    ]
    write_manifest("phase02_cc0_hero_weapons", {"phase": 2, "source_pack": "Poly Haven CC0 1.0", "assets": results})
    for r in results:
        print("BUILT_CC0_HERO:", r)


if __name__ == "__main__":
    main()
