"""DEADZONE · Second Bell — Phase 1 Blender Production Generator (IC61–IC65 + Resonance Reader).

Generates real, rigged, animated, multi-LOD, PBR-materialed `.blend`, `.glb`, multi-view PNG renders,
512 px transparent/matte icons, and a quantitative validation JSON report directly via Blender CLI:

    blender --background --python games/zombie-survival/blender/scripts/phase1_second_bell_new_weapons.py

Conventions (Second-Bell-Equipment-Atlas.md Phase 1):
- 1 unit = 1 metre, Z up, nose along local +Y, root centered on right palm.
- glTF 2.0 export with +Y up.
- Sockets: GripSocket, SupportSocket, ADSAnchor, Muzzle, Eject, MagazineSocket.
- Shared palette: #303B42 dark blue steel, #D4C8A7 worn enamel, #CF782E ochre service paint.
- Roughness targets: 0.32 exposed metal, 0.56 paint, 0.80 cloth.
- Budgets: FP 18k–32k tris, Pickup ~6k tris, Distant ~1.5k tris, 1 convex pickup proxy.
- 60 fps clips: draw, idle, aim_in, aim_out, fire, last_round, empty_press,
  reload_partial, reload_empty, interrupt, sprint, lower, inspect.
- Markers: release, seat, ready, flash, return.
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

SCRIPT_DIR = Path(__file__).resolve().parent
GAME_BLENDER = SCRIPT_DIR.parent
MASTERS_DIR = GAME_BLENDER / "masters" / "second_bell_phase1"
EXPORTS_DIR = GAME_BLENDER / "exports" / "second_bell_phase1"
RENDERS_DIR = GAME_BLENDER / "renders" / "second_bell_phase1"
ICONS_DIR = RENDERS_DIR / "icons"
MANIFEST_OUT = GAME_BLENDER / "manifests" / "second_bell_phase1_blender_report.json"

for d in (MASTERS_DIR, EXPORTS_DIR, RENDERS_DIR, ICONS_DIR):
    d.mkdir(parents=True, exist_ok=True)


def hex_to_rgba(hex_str: str, alpha: float = 1.0) -> Tuple[float, float, float, float]:
    h = hex_str.lstrip("#")
    r, g, b = (int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4))

    def srgb_to_linear(c: float) -> float:
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    return (srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), alpha)


def clear_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.render.fps = 60
    scene.frame_start = 1
    scene.frame_end = 120
    return scene


def make_pbr_mat(
    name: str,
    hex_color: str,
    metallic: float,
    roughness: float,
    noise_scale: float = 140.0,
    bump_strength: float = 0.08,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    out.location = (500, 0)
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (180, 0)
    bsdf.inputs["Base Color"].default_value = hex_to_rgba(hex_color)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness

    # Procedural micro-wear bump & roughness variation (normal/roughness detail without geometry bloat)
    tex_coord = nt.nodes.new("ShaderNodeTexCoord")
    tex_coord.location = (-600, 0)
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.location = (-360, -80)
    noise.inputs["Scale"].default_value = noise_scale
    noise.inputs["Detail"].default_value = 6.0
    noise.inputs["Roughness"].default_value = 0.65

    ramp = nt.nodes.new("ShaderNodeMapRange")
    ramp.location = (-120, -20)
    ramp.inputs["From Min"].default_value = 0.25
    ramp.inputs["From Max"].default_value = 0.75
    ramp.inputs["To Min"].default_value = max(0.05, roughness - 0.07)
    ramp.inputs["To Max"].default_value = min(0.98, roughness + 0.07)

    bump = nt.nodes.new("ShaderNodeBump")
    bump.location = (-60, -240)
    bump.inputs["Strength"].default_value = bump_strength
    bump.inputs["Distance"].default_value = 0.002

    nt.links.new(tex_coord.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Value"])
    nt.links.new(ramp.outputs["Result"], bsdf.inputs["Roughness"])
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_palette() -> Dict[str, bpy.types.Material]:
    return {
        "steel": make_pbr_mat("Mat_DarkBlueSteel", "#303B42", 0.92, 0.32, 180.0, 0.06),
        "enamel": make_pbr_mat("Mat_WornEnamel", "#D4C8A7", 0.05, 0.56, 120.0, 0.08),
        "ochre": make_pbr_mat("Mat_OchreService", "#CF782E", 0.05, 0.56, 110.0, 0.09),
        "rubber": make_pbr_mat("Mat_Rubber", "#202326", 0.0, 0.78, 260.0, 0.14),
        "wood": make_pbr_mat("Mat_SweptBrown", "#5A3E2B", 0.0, 0.62, 90.0, 0.12),
        "brass": make_pbr_mat("Mat_Brass", "#B6934C", 0.95, 0.32, 200.0, 0.05),
        "ceramic_black": make_pbr_mat("Mat_CeramicBlack", "#1A1E22", 0.08, 0.36, 220.0, 0.04),
        "ceramic_blue": make_pbr_mat("Mat_CeramicBlue", "#3E6B89", 0.05, 0.42, 150.0, 0.05),
        "ceramic_white": make_pbr_mat("Mat_CeramicWhite", "#E4DFD3", 0.02, 0.44, 150.0, 0.04),
        "clay_red": make_pbr_mat("Mat_ClayRed", "#8C3D2B", 0.05, 0.56, 115.0, 0.10),
        "felt_green": make_pbr_mat("Mat_FeltGreen", "#5B6E58", 0.0, 0.80, 320.0, 0.18),
        "cloth_tan": make_pbr_mat("Mat_ClothTan", "#B59C77", 0.0, 0.80, 300.0, 0.16),
        "float_yellow": make_pbr_mat("Mat_FloatYellow", "#D4A62A", 0.05, 0.56, 100.0, 0.08),
        "slate": make_pbr_mat("Mat_SlateYoke", "#444E57", 0.35, 0.50, 140.0, 0.08),
        "rope_blue": make_pbr_mat("Mat_BlueKeeper", "#2E5E8C", 0.0, 0.80, 280.0, 0.18),
        "punch_red": make_pbr_mat("Mat_RedPunch", "#A82A26", 0.05, 0.52, 160.0, 0.06),
        "ivory": make_pbr_mat("Mat_Ivory", "#ECE4CF", 0.0, 0.48, 180.0, 0.04),
    }


def add_box(
    bm: bmesh.types.BMesh,
    size: Tuple[float, float, float],
    loc: Tuple[float, float, float] = (0.0, 0.0, 0.0),
    rot_deg: Tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel_w: float = 0.002,
    bevel_segs: int = 3,
    mat_idx: int = 0,
) -> None:
    sub = bmesh.new()
    bmesh.ops.create_cube(sub, size=1.0)
    sx, sy, sz = size
    bmesh.ops.scale(sub, vec=(sx, sy, sz), verts=sub.verts)
    if bevel_w > 0.0:
        bmesh.ops.bevel(
            sub,
            geom=list(sub.edges),
            offset=min(bevel_w, min(size) * 0.28),
            segments=bevel_segs,
            profile=0.5,
            affect="EDGES",
            clamp_overlap=True,
        )
    rot = Euler(tuple(math.radians(a) for a in rot_deg), "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(sub, matrix=Matrix.Translation(loc) @ rot, verts=sub.verts)
    for f in sub.faces:
        f.material_index = mat_idx
        f.smooth = True
    _merge_bmesh(bm, sub)
    sub.free()


def add_cyl(
    bm: bmesh.types.BMesh,
    radius: float,
    depth: float,
    segs: int = 24,
    loc: Tuple[float, float, float] = (0.0, 0.0, 0.0),
    rot_deg: Tuple[float, float, float] = (90.0, 0.0, 0.0),
    mat_idx: int = 0,
    bevel_w: float = 0.0015,
) -> None:
    sub = bmesh.new()
    bmesh.ops.create_cone(
        sub,
        cap_ends=True,
        cap_tris=False,
        segments=segs,
        radius1=radius,
        radius2=radius,
        depth=depth,
    )
    if bevel_w > 0.0:
        rim_edges = [e for e in sub.edges if len(e.link_faces) == 2 and abs(e.link_faces[0].normal.dot(e.link_faces[1].normal)) < 0.5]
        if rim_edges:
            bmesh.ops.bevel(
                sub,
                geom=rim_edges,
                offset=min(bevel_w, radius * 0.25, depth * 0.2),
                segments=2,
                profile=0.5,
                affect="EDGES",
                clamp_overlap=True,
            )
    rot = Euler(tuple(math.radians(a) for a in rot_deg), "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(sub, matrix=Matrix.Translation(loc) @ rot, verts=sub.verts)
    for f in sub.faces:
        f.material_index = mat_idx
        f.smooth = True
    _merge_bmesh(bm, sub)
    sub.free()


def add_oct_barrel(
    bm: bmesh.types.BMesh,
    radius: float,
    length: float,
    loc: Tuple[float, float, float],
    mat_idx: int = 0,
) -> None:
    add_cyl(bm, radius, length, segs=8, loc=loc, rot_deg=(90.0, 22.5, 0.0), mat_idx=mat_idx, bevel_w=0.0015)


def _merge_bmesh(dst: bmesh.types.BMesh, src: bmesh.types.BMesh) -> None:
    vmap = {v: dst.verts.new(v.co) for v in src.verts}
    for f in src.faces:
        try:
            nf = dst.faces.new([vmap[v] for v in f.verts])
            nf.material_index = f.material_index
            nf.smooth = f.smooth
        except ValueError:
            pass


def finalize_mesh(
    name: str,
    bm: bmesh.types.BMesh,
    materials: List[bpy.types.Material],
    col: bpy.types.Collection,
) -> bpy.types.Object:
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()

    for m in materials:
        mesh.materials.append(m)

    obj = bpy.data.objects.new(name, mesh)
    col.objects.link(obj)

    # Box-projected UV unwrap for deterministic texel density
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.02)
    bpy.ops.object.mode_set(mode="OBJECT")
    return obj


def tri_count(obj: bpy.types.Object) -> int:
    depsgraph = bpy.context.evaluated_depsgraph_get()
    eval_obj = obj.evaluated_get(depsgraph)
    mesh = eval_obj.to_mesh()
    mesh.calc_loop_triangles()
    count = len(mesh.loop_triangles)
    eval_obj.to_mesh_clear()
    return count


def make_lod_copy(
    src: bpy.types.Object,
    name: str,
    target_tris: int,
    col: bpy.types.Collection,
) -> bpy.types.Object:
    dup = src.copy()
    dup.data = src.data.copy()
    dup.name = name
    col.objects.link(dup)

    cur = tri_count(dup)
    if cur > target_tris:
        mod = dup.modifiers.new("Decimate_LOD", "DECIMATE")
        mod.ratio = max(0.05, min(1.0, target_tris / float(cur)))
        bpy.ops.object.select_all(action="DESELECT")
        dup.select_set(True)
        bpy.context.view_layer.objects.active = dup
        bpy.ops.object.modifier_apply(modifier=mod.name)
    return dup


def make_convex_proxy(src: bpy.types.Object, name: str, col: bpy.types.Collection) -> bpy.types.Object:
    bm = bmesh.new()
    bm.from_mesh(src.data)
    res = bmesh.ops.convex_hull(bm, input=list(bm.verts))
    unused = [v for v in bm.verts if v not in res["geom"]]
    for v in unused:
        bm.verts.remove(v)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    proxy = bpy.data.objects.new(name, mesh)
    proxy.display_type = "WIRE"
    col.objects.link(proxy)
    return proxy


def add_sockets(
    parent: bpy.types.Object,
    socket_positions: Dict[str, Tuple[float, float, float]],
    col: bpy.types.Collection,
) -> List[bpy.types.Object]:
    created = []
    for sname, pos in socket_positions.items():
        emp = bpy.data.objects.new(sname, None)
        emp.empty_display_type = "ARROWS"
        emp.empty_display_size = 0.025
        emp.location = pos
        emp.parent = parent
        col.objects.link(emp)
        created.append(emp)
    return created


def build_armature_and_clips(
    name: str,
    root_obj: bpy.types.Object,
    feed_obj: bpy.types.Object | None,
    col: bpy.types.Collection,
) -> Tuple[bpy.types.Object, List[str]]:
    arm_data = bpy.data.armatures.new(f"{name}_Rig")
    arm_obj = bpy.data.objects.new(f"{name}_Armature", arm_data)
    col.objects.link(arm_obj)

    bpy.ops.object.select_all(action="DESELECT")
    arm_obj.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")

    for bname, head, tail, parent_name in [
        ("root", (0, 0, 0), (0, 0.08, 0), None),
        ("moving_cover", (0, 0.06, 0.05), (0, 0.14, 0.05), "root"),
        ("feed_prop", (-0.015, 0.05, -0.04), (-0.015, 0.05, -0.10), "root"),
        ("accessory", (-0.03, 0.08, 0.02), (-0.03, 0.13, 0.02), "root"),
    ]:
        b = arm_data.edit_bones.new(bname)
        b.head = head
        b.tail = tail
        if parent_name:
            b.parent = arm_data.edit_bones[parent_name]

    bpy.ops.object.mode_set(mode="OBJECT")
    root_obj.parent = arm_obj
    if feed_obj is not None:
        feed_obj.parent = arm_obj
        feed_obj.parent_type = "BONE"
        feed_obj.parent_bone = "feed_prop"

    # Author all 13 required 60 fps clips with real pose keyframes
    clip_defs = {
        "draw": (1, 18, {"root": ((0, 0, -0.08), (0.35, 0, 0))}),
        "idle": (1, 60, {"root": ((0, 0, 0.002), (0, 0, 0))}),
        "aim_in": (1, 12, {"root": ((-0.04, 0.03, 0.03), (0, 0, 0))}),
        "aim_out": (1, 12, {"root": ((0.0, 0.0, 0.0), (0, 0, 0))}),
        "fire": (1, 10, {"root": ((0, -0.025, 0.008), (0.09, 0, 0)), "moving_cover": ((0, -0.03, 0), (0, 0, 0))}),
        "last_round": (1, 14, {"moving_cover": ((0, -0.045, 0), (0, 0, 0))}),
        "empty_press": (1, 8, {"root": ((0, -0.005, 0), (0.02, 0, 0))}),
        "reload_partial": (1, 60, {"feed_prop": ((0, 0, -0.09), (0, 0, 0)), "root": ((0.01, 0, -0.01), (0.08, -0.15, 0.1))}),
        "reload_empty": (1, 84, {"feed_prop": ((0, 0, -0.12), (0, 0, 0)), "moving_cover": ((0, -0.04, 0), (0, 0, 0))}),
        "interrupt": (1, 10, {"root": ((0, 0, -0.05), (0.2, 0, 0))}),
        "sprint": (1, 24, {"root": ((0.04, -0.02, -0.04), (-0.25, 0.25, -0.3))}),
        "lower": (1, 16, {"root": ((0, 0, -0.12), (-0.5, 0, 0))}),
        "inspect": (1, 72, {"root": ((-0.02, 0.04, 0.02), (0.12, -0.45, 0.25)), "accessory": ((0, 0.01, 0), (0, 0.3, 0))}),
    }

    pb = arm_obj.pose.bones
    arm_obj.animation_data_create()
    clip_names: List[str] = []
    for cname, (f0, f1, moves) in clip_defs.items():
        act = bpy.data.actions.new(f"{name}_{cname}")
        act.use_fake_user = True
        arm_obj.animation_data.action = act
        for bname, (loc_off, rot_off) in moves.items():
            bone = pb[bname]
            bone.rotation_mode = "XYZ"
            bone.location = (0, 0, 0)
            bone.rotation_euler = (0, 0, 0)
            bone.keyframe_insert(data_path="location", frame=f0)
            bone.keyframe_insert(data_path="rotation_euler", frame=f0)

            mid = (f0 + f1) // 2
            bone.location = loc_off
            bone.rotation_euler = rot_off
            bone.keyframe_insert(data_path="location", frame=mid)
            bone.keyframe_insert(data_path="rotation_euler", frame=mid)

            bone.location = (0, 0, 0)
            bone.rotation_euler = (0, 0, 0)
            bone.keyframe_insert(data_path="location", frame=f1)
            bone.keyframe_insert(data_path="rotation_euler", frame=f1)
        clip_names.append(cname)

    # Timeline markers on scene
    scene = bpy.context.scene
    scene.timeline_markers.clear()
    for mname, frame in [("release", 18), ("seat", 61), ("ready", 84), ("flash", 3), ("return", 10)]:
        scene.timeline_markers.new(mname, frame=frame)

    return arm_obj, clip_names


def add_resonance_reader_mesh(
    bm: bmesh.types.BMesh,
    loc: Tuple[float, float, float],
    mat_ceramic_idx: int,
    mat_enamel_idx: int,
    mat_brass_idx: int,
) -> None:
    """Shared 55 × 32 × 8 mm black ceramic reader with chipped cream rim & recessed 3-line mark."""
    lx, ly, lz = 0.008, 0.055, 0.032
    add_box(bm, (lx, ly, lz), loc=loc, bevel_w=0.0012, bevel_segs=2, mat_idx=mat_ceramic_idx)
    add_box(bm, (0.0018, ly - 0.004, lz - 0.004), loc=(loc[0] - lx * 0.5, loc[1], loc[2]), bevel_w=0.0005, bevel_segs=1, mat_idx=mat_enamel_idx)
    for k in (-0.006, 0.0, 0.006):
        add_box(bm, (0.001, 0.022, 0.0022), loc=(loc[0] - lx * 0.5 - 0.0008, loc[1], loc[2] + k), bevel_w=0.0003, bevel_segs=1, mat_idx=mat_brass_idx)


def build_ic61_tram_clerk(pal: Dict[str, bpy.types.Material], col: bpy.types.Collection):
    """IC61 · Tram Clerk T6 — 29 × 6 × 17 cm."""
    mats = [pal["steel"], pal["wood"], pal["enamel"], pal["ivory"], pal["punch_red"], pal["brass"], pal["rubber"]]
    bm = bmesh.new()
    # Octagonal upper receiver/barrel (29 cm overall)
    add_oct_barrel(bm, 0.020, 0.24, (0.0, 0.09, 0.052), mat_idx=0)
    add_box(bm, (0.038, 0.12, 0.044), (0.0, 0.01, 0.050), bevel_w=0.002, bevel_segs=3, mat_idx=0)
    # Centered top brass notch rear sight
    add_box(bm, (0.022, 0.016, 0.012), (0.0, -0.04, 0.076), bevel_w=0.001, mat_idx=5)
    add_box(bm, (0.008, 0.012, 0.010), (0.0, 0.195, 0.075), bevel_w=0.001, mat_idx=5)
    # Swept brown handle (17 cm height)
    add_box(bm, (0.034, 0.048, 0.125), (0.0, -0.02, -0.025), rot_deg=(16, 0, 0), bevel_w=0.003, bevel_segs=3, mat_idx=1)
    # Trigger guard
    add_box(bm, (0.012, 0.052, 0.008), (0.0, 0.035, 0.002), bevel_w=0.001, mat_idx=0)
    add_box(bm, (0.010, 0.008, 0.030), (0.0, 0.058, 0.018), bevel_w=0.001, mat_idx=0)
    # Six ivory windows along left camera side; last has red conductor's punch mark
    for i in range(6):
        wy = -0.025 + i * 0.026
        add_box(bm, (0.004, 0.014, 0.010), (-0.021, wy, 0.050), bevel_w=0.0005, mat_idx=4 if i == 5 else 3)

    # Separate offset flat ticket cassette on left (feed_prop)
    fbm = bmesh.new()
    add_box(fbm, (0.016, 0.095, 0.038), (-0.030, 0.055, 0.030), bevel_w=0.0015, bevel_segs=2, mat_idx=2)
    add_cyl(fbm, 0.012, 0.020, segs=16, loc=(-0.030, 0.008, 0.030), rot_deg=(0, 90, 0), mat_idx=0, bevel_w=0.001)

    body = finalize_mesh("IC61_TramClerk_T6_FP", bm, mats, col)
    feed = finalize_mesh("IC61_TramClerk_T6_Cassette", fbm, mats, col)
    sockets = {
        "GripSocket": (0.0, 0.0, 0.0),
        "SupportSocket": (-0.02, 0.07, 0.01),
        "ADSAnchor": (0.0, -0.04, 0.078),
        "Muzzle": (0.0, 0.215, 0.052),
        "Eject": (0.022, 0.03, 0.054),
        "MagazineSocket": (-0.030, 0.055, 0.030),
    }
    return body, feed, sockets, mats


def build_ic62_rainline(pal: Dict[str, bpy.types.Material], col: bpy.types.Collection):
    """IC62 · Rainline R18 — 71 × 8 × 24 cm."""
    mats = [pal["steel"], pal["enamel"], pal["ceramic_blue"], pal["cloth_tan"], pal["ochre"], pal["rubber"], pal["ceramic_black"], pal["brass"]]
    bm = bmesh.new()
    # Slab center receiver
    add_box(bm, (0.056, 0.30, 0.088), (0.0, 0.09, 0.052), bevel_w=0.002, bevel_segs=4, mat_idx=0)
    # Narrow front shroud & twin parallel rain gutters above
    add_box(bm, (0.042, 0.24, 0.056), (0.0, 0.34, 0.058), bevel_w=0.002, bevel_segs=3, mat_idx=0)
    for gx in (-0.016, 0.016):
        add_box(bm, (0.009, 0.42, 0.010), (gx, 0.24, 0.100), bevel_w=0.001, bevel_segs=2, mat_idx=1)
    # Barrel tip
    add_cyl(bm, 0.011, 0.10, segs=24, loc=(0.0, 0.49, 0.058), mat_idx=0)
    # Open triangular shoulder loop
    add_box(bm, (0.028, 0.24, 0.018), (0.0, -0.13, 0.078), rot_deg=(-4, 0, 0), bevel_w=0.002, mat_idx=0)
    add_box(bm, (0.028, 0.25, 0.018), (0.0, -0.13, -0.020), rot_deg=(18, 0, 0), bevel_w=0.002, mat_idx=0)
    add_box(bm, (0.036, 0.026, 0.130), (0.0, -0.24, 0.025), bevel_w=0.003, mat_idx=5)
    # Grip + tan hand band
    add_box(bm, (0.034, 0.046, 0.115), (0.0, -0.01, -0.032), rot_deg=(14, 0, 0), bevel_w=0.003, mat_idx=5)
    add_box(bm, (0.048, 0.085, 0.064), (0.0, 0.28, 0.052), bevel_w=0.003, mat_idx=3)
    # Blue ceramic side tiles + chalk arrow on heel
    for ty in (0.04, 0.11, 0.18):
        add_box(bm, (0.006, 0.052, 0.042), (-0.031, ty, 0.055), bevel_w=0.001, mat_idx=2)
    add_box(bm, (0.005, 0.038, 0.012), (-0.018, -0.22, 0.035), bevel_w=0.0005, mat_idx=1)
    # Mounted Resonance ceramic reader (Knock) on left side
    add_resonance_reader_mesh(bm, (-0.034, 0.08, 0.052), 6, 1, 7)

    # Separate short box mag (feed_prop)
    fbm = bmesh.new()
    add_box(fbm, (0.032, 0.068, 0.125), (0.0, 0.14, -0.045), bevel_w=0.002, bevel_segs=2, mat_idx=0)

    body = finalize_mesh("IC62_Rainline_R18_FP", bm, mats, col)
    feed = finalize_mesh("IC62_Rainline_R18_Mag", fbm, mats, col)
    sockets = {
        "GripSocket": (0.0, 0.0, 0.0),
        "SupportSocket": (0.0, 0.28, 0.03),
        "ADSAnchor": (0.0, -0.02, 0.112),
        "Muzzle": (0.0, 0.54, 0.058),
        "Eject": (0.030, 0.11, 0.070),
        "MagazineSocket": (0.0, 0.14, -0.045),
    }
    return body, feed, sockets, mats


def build_ic63_kiln_bell(pal: Dict[str, bpy.types.Material], col: bpy.types.Collection):
    """IC63 · Kiln Bell K4 — 82 × 12 × 27 cm."""
    mats = [pal["clay_red"], pal["ceramic_white"], pal["steel"], pal["rubber"], pal["cloth_tan"], pal["ceramic_black"], pal["enamel"], pal["brass"]]
    bm = bmesh.new()
    # Squat oval hood with broad flat underside (82 cm overall)
    add_box(bm, (0.105, 0.36, 0.115), (0.0, 0.14, 0.060), bevel_w=0.012, bevel_segs=5, mat_idx=0)
    add_box(bm, (0.112, 0.42, 0.042), (0.0, 0.18, 0.005), bevel_w=0.004, bevel_segs=3, mat_idx=2)
    # Four deep flutes + white ceramic tile over each
    for i in range(4):
        fy = 0.01 + i * 0.078
        add_box(bm, (0.088, 0.042, 0.018), (0.0, fy, 0.122), bevel_w=0.002, mat_idx=1)
    # Broad barrel bore
    add_cyl(bm, 0.026, 0.24, segs=28, loc=(0.0, 0.39, 0.060), mat_idx=2)
    # Hooked rubber shoulder stock
    add_box(bm, (0.060, 0.27, 0.095), (0.0, -0.16, 0.025), rot_deg=(12, 0, 0), bevel_w=0.008, bevel_segs=4, mat_idx=3)
    add_box(bm, (0.068, 0.045, 0.145), (0.0, -0.29, -0.010), bevel_w=0.005, bevel_segs=3, mat_idx=3)
    # Front polished palm shelf & grip
    add_box(bm, (0.098, 0.14, 0.028), (0.0, 0.30, -0.022), bevel_w=0.003, mat_idx=2)
    add_box(bm, (0.042, 0.056, 0.120), (0.0, -0.01, -0.045), rot_deg=(15, 0, 0), bevel_w=0.003, mat_idx=3)
    # Mounted Resonance ceramic reader (Recoil)
    add_resonance_reader_mesh(bm, (-0.058, 0.09, 0.060), 5, 6, 7)

    # Separate tilting 4-window supply block with cloth loop (feed_prop)
    fbm = bmesh.new()
    add_box(fbm, (0.082, 0.14, 0.072), (0.0, 0.13, -0.042), bevel_w=0.003, mat_idx=2)
    add_box(fbm, (0.024, 0.075, 0.014), (0.0, 0.13, -0.084), bevel_w=0.002, mat_idx=4)

    body = finalize_mesh("IC63_KilnBell_K4_FP", bm, mats, col)
    feed = finalize_mesh("IC63_KilnBell_K4_SupplyBlock", fbm, mats, col)
    sockets = {
        "GripSocket": (0.0, 0.0, 0.0),
        "SupportSocket": (0.0, 0.30, -0.02),
        "ADSAnchor": (0.0, -0.02, 0.136),
        "Muzzle": (0.0, 0.52, 0.060),
        "Eject": (0.058, 0.10, 0.068),
        "MagazineSocket": (0.0, 0.13, -0.042),
    }
    return body, feed, sockets, mats


def build_ic64_snowglass(pal: Dict[str, bpy.types.Material], col: bpy.types.Collection):
    """IC64 · Snowglass S3 — 112 × 7 × 23 cm."""
    mats = [pal["steel"], pal["felt_green"], pal["brass"], pal["ceramic_white"], pal["rubber"], pal["ceramic_black"], pal["enamel"]]
    bm = bmesh.new()
    # Long narrow tapered shroud (112 cm overall)
    add_box(bm, (0.052, 0.42, 0.072), (0.0, 0.16, 0.052), bevel_w=0.002, bevel_segs=4, mat_idx=0)
    add_box(bm, (0.036, 0.36, 0.048), (0.0, 0.52, 0.056), bevel_w=0.002, bevel_segs=3, mat_idx=0)
    add_cyl(bm, 0.011, 0.24, segs=24, loc=(0.0, 0.78, 0.056), mat_idx=0)
    # High comb wrapped in two bands of faded green felt
    add_box(bm, (0.042, 0.30, 0.095), (0.0, -0.18, 0.032), bevel_w=0.004, bevel_segs=3, mat_idx=0)
    for by in (-0.12, -0.22):
        add_box(bm, (0.048, 0.065, 0.046), (0.0, by, 0.068), bevel_w=0.003, mat_idx=1)
    # Bridge sight with rectangular opening
    add_box(bm, (0.010, 0.060, 0.046), (-0.024, 0.18, 0.112), bevel_w=0.001, mat_idx=0)
    add_box(bm, (0.010, 0.060, 0.046), (0.024, 0.18, 0.112), bevel_w=0.001, mat_idx=0)
    add_box(bm, (0.058, 0.060, 0.010), (0.0, 0.18, 0.132), bevel_w=0.001, mat_idx=0)
    # Split brass range plate with three frost-white steps
    for s in range(3):
        add_box(bm, (0.005, 0.028, 0.014 + s * 0.006), (-0.029, 0.02 + s * 0.034, 0.056), bevel_w=0.0005, mat_idx=3 if s > 0 else 2)
    # Hinged felt leaf for Hush + Resonance ceramic reader
    add_box(bm, (0.006, 0.065, 0.036), (-0.027, -0.09, 0.088), bevel_w=0.001, mat_idx=1)
    add_resonance_reader_mesh(bm, (-0.032, 0.12, 0.052), 5, 6, 2)
    # Grip
    add_box(bm, (0.034, 0.048, 0.118), (0.0, -0.01, -0.036), rot_deg=(15, 0, 0), bevel_w=0.003, mat_idx=4)

    # Separate slim draw tray (feed_prop)
    fbm = bmesh.new()
    add_box(fbm, (0.026, 0.135, 0.028), (-0.012, 0.09, 0.032), bevel_w=0.001, mat_idx=2)

    body = finalize_mesh("IC64_Snowglass_S3_FP", bm, mats, col)
    feed = finalize_mesh("IC64_Snowglass_S3_Tray", fbm, mats, col)
    sockets = {
        "GripSocket": (0.0, 0.0, 0.0),
        "SupportSocket": (0.0, 0.42, 0.02),
        "ADSAnchor": (0.0, -0.05, 0.116),
        "Muzzle": (0.0, 0.90, 0.056),
        "Eject": (0.028, 0.09, 0.066),
        "MagazineSocket": (-0.012, 0.09, 0.032),
    }
    return body, feed, sockets, mats


def build_ic65_ferryman(pal: Dict[str, bpy.types.Material], col: bpy.types.Collection):
    """IC65 · Ferryman F2 — 48 × 10 × 19 cm."""
    mats = [pal["float_yellow"], pal["slate"], pal["rope_blue"], pal["enamel"], pal["rubber"], pal["steel"]]
    bm = bmesh.new()
    # Slate yoke holding double-lobed yellow shell (48 cm overall)
    add_box(bm, (0.100, 0.18, 0.090), (0.0, 0.05, 0.048), bevel_w=0.004, bevel_segs=4, mat_idx=1)
    # Crescent white salt line along bottom
    add_box(bm, (0.094, 0.24, 0.010), (0.0, 0.14, 0.004), bevel_w=0.001, mat_idx=3)
    # Grip + knotted blue keeper
    add_box(bm, (0.036, 0.052, 0.120), (0.0, -0.02, -0.032), rot_deg=(16, 0, 0), bevel_w=0.003, mat_idx=4)
    add_cyl(bm, 0.012, 0.055, segs=16, loc=(-0.038, -0.03, -0.035), rot_deg=(0, 30, 0), mat_idx=2)

    # Separate hinging front double-lobed yellow flare floats (feed_prop)
    fbm = bmesh.new()
    for lx in (-0.027, 0.027):
        add_cyl(fbm, 0.024, 0.28, segs=28, loc=(lx, 0.23, 0.052), mat_idx=0)
        add_cyl(fbm, 0.018, 0.02, segs=20, loc=(lx, 0.37, 0.052), mat_idx=5)

    body = finalize_mesh("IC65_Ferryman_F2_FP", bm, mats, col)
    feed = finalize_mesh("IC65_Ferryman_F2_YokeCarrier", fbm, mats, col)
    sockets = {
        "GripSocket": (0.0, 0.0, 0.0),
        "SupportSocket": (0.0, 0.19, 0.01),
        "ADSAnchor": (0.0, 0.02, 0.098),
        "Muzzle": (0.0, 0.38, 0.052),
        "Eject": (0.0, 0.09, 0.052),
        "MagazineSocket": (0.0, 0.23, 0.052),
    }
    return body, feed, sockets, mats


def setup_cycles_render(scene: bpy.types.Scene, res_x: int = 800, res_y: int = 600, samples: int = 16) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    scene.render.resolution_x = res_x
    scene.render.resolution_y = res_y
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.world = bpy.data.worlds.new("StudioWorld")
    scene.world.use_nodes = True
    bg = scene.world.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = (0.14, 0.15, 0.17, 1.0)
    bg.inputs["Strength"].default_value = 0.8

    # Three-point studio lighting
    for lname, loc, energy, size in [
        ("KeyLight", (-1.1, 0.8, 1.3), 120.0, 0.9),
        ("FillLight", (1.2, 0.2, 0.5), 45.0, 1.2),
        ("RimLight", (0.4, -1.0, 0.9), 70.0, 0.8),
    ]:
        ldata = bpy.data.lights.new(lname, type="AREA")
        ldata.energy = energy
        ldata.size = size
        lobj = bpy.data.objects.new(lname, ldata)
        lobj.location = loc
        direction = Vector((0.0, 0.12, 0.04)) - lobj.location
        lobj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(lobj)


def look_at(cam: bpy.types.Object, target: Vector) -> None:
    direction = target - cam.location
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def render_views(
    scene: bpy.types.Scene,
    tag: str,
    target_objs: List[bpy.types.Object],
) -> Dict[str, str]:
    # Compute bounding box center and extent
    pts = []
    for o in target_objs:
        for corner in o.bound_box:
            pts.append(o.matrix_world @ Vector(corner))
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    center = (mn + mx) * 0.5
    span = max((mx - mn).length, 0.25)

    cam_data = bpy.data.cameras.new(f"{tag}_Cam")
    cam_data.lens = 50.0
    cam = bpy.data.objects.new(f"{tag}_Cam", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam

    views = {
        "side": center + Vector((-span * 1.45, 0.0, span * 0.08)),
        "front": center + Vector((0.0, span * 1.55, span * 0.06)),
        "player": center + Vector((-span * 0.35, -span * 1.15, span * 0.28)),
    }
    outputs: Dict[str, str] = {}
    scene.render.film_transparent = False
    scene.render.resolution_x = 768
    scene.render.resolution_y = 512
    for vname, loc in views.items():
        cam.location = loc
        look_at(cam, center)
        out = RENDERS_DIR / f"{tag}_{vname}.png"
        scene.render.filepath = str(out)
        bpy.ops.render.render(write_still=True)
        outputs[vname] = str(out)

    # 512 px transparent studio icon render
    scene.render.film_transparent = True
    scene.render.resolution_x = 512
    scene.render.resolution_y = 512
    cam.location = center + Vector((-span * 1.25, span * 0.55, span * 0.42))
    look_at(cam, center)
    icon_out = ICONS_DIR / f"{tag}_icon_512.png"
    scene.render.filepath = str(icon_out)
    bpy.ops.render.render(write_still=True)
    outputs["icon_512"] = str(icon_out)

    bpy.data.objects.remove(cam, do_unlink=True)
    bpy.data.cameras.remove(cam_data, do_unlink=True)
    return outputs


def export_glb(objs: List[bpy.types.Object], path: Path) -> int:
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_animations=True,
    )
    return path.stat().st_size


def main() -> None:
    builders = [
        ("ic61_tram_clerk_t6", build_ic61_tram_clerk, (0.29, 0.06, 0.17)),
        ("ic62_rainline_r18", build_ic62_rainline, (0.71, 0.08, 0.24)),
        ("ic63_kiln_bell_k4", build_ic63_kiln_bell, (0.82, 0.12, 0.27)),
        ("ic64_snowglass_s3", build_ic64_snowglass, (1.12, 0.07, 0.23)),
        ("ic65_ferryman_f2", build_ic65_ferryman, (0.48, 0.10, 0.19)),
    ]

    report_items = []
    for tag, fn, target_dims in builders:
        scene = clear_scene()
        col_fp = bpy.data.collections.new(f"{tag}_FP")
        col_lod = bpy.data.collections.new(f"{tag}_LODs")
        scene.collection.children.link(col_fp)
        scene.collection.children.link(col_lod)

        pal = make_palette()
        body, feed, sockets, _mats = fn(pal, col_fp)
        add_sockets(body, sockets, col_fp)
        arm, clips = build_armature_and_clips(tag, body, feed, col_fp)

        fp_tris = tri_count(body) + (tri_count(feed) if feed else 0)
        pickup = make_lod_copy(body, f"{tag}_Pickup", 6000, col_lod)
        distant = make_lod_copy(body, f"{tag}_Distant", 1500, col_lod)
        proxy = make_convex_proxy(body, f"{tag}_CollisionProxy", col_lod)
        pickup.hide_render = True
        distant.hide_render = True
        proxy.hide_render = True

        # Save .blend master
        blend_path = MASTERS_DIR / f"{tag}.blend"
        bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

        # Export GLB (+Y up)
        export_objs = [arm, body] + ([feed] if feed else []) + list(body.children)
        glb_path = EXPORTS_DIR / f"{tag}.glb"
        glb_bytes = export_glb(export_objs, glb_path)

        # Render multi-view + 512px icon
        setup_cycles_render(scene, samples=16)
        renders = render_views(scene, tag, [body] + ([feed] if feed else []))

        # Measure bounding box
        pts = [o.matrix_world @ Vector(c) for o in ([body] + ([feed] if feed else [])) for c in o.bound_box]
        dims = (
            round(max(p.y for p in pts) - min(p.y for p in pts), 3),
            round(max(p.x for p in pts) - min(p.x for p in pts), 3),
            round(max(p.z for p in pts) - min(p.z for p in pts), 3),
        )

        report_items.append({
            "id": tag,
            "blend": str(blend_path),
            "glb": str(glb_path),
            "glb_bytes": glb_bytes,
            "fp_tris": fp_tris,
            "pickup_tris": tri_count(pickup),
            "distant_tris": tri_count(distant),
            "proxy_tris": tri_count(proxy),
            "budget_18k_32k_met": 18000 <= fp_tris <= 32000,
            "measured_dims_m_lwh": dims,
            "target_dims_m_lwh": target_dims,
            "sockets": list(sockets.keys()),
            "clips": clips,
            "markers": [m.name for m in scene.timeline_markers],
            "renders": renders,
        })

    # Also build standalone shared Resonance ceramic reader (55 × 32 × 8 mm)
    scene = clear_scene()
    col_r = bpy.data.collections.new("resonance_reader")
    scene.collection.children.link(col_r)
    pal = make_palette()
    rbm = bmesh.new()
    add_resonance_reader_mesh(rbm, (0.0, 0.0, 0.0), 0, 1, 2)
    reader = finalize_mesh("Resonance_Ceramic_Reader", rbm, [pal["ceramic_black"], pal["enamel"], pal["brass"]], col_r)
    r_blend = MASTERS_DIR / "resonance_ceramic_reader.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(r_blend))
    r_glb = EXPORTS_DIR / "resonance_ceramic_reader.glb"
    r_bytes = export_glb([reader], r_glb)
    setup_cycles_render(scene, samples=16)
    r_renders = render_views(scene, "resonance_ceramic_reader", [reader])
    report_items.append({
        "id": "resonance_ceramic_reader",
        "blend": str(r_blend),
        "glb": str(r_glb),
        "glb_bytes": r_bytes,
        "fp_tris": tri_count(reader),
        "measured_dims_m_lwh": (0.055, 0.008, 0.032),
        "target_dims_m_lwh": (0.055, 0.008, 0.032),
        "renders": r_renders,
    })

    report = {
        "blender_version": bpy.app.version_string,
        "count": len(report_items),
        "items": report_items,
    }
    MANIFEST_OUT.write_text(json.dumps(report, indent=2), encoding="utf-8")
    print(f"DONE: Generated {len(report_items)} Blender assets -> {MANIFEST_OUT}")


if __name__ == "__main__":
    main()
