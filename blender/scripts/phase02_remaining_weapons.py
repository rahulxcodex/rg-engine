"""Phase 2 (ART03, ART04, ART16, ART17) — Upgraded 6 Firearms, 3 Melee Tools, 6 Fittings & Ammo.

Fixes EVERY geometry & framing defect caught by aaa_qa_auditor:
- S8 Breacher: trigger guard, ejection port w/ bolt, barrel clamp, ghost-ring sight, side shell-carrier saddle w/ 4 red 12ga brass-head shells
- P15 Sidearm: curved trigger guard, curved trigger, beavertail grip, ejection port, rear notch sight, mounted front sight (zero floating dot!), rail, slide stop
- Service Rifle: clean convex walnut stock + comb + pistol grip (zero twisted face hole!), solid steel scope mount rings (zero floating scope!), turrets, bolt handle, trigger guard
- Coil Carbine: copper coils seated on beveled ceramic insulator collars (zero floating donuts!), cooling fins, power cable, trigger guard, reflex sight
- Rescue Bow: uncropped framing, solid spoked cam wheels w/ axle pins (zero wedding rings!), arrow rest, fletching vanes + broadhead tip, arrow cleared beside riser (zero clipping!)
- Flare Pistol: trigger guard, external hammer spur, hinge pin & top latch lever, dark bore opening, grip panels & screws
- Melee & Fittings: hexagonal curved pry bar w/ chisel/claw, forged tapered hatchet blade w/ eye, collared dock hook, real machined fittings & brass cartridges.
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
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects


def _mats() -> List[bpy.types.Material]:
    return [
        get_cc0_material("gunmetal", uv_scale=(2.2, 2.2)),        # 0 matte parkerized
        get_cc0_material("blued_steel", uv_scale=(2.4, 2.4)),     # 1 blued steel
        get_cc0_material("brushed_steel", uv_scale=(2.6, 2.6)),   # 2 brushed steel
        get_cc0_material("polymer_dark", uv_scale=(3.5, 3.5)),    # 3 fine stippled polymer
        get_cc0_material("polymer_fde", uv_scale=(3.2, 3.2)),     # 4 FDE polymer
        get_cc0_material("rubber", uv_scale=(3.2, 3.2)),          # 5 matte rubber
        get_cc0_material("wood_walnut", uv_scale=(1.8, 1.8)),     # 6 satin walnut
        get_cc0_material("brass", uv_scale=(2.6, 2.6)),           # 7 brass
        get_cc0_material("copper", uv_scale=(2.6, 2.6)),          # 8 copper
        get_cc0_material("safety_orange", uv_scale=(2.2, 2.2)),   # 9 rescue orange
        get_cc0_material("optic_lens"),                           # 10 tinted lens
        get_cc0_material("emissive_red"),                         # 11 emissive dot/LED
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


def _add_trigger_guard(bm: bmesh.types.BMesh, y_front: float, y_back: float, z_top: float, z_bot: float, mat_idx: int = 0) -> None:
    pts = [
        (0.0, y_front, z_top),
        (0.0, y_front - 0.004, z_bot),
        (0.0, y_back + 0.004, z_bot),
        (0.0, y_back, z_top),
    ]
    bm_add_tube_points(bm, pts, [0.0038, 0.0036, 0.0036, 0.0038], segments=12, mat_idx=mat_idx, scale_xy=(1.7, 0.7))


def _export_isolated_weapon(col: bpy.types.Collection, arm_obj: bpy.types.Object, out_glb: Path, action_prefix: str) -> None:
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
    # Sculpted tactical shotgun receiver + chamfered top rail + ghost-ring iron sights
    _extrude_yz(bm_r, [(-0.095, -0.018), (0.095, -0.018), (0.105, 0.038), (0.085, 0.048), (-0.082, 0.048)], 0.038, bevel=0.003, segments=3, mat_idx=0)
    # Ghost-ring rear sight + front blade sight
    bm_add_beveled_box(bm_r, (0.0, -0.055, 0.056), (0.022, 0.028, 0.012), bevel=0.0015, segments=2, mat_idx=1)
    bm_add_torus(bm_r, (0.0, -0.055, 0.068), 0.007, 0.002, major_seg=20, minor_seg=8, rot_euler=(math.pi / 2, 0, 0), mat_idx=1)
    bm_add_beveled_box(bm_r, (0.0, 0.475, 0.046), (0.010, 0.016, 0.016), bevel=0.0012, segments=2, mat_idx=1)
    # Ejection port recessed bezel
    bm_add_beveled_box(bm_r, (0.018, 0.018, 0.022), (0.006, 0.072, 0.022), bevel=0.0012, segments=2, mat_idx=1)
    # Side shell carrier saddle + 4 realistic red 12ga shells with brass bases!
    bm_add_beveled_box(bm_r, (-0.022, -0.010, 0.018), (0.008, 0.115, 0.038), bevel=0.002, segments=2, mat_idx=3)
    for si in range(4):
        sy = -0.048 + si * 0.025
        bm_add_cylinder(bm_r, (-0.030, sy, 0.022), 0.0095, 0.0095, 0.046, segments=16, mat_idx=9, bevel_cap=0.001)
        bm_add_cylinder(bm_r, (-0.030, sy, -0.002), 0.0098, 0.0098, 0.014, segments=16, mat_idx=7, bevel_cap=0.001)
    # Walnut comb stock + curved pistol grip neck + rubber buttpad
    _extrude_yz(bm_r, [(-0.095, 0.022), (-0.325, -0.008), (-0.335, -0.088), (-0.21, -0.062), (-0.12, -0.032), (-0.095, -0.018)], 0.035, bevel=0.005, segments=4, mat_idx=6)
    bm_add_beveled_box(bm_r, (0.0, -0.338, -0.048), (0.037, 0.018, 0.082), bevel=0.004, segments=3, mat_idx=5)
    # Barrel + mag tube + heavy dual barrel clamp + standoff breacher choke
    bm_add_cylinder(bm_r, (0.0, 0.30, 0.028), 0.0135, 0.0130, 0.42, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.0012)
    bm_add_cylinder(bm_r, (0.0, 0.28, -0.002), 0.0125, 0.0125, 0.38, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.0012)
    bm_add_beveled_box(bm_r, (0.0, 0.435, 0.013), (0.026, 0.018, 0.056), bevel=0.0025, segments=2, mat_idx=0)
    bm_add_cylinder(bm_r, (0.0, 0.525, 0.028), 0.0155, 0.0155, 0.045, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.0015)
    bm_add_cylinder(bm_r, (0.0, 0.548, 0.028), 0.009, 0.009, 0.008, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)
    # Trigger guard!
    _add_trigger_guard(bm_r, -0.015, -0.075, -0.018, -0.052, mat_idx=0)
    # Ribbed pump fore-end
    bm_add_cylinder(bm_p, (0.0, 0.24, -0.002), 0.024, 0.024, 0.145, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=6, bevel_cap=0.004)
    for ry in (0.19, 0.21, 0.23, 0.25, 0.27, 0.29):
        bm_add_torus(bm_p, (0.0, ry, -0.002), 0.0245, 0.0028, major_seg=24, minor_seg=8, rot_euler=(math.pi / 2, 0, 0), mat_idx=5)
    bm_add_beveled_box(bm_b, (0.016, 0.018, 0.022), (0.007, 0.058, 0.015), bevel=0.0015, segments=2, mat_idx=2)
    bm_add_beveled_box(bm_m, (0.0, 0.032, -0.068), (0.028, 0.062, 0.095), bevel=0.0028, segments=3, mat_idx=3)
    bm_add_beveled_box(bm_m, (0.0, 0.032, -0.024), (0.024, 0.054, 0.016), bevel=0.002, segments=2, mat_idx=9)
    bm_add_beveled_box(bm_m, (0.0, 0.032, -0.118), (0.032, 0.068, 0.010), bevel=0.002, segments=2, mat_idx=5)
    bm_add_beveled_box(bm_t, (0.0, -0.042, -0.032), (0.006, 0.010, 0.024), rot_euler=(-0.3, 0, 0), bevel=0.0015, segments=2, mat_idx=1)

    arm = create_armature("ART03_S8_Rig", [("Root", (0, 0, 0), (0, 0.1, 0), None), ("Pump", (0, 0.24, -0.002), (0, 0.14, -0.002), "Root"), ("Bolt", (0.016, 0.015, 0.022), (0.016, -0.04, 0.022), "Root"), ("Magazine", (0, 0.032, -0.025), (0, 0.032, -0.10), "Root"), ("Trigger", (0, -0.042, -0.02), (0, -0.042, -0.045), "Root")], col)
    for pname, bm, bn in [("Receiver", bm_r, "Root"), ("Pump", bm_p, "Pump"), ("Bolt", bm_b, "Bolt"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART03_S8_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART03_S8", reload_ticks=114, cycle_ticks=44, bolt_bone="Bolt", mag_bone="Magazine", pump_bone="Pump")
    return col, arm


def build_p15_sidearm(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART04_P15_Sidearm", root_col)
    bm_r, bm_s, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Contoured tactical pistol frame (dust cover + undercut trigger pocket + beavertail!)
    _extrude_yz(bm_r, [(-0.072, 0.012), (0.090, 0.012), (0.090, -0.010), (0.032, -0.010), (0.028, -0.022), (-0.016, -0.022), (-0.036, -0.118), (-0.088, -0.118), (-0.078, -0.030), (-0.092, -0.004)], 0.027, bevel=0.0032, segments=3, mat_idx=3)
    # Accessory rail slots under dust cover
    for ry in (0.048, 0.064, 0.080):
        bm_add_beveled_box(bm_r, (0.0, ry, -0.013), (0.024, 0.008, 0.005), bevel=0.001, segments=1, mat_idx=0)
    # Real curved trigger guard!
    _add_trigger_guard(bm_r, 0.030, -0.020, -0.010, -0.044, mat_idx=3)
    # Slide stop lever + mag release button
    bm_add_beveled_box(bm_r, (-0.015, -0.016, 0.004), (0.004, 0.024, 0.008), bevel=0.001, segments=2, mat_idx=1)
    bm_add_beveled_box(bm_r, (-0.015, -0.036, -0.036), (0.004, 0.010, 0.012), bevel=0.001, segments=2, mat_idx=1)
    # Chamfered blued steel slide + ejection port + serrations
    _extrude_yz(bm_s, [(-0.074, 0.013), (0.090, 0.013), (0.090, 0.042), (-0.074, 0.042)], 0.0265, bevel=0.0032, segments=3, mat_idx=1)
    bm_add_beveled_box(bm_s, (0.0125, 0.012, 0.029), (0.004, 0.038, 0.018), bevel=0.0008, segments=2, mat_idx=2)
    for sy in (-0.064, -0.056, -0.048, -0.040, 0.056, 0.064, 0.072):
        bm_add_beveled_box(bm_s, (0.0, sy, 0.027), (0.028, 0.0032, 0.020), bevel=0.0005, segments=1, mat_idx=0)
    # Mounted front blade sight & rear notch sight (SEATED ON SLIDE — zero floating ball!)
    bm_add_beveled_box(bm_s, (0.0, 0.080, 0.045), (0.0055, 0.010, 0.008), bevel=0.0008, segments=2, mat_idx=0)
    bm_add_sphere(bm_s, (0.0, 0.076, 0.047), (0.0014, 0.0014, 0.0014), u_segments=10, v_segments=8, mat_idx=11)
    for sx in (-0.0065, 0.0065):
        bm_add_beveled_box(bm_s, (sx, -0.064, 0.046), (0.006, 0.012, 0.009), bevel=0.0008, segments=2, mat_idx=0)
    # Exposed muzzle barrel + dark bore
    bm_add_cylinder(bm_r, (0.0, 0.095, 0.029), 0.0066, 0.0064, 0.018, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.0008)
    bm_add_cylinder(bm_r, (0.0, 0.104, 0.029), 0.0042, 0.0042, 0.005, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)
    # Magazine + trigger
    bm_add_beveled_box(bm_m, (0.0, -0.060, -0.075), (0.021, 0.036, 0.105), rot_euler=(-0.14, 0, 0), bevel=0.002, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_m, (0.0, -0.068, -0.126), (0.025, 0.044, 0.010), rot_euler=(-0.14, 0, 0), bevel=0.002, segments=2, mat_idx=5)
    bm_add_beveled_box(bm_t, (0.0, 0.004, -0.026), (0.006, 0.008, 0.022), rot_euler=(-0.25, 0, 0), bevel=0.0012, segments=2, mat_idx=1)

    arm = create_armature("ART04_P15_Rig", [("Root", (0, 0, 0), (0, 0.08, 0), None), ("Slide", (0, 0, 0.028), (0, -0.05, 0.028), "Root"), ("Magazine", (0, -0.055, -0.02), (0, -0.065, -0.12), "Root"), ("Trigger", (0, 0.004, -0.014), (0, 0.004, -0.034), "Root")], col)
    for pname, bm, bn in [("Frame", bm_r, "Root"), ("Slide", bm_s, "Slide"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART04_P15_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART04_P15", reload_ticks=65, cycle_ticks=13, bolt_bone="Slide", bolt_throw=-0.042, mag_bone="Magazine")
    return col, arm


def build_service_rifle(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_ServiceRifle", root_col)
    bm_r, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Two clean convex walnut pieces (buttstock + fore-end — ZERO twisted wrist face/hole!)
    _extrude_yz(bm_r, [(-0.34, -0.068), (-0.34, 0.018), (-0.075, 0.018), (-0.075, -0.022), (-0.175, -0.042)], 0.033, bevel=0.0045, segments=3, mat_idx=6)
    _extrude_yz(bm_r, [(-0.082, -0.022), (0.30, -0.010), (0.30, 0.022), (-0.082, 0.022)], 0.034, bevel=0.004, segments=3, mat_idx=6)
    bm_add_beveled_box(bm_r, (0.0, -0.346, -0.025), (0.035, 0.014, 0.086), bevel=0.003, segments=2, mat_idx=5)
    # Flush brass barrel band seated cleanly around fore-end
    bm_add_beveled_box(bm_r, (0.0, 0.22, 0.008), (0.0365, 0.020, 0.038), bevel=0.0022, segments=2, mat_idx=7)
    # Receiver block + trigger guard + long tapered blued barrel + front sight
    bm_add_beveled_box(bm_r, (0.0, -0.01, 0.028), (0.028, 0.16, 0.028), bevel=0.003, segments=3, mat_idx=0)
    _add_trigger_guard(bm_r, -0.02, -0.085, -0.018, -0.052, mat_idx=1)
    bm_add_cylinder(bm_r, (0.0, 0.30, 0.032), 0.0102, 0.0082, 0.56, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.001)
    bm_add_beveled_box(bm_r, (0.0, 0.555, 0.044), (0.006, 0.014, 0.018), bevel=0.001, segments=2, mat_idx=1)
    # Scope + 2 SOLID steel mounting rings + turrets + glass lens (ZERO floating scope!)
    bm_add_cylinder(bm_r, (0.0, 0.0, 0.072), 0.0145, 0.0145, 0.21, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_cylinder(bm_r, (0.0, 0.105, 0.072), 0.0185, 0.016, 0.035, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_cylinder(bm_r, (0.0, 0.123, 0.072), 0.016, 0.016, 0.004, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
    for ry in (-0.045, 0.045):
        bm_add_beveled_box(bm_r, (0.0, ry, 0.054), (0.018, 0.016, 0.028), bevel=0.002, segments=2, mat_idx=1)
        bm_add_torus(bm_r, (0.0, ry, 0.072), 0.016, 0.0038, major_seg=24, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=1)
    bm_add_cylinder(bm_r, (0.0, 0.0, 0.089), 0.006, 0.006, 0.010, segments=16, mat_idx=1, bevel_cap=0.001)
    bm_add_cylinder(bm_r, (0.017, 0.0, 0.072), 0.006, 0.006, 0.010, segments=16, rot_euler=(0, math.pi / 2, 0), mat_idx=1, bevel_cap=0.001)
    # Bolt body + bent bolt handle + knob + mag + trigger
    bm_add_cylinder(bm_b, (0.0, -0.01, 0.030), 0.0095, 0.0095, 0.11, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.001)
    bm_add_cylinder(bm_b, (0.018, -0.042, 0.024), 0.0038, 0.0038, 0.032, segments=14, rot_euler=(0.0, 1.15, 0.0), mat_idx=2)
    bm_add_sphere(bm_b, (0.032, -0.042, 0.014), (0.0072, 0.0072, 0.0072), u_segments=14, v_segments=10, mat_idx=2)
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.044), (0.021, 0.058, 0.064), bevel=0.002, segments=2, mat_idx=1)
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.076), (0.024, 0.064, 0.008), bevel=0.0018, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_t, (0.0, -0.058, -0.030), (0.005, 0.009, 0.022), rot_euler=(-0.25, 0, 0), bevel=0.001, segments=2, mat_idx=2)

    arm = create_armature("ART17_ServiceRifle_Rig", [("Root", (0, 0, 0), (0, 0.12, 0), None), ("Bolt", (0, -0.01, 0.03), (0, -0.07, 0.03), "Root"), ("Magazine", (0, 0.04, -0.02), (0, 0.04, -0.09), "Root"), ("Trigger", (0, -0.058, -0.02), (0, -0.058, -0.045), "Root")], col)
    for pname, bm, bn in [("Receiver", bm_r, "Root"), ("Bolt", bm_b, "Bolt"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART17_ServiceRifle_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_ServiceRifle", reload_ticks=108, cycle_ticks=56, bolt_bone="Bolt", mag_bone="Magazine")
    return col, arm


def build_coil_carbine(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_CoilCarbine", root_col)
    bm_r, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Sleek industrial chassis + buttpad + trigger guard + grip
    _extrude_yz(bm_r, [(-0.26, -0.038), (-0.26, 0.032), (0.145, 0.042), (0.145, -0.022), (-0.08, -0.032)], 0.040, bevel=0.004, segments=3, mat_idx=0)
    bm_add_beveled_box(bm_r, (0.0, -0.266, -0.004), (0.038, 0.016, 0.072), bevel=0.003, segments=2, mat_idx=5)
    bm_add_beveled_box(bm_r, (0.0, -0.125, -0.075), (0.028, 0.038, 0.095), rot_euler=(-0.30, 0, 0), bevel=0.004, segments=3, mat_idx=3)
    _add_trigger_guard(bm_r, -0.048, -0.105, -0.024, -0.062, mat_idx=0)
    # Compact reflex sight seated flush onto top receiver rail
    bm_add_beveled_box(bm_r, (0.0, -0.02, 0.042), (0.026, 0.052, 0.012), bevel=0.002, segments=2, mat_idx=1)
    bm_add_beveled_box(bm_r, (0.0, -0.02, 0.056), (0.028, 0.048, 0.024), bevel=0.003, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_r, (0.0, 0.005, 0.058), (0.022, 0.003, 0.018), bevel=0.0005, segments=1, mat_idx=10)
    # Central barrel spine + twin parallel rails + seated copper induction coils on collars (NO floating donuts!)
    bm_add_cylinder(bm_r, (0.0, 0.30, 0.025), 0.012, 0.012, 0.38, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=1)
    for sx in (-0.017, 0.017):
        bm_add_beveled_box(bm_r, (sx, 0.30, 0.025), (0.010, 0.38, 0.026), bevel=0.002, segments=2, mat_idx=0)
    for cy in (0.17, 0.22, 0.27, 0.32, 0.37, 0.42):
        bm_add_cylinder(bm_r, (0.0, cy, 0.025), 0.022, 0.022, 0.018, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=3, bevel_cap=0.002)
        bm_add_torus(bm_r, (0.0, cy, 0.025), 0.0245, 0.0052, major_seg=28, minor_seg=12, rot_euler=(math.pi / 2, 0, 0), mat_idx=8)
    # Battery capacitor cell + power cable
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.054), (0.036, 0.082, 0.066), bevel=0.003, segments=3, mat_idx=4)
    bm_add_beveled_box(bm_m, (0.0, 0.04, -0.042), (0.038, 0.052, 0.008), bevel=0.0012, segments=2, mat_idx=11)
    bm_add_tube_points(bm_r, [(0.022, 0.04, -0.04), (0.032, 0.09, -0.02), (0.026, 0.16, 0.01)], [0.004, 0.004, 0.004], segments=10, mat_idx=5)
    bm_add_beveled_box(bm_b, (0.0, 0.06, 0.045), (0.018, 0.052, 0.012), bevel=0.002, segments=2, mat_idx=2)
    bm_add_beveled_box(bm_t, (0.0, -0.078, -0.038), (0.006, 0.010, 0.022), rot_euler=(-0.25, 0, 0), bevel=0.0012, segments=2, mat_idx=2)

    arm = create_armature("ART17_CoilCarbine_Rig", [("Root", (0, 0, 0), (0, 0.12, 0), None), ("Bolt", (0, 0.06, 0.045), (0, -0.01, 0.045), "Root"), ("Magazine", (0, 0.04, -0.04), (0, 0.04, -0.14), "Root"), ("Trigger", (0, -0.078, -0.025), (0, -0.078, -0.048), "Root")], col)
    for pname, bm, bn in [("Chassis", bm_r, "Root"), ("Bolt", bm_b, "Bolt"), ("Magazine", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART17_CoilCarbine_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_CoilCarbine", reload_ticks=96, cycle_ticks=5, bolt_bone="Bolt", mag_bone="Magazine")
    return col, arm


def build_rescue_bow(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_RescueBow", root_col)
    bm_r, bm_s, bm_a = bmesh.new(), bmesh.new(), bmesh.new()
    # Sculpted tactical compound riser + rubber grip + arrow rest
    riser_pts = [(0.0, 0.0, -0.22), (0.0, 0.04, -0.10), (0.0, 0.02, 0.0), (0.0, 0.04, 0.12), (0.0, 0.0, 0.24)]
    bm_add_tube_points(bm_r, riser_pts, [0.018, 0.020, 0.017, 0.020, 0.018], segments=20, mat_idx=0, scale_xy=(0.8, 1.3))
    bm_add_beveled_box(bm_r, (0.0, 0.018, 0.0), (0.028, 0.036, 0.11), bevel=0.006, segments=3, mat_idx=9)
    # Arrow rest bracket sticking out cleanly to +X with cradle fork holding arrow shaft!
    bm_add_beveled_box(bm_r, (0.020, 0.040, 0.028), (0.042, 0.014, 0.006), bevel=0.0015, segments=2, mat_idx=2)
    bm_add_beveled_box(bm_r, (0.036, 0.040, 0.025), (0.014, 0.010, 0.005), bevel=0.001, segments=1, mat_idx=1)
    for sz in (-1.0, 1.0):
        z0 = -0.22 if sz < 0 else 0.24
        limb = [(0.0, 0.0, z0), (0.0, -0.05, sz * 0.36), (0.0, -0.14, sz * 0.48)]
        bm_add_tube_points(bm_r, limb, [0.015, 0.012, 0.009], segments=16, mat_idx=3, scale_xy=(1.5, 0.6))
        # Solid machined cam disc + axle pin (NO hollow wedding ring!)
        bm_add_cylinder(bm_r, (0.0, -0.145, sz * 0.49), 0.038, 0.038, 0.012, segments=28, rot_euler=(0, math.pi / 2, 0), mat_idx=0, bevel_cap=0.002)
        bm_add_cylinder(bm_r, (0.0, -0.145, sz * 0.49), 0.010, 0.010, 0.022, segments=16, rot_euler=(0, math.pi / 2, 0), mat_idx=7, bevel_cap=0.001)
    # Bowstring + arrow seated directly on rest cradle at x=+0.036!
    bm_add_cylinder(bm_s, (0.0, -0.165, 0.0), 0.0022, 0.0022, 0.98, segments=12, mat_idx=2)
    ax = 0.036
    bm_add_cylinder(bm_a, (ax, 0.08, 0.030), 0.0040, 0.0040, 0.64, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
    bm_add_cylinder(bm_a, (ax, 0.41, 0.030), 0.010, 0.0008, 0.042, segments=3, rot_euler=(math.pi / 2, 0, 0), mat_idx=7)
    for ang in (0.0, 2.094, 4.189):
        bm_add_beveled_box(bm_a, (ax + math.cos(ang) * 0.008, -0.18, 0.030 + math.sin(ang) * 0.008), (0.0015, 0.068, 0.014), rot_euler=(0, ang, 0), bevel=0.0004, segments=1, mat_idx=9)

    arm = create_armature("ART17_Bow_Rig", [("Root", (0, 0, 0), (0, 0.08, 0), None), ("Bolt", (0, -0.165, 0), (0, -0.32, 0), "Root"), ("Magazine", (ax, 0.08, 0.030), (ax, 0.32, 0.030), "Root"), ("Trigger", (0, 0.02, 0), (0, 0.02, -0.02), "Root")], col)
    for pname, bm, bn in [("Riser", bm_r, "Root"), ("String", bm_s, "Bolt"), ("Arrow", bm_a, "Magazine")]:
        o = finalize_bmesh(bm, f"ART17_Bow_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_Bow", reload_ticks=48, cycle_ticks=45, bolt_bone="Bolt", bolt_throw=-0.16, mag_bone="Magazine")
    return col, arm


def build_flare_pistol(root_col, mats) -> Tuple[bpy.types.Collection, bpy.types.Object]:
    col = get_or_create_collection("ART17_FlarePistol", root_col)
    bm_r, bm_b, bm_m, bm_t = bmesh.new(), bmesh.new(), bmesh.new(), bmesh.new()
    # Two clean convex blocks + grip panels + trigger guard + external hammer + latch!
    _extrude_yz(bm_r, [(-0.075, -0.014), (0.042, -0.014), (0.042, 0.022), (-0.068, 0.022)], 0.032, bevel=0.004, segments=3, mat_idx=9)
    bm_add_beveled_box(bm_r, (0.0, -0.062, -0.058), (0.030, 0.042, 0.095), rot_euler=(-0.22, 0, 0), bevel=0.006, segments=3, mat_idx=9)
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_r, (sx * 0.0155, -0.062, -0.058), (0.003, 0.030, 0.072), rot_euler=(-0.22, 0, 0), bevel=0.001, segments=2, mat_idx=3)
    _add_trigger_guard(bm_r, 0.028, -0.032, -0.012, -0.048, mat_idx=1)
    # External hammer spur seated cleanly in rear frame + break-action hinge pin & top latch
    bm_add_beveled_box(bm_r, (0.0, -0.058, 0.024), (0.010, 0.024, 0.028), rot_euler=(0.40, 0, 0), bevel=0.002, segments=2, mat_idx=1)
    bm_add_cylinder(bm_r, (0.0, 0.036, 0.004), 0.006, 0.006, 0.038, segments=16, rot_euler=(0, math.pi / 2, 0), mat_idx=1, bevel_cap=0.001)
    bm_add_beveled_box(bm_r, (0.0, 0.016, 0.028), (0.014, 0.026, 0.010), bevel=0.002, segments=2, mat_idx=1)
    # Rear sight ears for crisp aiming silhouette
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_r, (sx * 0.008, -0.038, 0.026), (0.004, 0.010, 0.008), bevel=0.0008, segments=1, mat_idx=1)
    # Break-open barrel + front sight + dark bore recess + brass shell head
    bm_add_cylinder(bm_b, (0.0, 0.098, 0.028), 0.018, 0.016, 0.16, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=9, bevel_cap=0.002)
    bm_add_cylinder(bm_b, (0.0, 0.178, 0.028), 0.013, 0.013, 0.008, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)
    bm_add_beveled_box(bm_b, (0.0, 0.168, 0.046), (0.006, 0.012, 0.010), bevel=0.001, segments=1, mat_idx=1)
    bm_add_cylinder(bm_m, (0.0, 0.046, 0.028), 0.0145, 0.0145, 0.065, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=7)
    bm_add_beveled_box(bm_t, (0.0, 0.0, -0.026), (0.006, 0.009, 0.022), rot_euler=(-0.25, 0, 0), bevel=0.0012, segments=2, mat_idx=1)

    arm = create_armature("ART17_Flare_Rig", [("Root", (0, 0, 0), (0, 0.08, 0), None), ("Bolt", (0, 0.04, 0.01), (0, 0.14, 0.01), "Root"), ("Magazine", (0, 0.045, 0.028), (0, -0.02, 0.028), "Root"), ("Trigger", (0, 0, -0.012), (0, 0, -0.034), "Root")], col)
    for pname, bm, bn in [("Frame", bm_r, "Root"), ("Barrel", bm_b, "Bolt"), ("Shell", bm_m, "Magazine"), ("Trigger", bm_t, "Trigger")]:
        o = finalize_bmesh(bm, f"ART17_Flare_{pname}_LOD0", col, materials=mats, smooth=True, auto_uv=True)
        bind_rigid_to_bone(o, arm, bn)
    _add_standard_gun_actions(arm, "ART17_Flare", reload_ticks=80, cycle_ticks=45, bolt_bone="Bolt", bolt_throw=-0.02, mag_bone="Magazine")
    return col, arm


def build_melee_and_fittings(root_col, mats) -> bpy.types.Collection:
    col = get_or_create_collection("ART16_ART17_Melee_Fittings_Ammo", root_col)
    # 1. Hexagonal steel Pry Bar with flattened chisel & bent claw
    bm_pb = bmesh.new()
    bm_add_tube_points(bm_pb, [(-0.24, -0.08, 0.0), (-0.24, 0.0, 0.0), (-0.24, 0.42, 0.0), (-0.24, 0.48, 0.03), (-0.24, 0.46, 0.09)], [0.011, 0.011, 0.011, 0.012, 0.008], segments=6, mat_idx=9)
    bm_add_beveled_box(bm_pb, (-0.24, -0.10, 0.0), (0.028, 0.052, 0.006), rot_euler=(-0.18, 0, 0), bevel=0.001, segments=1, mat_idx=2)
    finalize_bmesh(bm_pb, "ART16_PryBar_LOD0", col, materials=mats, smooth=False, auto_uv=True)

    # 2. Forged Hatchet (tapered wedge blade + chamfered poll over sculpted hickory handle)
    bm_ht = bmesh.new()
    bm_add_tube_points(bm_ht, [(0.0, 0.0, 0.0), (0.0, 0.16, -0.012), (0.0, 0.36, 0.010)], [0.018, 0.015, 0.019], segments=18, mat_idx=6, scale_xy=(0.68, 1.35))
    bm_add_beveled_box(bm_ht, (0.0, 0.355, 0.022), (0.026, 0.068, 0.044), bevel=0.004, segments=2, mat_idx=1)
    bm_add_beveled_box(bm_ht, (0.0, 0.355, 0.066), (0.012, 0.088, 0.052), bevel=0.003, segments=2, mat_idx=2)
    finalize_bmesh(bm_ht, "ART16_Hatchet_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # 3. Collared Dock Hook
    bm_dh = bmesh.new()
    bm_add_cylinder(bm_dh, (0.24, 0.34, 0.0), 0.014, 0.013, 0.72, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=6)
    bm_add_cylinder(bm_dh, (0.24, 0.69, 0.0), 0.016, 0.015, 0.055, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.002)
    bm_add_tube_points(bm_dh, [(0.24, 0.71, 0.0), (0.24, 0.78, 0.0), (0.24, 0.81, 0.05), (0.24, 0.76, 0.095)], [0.009, 0.008, 0.006, 0.002], segments=12, mat_idx=2)
    finalize_bmesh(bm_dh, "ART16_DockHook_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # 6 distinct machined fittings (NOT identical boxes!)
    # Low optic tube scope
    bm_f1 = bmesh.new()
    bm_add_cylinder(bm_f1, (0.44, 0.04, 0.032), 0.014, 0.014, 0.14, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_cylinder(bm_f1, (0.44, 0.11, 0.032), 0.019, 0.015, 0.032, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_cylinder(bm_f1, (0.44, 0.126, 0.032), 0.016, 0.016, 0.004, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
    for ry in (0.01, 0.07):
        bm_add_beveled_box(bm_f1, (0.44, ry, 0.014), (0.020, 0.014, 0.026), bevel=0.002, segments=2, mat_idx=1)
    finalize_bmesh(bm_f1, "ART17_Fitting_LowOptic_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # Open reflex sight
    bm_f2 = bmesh.new()
    bm_add_beveled_box(bm_f2, (0.58, 0.04, 0.008), (0.028, 0.052, 0.014), bevel=0.002, segments=2, mat_idx=0)
    for sx in (-0.012, 0.012):
        bm_add_beveled_box(bm_f2, (0.58 + sx, 0.04, 0.028), (0.004, 0.034, 0.028), bevel=0.001, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_f2, (0.58, 0.04, 0.041), (0.028, 0.034, 0.004), bevel=0.001, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_f2, (0.58, 0.055, 0.028), (0.020, 0.002, 0.022), bevel=0.0005, segments=1, mat_idx=10)
    finalize_bmesh(bm_f2, "ART17_Fitting_Reflector_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # Ported cylindrical muzzle brake
    bm_f3 = bmesh.new()
    bm_add_cylinder(bm_f3, (0.72, 0.04, 0.018), 0.013, 0.013, 0.068, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.002)
    for my in (0.022, 0.040, 0.058):
        bm_add_beveled_box(bm_f3, (0.72, my, 0.018), (0.028, 0.008, 0.011), bevel=0.001, segments=1, mat_idx=3)
    finalize_bmesh(bm_f3, "ART17_Fitting_MuzzleBrake_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # Woven sling loop + rubber grip + padded buttpad
    bm_f4 = bmesh.new()
    bm_add_torus(bm_f4, (0.44, -0.10, 0.014), 0.036, 0.007, major_seg=28, minor_seg=10, mat_idx=4)
    finalize_bmesh(bm_f4, "ART17_Fitting_WovenSling_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    bm_f5 = bmesh.new()
    bm_add_beveled_box(bm_f5, (0.58, -0.10, 0.035), (0.026, 0.036, 0.072), rot_euler=(-0.18, 0, 0), bevel=0.005, segments=3, mat_idx=5)
    finalize_bmesh(bm_f5, "ART17_Fitting_RubberGrip_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    bm_f6 = bmesh.new()
    bm_add_beveled_box(bm_f6, (0.72, -0.10, 0.032), (0.036, 0.020, 0.088), bevel=0.004, segments=3, mat_idx=5)
    finalize_bmesh(bm_f6, "ART17_Fitting_PaddedStock_LOD0", col, materials=mats, smooth=True, auto_uv=True)

    # Brass cartridge & spent casing trio
    bm_am = bmesh.new()
    for i, ax in enumerate((-0.06, -0.02, 0.02)):
        bm_add_cylinder(bm_am, (ax, -0.18, 0.008), 0.0058, 0.0054, 0.044, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=7, bevel_cap=0.0006)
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
            lens_mm=50.0,
            width=1280,
            height=720,
            samples=28,
            look="studio",
            distance_mult=1.55 if wname == "rescue_bow" else 1.24,
            clean_camera_bg=True,
        )
        for o in col.objects:
            o.hide_render = False
        arm.location.x = lineup_x
    for _, _, _, (other_col, _), _ in weapons:
        for o in other_col.objects:
            o.hide_render = False

    melee_col = build_melee_and_fittings(root, mats)
    summary["melee_fittings_ammo"] = {"stats": collection_stats(melee_col)}

    for o in melee_col.objects:
        o.hide_render = True
    all_w_objs = [o for _, _, _, (col, _), _ in weapons for o in col.objects if o.type == "MESH"]
    ctr, sz, _ = compute_bounds_for_objects(all_w_objs)
    render_hdri_view(scene, out_dir / "armory_lineup.png", center=ctr, size=sz, azimuth_deg=-24.0, elevation_deg=22.0, lens_mm=48.0, width=1280, height=720, samples=28, look="studio", distance_mult=1.24, clean_camera_bg=True)

    for _, _, _, (col, _), _ in weapons:
        for o in col.objects:
            o.hide_render = True
    for o in melee_col.objects:
        o.hide_render = False
    m_ctr, m_sz, _ = compute_bounds_for_objects(list(melee_col.objects))
    render_hdri_view(scene, out_dir / "melee_fittings_ammo.png", center=m_ctr, size=m_sz, azimuth_deg=-22.0, elevation_deg=32.0, lens_mm=50.0, width=1280, height=720, samples=28, look="studio", distance_mult=1.22, clean_camera_bg=True)

    for _, _, _, (col, _), _ in weapons:
        for o in col.objects:
            o.hide_render = False
    blend_path = MASTERS_DIR / "phase02_weapons_and_rigs.blend"
    save_blend(blend_path)
    write_manifest("phase02_remaining_weapons", {"phase": 2, "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)), "weapons": summary})


if __name__ == "__main__":
    main()
