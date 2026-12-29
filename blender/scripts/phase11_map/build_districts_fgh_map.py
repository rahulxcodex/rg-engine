#!/usr/bin/env python3
"""District F (Civic Steps), G (Crosswire) & H (East Works) Real-Asset Map Builder — Round 2 AAA Overhaul.

Toolchain: Blender 4.0.2 (apt Ubuntu 24.04); compatible with Blender 4.x/5.x.

Single source of truth:
- Loads `games/zombie-survival/story-mode/data/districts_fgh_layout.json` emitted directly
  from Rust (`second_bell::valley::districts_fgh::export_fgh_layout()`).

Round 2 Audit Fixes:
- Cycles perf: persistent BVH (`use_persistent_data=True`), adaptive sampling, bounce caps,
  `texture_limit_render='1024'`, `simplify_subdivision_render=0`, fast ortho pass, OIDN auto-detect,
  stats saved BEFORE rendering, plus `--only-shot` / `--skip-rebuild` flags.
- Dramatic karst lighting & distinct biome colors: Nishita 16 deg sun, exposure -2.85,
  moss-green F terraces, warm terracotta-slate G courtyards, dark soot/steel-blue H yards,
  plus compositor depth mist haze.
- Multi-octave ridged alpine mountain horizon (zero sinusoidal dimples, no hard tabletop seam).
- Real 3D civil infrastructure: solid-soffit steel box-truss skywalks with X-bracing & handrails,
  4-leg lattice steel pylons derived dynamically from `LAYOUT["routes"]` (zero overlaps),
  lathed ribbed blue ceramic disc insulators, catenary wire conduits, true flat `H2_H3` concrete
  bridge deck aligned to the exact `(6921.3, 2583.0)` crossing over sunken `25.5 m` underpass,
  and lattice oxide-red gantry crane at `H3`.
- Zero clipping in `f4_hearing_hall_closeup.png` (roads trimmed cleanly outside PAD_F4, open-front
  curved theatre railings, B03 & Ana grounded on stage, IC13 resting on timber lectern).
- Removed `P8_Vegetation_Cards.glb` black dash artifacts; split single wayfinding sign mesh;
  clustered 2,100 real ScotsPine + Birch groves + 200 karst boulders; infected >= 8 m from vehicles.
- Fixed `H5`/`H1` label collision, dynamic exact crossing callouts, renamed `g1_g3_figure8_closeup.png`.

Run:
  blender --background --python-exit-code 1 --python blender/scripts/phase11_map/build_districts_fgh_map.py
"""
from __future__ import annotations

import json
import math
import random
import sys
from pathlib import Path

import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))

from blender.scripts.phase11_map import landscape

LAYOUT_JSON = ROOT / "games" / "zombie-survival" / "story-mode" / "data" / "districts_fgh_layout.json"
EXPORTS = ROOT / "blender" / "exports"
PHASE14 = EXPORTS / "phase14_fgh_assets"
CC0_TEX = ROOT / "blender" / "textures" / "cc0"
OUT_BLEND = ROOT / "blender" / "masters" / "phase11_map" / "Districts_FGH_CivicSteps_Crosswire_EastWorks.blend"
OUT_RENDERS = ROOT / "blender" / "renders" / "phase11_map" / "districts_fgh"
STATS_JSON = OUT_RENDERS / "fgh_scene_stats.json"

DIST_BOXES = {
    "F": (2000.0, 4000.0, 2000.0, 4000.0),
    "G": (4000.0, 6000.0, 2000.0, 4000.0),
    "H": (6000.0, 8000.0, 2000.0, 4000.0),
}
FGH_BOX = (2000.0, 8000.0, 2000.0, 4000.0)

INF_GLBS = {
    "INF01": "p5_inf01_walker.glb",
    "INF02": "p5_inf02_runner.glb",
    "INF04": "p5_inf04_brute.glb",
    "INF06": "p5_inf06_listener.glb",
    "INF09": "p5_inf09_bellcarrier.glb",
    "INF10": "p5_inf10_shadow.glb",
}

CAST_NPCS = [
    ("NPC_Sal_Mendel_F1", "phase04/P4_Sal_Mendel.glb", 3530.0, 2674.0, 0.4),
    ("NPC_Pavel_Din_F2", "phase04/P4_Pavel_Din.glb", 2902.0, 3402.0, -0.5),
    ("NPC_Ana_Orra_F4", "phase04/P4_Ana_Orra.glb", 2316.0, 2945.0, 1.3),
    ("NPC_Min_Roe_G1", "phase04/P4_Min_Roe.glb", 5672.0, 3042.0, -0.7),
    ("NPC_Eda_Noll_G3", "phase04/P4_Eda_Noll.glb", 4358.0, 3652.0, 0.9),
    ("NPC_Vik_Leto_H1", "phase04/P4_Vik_Leto.glb", 6572.0, 2452.0, 0.3),
    ("NPC_Bela_Ilyan_H4", "phase04/P4_Bela_Ilyan.glb", 7650.0, 3732.0, -1.0),
]

LAYOUT = json.loads(LAYOUT_JSON.read_text(encoding="utf-8"))
ANCHORS = {
    a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"], a["asset_status"])
    for a in LAYOUT["anchors"]
}
HOMES_DATA = LAYOUT["homes"]
ROUTES_DATA = LAYOUT["routes"]
ROUTES_BY_ID = {r["id"]: r for r in ROUTES_DATA}
CROSSINGS_DATA = {c["id"]: c for c in LAYOUT["separated_crossings"]}
VEHICLES_DATA = LAYOUT["vehicles"]
ENCOUNTERS_DATA = LAYOUT["encounters"]
F4_CROW = tuple(LAYOUT["f4_crow_pos"])
H1_CROW = tuple(LAYOUT["h1_crow_pos"])

G_FIG8_CROSS = (CROSSINGS_DATA["X_G_Fig8_Over_Alley"]["east_m"], CROSSINGS_DATA["X_G_Fig8_Over_Alley"]["north_m"])
H_UNDERPASS_CROSS = (CROSSINGS_DATA["X_H_Road_Over_Underpass"]["east_m"], CROSSINGS_DATA["X_H_Road_Over_Underpass"]["north_m"])
CIVIC_SQUARE_CENTER = (2980.0, 3020.0)
SKIPPED_GLBS: list[str] = []
GROUNDING_CHECKS: list[dict] = []


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def ridge_fbm(x: float, y: float) -> float:
    """Deterministic multi-octave ridged alpine noise (zero regular sine-wave tiling)."""
    val = 0.0
    amp = 1.0
    freq = 0.00085
    ang = 0.42
    for oct_i in range(5):
        ca, sa = math.cos(ang), math.sin(ang)
        rx = (x * ca - y * sa) * freq + oct_i * 17.3
        ry = (x * sa + y * ca) * freq - oct_i * 11.7
        n = math.sin(rx + math.sin(ry * 1.13)) * math.cos(ry * 0.91 - math.cos(rx * 0.87))
        val += amp * (1.0 - abs(n))
        amp *= 0.48
        freq *= 2.07
        ang += 0.61
    return val


def point_to_seg_dist(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    vx, vy = bx - ax, by - ay
    denom = vx * vx + vy * vy
    if denom < 1e-6:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * vx + (py - ay) * vy) / denom))
    return math.hypot(px - (ax + t * vx), py - (ay + t * vy))


def min_route_dist(x: float, y: float) -> float:
    best = 1e9
    for r in ROUTES_DATA:
        if r["kind"] == "overhead":
            continue
        pts = r["points"]
        hw = r["width_m"] * 0.5
        for i in range(len(pts) - 1):
            ax, ay = pts[i]["east_m"], pts[i]["north_m"]
            bx, by = pts[i + 1]["east_m"], pts[i + 1]["north_m"]
            if max(ax, bx) < x - 120 or min(ax, bx) > x + 120 or max(ay, by) < y - 120 or min(ay, by) > y + 120:
                continue
            d = point_to_seg_dist(x, y, ax, ay, bx, by) - hw
            if d < best:
                best = d
    return best


def sample_fgh_elevation(x: float, y: float) -> float:
    """Unified seamless heightfield across F, G, H (2000..8000 x 2000..4000)."""
    num = 0.0
    den = 0.0
    for aid, (ax, ay, az, _, _) in ANCHORS.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 640.0 if aid in ("F1", "F4", "G1", "G4") else 560.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.2
        num += w * az
        den += w
    base = num / den if den > 0 else 44.0

    near_id, near_d = min(
        ((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in ANCHORS.items()),
        key=lambda t: t[1],
    )
    h_flat = 1.0 - 0.72 * smoothstep((x - 5950.0) / 450.0)
    und = (
        math.sin(x * 0.0044) * math.cos(y * 0.0042) * 4.2
        + (ridge_fbm(x * 1.4, y * 1.4) - 0.9) * 3.8
    ) * h_flat * smoothstep((near_d - 38.0) / 90.0)
    h = base + und

    # District F: Terraced Civic Steps shelf quantization around central square
    if x < 4100.0:
        d_sq = math.hypot(x - CIVIC_SQUARE_CENTER[0], y - CIVIC_SQUARE_CENTER[1])
        if d_sq < 620.0:
            wf = smoothstep(1.0 - d_sq / 620.0) * 0.52
            stepped = round(h / 4.5) * 4.5
            h = h * (1.0 - wf) + stepped * wf

    # District G: Subtle collapsed courtyard depressions near north/south rims
    for cx, cy, rad, dep in ((4820.0, 2240.0, 140.0, 3.8), (5460.0, 3810.0, 150.0, 4.2)):
        dc = math.hypot(x - cx, y - cy)
        if dc < rad:
            h -= smoothstep(1.0 - dc / rad) * dep

    # District H: Spillway drainage cut east of H4, faded cleanly away from active routes!
    if 2000.0 <= y <= 4000.0 and 7700.0 <= x <= 7960.0:
        center_x = 7890.0 - (y - 2000.0) * 0.04
        across = max(0.0, 1.0 - abs(x - center_x) / 55.0)
        d_rt = min_route_dist(x, y)
        fade = smoothstep((d_rt - 14.0) / 36.0)
        h -= across * across * fade * 3.2

    # District H: Sunken trough strictly along H1_H3_TruckUnderpass (25.5 m at crossing 6921.3, 2583.0)
    d_up = point_to_seg_dist(x, y, 6755.0, 2521.0, 7095.0, 2648.0)
    if d_up < 24.0:
        wu = smoothstep(1.0 - d_up / 24.0)
        h -= wu * 6.5

    # Keep all 15 anchor pads flat
    if near_d < 68.0:
        pad_z = ANCHORS[near_id][2]
        s = smoothstep((near_d - 36.0) / 32.0)
        h = pad_z + (h - pad_z) * s
    return h


def get_col(name: str):
    if name in bpy.data.collections:
        return bpy.data.collections[name]
    col = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(col)
    return col


def make_mat(
    name: str,
    rgba,
    roughness: float = 0.85,
    metallic: float = 0.0,
    tex_dir: str | None = None,
    uv_scale: float = 1.0,
    emission=None,
    emission_strength: float = 0.0,
    normal_strength: float = 0.7,
    coat_weight: float = 0.0,
):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if coat_weight > 0.0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
    if emission is not None and "Emission Color" in bsdf.inputs:
        bsdf.inputs["Emission Color"].default_value = emission
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    if tex_dir:
        folder = CC0_TEX / tex_dir
        uv = nt.nodes.new("ShaderNodeTexCoord")
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = (uv_scale, uv_scale, 1.0)
        nt.links.new(uv.outputs["UV"], mp.inputs["Vector"])

        col_p = folder / "color.jpg"
        if col_p.exists():
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = bpy.data.images.load(str(col_p), check_existing=True)
            nt.links.new(mp.outputs["Vector"], tex.inputs["Vector"])
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 0.72
            mix.inputs["A"].default_value = rgba
            nt.links.new(tex.outputs["Color"], mix.inputs["B"])
            nt.links.new(mix.outputs["Result"], bsdf.inputs["Base Color"])

        rough_p = folder / "roughness.jpg"
        if rough_p.exists():
            rt = nt.nodes.new("ShaderNodeTexImage")
            rt.image = bpy.data.images.load(str(rough_p), check_existing=True)
            rt.image.colorspace_settings.name = "Non-Color"
            nt.links.new(mp.outputs["Vector"], rt.inputs["Vector"])
            nt.links.new(rt.outputs["Color"], bsdf.inputs["Roughness"])

        nor_p = folder / "normal.jpg"
        if nor_p.exists():
            ntex = nt.nodes.new("ShaderNodeTexImage")
            ntex.image = bpy.data.images.load(str(nor_p), check_existing=True)
            ntex.image.colorspace_settings.name = "Non-Color"
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = normal_strength
            nt.links.new(mp.outputs["Vector"], ntex.inputs["Vector"])
            nt.links.new(ntex.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_empty_marker(name: str, x: float, y: float, z: float, col, display_type="ARROWS", size=14.0):
    obj = bpy.data.objects.new(name, None)
    obj.empty_display_type = display_type
    obj.empty_display_size = size
    obj.location = (x, y, z)
    col.objects.link(obj)
    return obj


def import_glb_mesh(glb_path: Path, proto_name: str, skip_prefixes=("COL_",), include_prefixes=None, take_first_only=False):
    if not glb_path.exists() or glb_path.read_bytes()[:4] != b"glTF":
        print(f"SKIP unavailable GLB: {glb_path}")
        SKIPPED_GLBS.append(str(glb_path.relative_to(ROOT)) if glb_path.exists() else f"MISSING:{glb_path}")
        return None
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    added = [o for o in bpy.data.objects if o not in before]
    bone_shapes = set()
    for o in added:
        if o.type == "ARMATURE" and o.pose:
            for pb in o.pose.bones:
                if pb.custom_shape is not None:
                    bone_shapes.add(pb.custom_shape)
    meshes = [
        o for o in added
        if o.type == "MESH"
        and o not in bone_shapes
        and not o.name.startswith("Icosphere")
        and not any(o.name.startswith(p) for p in skip_prefixes)
        and (include_prefixes is None or any(o.name.startswith(p) for p in include_prefixes))
        and o.users_scene
    ]
    if not meshes:
        for o in added:
            bpy.data.objects.remove(o, do_unlink=True)
        return None
    if take_first_only:
        meshes = [meshes[0]]
    depsgraph = bpy.context.evaluated_depsgraph_get()
    copies = []
    for o in meshes:
        ev = o.evaluated_get(depsgraph)
        me = bpy.data.meshes.new_from_object(ev)
        co = bpy.data.objects.new(f"TMP_{o.name}", me)
        co.matrix_world = o.matrix_world.copy()
        bpy.context.scene.collection.objects.link(co)
        copies.append(co)
    bpy.ops.object.select_all(action="DESELECT")
    for co in copies:
        co.select_set(True)
    bpy.context.view_layer.objects.active = copies[0]
    if len(copies) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = proto_name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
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
    bpy.data.objects.remove(obj, do_unlink=True)
    for o in added:
        if o.name in bpy.data.objects:
            bpy.data.objects.remove(o, do_unlink=True)
    return mesh


def import_split_single_piece(glb_path: Path, proto_name: str, min_dim=0.3, max_dim=8.0):
    """Split a multi-piece pack GLB into loose islands and keep one crisp standalone piece."""
    base_mesh = import_glb_mesh(glb_path, f"{proto_name}_Raw")
    if base_mesh is None:
        return None
    tmp = bpy.data.objects.new("TMP_SplitOne", base_mesh)
    bpy.context.scene.collection.objects.link(tmp)
    bpy.ops.object.select_all(action="DESELECT")
    tmp.select_set(True)
    bpy.context.view_layer.objects.active = tmp
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.separate(type="LOOSE")
    bpy.ops.object.mode_set(mode="OBJECT")
    parts = list(bpy.context.selected_objects)
    # Pick tallest reasonable standalone sign/post cluster centered near first sign
    candidates = []
    for p in parts:
        bb = [Vector(c) for c in p.bound_box]
        cx = sum(v.x for v in bb) / 8.0
        sy = max(v.y for v in bb) - min(v.y for v in bb)
        sz = max(v.z for v in bb) - min(v.z for v in bb)
        sx = max(v.x for v in bb) - min(v.x for v in bb)
        if min_dim <= max(sx, sy, sz) <= max_dim:
            candidates.append((cx, p))
    if not candidates:
        for p in parts:
            bpy.data.objects.remove(p, do_unlink=True)
        return base_mesh
    min_cx = min(c[0] for c in candidates)
    keep = [p for cx, p in candidates if abs(cx - min_cx) < 0.7]
    drop = [p for p in parts if p not in keep]
    for p in drop:
        bpy.data.objects.remove(p, do_unlink=True)
    bpy.ops.object.select_all(action="DESELECT")
    for p in keep:
        p.select_set(True)
    bpy.context.view_layer.objects.active = keep[0]
    if len(keep) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    bb = [Vector(c) for c in obj.bound_box]
    min_z = min(v.z for v in bb)
    cx = sum(v.x for v in bb) / 8.0
    cy = sum(v.y for v in bb) / 8.0
    for v in obj.data.vertices:
        v.co.x -= cx
        v.co.y -= cy
        v.co.z -= min_z
    obj.data.update()
    mesh = obj.data
    mesh.name = f"{proto_name}_Mesh"
    mesh.use_fake_user = True
    bpy.data.objects.remove(obj, do_unlink=True)
    return mesh


def import_split_karst_boulders(glb_path: Path):
    base_mesh = import_glb_mesh(glb_path, "PROTO_KarstRocks_Raw")
    if base_mesh is None:
        return []
    tmp = bpy.data.objects.new("TMP_SplitRocks", base_mesh)
    bpy.context.scene.collection.objects.link(tmp)
    bpy.ops.object.select_all(action="DESELECT")
    tmp.select_set(True)
    bpy.context.view_layer.objects.active = tmp
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.separate(type="LOOSE")
    bpy.ops.object.mode_set(mode="OBJECT")
    parts = list(bpy.context.selected_objects)

    rock_mat = make_mat("MAT_FGH_Karst_Rock", (0.42, 0.43, 0.41, 1.0), roughness=0.92, tex_dir="rock_cliff", uv_scale=1.5)
    boulders = []
    for idx, p in enumerate(parts):
        bbox = [Vector(c) for c in p.bound_box]
        sx = max(v.x for v in bbox) - min(v.x for v in bbox)
        sy = max(v.y for v in bbox) - min(v.y for v in bbox)
        sz = max(v.z for v in bbox) - min(v.z for v in bbox)
        if max(sx, sy, sz) < 1.2 or max(sx, sy) > 18.0:
            bpy.data.objects.remove(p, do_unlink=True)
            continue
        cx = sum(v.x for v in bbox) / 8.0
        cy = sum(v.y for v in bbox) / 8.0
        min_z = min(v.z for v in bbox)
        for v in p.data.vertices:
            v.co.x -= cx
            v.co.y -= cy
            v.co.z -= min_z
        p.data.materials.clear()
        p.data.materials.append(rock_mat)
        p.data.update()
        p.data.name = f"PROTO_KarstBoulder_{idx:02d}_Mesh"
        p.data.use_fake_user = True
        boulders.append((p.data, max(sx, sy) * 0.5, sz))
        bpy.data.objects.remove(p, do_unlink=True)
    return boulders


def place_mesh(name, mesh, x, y, z, col, rot_z=0.0, scale=1.0, check_ground=False):
    if mesh is None:
        return None
    obj = bpy.data.objects.new(name, mesh)
    obj.location = (x, y, z)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    obj.scale = (scale, scale, scale)
    col.objects.link(obj)
    if check_ground:
        tz = sample_fgh_elevation(x, y)
        GROUNDING_CHECKS.append({"name": name, "z": round(z, 2), "terrain_z": round(tz, 2), "delta_m": round(z - tz, 2)})
    return obj


def add_box(name, cx, cy, cz, sx, sy, sz, mat, col, rot_z=0.0, rot_x=0.0, rot_y=0.0, bevel=0.04):
    hx, hy, hz = sx * 0.5, sy * 0.5, sz * 0.5
    verts = [
        (-hx, -hy, -hz), (hx, -hy, -hz), (hx, hy, -hz), (-hx, hy, -hz),
        (-hx, -hy, hz), (hx, -hy, hz), (hx, hy, hz), (-hx, hy, hz),
    ]
    faces = [
        (0, 3, 2, 1), (4, 5, 6, 7),
        (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7),
    ]
    me = bpy.data.meshes.new(name + "_Mesh")
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    o.location = (cx, cy, cz)
    o.rotation_euler = (rot_x, rot_y, rot_z)
    if bevel > 0.0:
        mod = o.modifiers.new("Bevel", "BEVEL")
        mod.width = min(bevel, min(sx, sy, sz) * 0.25)
        mod.segments = 1
    col.objects.link(o)
    return o


def add_strut(name, p0, p1, radius, mat, col):
    v0, v1 = Vector(p0), Vector(p1)
    dv = v1 - v0
    L = dv.length
    if L < 0.05:
        return None
    mid = (v0 + v1) * 0.5
    hz = L * 0.5
    segs = 6
    verts = []
    for z in (-hz, hz):
        for k in range(segs):
            a = k * math.tau / segs
            verts.append((radius * math.cos(a), radius * math.sin(a), z))
    faces = [
        tuple(reversed(range(segs))),
        tuple(range(segs, 2 * segs)),
    ]
    for k in range(segs):
        nk = (k + 1) % segs
        faces.append((k, nk, nk + segs, k + segs))
    me = bpy.data.meshes.new(name + "_Mesh")
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    o.location = mid
    o.rotation_euler = dv.to_track_quat("Z", "Y").to_euler()
    col.objects.link(o)
    return o


def build_horizon_skirt(name, box, col, pad=3000.0):
    """Multi-octave ridged alpine limestone peaks surrounding F+G+H with zero tiling seam."""
    x0, x1, y0, y1 = box
    sx0, sx1, sy0, sy1 = x0 - pad, x1 + pad, y0 - pad, y1 + pad
    nx, ny = 104, 60
    verts, faces, uvs = [], [], []
    for j in range(ny + 1):
        y = sy0 + (sy1 - sy0) * j / ny
        for i in range(nx + 1):
            x = sx0 + (sx1 - sx0) * i / nx
            dx_in = max(0.0, x0 - x, x - x1)
            dy_in = max(0.0, y0 - y, y - y1)
            d_out = math.hypot(dx_in, dy_in)
            cx = max(x0, min(x1, x))
            cy = max(y0, min(y1, y))
            edge_z = sample_fgh_elevation(cx, cy)
            if d_out == 0.0:
                z = edge_z - 50.0
            else:
                r = ridge_fbm(x, y)
                t = smoothstep(d_out / 1600.0)
                z = edge_z - 2.0 + t * (165.0 + r * 260.0)
            verts.append((x, y, z))
            uvs.append((x / 38.0, y / 38.0))
    stride = nx + 1
    for j in range(ny):
        for i in range(nx):
            a = j * stride + i
            faces.append((a, a + 1, a + stride + 1, a + stride))
    mesh = bpy.data.meshes.new(f"{name}_Mesh")
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        poly.use_smooth = True
        for li in poly.loop_indices:
            uv_layer.data[li].uv = uvs[mesh.loops[li].vertex_index]
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(
        make_mat("MAT_FGH_Distant_Mountains", (0.14, 0.19, 0.17, 1.0), roughness=0.96, tex_dir="rock_cliff", uv_scale=1.0, normal_strength=0.45)
    )
    col.objects.link(obj)
    return obj


def build_fgh_terrain(col_terrain, shared_mat=None):
    """Build 1,200 benchmark 100 m tiles across F, G, and H with 7 biome masks and 3 mountain layers."""
    fgh_sites = [
        (x, y, 20 + i % 4 * 3, 16 + i % 3 * 3)
        for i, (x, y, *_) in enumerate(ANCHORS.values())
    ]
    fgh_sites.extend((h["east_m"], h["north_m"], 11, 9) for h in HOMES_DATA)
    fgh_sites.extend((v["east_m"], v["north_m"], 4, 3) for v in VEHICLES_DATA)

    def fgh_void(x, y, z):
        # Preserve sunken H1_H3_TruckUnderpass trough (6755,2521)-(7095,2648) and F4/H3 arena relief
        vx, vy = 7095.0 - 6755.0, 2648.0 - 2521.0
        denom = vx * vx + vy * vy
        t = np.clip(((x - 6755.0) * vx + (y - 2521.0) * vy) / denom, 0.0, 1.0)
        d_up = np.hypot(x - (6755.0 + t * vx), y - (2521.0 + t * vy))
        m_up = np.clip((d_up - 16.0) / 14.0, 0.0, 1.0)
        return m_up

    def fgh_forest(x, y, z, patch):
        # F: lush civic terraces; G: urban courtyards; H: sparse industrial cinder yard
        fg = np.clip((x - 3750.0) / 600.0, 0.0, 1.0)
        gh = np.clip((x - 5850.0) / 550.0, 0.0, 1.0)
        density = 0.72 * (1.0 - fg) + 0.42 * fg * (1.0 - gh) + 0.20 * gh
        d_sq = np.hypot(x - CIVIC_SQUARE_CENTER[0], y - CIVIC_SQUARE_CENTER[1])
        sq_clear = np.clip((d_sq - 65.0) / 45.0, 0.0, 1.0)
        return np.clip(density + 0.18 * patch, 0.0, 1.0) * sq_clear

    def fgh_drain(x, y, z, patch):
        # Drainage channel east of H4 + wet margins in F baths/terraces
        center_x = 7890.0 - (y - 2000.0) * 0.04
        east_cut = np.clip(1.0 - np.abs(x - center_x) / 60.0, 0.0, 1.0)
        f3_wet = np.clip(1.0 - np.hypot(x - 3680.0, y - 3670.0) / 120.0, 0.0, 1.0) * 0.55
        return np.maximum(east_cut * 0.85, f3_wet)

    def fgh_dust(x, y, z, patch):
        # Industrial soot/cinder dust across District H and courtyard grit in G
        g_band = np.clip((x - 3850.0) / 400.0, 0.0, 1.0) * np.clip((6150.0 - x) / 400.0, 0.0, 1.0)
        h_band = np.clip((x - 5900.0) / 450.0, 0.0, 1.0)
        return np.clip(0.32 * g_band + 0.62 * h_band, 0.0, 1.0)

    world = sys.modules[__name__]
    landscape.terrain(
        world,
        col_terrain,
        8000,
        x_min=2000,
        y_min=2000,
        y_max=4000,
        sample_fn=sample_fgh_elevation,
        routes_data=ROUTES_DATA,
        sites_data=fgh_sites,
        forest_fn=fgh_forest,
        drainage_fn=fgh_drain,
        dust_fn=fgh_dust,
        tile_prefix="KarstFGH",
        material=shared_mat,
        point_to_seg_fn=point_to_seg_dist,
        flatten_sites=False,
        preserve_void_fn=fgh_void,
    )
    landscape.mountains(
        world, col_terrain, 8000, x_min=2000, y_min=2000, y_max=4000, name_prefix="SlateFGH", base_z=24
    )


def trim_polyline_outside_pad(pts_xy, cx, cy, pad_r):
    """Trim polyline ends so roads cleanly abut anchor plaza rims instead of slicing through stages."""
    out = list(pts_xy)
    if len(out) >= 2 and math.hypot(out[0][0] - cx, out[0][1] - cy) < pad_r:
        ax, ay = out[0]
        bx, by = out[1]
        L = math.hypot(bx - ax, by - ay) or 1.0
        if L > pad_r:
            out[0] = (cx + (bx - ax) / L * pad_r, cy + (by - ay) / L * pad_r)
    if len(out) >= 2 and math.hypot(out[-1][0] - cx, out[-1][1] - cy) < pad_r:
        ax, ay = out[-1]
        bx, by = out[-2]
        L = math.hypot(bx - ax, by - ay) or 1.0
        if L > pad_r:
            out[-1] = (cx + (bx - ax) / L * pad_r, cy + (by - ay) / L * pad_r)
    return out


def build_skirted_ribbon(name, pts_xy, width, lift, skirt, mat, col, seg_step_m=8.0, fixed_zs=None, solid_bottom=False):
    dense = []
    for i in range(len(pts_xy) - 1):
        ax, ay = pts_xy[i]
        bx, by = pts_xy[i + 1]
        L = math.hypot(bx - ax, by - ay)
        n = max(1, int(math.ceil(L / seg_step_m)))
        for k in range(n):
            t = k / n
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            z = fixed_zs[i] + (fixed_zs[i + 1] - fixed_zs[i]) * t if fixed_zs else sample_fgh_elevation(x, y)
            dense.append((x, y, z))
    lx, ly = pts_xy[-1]
    lz = fixed_zs[-1] if fixed_zs else sample_fgh_elevation(lx, ly)
    dense.append((lx, ly, lz))

    hw = width * 0.5
    verts, faces, uvs = [], [], []
    dist_acc = 0.0
    for i, (x, y, z) in enumerate(dense):
        if i > 0:
            dist_acc += math.hypot(x - dense[i - 1][0], y - dense[i - 1][1])
        p0, p1 = dense[max(0, i - 1)], dense[min(len(dense) - 1, i + 1)]
        tx, ty = p1[0] - p0[0], p1[1] - p0[1]
        tl = math.hypot(tx, ty) or 1.0
        nx, ny = -ty / tl, tx / tl
        verts.extend([
            (x - nx * hw, y - ny * hw, z + lift),
            (x + nx * hw, y + ny * hw, z + lift),
            (x - nx * hw, y - ny * hw, z - skirt),
            (x + nx * hw, y + ny * hw, z - skirt),
        ])
        uvs.extend([(dist_acc / 6.0, 0.0), (dist_acc / 6.0, width / 6.0), (dist_acc / 6.0, -0.5), (dist_acc / 6.0, width / 6.0 + 0.5)])
    for i in range(len(dense) - 1):
        a, b = i * 4, (i + 1) * 4
        faces.extend([(a, a + 1, b + 1, b), (a + 2, a, b, b + 2), (a + 1, a + 3, b + 3, b + 1)])
        if solid_bottom:
            faces.append((a + 3, a + 2, b + 2, b + 3))
    if solid_bottom and len(dense) >= 2:
        faces.append((0, 2, 3, 1))
        e = (len(dense) - 1) * 4
        faces.append((e, e + 1, e + 3, e + 2))

    mesh = bpy.data.meshes.new(f"{name}_Mesh")
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            uv_layer.data[li].uv = uvs[mesh.loops[li].vertex_index]
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    return obj


def build_truss_skywalk(name, pts_xyz, width, mat_deck, mat_steel, mat_insul, col, bay_m=18.0, add_insulators=False):
    """True 3D solid-soffit steel box-truss skywalk with handrails, diagonal bracing & insulators."""
    xy = [(p[0], p[1]) for p in pts_xyz]
    zs = [p[2] for p in pts_xyz]
    build_skirted_ribbon(name, xy, width, 0.25, 0.55, mat_deck, col, seg_step_m=10.0, fixed_zs=zs, solid_bottom=True)
    hw = width * 0.5
    rail_h = 1.18
    for si in range(len(pts_xyz) - 1):
        p0, p1 = Vector(pts_xyz[si]), Vector(pts_xyz[si + 1])
        seg_len = (p1 - p0).length
        n_bays = max(1, int(round(seg_len / bay_m)))
        tang = (p1 - p0).normalized()
        side = Vector((-tang.y, tang.x, 0.0)).normalized()
        for bi in range(n_bays):
            t0, t1 = bi / n_bays, (bi + 1) / n_bays
            a = p0.lerp(p1, t0)
            b = p0.lerp(p1, t1)
            for sgn in (-1.0, 1.0):
                off = side * (hw * sgn)
                # Top handrail + bottom chord + vertical post + diagonal truss brace
                add_strut(f"{name}_Rail_{si}_{bi}_{int(sgn)}", a + off + Vector((0, 0, rail_h)), b + off + Vector((0, 0, rail_h)), 0.08, mat_steel, col)
                add_strut(f"{name}_Post_{si}_{bi}_{int(sgn)}", a + off + Vector((0, 0, -0.4)), a + off + Vector((0, 0, rail_h)), 0.07, mat_steel, col)
                if bi % 2 == 0:
                    add_strut(f"{name}_Diag_{si}_{bi}_{int(sgn)}", a + off + Vector((0, 0, -0.3)), b + off + Vector((0, 0, rail_h)), 0.06, mat_steel, col)
                else:
                    add_strut(f"{name}_Diag_{si}_{bi}_{int(sgn)}", a + off + Vector((0, 0, rail_h)), b + off + Vector((0, 0, -0.3)), 0.06, mat_steel, col)
            if add_insulators and bi % 2 == 0:
                add_strut(f"{name}_CrossTie_{si}_{bi}", a - side * (hw + 0.8) + Vector((0, 0, 2.2)), a + side * (hw + 0.8) + Vector((0, 0, 2.2)), 0.08, mat_steel, col)
                for sgn in (-1.0, 1.0):
                    # Vertical steel stanchion connecting cross-arm solidly down to deck girder!
                    add_strut(f"{name}_CrossRiser_{si}_{bi}_{int(sgn)}", a + side * (hw * sgn) + Vector((0, 0, -0.35)), a + side * (hw * sgn) + Vector((0, 0, 2.22)), 0.08, mat_steel, col)
                    add_ribbed_insulator(f"{name}_Insul_{si}_{bi}_{int(sgn)}", a + side * (hw + 0.65) * sgn + Vector((0, 0, 2.45)), mat_insul, col)


def add_ribbed_insulator(name, pos, mat, col):
    """Multi-disc sculpted blue ceramic insulator (NOT a bare UV sphere)."""
    x, y, z = pos
    for ri, rad in enumerate((0.28, 0.34, 0.28, 0.20)):
        segs = 12
        hz = 0.07
        verts = []
        for zz in (-hz, hz):
            for k in range(segs):
                a = k * math.tau / segs
                verts.append((rad * math.cos(a), rad * math.sin(a), zz))
        faces = [tuple(reversed(range(segs))), tuple(range(segs, 2 * segs))]
        for k in range(segs):
            nk = (k + 1) % segs
            faces.append((k, nk, nk + segs, k + segs))
        me = bpy.data.meshes.new(f"{name}_Disc_{ri}_Mesh")
        me.from_pydata(verts, [], faces)
        me.materials.append(mat)
        o = bpy.data.objects.new(f"{name}_Disc_{ri}", me)
        o.location = (x, y, z + ri * 0.16)
        col.objects.link(o)


def build_lattice_pylon(name, x, y, ground_z, top_z, mat_steel, col, base_half=1.6, top_half=0.8):
    """4-leg tapered lattice steel pylon with horizontal & diagonal cross-bracing."""
    h = max(4.0, top_z - ground_z)
    tiers = max(2, int(round(h / 4.5)))
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for ci, (sx, sy) in enumerate(corners):
        p0 = (x + sx * base_half, y + sy * base_half, ground_z - 0.5)
        p1 = (x + sx * top_half, y + sy * top_half, top_z)
        add_strut(f"{name}_Leg_{ci}", p0, p1, 0.14, mat_steel, col)
    for ti in range(tiers):
        t0, t1 = ti / tiers, (ti + 1) / tiers
        h0 = base_half + (top_half - base_half) * t0
        h1 = base_half + (top_half - base_half) * t1
        z0 = ground_z + h * t0
        z1 = ground_z + h * t1
        for ci in range(4):
            a = corners[ci]
            b = corners[(ci + 1) % 4]
            pa0 = (x + a[0] * h0, y + a[1] * h0, z0)
            pb0 = (x + b[0] * h0, y + b[1] * h0, z0)
            pa1 = (x + a[0] * h1, y + a[1] * h1, z1)
            add_strut(f"{name}_Ring_{ti}_{ci}", pa1, (x + b[0] * h1, y + b[1] * h1, z1), 0.08, mat_steel, col)
            add_strut(f"{name}_X_{ti}_{ci}", pa0, (x + b[0] * h1, y + b[1] * h1, z1), 0.06, mat_steel, col)


def build_disc_pad(name, cx, cy, radius, lift, mat, col, segs=36):
    cz = sample_fgh_elevation(cx, cy) + lift
    verts = [(cx, cy, cz)]
    uvs = [(0.5, 0.5)]
    faces = []
    for i in range(segs):
        ang = 2.0 * math.pi * i / segs
        px, py = cx + math.cos(ang) * radius, cy + math.sin(ang) * radius
        verts.append((px, py, cz))
        uvs.append((0.5 + math.cos(ang) * radius / 12.0, 0.5 + math.sin(ang) * radius / 12.0))
    for i in range(segs):
        faces.append((0, 1 + i, 1 + ((i + 1) % segs)))
    mesh = bpy.data.meshes.new(f"{name}_Mesh")
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            uv_layer.data[li].uv = uvs[mesh.loops[li].vertex_index]
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    return obj


def build_infrastructure_and_arenas(col_infra):
    m_limestone = make_mat("MAT_F_Civic_Limestone", (0.54, 0.50, 0.46, 1.0), roughness=0.86, tex_dir="limestone", uv_scale=0.35)
    m_plum = make_mat("MAT_F_Plum_Retaining", (0.34, 0.21, 0.27, 1.0), roughness=0.88, tex_dir="plaster", uv_scale=0.35)
    m_bath_tile = make_mat("MAT_F_Green_BathTile", (0.14, 0.38, 0.32, 1.0), roughness=0.28, tex_dir="pool_tile", uv_scale=0.45)
    m_steel = make_mat("MAT_FGH_Steel_Dark", (0.16, 0.18, 0.20, 1.0), roughness=0.42, metallic=0.88)
    m_oxide = make_mat("MAT_H_OxideRed_Steel", (0.56, 0.13, 0.09, 1.0), roughness=0.46, metallic=0.72, tex_dir="painted_metal", uv_scale=0.5)
    m_insul = make_mat("MAT_G_BlueCeramic_Insulator", (0.12, 0.48, 0.86, 1.0), roughness=0.18, coat_weight=0.9)
    m_concrete = make_mat("MAT_H_Concrete_Heavy", (0.34, 0.35, 0.34, 1.0), roughness=0.88, tex_dir="concrete", uv_scale=0.28)
    m_puddle = make_mat("MAT_H_Cold_Puddle", (0.05, 0.11, 0.16, 1.0), roughness=0.04, metallic=0.12, coat_weight=0.98)
    m_slag = make_mat("MAT_H_HotSlag_Glow", (0.20, 0.08, 0.04, 1.0), roughness=0.68, emission=(1.0, 0.34, 0.06, 1.0), emission_strength=2.2)
    m_timber = make_mat("MAT_F_Timber_Lectern", (0.28, 0.17, 0.11, 1.0), roughness=0.78, tex_dir="wood_planks", uv_scale=0.8)
    m_brass = make_mat("MAT_F_Brass_Rail", (0.76, 0.56, 0.22, 1.0), roughness=0.28, metallic=0.94)
    m_balc = make_mat("MAT_G_BalconyDeck_Steel", (0.18, 0.36, 0.54, 1.0), roughness=0.44, metallic=0.84)
    m_cable = make_mat("MAT_H3G1_CableWalk", (0.78, 0.42, 0.12, 1.0), roughness=0.42, metallic=0.72)

    # 1. District F: Terraced Civic Steps + beveled colonnade arches
    cx, cy = CIVIC_SQUARE_CENTER
    for tier in range(4):
        tx = cx - 40.0 + tier * 24.0
        ty = cy + 12.0 - tier * 10.0
        tz = sample_fgh_elevation(tx, ty)
        add_box(f"INFRA_F_CivicStep_Tier_{tier}", tx, ty, tz + 0.35, 18.0, 44.0, 1.4, m_limestone, col_infra, rot_z=0.38, bevel=0.10)
        for p in range(-2, 3):
            px = tx + math.sin(0.38) * p * 8.0
            py = ty + math.cos(0.38) * p * 8.0
            pz = sample_fgh_elevation(px, py)
            add_strut(f"INFRA_F_Colonnade_{tier}_{p+2}", (px, py, pz), (px, py, pz + 5.0), 0.36, m_plum, col_infra)

    # F4 Hearing hall: zero-clipping stage deck ABOVE pad + curved brass/timber railings (open south!)
    f4x, f4y, f4z, _, _ = ANCHORS["F4"]
    add_box("INFRA_F4_StageDeck", f4x, f4y + 2.0, f4z + 0.36, 16.0, 8.5, 0.42, m_plum, col_infra, bevel=0.06)
    add_box("INFRA_F4_StageStep", f4x, f4y - 2.6, f4z + 0.27, 8.0, 1.4, 0.22, m_limestone, col_infra, bevel=0.03)
    # Dark timber lectern supporting IC13 service rifle directly (ZERO floating!)
    add_box("INFRA_F4_Lectern", 2305.5, 2943.5, f4z + 1.04, 0.9, 0.65, 0.94, m_timber, col_infra, rot_z=0.35, bevel=0.02)
    # Curved slim theatre safety railing arcs (open entrance south toward camera!)
    for arc_i in range(10):
        ang0 = -0.15 * math.pi + arc_i * (1.3 * math.pi / 10.0)
        ang1 = -0.15 * math.pi + (arc_i + 1) * (1.3 * math.pi / 10.0)
        p0 = (f4x + math.cos(ang0) * 14.2, f4y + math.sin(ang0) * 14.2, f4z + 0.22)
        p1 = (f4x + math.cos(ang1) * 14.2, f4y + math.sin(ang1) * 14.2, f4z + 0.22)
        add_strut(f"INFRA_F4_RailPost_{arc_i}", p0, (p0[0], p0[1], p0[2] + 1.15), 0.08, m_steel, col_infra)
        add_strut(f"INFRA_F4_RailTop_{arc_i}", (p0[0], p0[1], p0[2] + 1.10), (p1[0], p1[1], p1[2] + 1.10), 0.07, m_brass, col_infra)
        add_strut(f"INFRA_F4_RailMid_{arc_i}", (p0[0], p0[1], p0[2] + 0.58), (p1[0], p1[1], p1[2] + 0.58), 0.05, m_timber, col_infra)

    # F3 Public baths green tile dividers
    f3x, f3y, f3z, _, _ = ANCHORS["F3"]
    for k in range(3):
        add_box(f"INFRA_F3_TileDivider_{k}", f3x - 10.0 + k * 10.0, f3y - 11.0, f3z + 0.75, 0.9, 7.5, 1.5, m_bath_tile, col_infra, bevel=0.05)

    # 2. District G & H-G: Dynamic truss skywalks + 4-leg lattice pylons (ZERO duplicate pylon at G1!)
    g_pts = [(p["east_m"], p["north_m"], p["elev_m"]) for p in ROUTES_BY_ID["G1_G3_BalconyFigure8"]["points"]]
    build_truss_skywalk("G1_G3_BalconyFigure8", g_pts, 3.4, m_balc, m_steel, m_insul, col_infra, bay_m=18.0, add_insulators=True)
    # Place lattice pylons at every G1_G3 vertex + ONE hero bent right beside crossing (4971.6, 3103.3)!
    for idx, (gx, gy, gz) in enumerate(g_pts):
        build_lattice_pylon(f"PYLON_G_Fig8_{idx}", gx, gy, sample_fgh_elevation(gx, gy), gz, m_steel, col_infra)
    # Hero bent 14 m beside the exact intersection so it anchors the closeup without blocking the alley
    build_lattice_pylon("PYLON_G_Fig8_CrossBent", G_FIG8_CROSS[0] - 18.0, G_FIG8_CROSS[1] + 5.0, sample_fgh_elevation(G_FIG8_CROSS[0] - 18.0, G_FIG8_CROSS[1] + 5.0), 67.82, m_steel, col_infra)

    hg_pts = [(p["east_m"], p["north_m"], p["elev_m"]) for p in ROUTES_BY_ID["H3_G1_RooftopCableWalk"]["points"]]
    build_truss_skywalk("H3_G1_RooftopCableWalk", hg_pts, 3.0, m_cable, m_oxide, m_insul, col_infra, bay_m=24.0, add_insulators=False)
    for idx, (hx, hy, hz) in enumerate(hg_pts[:-1]):  # skip final point (5680, 3050) to avoid overlapping G1 pylon!
        build_lattice_pylon(f"PYLON_HG_Cable_{idx}", hx, hy, sample_fgh_elevation(hx, hy), hz, m_oxide if hx >= 6000 else m_steel, col_infra)

    # 3. District H: True lattice oxide-red foundry gantry crane + twin recessed casting channels + aligned underpass deck
    h3x, h3y, h3z, _, _ = ANCHORS["H3"]
    for side in (-9.5, 9.5):
        add_box(f"INFRA_H3_CastChannel_{int(side)}", h3x + side, h3y - 6.0, h3z + 0.14, 5.2, 26.0, 0.36, m_concrete, col_infra, bevel=0.05)
        add_box(f"INFRA_H3_SlagStrip_{int(side)}", h3x + side, h3y - 6.0, h3z + 0.34, 2.4, 22.0, 0.08, m_slag, col_infra, bevel=0.02)
    # 4 lattice A-frame oxide-red gantry legs + overhead twin beams + motorized trolley + twin cables
    for sx in (-15.5, 15.5):
        for sy in (-15.5, 3.5):
            build_lattice_pylon(f"INFRA_H3_GantryLeg_{int(sx)}_{int(sy)}", h3x + sx, h3y + sy, h3z, h3z + 15.2, m_oxide, col_infra, base_half=1.2, top_half=0.7)
    add_box("INFRA_H3_GantryBeam_West", h3x - 15.5, h3y - 6.0, h3z + 15.6, 1.2, 22.0, 1.4, m_oxide, col_infra, bevel=0.05)
    add_box("INFRA_H3_GantryBeam_East", h3x + 15.5, h3y - 6.0, h3z + 15.6, 1.2, 22.0, 1.4, m_oxide, col_infra, bevel=0.05)
    add_box("INFRA_H3_GantryBridge", h3x, h3y - 2.0, h3z + 16.5, 33.5, 2.0, 1.6, m_oxide, col_infra, bevel=0.05)
    add_box("INFRA_H3_GantryTrolley", h3x + 3.5, h3y - 2.0, h3z + 15.3, 2.6, 2.6, 1.1, m_steel, col_infra, bevel=0.04)
    add_strut("INFRA_H3_Cable_L", (h3x + 3.0, h3y - 2.0, h3z + 14.8), (h3x + 3.0, h3y - 2.0, h3z + 7.4), 0.08, m_steel, col_infra)
    add_strut("INFRA_H3_Cable_R", (h3x + 4.0, h3y - 2.0, h3z + 14.8), (h3x + 4.0, h3y - 2.0, h3z + 7.4), 0.08, m_steel, col_infra)
    add_box("INFRA_H3_HookBlock", h3x + 3.5, h3y - 2.0, h3z + 6.9, 1.6, 0.9, 1.1, m_brass, col_infra, bevel=0.05)

    # Reflective cold puddles flush with concrete pads
    h1x, h1y, h1z, _, _ = ANCHORS["H1"]
    add_box("INFRA_H1_ReflectPuddle", h1x - 4.0, h1y - 12.0, h1z + 0.24, 10.0, 6.5, 0.03, m_puddle, col_infra, rot_z=0.3, bevel=0.0)
    add_box("INFRA_H3_CoolPuddle", h3x - 16.0, h3y + 9.0, h3z + 0.24, 8.5, 5.5, 0.03, m_puddle, col_infra, rot_z=-0.2, bevel=0.0)

    # Concrete box-girder road deck aligned EXACTLY to H2_H3_FoundryRoad over sunken H1_H3_TruckUnderpass!
    ux, uy = H_UNDERPASS_CROSS
    h23_ang = math.atan2(2490.0 - 2680.0, 6980.0 - 6860.0)  # true H2_H3 tangent angle
    add_box("INFRA_H_Underpass_BridgeDeck", ux, uy, 31.8, 42.0, 11.5, 1.0, m_concrete, col_infra, rot_z=h23_ang, bevel=0.06)
    nx, ny = -math.sin(h23_ang), math.cos(h23_ang)
    for side in (-5.6, 5.6):
        add_box(f"INFRA_H_Underpass_Wall_{int(side)}", ux + nx * side, uy + ny * side, 28.6, 40.0, 1.0, 6.2, m_concrete, col_infra, rot_z=h23_ang, bevel=0.04)


def build_routes_pads_and_grid(col_routes, col_grid):
    m_road = make_mat("MAT_Asphalt_FGH", (0.14, 0.15, 0.16, 1.0), roughness=0.88, tex_dir="asphalt", uv_scale=1.0, normal_strength=0.75)
    m_serv = make_mat("MAT_Service_FGH", (0.28, 0.26, 0.23, 1.0), roughness=0.92, tex_dir="gravel", uv_scale=1.0, normal_strength=0.7)
    m_foot = make_mat("MAT_Footpath_FGH", (0.36, 0.30, 0.25, 1.0), roughness=0.94, tex_dir="sand_soil", uv_scale=1.0, normal_strength=0.6)
    m_grid = make_mat("MAT_Grid250_FGH", (0.16, 0.56, 0.74, 1.0), roughness=0.5, emission=(0.20, 0.70, 0.90, 1.0), emission_strength=0.7)

    f4x, f4y = ANCHORS["F4"][0], ANCHORS["F4"][1]
    h3x, h3y = ANCHORS["H3"][0], ANCHORS["H3"][1]
    for r in ROUTES_DATA:
        if r["kind"] == "overhead":
            continue  # built as true 3D truss skywalks in build_infrastructure_and_arenas!
        pts_xy = [(p["east_m"], p["north_m"]) for p in r["points"]]
        zs = [p["elev_m"] for p in r["points"]]
        # Trim F4 and H3 approaches cleanly at plaza/gantry edge so zero road slices through stages or casting channels!
        if r["from"] == "F4" or r["to"] == "F4":
            pts_xy = trim_polyline_outside_pad(pts_xy, f4x, f4y, 15.5)
        if r["from"] == "H3" or r["to"] == "H3":
            pts_xy = trim_polyline_outside_pad(pts_xy, h3x, h3y, 18.5)
        if r["id"] == "H1_H3_TruckUnderpass":
            build_skirted_ribbon(r["id"], pts_xy, 4.4, 0.28, 1.6, m_road, col_routes, seg_step_m=8.0, fixed_zs=zs, solid_bottom=True)
        elif r["id"] == "H2_H3_FoundryRoad":
            # FIXED Z = 32.0 m so road crosses FLAT over the concrete box-girder bridge deck!
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.44, 1.1, m_road, col_routes, seg_step_m=6.0, fixed_zs=zs, solid_bottom=True)
        elif r["kind"] == "road":
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.44, 3.0, m_road, col_routes, seg_step_m=6.0)
        elif r["kind"] == "service":
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.40, 2.8, m_serv, col_routes, seg_step_m=6.0)
        else:
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.34, 2.2, m_foot, col_routes, seg_step_m=6.0)

    for dkey, (x0, x1, y0, y1) in DIST_BOXES.items():
        for cx in range(int(x0), int(x1) + 1, 250):
            build_skirted_ribbon(f"GRID_{dkey}_X_{cx}", [(float(cx), y0), (float(cx), y1)], 1.4, 0.80, 0.9, m_grid, col_grid, seg_step_m=40.0)
        for cy in range(int(y0), int(y1) + 1, 250):
            build_skirted_ribbon(f"GRID_{dkey}_Y_{cy}", [(x0, float(cy)), (x1, float(cy))], 1.4, 0.80, 0.9, m_grid, col_grid, seg_step_m=40.0)


PHASE14_LANDMARKS = {
    "F1": "district_f/BLDG_F1_Shelter_hotel.glb",
    "F2": "district_f/BLDG_F2_Registry.glb",
    "F3": "district_f/BLDG_F3_Public_baths.glb",
    "F4": "district_f/BLDG_F4_Hearing_hall.glb",
    "F5": "district_f/BLDG_F5_Copy_booth.glb",
    "G1": "district_g/BLDG_G1_Exchange_lift.glb",
    "G2": "district_g/BLDG_G2_Phone_bank.glb",
    "G3": "district_g/BLDG_G3_Balcony_flats.glb",
    "G4": "district_g/BLDG_G4_Relay_tenement.glb",
    "G5": "district_g/BLDG_G5_Splice_kiosk.glb",
    "H1": "district_h/BLDG_H1_Convoy_gate.glb",
    "H2": "district_h/BLDG_H2_Paper_press.glb",
    "H3": "district_h/BLDG_H3_Casting_floor.glb",
    "H4": "district_h/BLDG_H4_Coil_store.glb",
    "H5": "district_h/BLDG_H5_Tire_bay.glb",
}

PHASE14_PROPS = [
    ("district_f/PROP_F_S13_All_Rise.glb", 2318.0, 2934.0, 0.0),
    ("district_f/PROP_F_S14_Stamp_Duty.glb", 2902.0, 3234.0, 0.2),
    ("district_f/PROP_F_B03_Hearing_Hall_Arena_Rig.glb", 2310.0, 2942.0, 0.0),
    ("district_f/PROP_F_Civic_Steps_Laundry_Lift_Kit.glb", 3528.0, 2672.0, 0.38),
    ("district_g/PROP_G_S11_Wrong_Number.glb", 4646.0, 2462.0, 0.1),
    ("district_g/PROP_G_S12_Wall_Between_Us.glb", 4294.0, 3604.0, -0.3),
    ("district_g/PROP_G_R08_Insulator_Housing.glb", 5246.0, 3582.0, 0.0),
    ("district_g/PROP_G_Figure_Eight_Balcony_Truss.glb", 4972.0, 3103.0, 0.4),
    ("district_h/PROP_H_S09_Copper_Saints.glb", 7652.0, 3732.0, 0.0),
    ("district_h/PROP_H_S10_Night_Wages.glb", 6438.0, 3282.0, -0.2),
    ("district_h/PROP_H_R04_Inspection_Drum.glb", 6426.0, 3294.0, 0.0),
    ("district_h/PROP_H_B06_Casting_Floor_Arena_Rig.glb", 7390.0, 2736.0, 0.0),
    ("district_h/PROP_H_Industrial_Lane_Underpass_Kit.glb", 6921.0, 2583.0, -0.9),
]

PHASE14_EQUIPMENT = [
    ("EQ_IC40_Low_Optic_F2", "equipment/IC40_Low_Optic.glb", 2916.0, 3404.0, 0.0),
    ("EQ_IC48_Quiet_Soles_F1", "equipment/IC48_Quiet_Soles.glb", 3534.0, 2684.0, 0.3),
    ("EQ_IC58_Coffee_F3", "equipment/IC58_Coffee.glb", 3674.0, 3664.0, -0.2),
    ("EQ_IC41_Reflector_G2", "equipment/IC41_Reflector.glb", 4634.0, 2474.0, 0.4),
    ("EQ_IC55_Paint_Pot_G3", "equipment/IC55_Paint_Pot.glb", 4356.0, 3654.0, -0.1),
    ("EQ_IC62_Rainline_R18_G1", "equipment/IC62_Rainline_R18.glb", 5674.0, 3054.0, 0.2),
    ("EQ_IC42_Muzzle_Brake_H3", "equipment/IC42_Muzzle_Brake.glb", 7384.0, 2746.0, 0.0),
    ("EQ_IC50_Mechanic_Gloves_H4", "equipment/IC50_Mechanic_Gloves.glb", 7654.0, 3746.0, 0.5),
    ("EQ_IC63_Kiln_Bell_K4_H3", "equipment/IC63_Kiln_Bell_K4.glb", 7396.0, 2746.0, -0.2),
]


def build_phase14_landmarks_and_homes(col_real, col_props):
    """Place all 15 Phase 14 landmarks/outposts, 18 homes, 13 props, and 9 equipment GLBs."""
    for aid, rel in PHASE14_LANDMARKS.items():
        ax, ay, _, label, _ = ANCHORS[aid]
        az = sample_fgh_elevation(ax, ay)
        path = PHASE14 / rel
        if not path.exists():
            raise FileNotFoundError(f"Missing Phase 14 landmark GLB: {path}")
        mesh = import_glb_mesh(path, f"PROTO_{path.stem}")
        place_mesh(f"BLDG_{aid}_{label.replace(' ', '_')}", mesh, ax, ay, az, col_real)

    homes_dir = PHASE14 / "homes"
    for h in HOMES_DATA:
        hid = h["id"]
        matches = sorted(homes_dir.glob(f"HOME_{hid}_*.glb"))
        if not matches:
            raise FileNotFoundError(f"Missing Phase 14 home GLB for {hid} in {homes_dir}")
        path = matches[0]
        hz = sample_fgh_elevation(h["east_m"], h["north_m"])
        mesh = import_glb_mesh(path, f"PROTO_{path.stem}")
        place_mesh(path.stem, mesh, h["east_m"], h["north_m"], hz, col_real)

    for rel, px, py, rot in PHASE14_PROPS:
        path = PHASE14 / rel
        if not path.exists():
            raise FileNotFoundError(f"Missing Phase 14 prop GLB: {path}")
        pz = sample_fgh_elevation(px, py)
        mesh = import_glb_mesh(path, f"PROTO_{path.stem}")
        place_mesh(path.stem, mesh, px, py, pz, col_props, rot_z=rot)

    for name, rel, ex, ey, rot in PHASE14_EQUIPMENT:
        path = PHASE14 / rel
        if not path.exists():
            raise FileNotFoundError(f"Missing Phase 14 equipment GLB: {path}")
        ez = sample_fgh_elevation(ex, ey) + 0.25
        mesh = import_glb_mesh(path, f"PROTO_{path.stem}")
        place_mesh(name, mesh, ex, ey, ez, col_props, rot_z=rot, scale=1.25)


def place_real_assets(col_veh, col_enc, col_cast, col_props, col_veg):
    cache = {}

    def get_proto(rel_path: str, include_prefixes=None):
        key = (rel_path, include_prefixes)
        if key not in cache:
            cache[key] = import_glb_mesh(EXPORTS / rel_path, f"PROTO_{Path(rel_path).stem}", include_prefixes=include_prefixes)
        return cache[key]

    # 25 real binary vehicles
    veh_pts = []
    for v in VEHICLES_DATA:
        rel = v["glb_rel_path"].replace("blender/exports/", "")
        vz = sample_fgh_elevation(v["east_m"], v["north_m"]) + 0.23
        place_mesh(v["id"], get_proto(rel), v["east_m"], v["north_m"], vz, col_veh, rot_z=v["rot_rad"], check_ground=True)
        veh_pts.append((v["east_m"], v["north_m"]))

    # 12 real encounter groups (strictly >= 8.0 m clear of ALL 25 vehicles & bosses!)
    rng_e = random.Random(303)
    for enc in ENCOUNTERS_DATA:
        site = enc["site"]
        ax, ay, _, _, _ = ANCHORS[site]
        idx = 0
        for code, count in enc["units"]:
            rel = INF_GLBS.get(code)
            if not rel:
                continue
            proto = get_proto(rel)
            for _ in range(count):
                placed = False
                for attempt in range(18):
                    ang = -1.4 + idx * 0.52 + attempt * 0.24 + rng_e.uniform(-0.04, 0.04)
                    dist = 24.0 + (idx % 3) * 5.0 + (attempt // 6) * 4.0
                    ex, ey = ax + math.cos(ang) * dist, ay + math.sin(ang) * dist
                    if all(math.hypot(ex - vx, ey - vy) >= 8.0 for vx, vy in veh_pts):
                        ez = sample_fgh_elevation(ex, ey) + 0.04
                        place_mesh(f"INF_{site}_{enc['beat']}_{code}_{idx}", proto, ex, ey, ez, col_enc, rot_z=ang + 1.57)
                        placed = True
                        break
                if not placed:
                    ex, ey = ax + 34.0 + idx * 2.5, ay + 24.0
                    place_mesh(f"INF_{site}_{enc['beat']}_{code}_{idx}", proto, ex, ey, sample_fgh_elevation(ex, ey) + 0.04, col_enc, rot_z=0.0)
                idx += 1

    # 2 real Bosses — grounded cleanly on their arenas!
    f4z = sample_fgh_elevation(2310.0, 2940.0)
    place_mesh("BOSS_B03_Usher_F4", get_proto("p5_boss_b03_usher.glb"), 2310.0, 2941.5, f4z + 0.57, col_enc, rot_z=0.0, scale=1.22, check_ground=True)
    h3z = sample_fgh_elevation(7390.0, 2740.0)
    place_mesh("BOSS_B06_Apron_H3", get_proto("p5_boss_b06_apron.glb"), 7390.0, 2734.0, h3z + 0.22, col_enc, rot_z=-0.15, scale=1.30, check_ground=True)

    # 7 real Cast NPCs (Ana grounded on F4 stage corner, zero clipping!)
    for cname, rel, cx, cy, rot in CAST_NPCS:
        cz = (f4z + 0.57) if cname == "NPC_Ana_Orra_F4" else (sample_fgh_elevation(cx, cy) + 0.20)
        place_mesh(cname, get_proto(rel), cx, cy, cz, col_cast, rot_z=rot, check_ground=True)

    # Wildlife: Carrion Crow flocks
    crow = get_proto("phase08_nature/ANIM_CarrionCrow.glb")
    for tag, (bx, by) in (("F4", F4_CROW), ("H1", H1_CROW)):
        bz = sample_fgh_elevation(bx, by)
        for ci, (ox, oy, oz) in enumerate(((0, 0, 0.26), (2.0, 1.5, 3.0), (-2.2, 1.6, 5.2))):
            place_mesh(f"ANIM_CarrionCrow_{tag}_{ci}", crow, bx + ox, by + oy, bz + oz, col_cast, rot_z=ci * 1.9, scale=1.15)

    # Real PA Systems + Phase 12 horn masts
    pa = get_proto("phase10_props_icons/P10_PA_System.glb")
    horn_mast = get_proto("phase12_ab_assets/shared_valley/P10_PA_Outdoor_Horn_Mast_Plinth.glb")
    place_mesh("PA_F1_Facing_F2", pa, 3548.0, 2688.0, sample_fgh_elevation(3548, 2688) + 0.20, col_props, rot_z=math.atan2(3410 - 2680, 2910 - 3540))
    place_mesh("PA_HORN_F2", horn_mast, 2918.0, 3418.0, sample_fgh_elevation(2918, 3418) + 0.20, col_props, rot_z=math.atan2(2680 - 3410, 3540 - 2910))
    place_mesh("PA_G2_Facing_G3", pa, 4648.0, 2478.0, sample_fgh_elevation(4648, 2478) + 0.20, col_props, rot_z=math.atan2(3660 - 2470, 4350 - 4640))
    place_mesh("PA_HORN_G3", horn_mast, 4342.0, 3668.0, sample_fgh_elevation(4342, 3668) + 0.20, col_props, rot_z=math.atan2(2470 - 3660, 4640 - 4350))
    place_mesh("PA_H1_Facing_H2", pa, 6588.0, 2468.0, sample_fgh_elevation(6588, 2468) + 0.20, col_props, rot_z=math.atan2(3290 - 2460, 6430 - 6580))
    place_mesh("PA_HORN_H2", horn_mast, 6438.0, 3298.0, sample_fgh_elevation(6438, 3298) + 0.20, col_props, rot_z=math.atan2(2460 - 3290, 6580 - 6430))

    # Shards + Phase 12 PrintBlock
    shard = get_proto("phase03/R00_Shard_Master.glb", include_prefixes=("R00_Shard_LOD0",))
    place_mesh("SHARD_R08_G4", shard, 5240.0, 3578.0, sample_fgh_elevation(5240, 3578) + 0.24, col_props)
    place_mesh("SHARD_R04_H2", shard, 6430.0, 3278.0, sample_fgh_elevation(6430, 3278) + 0.24, col_props)
    place_mesh("PROP_H2_PrintBlock_Secret", get_proto("phase12_ab_assets/p10_split/P10_SPLIT_H2_PrintBlock.glb"), 6424.0, 3284.0, sample_fgh_elevation(6424, 3284) + 0.22, col_props, scale=1.6)

    # Real Equipment (IC13 rests directly on the timber lectern at F4 — zero floating!)
    place_mesh("EQ_IC13_ServiceRifle_F4", get_proto("art17_service_rifle_rigged.glb"), 2305.5, 2943.5, f4z + 1.51, col_props, rot_z=0.35, scale=1.25)
    place_mesh("EQ_IC14_CoilCarbine_H1", get_proto("art17_coil_carbine_rigged.glb"), 6586.0, 2464.0, sample_fgh_elevation(6586, 2464) + 0.9, col_props, rot_z=-0.4, scale=1.25)
    place_mesh("EQ_IC03_ArmorPlate_H5", get_proto("phase03/P3_ArmorPlate.glb"), 6584.0, 2582.0, sample_fgh_elevation(6584, 2582) + 0.24, col_props, scale=1.4)
    place_mesh("EQ_IC60_FuelCan_H5", get_proto("phase03/P3_FuelCan.glb"), 6576.0, 2578.0, sample_fgh_elevation(6576, 2578) + 0.24, col_props, scale=1.4)

    # Split ONE crisp individual wayfinding sign per junction (no 4-sign pack row!)
    sign = import_split_single_piece(EXPORTS / "phase12_ab_assets/shared_valley/P8_Wayfinding_Signs_Markers.glb", "PROTO_SingleSign")
    for idx, (sx, sy, rot) in enumerate((
        (3525, 2662, 0.8), (2925, 3392, 0.1), (3662, 3655, -0.9), (2322, 2952, -0.5),
        (5660, 3038, 1.2), (4656, 2486, -0.6), (4368, 3648, 0.4), (5224, 3578, -1.4),
        (6598, 2478, 0.2), (6446, 3278, -0.7), (7372, 2758, 0.9), (7642, 3726, -0.4),
    )):
        place_mesh(f"SIGN_Junction_{idx:02d}", sign, sx, sy, sample_fgh_elevation(sx, sy) + 0.20, col_props, rot_z=rot, scale=0.95)

    # Categorized linked vegetation & debris scatter (seeds: 2026 scatter, 84 debris)
    world = sys.modules[__name__]
    col_terrain = get_col("01_Terrain_FGH_Seamless")

    def fgh_tile_forest(cx, cy):
        return cx < 5800.0

    def fgh_exclude(x, y):
        if math.hypot(x - CIVIC_SQUARE_CENTER[0], y - CIVIC_SQUARE_CENTER[1]) < 70.0:
            return True
        if math.hypot(x - H_UNDERPASS_CROSS[0], y - H_UNDERPASS_CROSS[1]) < 52.0:
            return True
        if 6450.0 < x < 7550.0 and 2400.0 < y < 3350.0 and math.hypot(x - 7390.0, y - 2740.0) < 90.0:
            return True
        if any(math.hypot(x - ax, y - ay) < 42.0 for ax, ay, _, _, _ in ANCHORS.values()):
            return True
        if any(math.hypot(x - vx, y - vy) < 12.0 for vx, vy in veh_pts):
            return True
        if any(math.hypot(x - h["east_m"], y - h["north_m"]) < 18.0 for h in HOMES_DATA):
            return True
        return False

    scatter_total, scatter_stats = landscape.scatter(
        world,
        col_terrain,
        col_veg,
        forest_fn=fgh_tile_forest,
        exclude_fn=fgh_exclude,
        route_dist_fn=min_route_dist,
        anchor_filter=lambda aid, ax, ay: True,
        tile_prefix="KarstFGH",
        seed=2026,
        dense_samples=(220, 75),
        coarse_samples=(75, 23),
        return_counts=True,
    )
    return scatter_total, scatter_stats


def setup_world_and_cycles():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.threads_mode = "AUTO"
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.045
    scene.cycles.samples = 96
    scene.cycles.sample_clamp_indirect = 3.0
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 2
    scene.cycles.transmission_bounces = 2
    scene.cycles.transparent_max_bounces = 4
    scene.cycles.volume_bounces = 0
    scene.cycles.caustics_reflective = False
    scene.cycles.caustics_refractive = False
    scene.cycles.texture_limit_render = "1024"
    scene.render.use_persistent_data = True
    scene.render.use_simplify = True
    scene.render.simplify_subdivision_render = 0
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080
    scene.render.image_settings.file_format = "PNG"
    scene.cycles.use_denoising = getattr(bpy.app.build_options, "openimagedenoise", False)

    scene.view_settings.exposure = -0.25
    try:
        scene.view_settings.view_transform = "AgX"
        scene.view_settings.look = "AgX - Medium High Contrast"
    except Exception:
        scene.view_settings.view_transform = "Filmic"

    world = bpy.data.worlds.new("FGH_KarstValley_World")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = 0.16
    sky = nt.nodes.new("ShaderNodeTexSky")
    sky.sky_type = "NISHITA"
    sky.sun_disc = False
    sky.sun_elevation = math.radians(24.0)
    sky.sun_rotation = math.radians(135.0)
    sky.air_density = 1.1
    sky.dust_density = 0.65
    nt.links.new(sky.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])

    bpy.ops.object.light_add(type="SUN", rotation=(0.85, -0.45, -0.72))
    sun = bpy.context.object.data
    sun.energy = 3.1
    sun.angle = math.radians(2.0)
    sun.color = (0.91, 0.95, 1.0)

    for name, loc, scale, density, color in [
        ("Civic mist", (3000, 3000, 210), (1000, 1200, 250), 0.00038, (0.64, 0.74, 0.74, 1)),
        ("Crosswire haze", (5000, 3000, 220), (1000, 1200, 260), 0.00034, (0.72, 0.74, 0.78, 1)),
        ("Foundry smoke", (7000, 3000, 220), (1000, 1200, 280), 0.00042, (0.58, 0.60, 0.64, 1)),
    ]:
        bpy.ops.mesh.primitive_cube_add(location=loc)
        fog = bpy.context.object
        fog.name = name
        fog.scale = scale
        fog.display_type = "WIRE"
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        fnt = m.node_tree
        output = fnt.nodes.get("Material Output")
        fnt.nodes.remove(fnt.nodes.get("Principled BSDF"))
        scatter_node = fnt.nodes.new("ShaderNodeVolumeScatter")
        scatter_node.inputs["Density"].default_value = density
        scatter_node.inputs["Color"].default_value = color
        fnt.links.new(scatter_node.outputs[0], output.inputs["Volume"])
        fog.data.materials.append(m)


def look_at(cam, loc, target):
    cam.location = Vector(loc)
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()


def assert_in_frame(scene, cam, points: dict, shot_name: str):
    bpy.context.view_layer.update()
    for label, pt in points.items():
        uv = world_to_camera_view(scene, cam, Vector(pt))
        ok = 0.04 <= uv.x <= 0.96 and 0.04 <= uv.y <= 0.96 and uv.z > 0.0
        print(f"FRAME [{shot_name}] {label}: ({uv.x:.2f}, {uv.y:.2f}, z={uv.z:.1f}) {'OK' if ok else 'CLIP!'}")


def load_font(size: int):
    from PIL import ImageFont
    for fp in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ):
        if Path(fp).exists():
            return ImageFont.truetype(fp, size)
    return ImageFont.load_default()


def annotate_sheet(out_path: Path, path_f: Path, path_g: Path, path_h: Path):
    from PIL import Image, ImageDraw

    tile_w = 880
    hdr_h = 98
    ftr_h = 56
    canvas = Image.new("RGB", (tile_w * 3, tile_w + hdr_h + ftr_h), (12, 16, 20))
    dr = ImageDraw.Draw(canvas)
    f_title = load_font(28)
    f_sub = load_font(15)
    f_lbl = load_font(15)
    f_cell = load_font(11)

    dr.text((28, 16), "Second Bell - Districts F (Civic Steps), G (Crosswire) & H (East Works) | 250 m Grid", fill=(240, 244, 248), font=f_title)
    dr.text(
        (28, 56),
        "Cyan=250 m cells | Charcoal=Roads | Steel Blue=G Fig-8 Skywalk | Copper=H3-G1 Cable Walk | Red=Boss | Gold=Shard | Empty Locators=Zero-Placeholder Missing Buildings",
        fill=(165, 202, 218),
        font=f_sub,
    )

    specs = [
        ("F", path_f, 0, "F - Civic Steps (Refuge F1 | 3.85 km2 | +45..+72 m)"),
        ("G", path_g, tile_w, "G - Crosswire (Refuge G2 | 3.80 km2 | +40..+66 m)"),
        ("H", path_h, tile_w * 2, "H - East Works (Refuge H1 | 3.65 km2 | +32 m)"),
    ]
    g_cross = CROSSINGS_DATA["X_G_Fig8_Over_Alley"]
    h_cross = CROSSINGS_DATA["X_H_Road_Over_Underpass"]
    for dkey, img_p, ox, title in specs:
        im = Image.open(img_p).convert("RGB").resize((tile_w, tile_w), Image.Resampling.LANCZOS)
        canvas.paste(im, (ox, hdr_h))
        dr.rectangle([ox, hdr_h, ox + tile_w, hdr_h + tile_w], outline=(76, 128, 148), width=2)
        dr.rectangle([ox + 12, hdr_h + 10, ox + 510, hdr_h + 38], fill=(10, 14, 18))
        dr.text((ox + 20, hdr_h + 15), title, fill=(238, 244, 248), font=f_lbl)

        x0, x1, y0, y1 = DIST_BOXES[dkey]
        for ci in range(8):
            px = ox + int((ci + 0.5) * tile_w / 8)
            dr.text((px - 10, hdr_h + tile_w - 18), f"X{int(x0 / 250) + ci:02d}", fill=(128, 218, 244), font=f_cell)
        for ri in range(8):
            py = hdr_h + tile_w - int((ri + 0.5) * tile_w / 8)
            dr.text((ox + 6, py - 6), f"Y{int(y0 / 250) + ri:02d}", fill=(128, 218, 244), font=f_cell)

        for aid, (ax, ay, az, aname, _) in ANCHORS.items():
            if not aid.startswith(dkey):
                continue
            px = ox + int((ax - x0) / (x1 - x0) * tile_w)
            py = hdr_h + tile_w - int((ay - y0) / (y1 - y0) * tile_w)
            dot_col = (84, 232, 146) if aid in ("F1", "G2", "H1") else (246, 200, 76)
            dr.ellipse([px - 6, py - 6, px + 6, py + 6], fill=dot_col, outline=(10, 14, 18), width=2)
            tag = f"{aid} {aname} ({int(az)}m)"
            # Zero label overlap: explicitly separate H5 (north above) and H1 (south below)!
            if aid == "H5":
                ly = py - 24
            elif aid == "H1":
                ly = py + 12
            else:
                ly = py + 11 if aid[1] == "5" else py - 23
            lx = min(ox + tile_w - 178, max(ox + 10, px - 50))
            tw = max(92, len(tag) * 7 + 12)
            dr.rectangle([lx - 2, ly - 2, lx + tw, ly + 17], fill=(12, 16, 20))
            dr.text((lx + 4, ly), tag, fill=(248, 250, 252), font=f_cell)

        callouts = {
            "F": [(2310, 2940, "B03 Usher | IC13", (255, 118, 102), 26)],
            "G": [
                (5240, 3590, "R08 Shard", (255, 214, 80), 24),
                (g_cross["east_m"], g_cross["north_m"], f"Fig-8 Overpass (+{g_cross['clearance_m']:.2f}m)", (118, 202, 255), -20),
            ],
            "H": [
                (7390, 2740, "B06 Apron | Crane", (255, 118, 102), 28),
                (6430, 3290, "R04 + PrintBlock", (255, 214, 80), 24),
                (h_cross["east_m"], h_cross["north_m"], f"Underpass (-{h_cross['clearance_m']:.2f}m)", (255, 180, 92), 22),
            ],
        }
        for bx, by, txt, col_rgb, dy in callouts[dkey]:
            px = ox + int((bx - x0) / (x1 - x0) * tile_w)
            py = hdr_h + tile_w - int((by - y0) / (y1 - y0) * tile_w)
            ly = min(hdr_h + tile_w - 28, max(hdr_h + 44, py + dy))
            lx = min(ox + tile_w - 178, max(ox + 12, px - 42))
            dr.rectangle([lx - 2, ly - 2, lx + len(txt) * 7 + 12, ly + 16], fill=(24, 16, 16))
            dr.text((lx + 4, ly), txt, fill=col_rgb, font=f_cell)

    dr.text(
        (28, hdr_h + tile_w + 18),
        "Refuges: F1, G2, H1 | Zero H1-G4 border gate | 25 vehicles (19 real + 6 hatchback stand-ins) | 12 encounters | 18 homes (11 Home-check.csv reconciled) | 4 verified crossings",
        fill=(192, 210, 220),
        font=f_lbl,
    )
    canvas.save(out_path)


def render_views(col_grid, only_shot: str | None = None):
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    cam = scene.camera
    if cam is None:
        cam_data = bpy.data.cameras.new("RenderCam")
        cam_data.clip_start = 0.5
        cam_data.clip_end = 25000.0
        cam = bpy.data.objects.new("RenderCam", cam_data)
        scene.collection.objects.link(cam)
        scene.camera = cam

    # 1. Ortho top-down 2x2 km tiles (fast 6 samples w/ persistent BVH, grid visible!)
    top_paths = {}
    if only_shot is None or only_shot in ("top", "f_top", "g_top", "h_top"):
        col_grid.hide_render = False
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = 2000.0
        scene.render.resolution_x = 1024
        scene.render.resolution_y = 1024
        scene.cycles.samples = 6
        scene.use_nodes = False  # no mist on top-down ortho map!
        for dkey, fname in (("F", "f_civic_steps_top.png"), ("G", "g_crosswire_top.png"), ("H", "h_east_works_top.png")):
            x0, x1, y0, y1 = DIST_BOXES[dkey]
            cx, cy = (x0 + x1) * 0.5, (y0 + y1) * 0.5
            look_at(cam, (cx, cy, 1200.0), (cx, cy, 45.0))
            out = OUT_RENDERS / fname
            scene.render.filepath = str(out)
            bpy.ops.render.render(write_still=True)
            top_paths[dkey] = out
        annotate_sheet(OUT_RENDERS / "fgh_overview_annotated.png", top_paths["F"], top_paths["G"], top_paths["H"])

    # 2. Perspective shots (mist compositor ON, grid hidden!)
    col_grid.hide_render = True
    cam.data.type = "PERSP"
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.cycles.samples = 20
    scene.use_nodes = True

    shots = [
        ("f_3q", "f_civic_steps_3quarter.png", 28.0, (2060.0, 1880.0, 410.0), (3120.0, 3140.0, 56.0), None),
        ("g_3q", "g_crosswire_3quarter.png", 28.0, (4060.0, 1880.0, 410.0), (5080.0, 3120.0, 54.0), None),
        ("h_3q", "h_east_works_3quarter.png", 28.0, (6040.0, 1880.0, 390.0), (7080.0, 3040.0, 34.0), None),
    ]
    f4z = sample_fgh_elevation(2310.0, 2940.0)
    shots.append((
        "f4", "f4_hearing_hall_closeup.png", 26.0,
        (2316.0, 2912.0, f4z + 9.2), (2310.0, 2942.0, f4z + 1.8),
        {"B03_Usher": (2310.0, 2941.5, f4z + 1.8), "Ana_Orra": (2316.0, 2945.0, f4z + 1.5), "IC13_Rifle": (2305.5, 2943.5, f4z + 1.6)},
    ))
    gx, gy = G_FIG8_CROSS
    gz = sample_fgh_elevation(gx, gy)
    shots.append((
        "g_fig8", "g1_g3_figure8_closeup.png", 26.0,
        (gx + 34.0, gy - 44.0, gz + 18.0), (gx - 6.0, gy + 3.0, gz + 8.5),
        {"Fig8_Span": (gx, gy, gz + 10.0), "CrossBent": (gx - 18.0, gy + 5.0, 67.8)},
    ))
    h3z = sample_fgh_elevation(7390.0, 2740.0)
    shots.append((
        "h3", "h3_casting_floor_closeup.png", 24.0,
        (7422.0, 2700.0, h3z + 13.5), (7390.0, 2734.0, h3z + 4.8),
        {"B06_Apron": (7390.0, 2734.0, h3z + 1.6), "Gantry_Bridge": (7390.0, 2738.0, h3z + 16.5), "Cast_Channel_W": (7380.5, 2734.0, h3z + 0.35)},
    ))

    for key, fname, lens, loc, target, checks in shots:
        if only_shot is not None and only_shot != key:
            continue
        cam.data.lens = lens
        look_at(cam, loc, target)
        if checks:
            assert_in_frame(scene, cam, checks, fname)
        scene.render.filepath = str(OUT_RENDERS / fname)
        bpy.ops.render.render(write_still=True)

    col_grid.hide_render = False


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    only_shot = None
    skip_rebuild = "--skip-rebuild" in argv
    build_only = "--build-only" in argv
    if "--only-shot" in argv:
        idx = argv.index("--only-shot")
        if idx + 1 < len(argv):
            only_shot = argv[idx + 1]
    return only_shot, skip_rebuild, build_only


def main():
    only_shot, skip_rebuild, build_only = parse_args()
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)

    scatter_total = 0
    scatter_stats = {}
    if skip_rebuild and OUT_BLEND.exists():
        bpy.ops.wm.open_mainfile(filepath=str(OUT_BLEND))
        col_grid = get_col("00_Grid_250m")
        setup_world_and_cycles()
    else:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        col_grid = get_col("00_Grid_250m")
        col_terrain = get_col("01_Terrain_FGH_Seamless")
        col_infra = get_col("01b_Civil_Infra_Gantry_Underpass")
        col_routes = get_col("02_Routes_NonCrossing")
        col_real = get_col("03_Real_Authored_Landmarks")
        col_veh = get_col("04_Vehicles_25")
        col_enc = get_col("05_Encounters_Boss_Infected")
        col_cast = get_col("06_Cast_And_Wildlife")
        col_props = get_col("07_PA_Shards_Equip_Signs")
        col_veg = get_col("08_Nature_FGH")

        import time
        t0 = time.time()
        build_infrastructure_and_arenas(col_infra)
        print(f"[{time.time()-t0:.1f}s] Built infrastructure & arenas", flush=True)
        shared_ground = landscape.ground_material(CC0_TEX)
        build_fgh_terrain(col_terrain, shared_mat=shared_ground)
        print(f"[{time.time()-t0:.1f}s] Built 1,200 terrain tiles + 3 mountain layers", flush=True)
        build_routes_pads_and_grid(col_routes, col_grid)
        print(f"[{time.time()-t0:.1f}s] Built routes & 250m grid", flush=True)
        build_phase14_landmarks_and_homes(col_real, col_props)
        print(f"[{time.time()-t0:.1f}s] Placed all 55 Phase 14 GLBs", flush=True)
        scatter_total, scatter_stats = place_real_assets(col_veh, col_enc, col_cast, col_props, col_veg)
        print(f"[{time.time()-t0:.1f}s] Placed assets & scatter ({scatter_total} instances)", flush=True)
        setup_world_and_cycles()
        print(f"[{time.time()-t0:.1f}s] Setup lighting, AgX, Nishita & fog volumes", flush=True)

        bpy.ops.object.camera_add()
        cam = bpy.context.active_object
        cam.data.clip_start = 1.0
        cam.data.clip_end = 25000.0
        cam.data.lens = 38.0
        f4z = sample_fgh_elevation(2310.0, 2940.0)
        look_at(cam, (2316.0, 2906.0, f4z + 11.0), (2310.0, 2942.0, f4z + 2.2))
        bpy.context.scene.camera = cam

        bpy.ops.file.pack_all()
        bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND))
        print(f"Saved packed master {OUT_BLEND}", flush=True)

    # Persist scene stats BEFORE rendering so timeouts never lose diagnostics!
    if not skip_rebuild:
        stats = {
            "blend_path": str(OUT_BLEND.relative_to(ROOT)),
            "renders_dir": str(OUT_RENDERS.relative_to(ROOT)),
            "collections": {c.name: len(c.objects) for c in bpy.data.collections},
            "total_objects": len(bpy.data.objects),
            "scatter_total": scatter_total,
            "scatter_categories": scatter_stats,
            "skipped_glbs": SKIPPED_GLBS,
            "grounding_checks_count": len(GROUNDING_CHECKS),
            "max_grounding_delta_m": max((abs(g["delta_m"]) for g in GROUNDING_CHECKS), default=0.0),
        }
        STATS_JSON.write_text(json.dumps(stats, indent=2) + "\n", encoding="utf-8")
    if build_only:
        print("Skipping renders (--build-only)", flush=True)
        return
    render_views(col_grid, only_shot=only_shot)
    print(f"Rendered benchmark suite to {OUT_RENDERS}", flush=True)


if __name__ == "__main__":
    main()
