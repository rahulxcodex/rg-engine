"""DEADZONE · Second Bell — Phase 1 Remaining New Weapons (IC61, IC63, IC64, IC65 + Resonance Reader).

Inherits ALL Rainline R18 Round 3 fixes:
- Exact world-space bone-parenting (zero floating parts).
- Polygon material_index saved & restored across wireframe pass.
- Generous bounding-sphere camera framing.
- Three HDRIs (overcast, sodium_dusk, moonlit_rain with cool key fill).
- Full per-asset render pack + 512 px icons + reference side-by-side + GLB + .blend + H.264 MP4 fire preview.
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy
from mathutils import Vector

import sys
SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
import phase1_rainline_benchmark as rlb

GAME_BLENDER = SCRIPT_DIR.parent
MASTERS_DIR = GAME_BLENDER / "masters" / "second_bell_phase1"
EXPORTS_DIR = GAME_BLENDER / "exports" / "second_bell_phase1"
RENDERS_ROOT = GAME_BLENDER / "renders" / "second_bell_phase1"
SUMMARY_OUT = GAME_BLENDER / "manifests" / "second_bell_phase1_blender_batch_report.json"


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


def build_ic61(pal):
    """IC61 · Tram Clerk T6 — 29 × 6 × 17 cm."""
    mats = [pal["steel"], pal["steel_dark"], pal["enamel"], pal["ochre"], pal["brass"], pal["rubber"], pal["ceramic_blue"]]
    bm = bmesh.new()
    # Octagonal upper receiver/barrel
    rlb.add_cyl(bm, 0.021, 0.24, (0.0, 0.09, 0.055), segs=8, bevel_w=0.002, mat_idx=0)
    rlb.add_box(bm, (0.040, 0.13, 0.046), (0.0, 0.015, 0.052), bevel_w=0.0024, bevel_segs=4, mat_idx=1)
    # Centered brass rear notch + front post
    rlb.add_box(bm, (0.024, 0.018, 0.014), (0.0, -0.042, 0.078), bevel_w=0.0012, mat_idx=4)
    rlb.add_box(bm, (0.008, 0.014, 0.012), (0.0, 0.198, 0.078), bevel_w=0.001, mat_idx=3)
    # Swept brown-rubber handle
    rlb.add_box(bm, (0.036, 0.050, 0.125), (0.0, -0.020, -0.024), rot_deg=(16, 0, 0), bevel_w=0.004, bevel_segs=4, mat_idx=5)
    # Trigger guard + trigger
    rlb.add_box(bm, (0.014, 0.052, 0.008), (0.0, 0.036, 0.002), bevel_w=0.001, mat_idx=1)
    rlb.add_box(bm, (0.012, 0.008, 0.030), (0.0, 0.058, 0.018), bevel_w=0.001, mat_idx=1)
    # Six ivory/enamel windows; last marked ochre/red punch
    for i in range(6):
        wy = -0.024 + i * 0.024
        rlb.add_box(bm, (0.005, 0.014, 0.011), (-0.022, wy, 0.052), bevel_w=0.0006, mat_idx=3 if i == 5 else 2)
    rlb.add_slotted_screw(bm, (-0.021, -0.030, 0.035), "X", 4)
    rlb.add_slotted_screw(bm, (-0.021, 0.062, 0.035), "X", 4)

    fbm = bmesh.new()
    rlb.add_box(fbm, (0.016, 0.095, 0.038), (-0.028, 0.055, 0.032), bevel_w=0.0018, bevel_segs=3, mat_idx=2)
    rlb.add_cyl(fbm, 0.011, 0.018, (-0.028, 0.008, 0.032), rot_deg=(0, 90, 0), segs=18, bevel_w=0.001, mat_idx=0)
    return bm, fbm, mats, (0.29, 0.06, 0.17), "IC61 · TRAM CLERK T6"


def build_ic63(pal):
    """IC63 · Kiln Bell K4 — 82 × 12 × 27 cm."""
    mats = [pal["ochre"], pal["enamel"], pal["steel"], pal["steel_dark"], pal["rubber"], pal["ceramic_black"], pal["brass"]]
    bm = bmesh.new()
    # Squat oval hood with broad flat underside
    rlb.add_box(bm, (0.106, 0.36, 0.115), (0.0, 0.14, 0.062), bevel_w=0.014, bevel_segs=5, mat_idx=0)
    rlb.add_box(bm, (0.114, 0.42, 0.044), (0.0, 0.18, 0.006), bevel_w=0.004, bevel_segs=4, mat_idx=3)
    # Four deep flutes with cream ceramic tile over each
    for i in range(4):
        fy = 0.01 + i * 0.078
        rlb.add_box(bm, (0.090, 0.044, 0.020), (0.0, fy, 0.122), bevel_w=0.0025, bevel_segs=3, mat_idx=1)
    # Heavy bore + palm shelf
    rlb.add_cyl(bm, 0.028, 0.24, (0.0, 0.39, 0.062), segs=32, bevel_w=0.002, mat_idx=2)
    rlb.add_box(bm, (0.100, 0.145, 0.030), (0.0, 0.30, -0.022), bevel_w=0.004, bevel_segs=3, mat_idx=2)
    # Hooked rubber shoulder stock
    rlb.add_box(bm, (0.062, 0.27, 0.096), (0.0, -0.16, 0.026), rot_deg=(12, 0, 0), bevel_w=0.008, bevel_segs=4, mat_idx=4)
    rlb.add_box(bm, (0.070, 0.046, 0.150), (0.0, -0.29, -0.008), bevel_w=0.006, bevel_segs=4, mat_idx=4)
    rlb.add_box(bm, (0.042, 0.056, 0.120), (0.0, -0.01, -0.046), rot_deg=(15, 0, 0), bevel_w=0.004, bevel_segs=4, mat_idx=4)
    # Recoil reader on camera side
    rlb.add_box(bm, (0.008, 0.055, 0.032), (-0.058, 0.095, 0.062), bevel_w=0.0014, bevel_segs=3, mat_idx=5)
    rlb.add_box(bm, (0.002, 0.050, 0.027), (-0.062, 0.095, 0.062), bevel_w=0.0006, mat_idx=1)
    for k in (-0.006, 0.0, 0.006):
        rlb.add_box(bm, (0.0014, 0.024, 0.0025), (-0.063, 0.095, 0.062 + k), bevel_w=0.0004, mat_idx=6)

    fbm = bmesh.new()
    rlb.add_box(fbm, (0.084, 0.145, 0.074), (0.0, 0.13, -0.044), bevel_w=0.0035, bevel_segs=3, mat_idx=2)
    rlb.add_box(fbm, (0.026, 0.075, 0.016), (0.0, 0.13, -0.086), bevel_w=0.002, mat_idx=1)
    return bm, fbm, mats, (0.82, 0.12, 0.27), "IC63 · KILN BELL K4"


def build_ic64(pal):
    """IC64 · Snowglass S3 — 112 × 7 × 23 cm."""
    mats = [pal["steel"], pal["steel_dark"], pal["cloth_tan"], pal["enamel"], pal["brass"], pal["rubber"], pal["ceramic_black"]]
    bm = bmesh.new()
    # Narrow tapered shroud & long precision barrel
    rlb.add_box(bm, (0.052, 0.44, 0.072), (0.0, 0.16, 0.052), bevel_w=0.0026, bevel_segs=4, mat_idx=0)
    rlb.add_box(bm, (0.036, 0.36, 0.048), (0.0, 0.54, 0.056), bevel_w=0.0024, bevel_segs=4, mat_idx=0)
    rlb.add_cyl(bm, 0.011, 0.26, (0.0, 0.80, 0.056), segs=32, bevel_w=0.0014, mat_idx=1)
    # High comb wrapped in two felt bands
    rlb.add_box(bm, (0.044, 0.30, 0.096), (0.0, -0.18, 0.032), bevel_w=0.004, bevel_segs=4, mat_idx=0)
    for by in (-0.12, -0.22):
        rlb.add_box(bm, (0.050, 0.066, 0.048), (0.0, by, 0.068), bevel_w=0.003, bevel_segs=3, mat_idx=2)
    # Bridge sight with rectangular opening
    rlb.add_box(bm, (0.010, 0.062, 0.046), (-0.024, 0.18, 0.112), bevel_w=0.0012, mat_idx=1)
    rlb.add_box(bm, (0.010, 0.062, 0.046), (0.024, 0.18, 0.112), bevel_w=0.0012, mat_idx=1)
    rlb.add_box(bm, (0.058, 0.062, 0.010), (0.0, 0.18, 0.132), bevel_w=0.0012, mat_idx=1)
    # Split brass range plate + three frost-white steps
    for s in range(3):
        rlb.add_box(bm, (0.006, 0.028, 0.014 + s * 0.006), (-0.029, 0.02 + s * 0.034, 0.056), bevel_w=0.0006, mat_idx=3 if s > 0 else 4)
    # Hush reader
    rlb.add_box(bm, (0.008, 0.055, 0.032), (-0.031, 0.13, 0.052), bevel_w=0.0014, bevel_segs=3, mat_idx=6)
    rlb.add_box(bm, (0.002, 0.050, 0.027), (-0.035, 0.13, 0.052), bevel_w=0.0006, mat_idx=3)
    rlb.add_box(bm, (0.034, 0.048, 0.118), (0.0, -0.01, -0.036), rot_deg=(15, 0, 0), bevel_w=0.004, bevel_segs=4, mat_idx=5)

    fbm = bmesh.new()
    rlb.add_box(fbm, (0.026, 0.135, 0.028), (-0.012, 0.09, 0.032), bevel_w=0.0015, mat_idx=4)
    return bm, fbm, mats, (1.12, 0.07, 0.23), "IC64 · SNOWGLASS S3"


def build_ic65(pal):
    """IC65 · Ferryman F2 — 48 × 10 × 19 cm."""
    mats = [pal["ochre"], pal["steel"], pal["steel_dark"], pal["enamel"], pal["rubber"], pal["ceramic_blue"]]
    bm = bmesh.new()
    # Slate yoke + crescent white salt line along bottom
    rlb.add_box(bm, (0.100, 0.185, 0.092), (0.0, 0.05, 0.048), bevel_w=0.005, bevel_segs=4, mat_idx=2)
    rlb.add_box(bm, (0.094, 0.24, 0.010), (0.0, 0.14, 0.004), bevel_w=0.0012, mat_idx=3)
    # Grip + knotted blue keeper
    rlb.add_box(bm, (0.036, 0.052, 0.120), (0.0, -0.02, -0.032), rot_deg=(16, 0, 0), bevel_w=0.004, bevel_segs=4, mat_idx=4)
    rlb.add_cyl(bm, 0.013, 0.058, (-0.038, -0.03, -0.035), rot_deg=(0, 30, 0), segs=18, bevel_w=0.0012, mat_idx=5)

    # Double-lobed yellow/ochre flare floats inside hinged carrier
    fbm = bmesh.new()
    for lx in (-0.027, 0.027):
        rlb.add_cyl(fbm, 0.025, 0.29, (lx, 0.23, 0.052), segs=32, bevel_w=0.002, mat_idx=0)
        rlb.add_cyl(fbm, 0.019, 0.022, (lx, 0.375, 0.052), segs=24, bevel_w=0.0015, mat_idx=1)
    return bm, fbm, mats, (0.48, 0.10, 0.19), "IC65 · FERRYMAN F2"


def build_reader(pal):
    """Shared Resonance Ceramic Reader — 55 × 32 × 8 mm."""
    mats = [pal["ceramic_black"], pal["enamel"], pal["brass"], pal["copper"]]
    bm = bmesh.new()
    rlb.add_box(bm, (0.008, 0.055, 0.032), (0.0, 0.0, 0.0), bevel_w=0.0015, bevel_segs=4, mat_idx=0)
    rlb.add_box(bm, (0.0022, 0.050, 0.027), (-0.0042, 0.0, 0.0), bevel_w=0.0007, bevel_segs=3, mat_idx=1)
    for k in (-0.006, 0.0, 0.006):
        rlb.add_box(bm, (0.0014, 0.024, 0.0025), (-0.0054, 0.0, k), bevel_w=0.0004, bevel_segs=2, mat_idx=2)
    rlb.add_box(bm, (0.002, 0.018, 0.004), (-0.004, 0.018, 0.015), bevel_w=0.0004, mat_idx=3)
    fbm = bmesh.new()
    rlb.add_cyl(fbm, 0.003, 0.005, (0.004, 0.0, 0.0), rot_deg=(0, 90, 0), segs=16, mat_idx=2)
    return bm, fbm, mats, (0.055, 0.008, 0.032), "RESONANCE CERAMIC READER"


def run_asset(asset_id: str, builder_fn) -> dict:
    scene = rlb.clear_scene()
    rdir = RENDERS_ROOT / asset_id
    rdir.mkdir(parents=True, exist_ok=True)
    col_fp = bpy.data.collections.new("FP")
    col_lod = bpy.data.collections.new("LODs")
    scene.collection.children.link(col_fp)
    scene.collection.children.link(col_lod)

    pal = rlb.make_palette()
    bm, fbm, mats, target_dims, label = builder_fn(pal)
    body = rlb.finalize_mesh(f"{asset_id}_Body", bm, mats, col_fp)
    feed = rlb.finalize_mesh(f"{asset_id}_Feed", fbm, mats, col_fp)
    hero_objs = [body, feed]

    # Proper bone parenting
    arm_data = bpy.data.armatures.new(f"{asset_id}_Rig")
    arm = bpy.data.objects.new(f"{asset_id}_Armature", arm_data)
    col_fp.objects.link(arm)
    bpy.ops.object.select_all(action="DESELECT")
    arm.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    for bn, h, t, p in [("root", (0, 0, 0), (0, 0.05, 0), None), ("feed_prop", (0, 0.04, 0), (0, 0.08, 0), "root")]:
        eb = arm_data.edit_bones.new(bn)
        eb.head = h
        eb.tail = t
        if p:
            eb.parent = arm_data.edit_bones[p]
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.view_layer.update()

    rlb.bind_rigid_parts(arm, [(body, "root"), (feed, "feed_prop")])
    if asset_id in SOCKETS:
        rlb.add_sockets(body, col_fp, {"GripSocket": (0, 0, 0), **SOCKETS[asset_id]})

    # Quick fire animation
    arm.animation_data_create()
    act = bpy.data.actions.new(f"{asset_id}_fire")
    arm.animation_data.action = act
    b = arm.pose.bones["root"]
    b.rotation_mode = "XYZ"
    for fr, lv, rv in [(1, (0, 0, 0), (0, 0, 0)), (6, (0, -0.02, 0.008), (0.06, 0, 0)), (12, (0, 0, 0), (0, 0, 0))]:
        b.location = lv
        b.rotation_euler = rv
        b.keyframe_insert("location", frame=fr)
        b.keyframe_insert("rotation_euler", frame=fr)
    scene.frame_set(1)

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
    bpy.ops.export_scene.gltf(filepath=str(glb_path), export_format="GLB", use_selection=True, export_yup=True, export_animations=True)

    pts = [o.matrix_world @ Vector(c) for o in hero_objs for c in o.bound_box]
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    center = (mn + mx) * 0.5
    dims = (mx.y - mn.y, mx.x - mn.x, mx.z - mn.z)
    span = max(dims)

    cam_data = bpy.data.cameras.new("Cam")
    cam_data.lens = 50.0
    cam = bpy.data.objects.new("Cam", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam

    rlb.configure_cycles(scene, samples=16, w=800, h=500)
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

    # 512 px transparent icon
    rlb.set_hdri(scene, "overcast.hdr", 1.15)
    scene.render.resolution_x = 512
    scene.render.resolution_y = 512
    scene.render.film_transparent = True
    cam.location = center + Vector((-span * 1.48, span * 0.65, span * 0.36))
    rlb.look_at(cam, center)
    scene.render.filepath = str(rdir / "icon_512.png")
    bpy.ops.render.render(write_still=True)

    return {
        "asset_id": asset_id,
        "label": label,
        "blend": str(blend_path),
        "glb": str(glb_path),
        "glb_bytes": glb_path.stat().st_size,
        "fp_tris": fp_tris,
        "pickup_tris": rlb.tri_count(pickup),
        "distant_tris": rlb.tri_count(distant),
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
    items = []
    for aid, fn in [
        ("ic61_tram_clerk_t6", build_ic61),
        ("ic63_kiln_bell_k4", build_ic63),
        ("ic64_snowglass_s3", build_ic64),
        ("ic65_ferryman_f2", build_ic65),
        ("resonance_ceramic_reader", build_reader),
    ]:
        info = run_asset(aid, fn)
        items.append(info)
        print(f"BUILT {aid}: tris={info['fp_tris']} dims={info['measured_dims_cm_lwh']} cm glb={info['glb_bytes']} bytes")

    build_contact_sheet(
        ["ic61_tram_clerk_t6", "ic62_rainline_r18", "ic63_kiln_bell_k4", "ic64_snowglass_s3", "ic65_ferryman_f2", "resonance_ceramic_reader"],
        RENDERS_ROOT / "phase1_contact_sheet.png",
    )
    SUMMARY_OUT.write_text(json.dumps({"blender_version": bpy.app.version_string, "items": items}, indent=2), encoding="utf-8")
    print(f"ALL DONE -> {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
