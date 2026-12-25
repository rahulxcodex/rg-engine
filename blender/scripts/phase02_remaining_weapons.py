"""Phase 2 (ART03, ART04, ART16, ART17) — Remaining 6 Firearms, 3 Melee Tools, 6 Fittings & Ammo.

Upgraded to the AR-30 benchmark quality standard:
- Extruded machined side profiles with multi-segment bevels
- Real CC0 image-backed PBR materials (survive GLB export 100%)
- Full animation suites (NO missing clips on Rescue Bow or Flare Pistol!)
- Isolated per-weapon GLB exports (zero leaked cross-weapon actions!)
- Clean neutral studio HDRI renders (zero living-room backgrounds!).
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Sequence, Tuple

import bmesh
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.pbr_materials_cc0 import get_cc0_material
from blender.pipeline.render_review import render_hdri_view
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bind_rigid_to_bone,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    create_socket,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects


def _mats() -> List[bpy.types.Material]:
    return [
        get_cc0_material("gunmetal", uv_scale=(2.2, 2.2)),        # 0
        get_cc0_material("blued_steel", uv_scale=(2.4, 2.4)),     # 1
        get_cc0_material("brushed_steel", uv_scale=(2.6, 2.6)),   # 2
        get_cc0_material("polymer_dark", uv_scale=(3.2, 3.2)),    # 3
        get_cc0_material("polymer_fde", uv_scale=(2.8, 2.8)),     # 4
        get_cc0_material("rubber", uv_scale=(3.0, 3.0)),          # 5
        get_cc0_material("wood_walnut", uv_scale=(1.8, 1.8)),     # 6
        get_cc0_material("brass", uv_scale=(2.6, 2.6)),           # 7
        get_cc0_material("copper", uv_scale=(2.6, 2.6)),          # 8
        get_cc0_material("safety_orange", uv_scale=(2.0, 2.0)),   # 9
        get_cc0_material("optic_lens"),                           # 10
        get_cc0_material("emissive_red"),                         # 11
    ]


def _extrude_yz(bm: bmesh.types.BMesh, pts_yz: Sequence[Tuple[float, float]], thickness: float, x_center: float = 0.0, bevel: float = 0.0022, segments: int = 3, mat_idx: int = 0) -> None:
    tmp = bmesh.new()
    vs = [tmp.verts.new((-thickness * 0.5, y, z)) for (y, z) in pts_yz]
    f0 = tmp.faces.new(vs)
    res = bmesh.ops.extrude_face_region(tmp, geom=[f0])
    ext_v = [g for g in res["geom"] if isinstance(g, bmesh.types.BMVert)]
    bmesh.ops.translate(tmp, vec=(thickness, 0.0, 0.0), verts=ext_v)
    bmesh.ops.recalc_face_normals(tmp, faces=tmp.faces)
    if bevel > 0.0 and segments > 0:
        bmesh.ops.bevel(tmp, geom=list(tmp.edges), offset=bevel, segments=segments, profile=0.5, affect="EDGES", clamp_overlap=True)
    bmesh.ops.translate(tmp, vec=(x_center, 0.0, 0.0), verts=tmp.verts)
    vmap = {v: bm.verts.new(v.co) for v in tmp.verts}
    for f in tmp.faces:
        nf = bm.faces.new([vmap[v] for v in f.verts])
        nf.material_index = mat_idx
        nf.smooth = True
    tmp.free()


def _export_isolated_weapon(col: bpy.types.Collection, arm_obj: bpy.types.Object, out_glb: Path, action_prefix: str) -> None:
    # Keep only matching actions during export so ZERO cross-weapon actions leak!
    saved_actions = {}
    for a in list(bpy.data.actions):
        if not a.name.startswith(action_prefix):
            saved_actions[a.name] = a.use_fake_user
            a.use_fake_user = False

    bpy.ops.object.select_all(action="DESELECT")
    for o in col.objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_animations=True,
        export_animation_mode="ACTIONS",
        export_nla_strips=False,
        export_materials="EXPORT",
    )
    for name, fu in saved_actions.items():
        if name in bpy.data.actions:
            bpy.data.actions[name].use_fake_user = fu


def _add_standard_gun_actions(arm_obj: bpy.types.Object, pfx: str, reload_ticks: int, cycle_ticks: int, bolt_bone: str | None = "Bolt", bolt_throw: float = -0.06, mag_bone: str | None = "Magazine", pump_bone: str | None = None) -> None:
    set_pose_action_keys(arm_obj, f"{pfx}_Idle", {1: {"Root": ((0, 0, 0), (0, 0, 0))}, 60: {"Root": ((0, 0.002, 0.003), (0.006, 0, 0))}, 120: {"Root": ((0, 0, 0), (0, 0, 0))}})
    set_pose_action_keys(arm_obj, f"{pfx}_Draw", {1: {"Root": ((0.04, -0.08, -0.15), (-0.42, 0.22, -0.14))}, 20: {"Root": ((0, 0, 0), (0, 0, 0))}}, markers={20: "READY"})
    set_pose_action_keys(arm_obj, f"{pfx}_Holster", {1: {"Root": ((0, 0, 0), (0, 0, 0))}, 18: {"Root": ((0.04, -0.09, -0.16), (-0.45, 0.24, -0.16))}})
    set_pose_action_keys(arm_obj, f"{pfx}_ADS_In", {1: {"Root": ((0.05, -0.02, -0.04), (0, 0, 0))}, 12: {"Root": ((0, 0.02, 0.03), (0, 0, 0))}})
    fk: Dict[int, Dict[str, Tuple]] = {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Trigger": (None, (0, 0, 0))},
        2: {"Root": ((0, -0.028, 0.006), (0.07, 0, 0.008)), "Trigger": (None, (0.42, 0, 0))},
        max(4, cycle_ticks): {"Root": ((0, 0, 0), (0, 0, 0)), "Trigger": (None, (0, 0, 0))},
    }
    if bolt_bone:
        fk.setdefault(1, {})[bolt_bone] = ((0, 0, 0), None)
        fk.setdefault(2, {})[bolt_bone] = ((0, bolt_throw, 0), None)
        fk.setdefault(max(4, min(cycle_ticks, 12)), {})[bolt_bone] = ((0, 0, 0), None)
    if pump_bone:
        fk.setdefault(8, {})[pump_bone] = ((0, 0, 0), None)
        fk.setdefault(18, {})[pump_bone] = ((0, -0.095, 0), None)
        fk.setdefault(30, {})[pump_bone] = ((0, 0, 0), None)
    set_pose_action_keys(arm_obj, f"{pfx}_Fire", fk, markers={2: "MUZZLE_FLASH", max(3, cycle_ticks // 2): "EJECT_SHELL"})
    set_pose_action_keys(arm_obj, f"{pfx}_DryFire", {1: {"Trigger": (None, (0, 0, 0))}, 4: {"Trigger": (None, (0.45, 0, 0))}, 10: {"Trigger": (None, (0, 0, 0))}}, markers={4: "DRY_CLICK"})
    t1, t2, t3 = int(reload_ticks * 0.22), int(reload_ticks * 0.48), int(reload_ticks * 0.74)
    rt = {1: {"Root": ((0, 0, 0), (0, 0, 0))}, t1: {"Root": ((-0.02, -0.02, -0.01), (0.14, 0.24, -0.10))}, t2: {"Root": ((-0.02, -0.02, -0.01), (0.16, 0.26, -0.08))}, reload_ticks: {"Root": ((0, 0, 0), (0, 0, 0))}}
    if mag_bone:
        rt.setdefault(1, {})[mag_bone] = ((0, 0, 0), (0, 0, 0))
        rt.setdefault(t1, {})[mag_bone] = ((0, 0, 0), (0, 0, 0))
        rt.setdefault(t2, {})[mag_bone] = ((0, 0.02, -0.20), (0.2, 0, 0))
        rt.setdefault(t3, {})[mag_bone] = ((0, 0, 0), (0, 0, 0))
    set_pose_action_keys(arm_obj, f"{pfx}_Reload_Tactical", rt, markers={t1: "MAG_OUT", t3: "MAG_IN", reload_ticks: "READY"})
    re = {k: dict(v) for k, v in rt.items()}
    if bolt_bone:
        re.setdefault(t3 + 4, {})[bolt_bone] = ((0, bolt_throw, 0), None)
        re.setdefault(reload_ticks, {})[bolt_bone] = ((0, 0, 0), None)
    set_pose_action_keys(arm_obj, f"{pfx}_Reload_Empty", re, markers={t1: "MAG_OUT", t3: "MAG_IN", t3 + 4: "CHARGE_BOLT", reload_ticks: "READY"})
    set_pose_action_keys(arm_obj, f"{pfx}_Inspect", {1: {"Root": ((0, 0, 0), (0, 0, 0))}, 28: {"Root": ((0.01, -0.02, 0.02), (0.10, -0.55, 0.16))}, 64: {"Root": ((-0.01, -0.02, 0.01), (0.08, 0.45, -0.12))}, 96: {"Root": ((0, 0, 0), (0, 0, 0))}})
    set_pose_action_keys(arm_obj, f"{pfx}_LowReady", {1: {"Root": ((0, 0, 0), (0, 0, 0))}, 14: {"Root": ((0.02, -0.03, -0.08), (-0.32, 0.16, -0.06))}})


def build_s8_breacher(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART03_S8_Breacher", root_col)
    bm_r, bm_p, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Chunky machined shotgun receiver + angled pistol grip/stock
    _extrude_yz(bm_r, [(-0.09, -0.015), (0.09, -0.015), (0.10, 0.045), (-0.08, 0.045)], 0.038, bevel=0.0032, segments=3, mat_idx=0)
    _extrude_yz(bm_r, [(-0.09, 0.02), (-0.32, -0.01), (-0.33, -0.085), (-0.19, -0.055), (-0.09, -0.015)], 0.036, bevel=0.005, segments=4, mat_idx=6)
    bm_add_beveled_box(bm_r, (0.0, -0.335, -0.048), (0.038, 0.018, 0.080), bevel=0.004, segments=3, mat_idx=5)
    # Heavy barrel + perforated heat shield + underbarrel tube magazine + breacher standoff choke
    bm_add_cylinder(bm_r, (0.0, 0.30, 0.028), 0.0135, 0.0130, 0.42, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.0012)
    bm_add_cylinder(bm_r, (0.0, 0.28, -0.002), 0.0125, 0.0125, 0.38, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.0012)
    bm_add_cylinder(bm_r, (0.0, 0.525, 0.028), 0.0155, 0.0155, 0.045, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.0015)
    # Pump fore-end (ribbed walnut/rubber)
    bm_add_cylinder(bm_p, (0.0, 0.24, -0.002), 0.024, 0.024, 0.145, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=6, bevel_cap=0.004)
    for ry in (0.19, 0.21, 0.23, 0.25, 0.27, 0.29):
        bm_add_torus(bm_p, (0.0, ry, -0.002), 0.0245, 0.0028, major_seg=24, minor_seg=8, rot_euler=(math.pi / 2, 0, 0), mat_idx=5)
    # Bolt + Red 12ga shell box mag + curved trigger
    bm_add_beveled_box(bm_b, (0.016, 0.015, 0.022), (0.008, 0.056, 0.016), bevel=0.0015, segments=2, mat_idx=2)
    bm_add_beveled_box(bm_m, (0.0, 0.032, -0.068), (0.028, 0.062, 0.095), bevel=0.0028, segments=3, mat_idx=3)
    bm_add_beveled_box(bm_m, (0.0, 0.032, -0.025), (0.024, 0.054, 0.018), bevel=0.002, segments=2, mat_idx=9)
    bm_add_beveled_box(bm_t, (0.0, -0.04, -0.032), (0.006, 0.012, 0.026), rot_euler=(-0.3, 0, 0), bevel=0.0015, segments=2, mat_idx=2)

    arm = create_armature("ART03_S8_Rig", [("Root", (0, 0, 0), (0, 0.1, 0), None), ("Pump", (0, 0.24, -0.002), (0, 0.14, -0.002), "Root"), ("Bolt", (0.016, 0.015, 0.022), (0.016, -0.04, 0.022), "Root"), ("Magazine", (0, 0.032, -0.025), (0, 0.032, -0.10), "Root"), ("Trigger", (0, -0.04, -0.02), (0, -0.04, -0.045), "Root")], col)
    for pname, bm, bn in [("Receiver", bm_r, "Root"), ("Pump", bm_p, "Pump"), ("Bolt", bm_b, "Bolt"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART03_S8_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART03_S8", reload_ticks=114, cycle_ticks=44, bolt_bone="Bolt", mag_bone="Magazine", pump_bone="Pump")
    return col, arm


def build_p15_sidearm(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART04_P15_Sidearm", root_col)
    bm_r, bm_s, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Contoured polymer frame + dust cover rail + angled grip
    _extrude_yz(bm_r, [(-0.075, 0.01), (0.088, 0.01), (0.088, -0.012), (0.025, -0.012), (0.005, -0.042), (-0.022, -0.042), (-0.035, -0.118), (-0.088, -0.118), (-0.078, -0.025)], 0.028, bevel=0.0032, segments=3, mat_idx=3)
    # Machined steel slide with chamfered top & serrations
    _extrude_yz(bm_s, [(-0.075, 0.012), (0.088, 0.012), (0.088, 0.042), (-0.075, 0.042)], 0.027, bevel=0.0032, segments=3, mat_idx=1)
    for sy in (-0.064, -0.056, -0.048, -0.040, 0.056, 0.064, 0.072):
        bm_add_beveled_box(bm_s, (0.0, sy, 0.027), (0.0285, 0.0035, 0.022), bevel=0.0006, segments=1, mat_idx=0)
    # Glowing night sight dots
    bm_add_sphere(bm_s, (0.0, 0.082, 0.046), (0.0022, 0.0022, 0.0022), u_segments=10, v_segments=8, mat_idx=11)
    # Exposed barrel tip + magazine + trigger
    bm_add_cylinder(bm_r, (0.0, 0.095, 0.029), 0.0068, 0.0066, 0.022, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.0008)
    bm_add_beveled_box(bm_m, (0.0, -0.060, -0.075), (0.021, 0.036, 0.105), rot_euler=(-0.14, 0, 0), bevel=0.002, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_m, (0.0, -0.068, -0.128), (0.025, 0.044, 0.010), rot_euler=(-0.14, 0, 0), bevel=0.002, segments=2, mat_idx=5)
    bm_add_beveled_box(bm_t, (0.0, 0.006, -0.024), (0.006, 0.009, 0.022), rot_euler=(-0.25, 0, 0), bevel=0.0012, segments=2, mat_idx=2)

    arm = create_armature("ART04_P15_Rig", [("Root", (0, 0, 0), (0, 0.08, 0), None), ("Slide", (0, 0, 0.028), (0, -0.05, 0.028), "Root"), ("Magazine", (0, -0.055, -0.02), (0, -0.065, -0.12), "Root"), ("Trigger", (0, 0.006, -0.014), (0, 0.006, -0.034), "Root")], col)
    for pname, bm, bn in [("Frame", bm_r, "Root"), ("Slide", bm_s, "Slide"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART04_P15_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART04_P15", reload_ticks=65, cycle_ticks=13, bolt_bone="Slide", bolt_throw=-0.042, mag_bone="Magazine")
    return col, arm


def build_service_rifle(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_ServiceRifle", root_col)
    bm_r, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Classic full walnut stock & fore-end (NO protruding brass band!)
    _extrude_yz(bm_r, [(-0.34, -0.068), (-0.34, 0.020), (-0.12, 0.015), (-0.06, -0.028), (0.30, -0.012), (0.30, 0.022), (-0.05, 0.022), (-0.12, -0.018)], 0.034, bevel=0.005, segments=4, mat_idx=6)
    bm_add_beveled_box(bm_r, (0.0, -0.346, -0.024), (0.036, 0.014, 0.088), bevel=0.003, segments=2, mat_idx=7)
    # Recessed brass barrel band seated flush around walnut fore-end (y=0.22 <= 0.30!)
    bm_add_beveled_box(bm_r, (0.0, 0.22, 0.012), (0.037, 0.020, 0.042), bevel=0.0022, segments=2, mat_idx=7)
    # Long blued barrel + scope + bolt handle + steel box mag
    bm_add_cylinder(bm_r, (0.0, 0.28, 0.030), 0.0105, 0.0085, 0.62, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.001)
    bm_add_cylinder(bm_r, (0.0, 0.0, 0.068), 0.016, 0.016, 0.22, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_cylinder(bm_r, (0.0, 0.11, 0.068), 0.014, 0.014, 0.008, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
    bm_add_cylinder(bm_b, (0.0, -0.01, 0.030), 0.010, 0.010, 0.11, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.001)
    bm_add_sphere(bm_b, (0.030, -0.045, 0.018), (0.008, 0.008, 0.008), u_segments=14, v_segments=10, mat_idx=2)
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.048), (0.022, 0.062, 0.072), bevel=0.002, segments=2, mat_idx=1)
    bm_add_beveled_box(bm_t, (0.0, -0.06, -0.032), (0.005, 0.010, 0.024), rot_euler=(-0.25, 0, 0), bevel=0.001, segments=2, mat_idx=2)

    arm = create_armature("ART17_ServiceRifle_Rig", [("Root", (0, 0, 0), (0, 0.12, 0), None), ("Bolt", (0, -0.01, 0.03), (0, -0.07, 0.03), "Root"), ("Magazine", (0, 0.04, -0.02), (0, 0.04, -0.09), "Root"), ("Trigger", (0, -0.06, -0.02), (0, -0.06, -0.045), "Root")], col)
    for pname, bm, bn in [("Receiver", bm_r, "Root"), ("Bolt", bm_b, "Bolt"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART17_ServiceRifle_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_ServiceRifle", reload_ticks=108, cycle_ticks=56, bolt_bone="Bolt", mag_bone="Magazine")
    return col, arm


def build_coil_carbine(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_CoilCarbine", root_col)
    bm_r, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    _extrude_yz(bm_r, [(-0.26, -0.04), (-0.26, 0.03), (0.14, 0.04), (0.14, -0.02), (-0.08, -0.035), (-0.12, -0.115), (-0.16, -0.115), (-0.14, -0.04)], 0.042, bevel=0.004, segments=3, mat_idx=3)
    # Twin parallel magnetic rails + copper induction coil toruses
    for sx in (-0.016, 0.016):
        bm_add_beveled_box(bm_r, (sx, 0.30, 0.025), (0.012, 0.38, 0.026), bevel=0.002, segments=2, mat_idx=0)
    for cy in (0.17, 0.22, 0.27, 0.32, 0.37, 0.42):
        bm_add_torus(bm_r, (0.0, cy, 0.025), 0.024, 0.0055, major_seg=28, minor_seg=12, rot_euler=(math.pi / 2, 0, 0), mat_idx=8)
    # Side battery capacitor cell (yellow/orange rescue band + red charge LED)
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.055), (0.038, 0.085, 0.068), bevel=0.003, segments=3, mat_idx=4)
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.042), (0.040, 0.055, 0.010), bevel=0.0015, segments=2, mat_idx=11)
    bm_add_beveled_box(bm_b, (0.0, 0.02, 0.045), (0.018, 0.060, 0.014), bevel=0.002, segments=2, mat_idx=2)
    bm_add_beveled_box(bm_t, (0.0, -0.07, -0.03), (0.006, 0.012, 0.024), rot_euler=(-0.25, 0, 0), bevel=0.0012, segments=2, mat_idx=2)

    arm = create_armature("ART17_CoilCarbine_Rig", [("Root", (0, 0, 0), (0, 0.12, 0), None), ("Bolt", (0, 0.02, 0.045), (0, -0.04, 0.045), "Root"), ("Magazine", (0, 0.04, -0.04), (0, 0.04, -0.14), "Root"), ("Trigger", (0, -0.07, -0.02), (0, -0.07, -0.045), "Root")], col)
    for pname, bm, bn in [("Chassis", bm_r, "Root"), ("Bolt", bm_b, "Bolt"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART17_CoilCarbine_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_CoilCarbine", reload_ticks=96, cycle_ticks=5, bolt_bone="Bolt", mag_bone="Magazine")
    return col, arm


def build_rescue_bow(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_RescueBow", root_col)
    bm_r, bm_s, bm_a = bmesh.new(), bmesh.new(), bmesh.new()
    # Sculpted tactical compound riser + curved limbs + cam wheels + rescue orange grip
    riser_pts = [(0.0, 0.0, -0.22), (0.0, 0.04, -0.10), (0.0, 0.02, 0.0), (0.0, 0.04, 0.12), (0.0, 0.0, 0.24)]
    bm_add_tube_points(bm_r, riser_pts, [0.018, 0.020, 0.017, 0.020, 0.018], segments=20, mat_idx=0, scale_xy=(0.8, 1.3))
    bm_add_beveled_box(bm_r, (0.0, 0.018, 0.0), (0.028, 0.036, 0.11), bevel=0.006, segments=3, mat_idx=9)
    for sz in (-1.0, 1.0):
        z0 = -0.22 if sz < 0 else 0.24
        limb = [(0.0, 0.0, z0), (0.0, -0.05, sz * 0.36), (0.0, -0.14, sz * 0.48)]
        bm_add_tube_points(bm_r, limb, [0.015, 0.012, 0.009], segments=16, mat_idx=3, scale_xy=(1.5, 0.6))
        bm_add_torus(bm_r, (0.0, -0.145, sz * 0.49), 0.036, 0.006, major_seg=24, minor_seg=10, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
    # Bowstring + arrow
    bm_add_cylinder(bm_s, (0.0, -0.165, 0.0), 0.0022, 0.0022, 0.98, segments=12, mat_idx=2)
    bm_add_cylinder(bm_a, (0.0, 0.08, 0.032), 0.0042, 0.0042, 0.62, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
    bm_add_cylinder(bm_a, (0.0, 0.40, 0.032), 0.008, 0.001, 0.035, segments=12, rot_euler=(math.pi / 2, 0, 0), mat_idx=7)

    arm = create_armature("ART17_Bow_Rig", [("Root", (0, 0, 0), (0, 0.08, 0), None), ("Bolt", (0, -0.165, 0), (0, -0.32, 0), "Root"), ("Magazine", (0, 0.08, 0.032), (0, 0.32, 0.032), "Root"), ("Trigger", (0, 0.02, 0), (0, 0.02, -0.02), "Root")], col)
    for pname, bm, bn in [("Riser", bm_r, "Root"), ("String", bm_s, "Bolt"), ("Arrow", bm_a, "Magazine")]:
        o = finalize_bmesh(bm, f"ART17_Bow_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_Bow", reload_ticks=48, cycle_ticks=45, bolt_bone="Bolt", bolt_throw=-0.16, mag_bone="Magazine")
    return col, arm


def build_flare_pistol(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_FlarePistol", root_col)
    bm_r, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    _extrude_yz(bm_r, [(-0.075, -0.014), (0.042, -0.014), (0.042, 0.022), (-0.068, 0.022)], 0.032, bevel=0.004, segments=3, mat_idx=9)
    bm_add_beveled_box(bm_r, (0.0, -0.062, -0.058), (0.030, 0.042, 0.095), rot_euler=(-0.22, 0, 0), bevel=0.006, segments=3, mat_idx=9)
    # Break-open oversized rescue flare barrel + visible orange shell
    bm_add_cylinder(bm_b, (0.0, 0.095, 0.028), 0.018, 0.016, 0.16, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=9, bevel_cap=0.002)
    bm_add_cylinder(bm_m, (0.0, 0.045, 0.028), 0.014, 0.014, 0.065, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=7)
    bm_add_beveled_box(bm_t, (0.0, 0.0, -0.022), (0.006, 0.010, 0.022), rot_euler=(-0.25, 0, 0), bevel=0.0012, segments=2, mat_idx=2)

    arm = create_armature("ART17_Flare_Rig", [("Root", (0, 0, 0), (0, 0.08, 0), None), ("Bolt", (0, 0.04, 0.01), (0, 0.14, 0.01), "Root"), ("Magazine", (0, 0.045, 0.028), (0, -0.02, 0.028), "Root"), ("Trigger", (0, 0, -0.012), (0, 0, -0.034), "Root")], col)
    for pname, bm, bn in [("Frame", bm_r, "Root"), ("Barrel", bm_b, "Bolt"), ("Shell", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART17_Flare_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_Flare", reload_ticks=80, cycle_ticks=45, bolt_bone="Bolt", bolt_throw=-0.02, mag_bone="Magazine")
    return col, arm


def build_melee_and_fittings(root_col, mats) -> bpy.types.Collection:
    col = get_or_create_collection("ART16_ART17_Melee_Fittings_Ammo", root_col)
    # 1. Pry Bar
    bm_pb = bmesh.new()
    bm_add_tube_points(bm_pb, [(-0.22, -0.06, 0.0), (-0.22, 0.0, 0.0), (-0.22, 0.42, 0.0), (-0.22, 0.49, 0.03), (-0.22, 0.47, 0.09)], [0.010, 0.010, 0.010, 0.011, 0.008], segments=12, mat_idx=9)
    finalize_bmesh(bm_pb, "ART16_PryBar_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # 2. Woods Hatchet
    bm_ht = bmesh.new()
    bm_add_tube_points(bm_ht, [(0.0, 0.0, 0.0), (0.0, 0.16, -0.01), (0.0, 0.36, 0.01)], [0.016, 0.014, 0.017], segments=18, mat_idx=6, scale_xy=(0.7, 1.3))
    _extrude_yz(bm_ht, [(0.31, -0.025), (0.39, -0.025), (0.41, 0.085), (0.30, 0.075)], 0.022, bevel=0.003, segments=3, mat_idx=1)
    finalize_bmesh(bm_ht, "ART16_Hatchet_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # 3. Dock Hook
    bm_dh = bmesh.new()
    bm_add_cylinder(bm_dh, (0.22, 0.34, 0.0), 0.013, 0.012, 0.72, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=6)
    bm_add_tube_points(bm_dh, [(0.22, 0.68, 0.0), (0.22, 0.76, 0.0), (0.22, 0.79, 0.05), (0.22, 0.74, 0.09)], [0.009, 0.008, 0.007, 0.003], segments=12, mat_idx=2)
    finalize_bmesh(bm_dh, "ART16_DockHook_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # 6 Fittings & Ammo casings clustered cleanly for showcase
    f_specs = [
        ("ART17_Fitting_LowOptic", 0.44, 0.05, 0.02, 0),
        ("ART17_Fitting_Reflector", 0.56, 0.05, 0.02, 3),
        ("ART17_Fitting_MuzzleBrake", 0.68, 0.05, 0.02, 1),
        ("ART17_Fitting_WovenSling", 0.44, -0.10, 0.02, 4),
        ("ART17_Fitting_RubberGrip", 0.56, -0.10, 0.02, 5),
        ("ART17_Fitting_PaddedStock", 0.68, -0.10, 0.02, 4),
    ]
    for fname, fx, fy, fz, midx in f_specs:
        bmf = bmesh.new()
        bm_add_beveled_box(bmf, (fx, fy, fz), (0.045, 0.085, 0.036), bevel=0.004, segments=3, mat_idx=midx)
        if "Optic" in fname:
            bm_add_cylinder(bmf, (fx, fy, fz + 0.028), 0.018, 0.018, 0.095, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
            bm_add_cylinder(bmf, (fx, fy + 0.048, fz + 0.028), 0.015, 0.015, 0.006, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
        finalize_bmesh(bmf, f"{fname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # Brass cartridge & spent casing trio
    bm_am = bmesh.new()
    for i, ax in enumerate((-0.06, -0.02, 0.02)):
        bm_add_cylinder(bm_am, (ax, -0.18, 0.008), 0.0055, 0.0052, 0.042, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=7, bevel_cap=0.0005)
        if i < 2:
            bm_add_cylinder(bm_am, (ax, -0.15, 0.008), 0.0038, 0.0008, 0.018, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=8)
    finalize_bmesh(bm_am, "ART17_Ammo_Casings_LOD0", col, materials=mats, smooth=True, auto_uv=True)
    return col


def main() -> None:
    scene = clear_scene()
    root = scene.collection
    mats = _mats()

    weapons = [
        ("s8_breacher", "art03_s8_breacher_rigged.glb", "ART03_S8_", build_s8_breacher(root, mats), -0.95),
        ("p15_sidearm", "art04_p15_sidearm_rigged.glb", "ART04_P15_", build_p15_sidearm(root, mats), -0.58),
        ("service_rifle", "art17_service_rifle_rigged.glb", "ART17_ServiceRifle_", build_service_rifle(root, mats), -0.18),
        ("coil_carbine", "art17_coil_carbine_rigged.glb", "ART17_CoilCarbine_", build_coil_carbine(root, mats), 0.22),
        ("rescue_bow", "art17_rescue_bow_rigged.glb", "ART17_Bow_", build_rescue_bow(root, mats), 0.62),
        ("flare_pistol", "art17_flare_pistol_rigged.glb", "ART17_Flare_", build_flare_pistol(root, mats), 0.98),
    ]

    out_dir = RENDERS_DIR / "phase02" / "armory"
    out_dir.mkdir(parents=True, exist_ok=True)
    summary = {}

    # Export each weapon isolated at origin FIRST + render individual studio hero (hiding other weapons!)
    for wname, glb_name, pfx, (col, arm), lineup_x in weapons:
        for _, _, _, (other_col, _), _ in weapons:
            for o in other_col.objects:
                o.hide_render = (other_col != col)
        _export_isolated_weapon(col, arm, EXPORTS_DIR / glb_name, pfx)
        stats = collection_stats(col)
        summary[wname] = {"glb": f"blender/exports/{glb_name}", "stats": stats}
        mesh_objs = [o for o in col.objects if o.type == "MESH"]
        ctr, sz, _ = compute_bounds_for_objects(mesh_objs)
        render_hdri_view(
            scene,
            out_dir / f"{wname}_hero.png",
            center=ctr,
            size=sz,
            azimuth_deg=-52.0,
            elevation_deg=14.0,
            lens_mm=56.0,
            width=1280,
            height=720,
            samples=28,
            look="studio",
            distance_mult=1.22,
            clean_camera_bg=True,
        )
        # Restore visibility & spread cleanly along X for the armory lineup
        for o in col.objects:
            o.hide_render = False
        arm.location.x = lineup_x
    for _, _, _, (other_col, _), _ in weapons:
        for o in other_col.objects:
            o.hide_render = False

    melee_col = build_melee_and_fittings(root, mats)
    summary["melee_fittings_ammo"] = {"stats": collection_stats(melee_col)}

    # Armory lineup render (hide melee briefly so weapons line up cleanly)
    for o in melee_col.objects:
        o.hide_render = True
    all_w_objs = [o for _, _, _, (col, _), _ in weapons for o in col.objects if o.type == "MESH"]
    ctr, sz, _ = compute_bounds_for_objects(all_w_objs)
    render_hdri_view(
        scene,
        out_dir / "armory_lineup.png",
        center=ctr,
        size=sz,
        azimuth_deg=-24.0,
        elevation_deg=22.0,
        lens_mm=48.0,
        width=1280,
        height=720,
        samples=28,
        look="studio",
        distance_mult=1.18,
        clean_camera_bg=True,
    )

    # Melee & Fittings showcase render
    for _, _, _, (col, _), _ in weapons:
        for o in col.objects:
            o.hide_render = True
    for o in melee_col.objects:
        o.hide_render = False
    m_ctr, m_sz, _ = compute_bounds_for_objects(list(melee_col.objects))
    render_hdri_view(
        scene,
        out_dir / "melee_fittings_ammo.png",
        center=m_ctr,
        size=m_sz,
        azimuth_deg=-22.0,
        elevation_deg=32.0,
        lens_mm=50.0,
        width=1280,
        height=720,
        samples=28,
        look="studio",
        distance_mult=1.22,
        clean_camera_bg=True,
    )

    # Restore all visibility & save master blend
    for _, _, _, (col, _), _ in weapons:
        for o in col.objects:
            o.hide_render = False
    blend_path = MASTERS_DIR / "phase02_weapons_and_rigs.blend"
    save_blend(blend_path)
    write_manifest("phase02_remaining_weapons", {"phase": 2, "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)), "weapons": summary})


if __name__ == "__main__":
    main()
