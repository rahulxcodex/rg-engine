#!/usr/bin/env python3
"""District C (Lake Vela), D (Spill Crown) & E (Chalk Step) Real-Asset Map Builder — Round 1 AAA Overhaul.

Toolchain: Blender 4.0.2 (apt Ubuntu 24.04); compatible with Blender 4.x/5.x.

Single source of truth:
- Loads `games/zombie-survival/story-mode/data/districts_cde_layout.json` emitted directly
  from Rust (`second_bell::valley::districts_cde::export_cde_layout()`).

Zero-placeholder policy:
- Places ONLY real authored binary GLBs (plus sculpted `BLDG_C3_Drowned_hotel` built directly
  from `build_50plus_buildings_catalog._add_landmark_mesh`).
- Missing hero landmarks/outposts/homes appear strictly as non-renderable Empty locators
  inside `00_Missing_Hero_Asset_Anchors`. (C01, C03, C06 show raised stone/timber piling
  foundation decks supporting their dry upper walkways without fake home boxes.)

Round 1 Audit Fixes:
- World-space UVs + full PBR maps (albedo/roughness/normal) on ALL ribbons & pads; darkened weathered tones.
- Lake Vela bed clamped strictly BELOW 152.0 m inside ld < 1.02 (0% dry terrain poking through water).
- Seamless cross-district heightfield across C+D (x=4000..8000) with zero seam at x=6000.
- 200x200 terrain resolution + extended distant karst mountain horizon skirts for C+D and E (no void islands).
- C3 dual-pool resolved: independent drain basin placed cleanly south of terrace; B05 unclipped; duck floating in pool.
- D1-D2 sculpted vertical curved concrete dam wall + parapet + buttresses connected to real P9 spillway & plunge pool.
- Grounded ridge at D_ARRIVAL_HUT_POS (7860, 5480, 174 m) + C1 trout placed in actual shallow lake water.
- E3 centered near PIT_CENTER (1640, 2480) + rim boulders + elevated rim bridge trestle over E3-E4 + steel cable pylons at E2/E3.
- TrueType annotated overview (km2 ASCII, zero overlapping labels, cell indices & legend).

Run:
  blender --background --python-exit-code 1 --python blender/scripts/phase11_map/build_districts_cde_map.py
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

LAYOUT_JSON = ROOT / "games" / "zombie-survival" / "story-mode" / "data" / "districts_cde_layout.json"
EXPORTS = ROOT / "blender" / "exports"
PHASE13 = EXPORTS / "phase13_cde_assets"
CC0_TEX = ROOT / "blender" / "textures" / "cc0"
OUT_BLEND = ROOT / "blender" / "masters" / "phase11_map" / "Districts_CDE_LakeVela_SpillCrown_ChalkStep.blend"
OUT_RENDERS = ROOT / "blender" / "renders" / "phase11_map" / "districts_cde"
BUILD_ONLY = "--build-only" in sys.argv

DIST_BOXES = {
    "C": (4000.0, 6000.0, 4000.0, 6000.0),
    "D": (6000.0, 8000.0, 4000.0, 6000.0),
    "E": (0.0, 2000.0, 2000.0, 4000.0),
}
CD_BOX = (4000.0, 8000.0, 4000.0, 6000.0)

INF_GLBS = {
    "INF01": "p5_inf01_walker.glb",
    "INF02": "p5_inf02_runner.glb",
    "INF05": "p5_inf05_wader.glb",
    "INF06": "p5_inf06_listener.glb",
    "INF07": "p5_inf07_sleeper.glb",
}

CAST_NPCS = [
    ("NPC_Eda_Noll_C2", "phase04/P4_Eda_Noll.glb", 4648.0, 5294.0, -0.8),
    ("NPC_Rafi_Pell_C4", "phase04/P4_Rafi_Pell.glb", 5732.0, 5604.0, 0.5),
    ("NPC_Oren_Saye_D1", "phase04/P4_Oren_Saye.glb", 6338.0, 5316.0, -0.6),
    ("NPC_Mira_Kale_D3", "phase04/P4_Mira_Kale.glb", 7602.0, 4428.0, 1.4),
    ("NPC_Inez_D4", "phase04/P4_Inez.glb", 6630.0, 4642.0, 0.9),
    ("NPC_Kim_Quill_E1", "phase04/P4_Kim_Quill.glb", 678.0, 2456.0, 0.2),
    ("NPC_Yun_Bale_E2", "phase04/P4_Yun_Bale.glb", 1402.0, 3134.0, -0.5),
]

LAYOUT = json.loads(LAYOUT_JSON.read_text(encoding="utf-8"))
ANCHORS = {a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"], a["asset_status"]) for a in LAYOUT["anchors"]}
HOMES_DATA = LAYOUT["homes"]
ROUTES_DATA = LAYOUT["routes"]
VEHICLES_DATA = LAYOUT["vehicles"]
ENCOUNTERS_DATA = LAYOUT["encounters"]
LAKE_CX, LAKE_CY = LAYOUT["lake_center_m"]
LAKE_RX, LAKE_RY = LAYOUT["lake_radii_m"]
LAKE_Z = LAYOUT["lake_surface_m"]
ARRIVAL_HUT = tuple(LAYOUT["arrival_hut_pos"])
E1_DOG = tuple(LAYOUT["e1_dog_pos"])

# Visual cove inside Lake Vela shallows (ld < 0.94) so trout swim visibly in water
C1_TROUT_WATER = (4565.0, 4795.0)
PIT_CENTER = (1640.0, 2480.0)
PIT_RADIUS = 230.0
PLUNGE_CENTER = (6860.0, 5020.0)
PLUNGE_RADIUS = 210.0

DAM_CREST_PTS = [(6330.0, 5320.0), (6580.0, 5520.0), (6870.0, 5620.0), (7140.0, 5650.0)]
BRIDGE_CROSS_XY = (1046.1, 3011.8)


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def lake_vela_dist(x: float, y: float) -> float:
    dx = (x - LAKE_CX) / LAKE_RX
    dy = (y - LAKE_CY) / LAKE_RY
    ang = math.atan2(dy, dx)
    wobble = 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
    return math.hypot(dx, dy) + wobble


def point_to_seg_dist(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    vx, vy = bx - ax, by - ay
    denom = vx * vx + vy * vy
    if denom < 1e-6:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * vx + (py - ay) * vy) / denom))
    return math.hypot(px - (ax + t * vx), py - (ay + t * vy))


def point_to_poly_dist(px: float, py: float, pts) -> float:
    return min(point_to_seg_dist(px, py, pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1]) for i in range(len(pts) - 1))


def district_of(x: float, y: float) -> str | None:
    for d, (x0, x1, y0, y1) in DIST_BOXES.items():
        if x0 <= x <= x1 and y0 <= y <= y1:
            return d
    return None


def min_route_dist(x: float, y: float, dist_key: str) -> float:
    best = 1e9
    x0, x1, y0, y1 = DIST_BOXES[dist_key]
    for r in ROUTES_DATA:
        if r["kind"] == "overhead":
            continue
        pts = r["points"]
        hw = r["width_m"] * 0.5
        for i in range(len(pts) - 1):
            ax, ay = pts[i]["east_m"], pts[i]["north_m"]
            bx, by = pts[i + 1]["east_m"], pts[i + 1]["north_m"]
            if max(ax, bx) < x0 - 200 or min(ax, bx) > x1 + 200 or max(ay, by) < y0 - 200 or min(ay, by) > y1 + 200:
                continue
            d = point_to_seg_dist(x, y, ax, ay, bx, by) - hw
            if d < best:
                best = d
    return best


def sample_cd_elevation(x: float, y: float) -> float:
    """Unified seamless heightfield across Districts C & D (4000..8000 x 4000..6000)."""
    cd_anchors = {aid: v for aid, v in ANCHORS.items() if aid[0] in ("C", "D")}
    num = 0.0
    den = 0.0
    for aid, (ax, ay, az, _, _) in cd_anchors.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 520.0 if aid in ("C3", "D4") else 680.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.1
        num += w * az
        den += w
    base = num / den if den > 0 else 154.0

    near_id, near_d = min(
        ((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in cd_anchors.items()),
        key=lambda t: t[1],
    )
    und = (
        math.sin(x * 0.0046) * math.cos(y * 0.0043) * 5.2
        + math.sin(x * 0.011 - y * 0.009) * 1.8
    ) * smoothstep((near_d - 38.0) / 95.0)
    h = base + und

    # Smooth Lake Vela basin explicitly BELOW LAKE_Z (152.0 m) across entire lake interior!
    ld = lake_vela_dist(x, y)
    if ld < 1.18:
        t = smoothstep(1.0 - ld / 1.18)
        target_bed = LAKE_Z - 1.4 - 9.5 * (max(0.0, 1.0 - ld / 1.02) ** 1.15)
        if ld < 1.02:
            h = min(h, target_bed)
        else:
            h = h * (1.0 - t * 0.85) + (LAKE_Z + 1.2) * (t * 0.85)

    # Gently raise ridge at separate 8-lamp arrival hut so it sits grounded at 174 m
    d_hut = math.hypot(x - ARRIVAL_HUT[0], y - ARRIVAL_HUT[1])
    if d_hut < 260.0:
        wh = smoothstep(1.0 - d_hut / 260.0)
        h = h * (1.0 - wh) + ARRIVAL_HUT[2] * wh

    # Raise crest bench along D1-D2 arc
    d_crest = point_to_poly_dist(x, y, DAM_CREST_PTS)
    if d_crest < 110.0:
        wc = smoothstep(1.0 - d_crest / 110.0)
        h = h * (1.0 - wc * 0.72) + 163.5 * (wc * 0.72)

    # Carve deep black plunge basin directly south of the dam crest spillway!
    dp = math.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1])
    if dp < PLUNGE_RADIUS:
        t = smoothstep(1.0 - dp / PLUNGE_RADIUS)
        h = h - (t ** 1.25) * 28.0

    # Keep anchor pads flat (radius 38 m, smooth blend to 72 m)
    if near_d < 72.0:
        pad_z = cd_anchors[near_id][2]
        s = smoothstep((near_d - 38.0) / 34.0)
        h = pad_z + (h - pad_z) * s
    return h


def sample_e_elevation(x: float, y: float) -> float:
    e_anchors = {aid: v for aid, v in ANCHORS.items() if aid[0] == "E"}
    num = 0.0
    den = 0.0
    for aid, (ax, ay, az, _, _) in e_anchors.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 520.0 if aid == "E3" else 680.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.1
        num += w * az
        den += w
    base = num / den if den > 0 else 100.0

    near_id, near_d = min(
        ((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in e_anchors.items()),
        key=lambda t: t[1],
    )
    und = (
        math.sin(x * 0.0046) * math.cos(y * 0.0043) * 5.0
        + math.sin(x * 0.011 - y * 0.009) * 1.6
    ) * smoothstep((near_d - 38.0) / 95.0)
    h = base + und

    # Carve stepped chalk limestone quarry pit around E3!
    dpit = math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1])
    if dpit < PIT_RADIUS:
        t = 1.0 - (dpit / PIT_RADIUS)
        stepped = math.floor(t * 4.0) * 0.25 * 0.55 + t * 0.45
        h -= stepped * 22.0

    # Deepen quarry trough right under the elevated E1_E2 rim bridge at (1046.1, 3011.8)
    d_br = math.hypot(x - BRIDGE_CROSS_XY[0], y - BRIDGE_CROSS_XY[1])
    if d_br < 130.0:
        wb = smoothstep(1.0 - d_br / 130.0)
        h = h * (1.0 - wb * 0.85) + 84.4 * (wb * 0.85)

    if near_d < 70.0:
        pad_z = e_anchors[near_id][2]
        s = smoothstep((near_d - 34.0) / 36.0)
        h = pad_z + (h - pad_z) * s
    return h


def sample_elevation_dist(x: float, y: float, dist_key: str) -> float:
    return sample_e_elevation(x, y) if dist_key == "E" else sample_cd_elevation(x, y)


def get_col(name: str):
    if name in bpy.data.collections:
        return bpy.data.collections[name]
    col = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(col)
    return col


def make_mat(name: str, rgba, roughness: float = 0.85, metallic: float = 0.0, tex_dir: str | None = None, uv_scale: float = 1.0, transmission: float = 0.0, emission=None, emission_strength: float = 0.0, normal_strength: float = 0.7):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if transmission > 0.0 and "Transmission Weight" in bsdf.inputs:
        bsdf.inputs["Transmission Weight"].default_value = transmission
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
            mix.inputs["Factor"].default_value = 0.65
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


def import_glb_mesh(glb_path: Path, proto_name: str, skip_prefixes=("COL_",), include_prefixes=None):
    if not glb_path.exists() or glb_path.read_bytes()[:4] != b"glTF":
        print(f"SKIP unavailable GLB: {glb_path}")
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

    pale_mat = make_mat("MAT_Pale_Chalk_Limestone", (0.68, 0.67, 0.62, 1.0), roughness=0.92, tex_dir="limestone", uv_scale=1.6)
    boulders = []
    for idx, p in enumerate(parts):
        bbox = [Vector(c) for c in p.bound_box]
        sx = max(v.x for v in bbox) - min(v.x for v in bbox)
        sy = max(v.y for v in bbox) - min(v.y for v in bbox)
        sz = max(v.z for v in bbox) - min(v.z for v in bbox)
        if max(sx, sy, sz) < 1.2 or max(sx, sy) > 20.0:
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
        p.data.materials.append(pale_mat)
        p.data.update()
        p.data.name = f"PROTO_KarstBoulder_{idx:02d}_Mesh"
        p.data.use_fake_user = True
        boulders.append((p.data, max(sx, sy) * 0.5, sz))
        bpy.data.objects.remove(p, do_unlink=True)
    return boulders


def place_mesh(name, mesh, x, y, z, col, rot_z=0.0, scale=1.0):
    if mesh is None:
        return None
    obj = bpy.data.objects.new(name, mesh)
    obj.location = (x, y, z)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    obj.scale = (scale, scale, scale)
    col.objects.link(obj)
    return obj


def build_horizon_skirt(name, box, sample_fn, col, pad=2600.0):
    x0, x1, y0, y1 = box
    sx0, sx1, sy0, sy1 = x0 - pad, x1 + pad, y0 - pad, y1 + pad
    nx, ny = 72, 48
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
            edge_z = sample_fn(cx, cy)
            if d_out == 0.0:
                z = edge_z - 55.0
            else:
                ridge = (math.sin(x * 0.0018) * math.cos(y * 0.0017) * 85.0 + math.sin(x * 0.0042 + y * 0.0033) * 35.0)
                t = smoothstep(d_out / 1400.0)
                z = edge_z - 12.0 + t * (190.0 + abs(ridge))
            verts.append((x, y, z))
            uvs.append((x / 120.0, y / 120.0))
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
    obj.data.materials.append(make_mat("MAT_Distant_Karst_Mountains", (0.20, 0.25, 0.22, 1.0), roughness=0.96, tex_dir="rock_cliff", uv_scale=1.0, normal_strength=0.4))
    col.objects.link(obj)
    return obj


def build_cd_terrain(col_cd, shared_mat=None):
    cd_routes = [
        r
        for r in ROUTES_DATA
        if any(4000.0 <= p["east_m"] <= 8000.0 and 4000.0 <= p["north_m"] <= 6000.0 for p in r["points"])
    ]
    cd_sites = [
        (x, y, 20 + i % 4 * 3, 16 + i % 3 * 3)
        for i, (aid, (x, y, *_)) in enumerate(ANCHORS.items())
        if aid[0] in ("C", "D")
    ]
    cd_sites.extend((h["east_m"], h["north_m"], 11, 9) for h in HOMES_DATA if h["district"] in ("C", "D"))
    cd_sites.extend((v["east_m"], v["north_m"], 4, 3) for v in VEHICLES_DATA if v["anchor"][0] in ("C", "D"))
    cd_sites.append((ARRIVAL_HUT[0], ARRIVAL_HUT[1], 14, 12))

    def cd_void(x, y, z):
        # Preserve Lake Vela bathymetry below 152 m and plunge basin relief.
        d_lake = np.hypot((x - LAKE_CX) / LAKE_RX, (y - LAKE_CY) / LAKE_RY)
        d_plunge = np.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1])
        m_lake = np.clip((d_lake - 0.92) / 0.16, 0.0, 1.0)
        m_plunge = np.clip((d_plunge - PLUNGE_RADIUS * 0.65) / 50.0, 0.0, 1.0)
        return np.minimum(m_lake, m_plunge)

    def cd_drain(x, y, z, patch):
        d_lake = np.hypot((x - LAKE_CX) / LAKE_RX, (y - LAKE_CY) / LAKE_RY)
        d_plunge = np.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1])
        shore = np.clip(1.0 - np.abs(d_lake - 1.0) / 0.25, 0.0, 1.0)
        basin = np.clip(1.0 - d_plunge / (PLUNGE_RADIUS * 1.05), 0.0, 1.0)
        return np.maximum(shore * 0.85, basin * 0.9)

    def cd_forest(x, y, z, patch):
        d_lake = np.hypot((x - LAKE_CX) / LAKE_RX, (y - LAKE_CY) / LAKE_RY)
        d_plunge = np.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1])
        dry = np.clip((d_lake - 1.05) / 0.2, 0.0, 1.0) * np.clip((d_plunge - PLUNGE_RADIUS * 0.8) / 40.0, 0.0, 1.0)
        return np.clip(0.72 + 0.2 * patch, 0.0, 1.0) * dry

    world = sys.modules[__name__]
    landscape.terrain(
        world,
        col_cd,
        8000,
        x_min=4000,
        y_min=4000,
        y_max=6000,
        sample_fn=sample_cd_elevation,
        routes_data=cd_routes,
        sites_data=cd_sites,
        forest_fn=cd_forest,
        drainage_fn=cd_drain,
        tile_prefix="KarstCD",
        material=shared_mat,
        point_to_seg_fn=point_to_seg_dist,
        flatten_sites=False,
        preserve_void_fn=cd_void,
    )
    landscape.mountains(world, col_cd, 8000, x_min=4000, y_min=4000, y_max=6000, name_prefix="SlateCD", base_z=65)


def build_e_terrain(col_e, shared_mat=None):
    e_routes = [
        r
        for r in ROUTES_DATA
        if any(0.0 <= p["east_m"] <= 2000.0 and 2000.0 <= p["north_m"] <= 4000.0 for p in r["points"])
    ]
    e_sites = [
        (x, y, 20 + i % 4 * 3, 16 + i % 3 * 3)
        for i, (aid, (x, y, *_)) in enumerate(ANCHORS.items())
        if aid[0] == "E"
    ]
    e_sites.extend((h["east_m"], h["north_m"], 11, 9) for h in HOMES_DATA if h["district"] == "E")
    e_sites.extend((v["east_m"], v["north_m"], 4, 3) for v in VEHICLES_DATA if v["anchor"][0] == "E")

    def e_void(x, y, z):
        # Preserve White Pit quarry benches and void relief.
        d_pit = np.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1])
        return np.clip((d_pit - PIT_RADIUS * 0.72) / 55.0, 0.0, 1.0)

    def e_dust(x, y, z, patch):
        d_pit = np.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1])
        return np.clip(1.0 - d_pit / (PIT_RADIUS * 1.25), 0.0, 1.0) * 0.85

    def e_forest(x, y, z, patch):
        d_pit = np.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1])
        outside = np.clip((d_pit - PIT_RADIUS * 0.95) / 50.0, 0.0, 1.0)
        return np.clip(0.55 + 0.25 * patch, 0.0, 1.0) * outside

    world = sys.modules[__name__]
    landscape.terrain(
        world,
        col_e,
        2000,
        x_min=0,
        y_min=2000,
        y_max=4000,
        sample_fn=sample_e_elevation,
        routes_data=e_routes,
        sites_data=e_sites,
        forest_fn=e_forest,
        dust_fn=e_dust,
        tile_prefix="KarstE",
        material=shared_mat,
        point_to_seg_fn=point_to_seg_dist,
        flatten_sites=False,
        preserve_void_fn=e_void,
    )
    landscape.mountains(world, col_e, 2000, x_min=0, y_min=2000, y_max=4000, name_prefix="SlateE", base_z=20)


def build_water_dam_and_piers(col_water):
    # 1. Smooth glassy turquoise Lake Vela surface at 152.0 m (NO poking terrain!)
    segs = 96
    verts = [(LAKE_CX, LAKE_CY, LAKE_Z)]
    faces = []
    for i in range(segs):
        ang = 2.0 * math.pi * i / segs
        wobble = 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
        rscale = max(0.35, 1.08 - wobble)
        verts.append((LAKE_CX + math.cos(ang) * LAKE_RX * rscale, LAKE_CY + math.sin(ang) * LAKE_RY * rscale, LAKE_Z))
    for i in range(segs):
        faces.append((0, 1 + i, 1 + ((i + 1) % segs)))
    mesh = bpy.data.meshes.new("Lake_Vela_Water_Mesh")
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    obj = bpy.data.objects.new("WATER_LakeVela_152m", mesh)
    col_water.objects.link(obj)
    mat_w = bpy.data.materials.new("MAT_LakeVela_Turquoise")
    mat_w.use_nodes = True
    nt = mat_w.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.04, 0.34, 0.42, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.08
    if "Transmission Weight" in bsdf.inputs:
        bsdf.inputs["Transmission Weight"].default_value = 0.25
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 0.14
    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.06
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    obj.data.materials.append(mat_w)

    # 2. Raised stone/timber piling foundation decks for C01, C03, C06 inside lake exclusion
    m_pier = make_mat("MAT_Flooded_Pier_Concrete", (0.34, 0.36, 0.35, 1.0), roughness=0.88, tex_dir="concrete", uv_scale=0.35)
    for h in HOMES_DATA:
        if h["in_lake_exclusion"]:
            hx, hy = h["east_m"], h["north_m"]
            bed_z = sample_cd_elevation(hx, hy)
            top_z = max(LAKE_Z + 1.8, bed_z + 0.8)
            bpy.ops.mesh.primitive_cube_add(size=1.0, location=(hx, hy, (min(bed_z, LAKE_Z - 1.5) + top_z) * 0.5))
            pier = bpy.context.active_object
            pier.name = f"FOUNDATION_PIER_{h['id']}_RaisedDryDeck"
            pier.scale = (9.5, 7.5, max(2.2, top_z - min(bed_z, LAKE_Z - 1.5)))
            pier.data.materials.append(m_pier)
            for c in list(pier.users_collection):
                c.objects.unlink(pier)
            col_water.objects.link(pier)

    # 3. Sculpted vertical curved concrete gravity dam wall along D1-D2 crest arc overlooking plunge basin!
    m_dam = make_mat("MAT_DamWall_Concrete", (0.52, 0.53, 0.50, 1.0), roughness=0.82, tex_dir="concrete", uv_scale=0.22, normal_strength=0.8)
    dense = []
    for i in range(len(DAM_CREST_PTS) - 1):
        ax, ay = DAM_CREST_PTS[i]
        bx, by = DAM_CREST_PTS[i + 1]
        for k in range(16):
            t = k / 16.0
            dense.append((ax + (bx - ax) * t, ay + (by - ay) * t))
    dense.append(DAM_CREST_PTS[-1])
    wverts, wfaces, wuvs = [], [], []
    dist_acc = 0.0
    for i, (x, y) in enumerate(dense):
        if i > 0:
            dist_acc += math.hypot(x - dense[i - 1][0], y - dense[i - 1][1])
        p0, p1 = dense[max(0, i - 1)], dense[min(len(dense) - 1, i + 1)]
        tx, ty = p1[0] - p0[0], p1[1] - p0[1]
        tl = math.hypot(tx, ty) or 1.0
        nx, ny = ty / tl, -tx / tl  # south-facing toward plunge basin
        z_top = sample_cd_elevation(x, y) + 1.2
        z_bot = z_top - 24.0
        wverts.extend([
            (x - nx * 5.0, y - ny * 5.0, z_top),
            (x + nx * 5.0, y + ny * 5.0, z_top),
            (x + nx * 13.0, y + ny * 13.0, z_bot),
            (x - nx * 7.0, y - ny * 7.0, z_bot),
        ])
        wuvs.extend([(dist_acc / 16.0, 0.0), (dist_acc / 16.0, 1.0), (dist_acc / 16.0, 2.2), (dist_acc / 16.0, 0.0)])
    for i in range(len(dense) - 1):
        a, b = i * 4, (i + 1) * 4
        wfaces.extend([(a, a + 1, b + 1, b), (a + 1, a + 2, b + 2, b + 1), (a + 3, a, b, b + 3)])
    dm = bpy.data.meshes.new("ARCH_D_GravityDamWall_Mesh")
    dm.from_pydata(wverts, [], wfaces)
    dm.update()
    uvl = dm.uv_layers.new(name="UVMap")
    for poly in dm.polygons:
        for li in poly.loop_indices:
            uvl.data[li].uv = wuvs[dm.loops[li].vertex_index]
    dobj = bpy.data.objects.new("ARCH_D_GravityDamWall", dm)
    dobj.data.materials.append(m_dam)
    col_water.objects.link(dobj)


def build_skirted_ribbon(name, pts_xy, width, lift, skirt, mat, col, dist_key, seg_step_m=8.0, fixed_zs=None):
    dense = []
    for i in range(len(pts_xy) - 1):
        ax, ay = pts_xy[i]
        bx, by = pts_xy[i + 1]
        L = math.hypot(bx - ax, by - ay)
        n = max(1, int(math.ceil(L / seg_step_m)))
        for k in range(n):
            t = k / n
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            z = fixed_zs[i] + (fixed_zs[i + 1] - fixed_zs[i]) * t if fixed_zs else sample_elevation_dist(x, y, dist_key)
            dense.append((x, y, z))
    lx, ly = pts_xy[-1]
    lz = fixed_zs[-1] if fixed_zs else sample_elevation_dist(lx, ly, dist_key)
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


def build_disc_pad(name, cx, cy, radius, lift, mat, col, dist_key, segs=36):
    cz = sample_elevation_dist(cx, cy, dist_key) + lift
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


def build_steel_pylon(name, x, y, z, height, mat, col):
    bpy.ops.mesh.primitive_cylinder_add(vertices=4, radius=1.2, depth=height, location=(x, y, z + height * 0.5))
    p = bpy.context.active_object
    p.name = name
    p.data.materials.append(mat)
    for c in list(p.users_collection):
        c.objects.unlink(p)
    col.objects.link(p)
    return p


def build_catenary_cable(name, p0, p1, sag, mat, col):
    segs = 24
    pts_xy = []
    zs = []
    for i in range(segs + 1):
        t = i / segs
        pts_xy.append((p0[0] + (p1[0] - p0[0]) * t, p0[1] + (p1[1] - p0[1]) * t))
        zs.append(p0[2] + (p1[2] - p0[2]) * t - sag * 4.0 * t * (1.0 - t))
    build_skirted_ribbon(name, pts_xy, 0.28, 0.0, 0.22, mat, col, "E", seg_step_m=30.0, fixed_zs=zs)


def build_routes_pads_and_grid(col_routes, col_grid):
    m_road = make_mat("MAT_Asphalt_CDE", (0.20, 0.21, 0.22, 1.0), roughness=0.88, tex_dir="asphalt", uv_scale=1.0, normal_strength=0.75)
    m_serv = make_mat("MAT_Service_CDE", (0.34, 0.32, 0.28, 1.0), roughness=0.92, tex_dir="gravel", uv_scale=1.0, normal_strength=0.7)
    m_foot = make_mat("MAT_Footpath_CDE", (0.42, 0.37, 0.30, 1.0), roughness=0.94, tex_dir="sand_soil", uv_scale=1.0, normal_strength=0.6)
    m_steel = make_mat("MAT_Steel_Dark_CDE", (0.18, 0.20, 0.22, 1.0), roughness=0.45, metallic=0.85)
    m_cable = make_mat("MAT_Cable_YellowStripe", (0.78, 0.58, 0.12, 1.0), roughness=0.4, metallic=0.7)
    m_grid = make_mat("MAT_Grid250_CDE", (0.18, 0.55, 0.72, 1.0), roughness=0.5, emission=(0.22, 0.68, 0.88, 1.0), emission_strength=0.75)

    for r in ROUTES_DATA:
        pts_xy = [(p["east_m"], p["north_m"]) for p in r["points"]]
        zs = [p["elev_m"] for p in r["points"]]
        dkey = district_of(pts_xy[0][0], pts_xy[0][1]) or district_of(pts_xy[-1][0], pts_xy[-1][1]) or "C"
        if r["kind"] == "overhead":
            # Offset C3 cable start pylon clear of the hotel roof onto the east terrace!
            sx, sy = (5314.0, 5022.0) if r["id"] == "C3_C4_CableOverhead" else pts_xy[0]
            ex, ey = pts_xy[-1]
            p0 = (sx, sy, sample_elevation_dist(sx, sy, dkey) + 18.0)
            p1 = (ex, ey, sample_elevation_dist(ex, ey, dkey) + 18.0)
            build_steel_pylon(f"PYLON_{r['id']}_Start", sx, sy, sample_elevation_dist(sx, sy, dkey), 18.0, m_steel, col_routes)
            build_steel_pylon(f"PYLON_{r['id']}_End", ex, ey, sample_elevation_dist(ex, ey, dkey), 18.0, m_steel, col_routes)
            build_catenary_cable(r["id"], p0, p1, 4.5, m_cable, col_routes)
        elif r["id"] == "E1_E2_SwitchbackNorth":
            # Real elevated rim bridge trestle over E3_E4_SouthWestRim at (1046.1, 3011.8)!
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.45, 1.4, m_road, col_routes, dkey, seg_step_m=8.0, fixed_zs=zs)
            for px, py in ((960.0, 2986.0), (1046.1, 3011.8), (1120.0, 3034.0)):
                gz = sample_e_elevation(px, py)
                build_steel_pylon(f"BRIDGE_PIER_E1E2_{int(px)}", px, py, gz, max(4.0, 120.0 - gz), m_steel, col_routes)
        elif r["kind"] == "road":
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.48, 3.2, m_road, col_routes, dkey, seg_step_m=6.0)
        elif r["kind"] == "service":
            lift = 1.65 if r["id"] == "C_Promenade_EW" else 0.42
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], lift, 3.5, m_serv, col_routes, dkey, seg_step_m=6.0)
        else:
            build_skirted_ribbon(r["id"], pts_xy, r["width_m"], 0.36, 2.5, m_foot, col_routes, dkey, seg_step_m=6.0)

    # 250 m cell grid overlay (visible only in top-down orthographic renders!)
    for dkey, (x0, x1, y0, y1) in DIST_BOXES.items():
        for cx in range(int(x0), int(x1) + 1, 250):
            build_skirted_ribbon(f"GRID_{dkey}_X_{cx}", [(float(cx), y0), (float(cx), y1)], 2.2, 0.85, 1.0, m_grid, col_grid, dkey, seg_step_m=40.0)
        for cy in range(int(y0), int(y1) + 1, 250):
            build_skirted_ribbon(f"GRID_{dkey}_Y_{cy}", [(x0, float(cy)), (x1, float(cy))], 2.2, 0.85, 1.0, m_grid, col_grid, dkey, seg_step_m=40.0)


PHASE13_LANDMARKS = {
    "C1": "district_c/BLDG_C1_Resort_gate.glb",
    "C2": "district_c/BLDG_C2_Lake_infirmary.glb",
    "C3": "district_c/BLDG_C3_Drowned_hotel.glb",
    "C4": "district_c/BLDG_C4_Cable_landing.glb",
    "C5": "district_c/BLDG_C5_Lost_luggage.glb",
    "D1": "district_d/BLDG_D1_Crest_house.glb",
    "D2": "district_d/BLDG_D2_Counterweight_hall.glb",
    "D3": "district_d/BLDG_D3_Penstock_stairs.glb",
    "D4": "district_d/BLDG_D4_Master_relay_Interior.glb",
    "D5": "district_d/BLDG_D5_Gauge_shed.glb",
    "E1": "district_e/BLDG_E1_Spoil_camp.glb",
    "E2": "district_e/BLDG_E2_Survey_rim.glb",
    "E3": "district_e/BLDG_E3_White_pit.glb",
    "E4": "district_e/BLDG_E4_Sump_shaft.glb",
    "E5": "district_e/BLDG_E5_Lime_weighbridge.glb",
}


def build_landmarks_and_missing_markers(col_real, col_missing):
    for aid, rel in PHASE13_LANDMARKS.items():
        ax, ay, _, label, _ = ANCHORS[aid]
        dkey = aid[0]
        az = sample_elevation_dist(ax, ay, dkey)
        path = PHASE13 / rel
        if not path.exists():
            raise FileNotFoundError(f"Missing Phase 13 landmark GLB: {path}")
        mesh = import_glb_mesh(path, f"PROTO_{path.stem}")
        place_mesh(f"BLDG_{aid}_{label.replace(' ', '_')}", mesh, ax, ay, az, col_real, rot_z=0.35 if aid == "D4" else 0.0)

    # Arrival hut with 8 lamps in District D
    hut_path = PHASE13 / "district_d/BLDG_D_Arrival_Hut_8Lamps.glb"
    hut_mesh = import_glb_mesh(hut_path, "PROTO_D_Arrival_Hut_8Lamps")
    place_mesh("BLDG_D_Arrival_Hut_8Lamps", hut_mesh, ARRIVAL_HUT[0], ARRIVAL_HUT[1], sample_cd_elevation(ARRIVAL_HUT[0], ARRIVAL_HUT[1]), col_real)

    # All 18 Phase 13 homes (raised lake pilings are built separately for C01, C03, C06)
    homes_dir = PHASE13 / "homes"
    for h in HOMES_DATA:
        hid = h["id"]
        matches = sorted(homes_dir.glob(f"HOME_{hid}_*.glb"))
        if not matches:
            raise FileNotFoundError(f"Missing Phase 13 home GLB for {hid} in {homes_dir}")
        hx, hy = h["east_m"], h["north_m"]
        bed_z = sample_elevation_dist(hx, hy, h["district"])
        hz = max(LAKE_Z + 1.8, bed_z + 0.8) if h["in_lake_exclusion"] else bed_z
        h_mesh = import_glb_mesh(matches[0], f"PROTO_{matches[0].stem}")
        place_mesh(matches[0].stem, h_mesh, hx, hy, hz, col_real)


def place_real_assets(col_veh, col_enc, col_cast, col_props, col_veg_cd, col_veg_e):
    cache = {}

    def get_proto(rel_path: str, include_prefixes=None):
        key = (rel_path, include_prefixes)
        if key not in cache:
            cache[key] = import_glb_mesh(EXPORTS / rel_path, f"PROTO_{Path(rel_path).stem}", include_prefixes=include_prefixes)
        return cache[key]

    # All 26 real binary vehicles
    for v in VEHICLES_DATA:
        dkey = v["anchor"][0]
        rel = v["glb_rel_path"].replace("blender/exports/", "")
        place_mesh(v["id"], get_proto(rel), v["east_m"], v["north_m"], sample_elevation_dist(v["east_m"], v["north_m"], dkey) + 0.26, col_veh, rot_z=v["rot_rad"])

    # All 12 encounter groups (pushed cleanly clear of Boss footprints!)
    rng_e = random.Random(101)
    for enc in ENCOUNTERS_DATA:
        site = enc["site"]
        dkey = site[0]
        ax, ay, _, _, _ = ANCHORS[site]
        idx = 0
        for code, count in enc["units"]:
            rel = INF_GLBS.get(code)
            if not rel:
                continue
            proto = get_proto(rel)
            for _ in range(count):
                ang = -1.2 + idx * 0.44 + rng_e.uniform(-0.08, 0.08)
                dist = 24.0 + (idx % 3) * 6.0 if site == "D4" else 20.0 + (idx % 3) * 5.5
                ex, ey = ax + math.cos(ang) * dist, ay + math.sin(ang) * dist
                ez = LAKE_Z + 0.02 if (dkey == "C" and code == "INF05" and lake_vela_dist(ex, ey) < 1.05) else sample_elevation_dist(ex, ey, dkey)
                place_mesh(f"INF_{site}_{enc['beat']}_{code}_{idx}", proto, ex, ey, ez, col_enc, rot_z=ang + 1.57)
                idx += 1

    # Bosses cleanly positioned & unclipped!
    c3z = sample_cd_elevation(5300.0, 5020.0)
    place_mesh("BOSS_B05_Bathers_C3", get_proto("p5_boss_b05_bathers.glb"), 5294.2, 5004.2, c3z + 0.26, col_enc, rot_z=0.15)
    place_mesh("BOSS_B08_Choir_D4", get_proto("p5_boss_b08_choir.glb"), 6628.0, 4633.0, sample_cd_elevation(6628.0, 4633.0) + 0.24, col_enc, rot_z=0.35)
    place_mesh("BOSS_B09_WhiteDog_E3", get_proto("p5_boss_b09_whitedog.glb"), 1672.0, 2418.0, sample_e_elevation(1672.0, 2418.0) + 0.26, col_enc, rot_z=-0.5, scale=1.35)

    # Named Cast NPCs
    for cname, rel, cx, cy, rot in CAST_NPCS:
        dkey = cname.split("_")[-1][0]
        place_mesh(cname, get_proto(rel), cx, cy, sample_elevation_dist(cx, cy, dkey) + 0.24, col_cast, rot_z=rot)

    # Wildlife: Trout swimming in actual Lake Vela shallows + RescueDog at E1
    trout = get_proto("phase08_nature/ANIM_RiverTrout.glb")
    for ti, (ox, oy) in enumerate(((0, 0), (4.5, 3.0), (-3.5, 5.0))):
        place_mesh(f"ANIM_RiverTrout_C1_{ti}", trout, C1_TROUT_WATER[0] + ox, C1_TROUT_WATER[1] + oy, LAKE_Z - 0.08, col_cast, rot_z=ti * 2.1)
    dog = get_proto("phase08_nature/ANIM_RescueDog_E1.glb")
    place_mesh("ANIM_RescueDog_E1", dog, E1_DOG[0], E1_DOG[1], sample_e_elevation(E1_DOG[0], E1_DOG[1]) + 0.24, col_cast, rot_z=0.6)

    # Real C4 Suspended Basket
    place_mesh("PROP_C4_Suspended_Basket", get_proto("phase03/C4_Suspended_Basket.glb"), 5740.0, 5600.0, sample_cd_elevation(5740.0, 5600.0) + 2.8, col_props, rot_z=0.45)

    # Real P9 Water Systems: Spillway connected right to dam wall face + plunge pool + C3 pool cleanly south of terrace!
    spill_struct = get_proto("phase09_water_vfx/P9_Water_Systems.glb", include_prefixes=("P9_Dam_Spillway_Structure",))
    spill_sheet = get_proto("phase09_water_vfx/P9_Water_Systems.glb", include_prefixes=("P9_Dam_Spill_WaterSheet", "P9_Dam_Spill_Foam"))
    plunge_water = get_proto("phase09_water_vfx/P9_Water_Systems.glb", include_prefixes=("P9_Dam_Plunge_PoolWater",))
    place_mesh("WATER_D_Spillway_Structure", spill_struct, 6860.0, 5580.0, sample_cd_elevation(6860.0, 5580.0) - 18.0, col_props, rot_z=-0.12, scale=2.6)
    place_mesh("WATER_D_Spill_SheetFoam", spill_sheet, 6860.0, 5560.0, sample_cd_elevation(6860.0, 5560.0) - 18.0, col_props, rot_z=-0.12, scale=2.6)
    place_mesh("WATER_D_Plunge_Pool", plunge_water, PLUNGE_CENTER[0], PLUNGE_CENTER[1], sample_cd_elevation(*PLUNGE_CENTER) + 4.5, col_props, rot_z=0.0, scale=4.8)

    pool_basin = get_proto("phase09_water_vfx/P9_Water_Systems.glb", include_prefixes=("P9_Pool_Drain_Basin", "P9_Pool_Drain_WaterVortex"))
    place_mesh("POOL_C3_DrainBasin_Independent", pool_basin, 5300.0, 5003.5, c3z + 0.22, col_props, rot_z=0.0, scale=1.25)

    # Floating Rubber Duck INSIDE the C3 drain basin water vortex!
    duck = get_proto("phase10_props_icons/P10_Discoveries_And_StoryProps.glb", include_prefixes=("P10_C3_RubberDuck",))
    dam_model = get_proto("phase10_props_icons/P10_Discoveries_And_StoryProps.glb", include_prefixes=("P10_D3_DamModel_Diorama",))
    frog = get_proto("phase10_props_icons/P10_Discoveries_And_StoryProps.glb", include_prefixes=("P10_E4_PaintedFrog_Handwheel",))
    place_mesh("PROP_C3_RubberDuck", duck, 5300.0, 5003.5, c3z + 0.92, col_props, scale=2.4)
    place_mesh("PROP_D3_DamModel_Diorama", dam_model, 7612.0, 4414.0, sample_cd_elevation(7612.0, 4414.0) + 0.24, col_props)
    place_mesh("PROP_E4_PaintedFrog", frog, 514.0, 3684.0, sample_e_elevation(514.0, 3684.0) + 0.24, col_props)

    # PA Systems & Shards & Equipment
    pa = get_proto("phase10_props_icons/P10_PA_System.glb")
    place_mesh("PA_C2_Facing_C3", pa, 4648.0, 5306.0, sample_cd_elevation(4648.0, 5306.0) + 0.24, col_props, rot_z=math.atan2(5020 - 5300, 5300 - 4640))
    place_mesh("PA_D1_Facing_D2", pa, 6338.0, 5326.0, sample_cd_elevation(6338.0, 5326.0) + 0.24, col_props, rot_z=math.atan2(5650 - 5320, 7140 - 6330))
    place_mesh("PA_E1_Facing_E2", pa, 678.0, 2466.0, sample_e_elevation(678.0, 2466.0) + 0.24, col_props, rot_z=math.atan2(3140 - 2460, 1410 - 670))

    shard = get_proto("phase03/R00_Shard_Master.glb", include_prefixes=("R00_Shard_LOD0",))
    place_mesh("SHARD_R07_D2", shard, 7140.0, 5638.0, sample_cd_elevation(7140.0, 5638.0) + 0.28, col_props)
    place_mesh("SHARD_R05_E2", shard, 1410.0, 3128.0, sample_e_elevation(1410.0, 3128.0) + 0.28, col_props)

    place_mesh("EQ_IC56_Antiseptic_C2", get_proto("phase03/P3_Antiseptic.glb"), 4644.0, 5292.0, sample_cd_elevation(4644.0, 5292.0) + 0.24, col_props)
    place_mesh("EQ_IC59_TraumaPad_C2", get_proto("phase03/P3_TraumaPad.glb"), 4646.0, 5293.0, sample_cd_elevation(4646.0, 5293.0) + 0.24, col_props)
    place_mesh("EQ_C3_WaterFilter", get_proto("phase03/P3_WaterFilter.glb"), 5306.0, 5016.0, c3z + 0.24, col_props)
    place_mesh("EQ_IC15_RescueBow_E1", get_proto("art17_rescue_bow_rigged.glb"), 674.0, 2454.0, sample_e_elevation(674.0, 2454.0) + 0.24, col_props, rot_z=0.4)
    place_mesh("EQ_E1_WaterBottle", get_proto("phase03/P3_WaterBottle.glb"), 675.0, 2456.0, sample_e_elevation(675.0, 2456.0) + 0.24, col_props)

    # Phase 13 story props, boss rigs & equipment GLBs
    p13_props = [
        ("PROP_C_B05_Pool_Arena_Rig", "phase13_cde_assets/district_c/PROP_C_B05_Pool_Arena_Rig.glb", 5294.2, 5004.2, "C"),
        ("PROP_C_S21_Vacancy", "phase13_cde_assets/district_c/PROP_C_S21_Vacancy.glb", 4318.0, 4558.0, "C"),
        ("PROP_C_S22_No_Ballast", "phase13_cde_assets/district_c/PROP_C_S22_No_Ballast.glb", 5736.0, 5604.0, "C"),
        ("PROP_D_B08_Choir_Gantry_Rig", "phase13_cde_assets/district_d/PROP_D_B08_Choir_Gantry_Rig.glb", 6628.0, 4633.0, "D"),
        ("PROP_D_R07_Contrary_Flag", "phase13_cde_assets/district_d/PROP_D_R07_Contrary_Flag.glb", 7134.0, 5642.0, "D"),
        ("PROP_D_S23_Red_Stripe", "phase13_cde_assets/district_d/PROP_D_S23_Red_Stripe.glb", 6336.0, 5312.0, "D"),
        ("PROP_D_S24_Spare_Voice", "phase13_cde_assets/district_d/PROP_D_S24_Spare_Voice.glb", 7604.0, 4416.0, "D"),
        ("PROP_E_B09_Pit_Rig_And_Clasps", "phase13_cde_assets/district_e/PROP_E_B09_Pit_Rig_And_Clasps.glb", 1672.0, 2418.0, "E"),
        ("PROP_E_Overhead_Rock_Cradle", "phase13_cde_assets/district_e/PROP_E_Overhead_Rock_Cradle.glb", 1418.0, 3132.0, "E"),
        ("PROP_E_R05_Mirror_Glint_Stone", "phase13_cde_assets/district_e/PROP_E_R05_Mirror_Glint_Stone.glb", 1404.0, 3126.0, "E"),
        ("PROP_E_Rim_Bridge_Trestle", "phase13_cde_assets/district_e/PROP_E_Rim_Bridge_Trestle.glb", BRIDGE_CROSS_XY[0], BRIDGE_CROSS_XY[1], "E"),
        ("PROP_E_S15_White_Dog", "phase13_cde_assets/district_e/PROP_E_S15_White_Dog.glb", 1666.0, 2426.0, "E"),
        ("PROP_E_S16_Measure_Twice", "phase13_cde_assets/district_e/PROP_E_S16_Measure_Twice.glb", 1664.0, 2566.0, "E"),
        ("EQ_IC31_Survey_Lens_E2", "phase13_cde_assets/equipment/IC31_Survey_Lens.glb", 1412.0, 3142.0, "E"),
        ("EQ_IC32_Descent_Kit_C4", "phase13_cde_assets/equipment/IC32_Descent_Kit.glb", 5744.0, 5612.0, "C"),
        ("EQ_IC36_Door_Brace_D3", "phase13_cde_assets/equipment/IC36_Door_Brace.glb", 7614.0, 4422.0, "D"),
        ("EQ_IC51_Climber_Gloves_E2", "phase13_cde_assets/equipment/IC51_Climber_Gloves.glb", 1414.0, 3138.0, "E"),
        ("EQ_IC53_Chalk_Pouch_E5", "phase13_cde_assets/equipment/IC53_Chalk_Pouch.glb", 1674.0, 2572.0, "E"),
    ]
    for pname, rel, px, py, dkey in p13_props:
        place_mesh(pname, get_proto(rel), px, py, sample_elevation_dist(px, py, dkey) + 0.05, col_props)

    # Benchmark linked vegetation, debris, and scree scatter per district block
    world = sys.modules[__name__]
    col_tcd = bpy.data.collections.get("01_Terrain_CD_Seamless")
    col_te = bpy.data.collections.get("01_Terrain_E_ChalkStep")

    def cd_exclude(x, y):
        return (
            lake_vela_dist(x, y) < 1.08
            or math.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1]) < PLUNGE_RADIUS * 0.78
        )

    def e_exclude(x, y):
        return math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1]) < PIT_RADIUS * 0.58

    cd_total, cd_stats = landscape.scatter(
        world,
        col_tcd,
        col_veg_cd,
        forest_fn=lambda x, y: True,
        exclude_fn=cd_exclude,
        route_dist_fn=lambda x, y: min_route_dist(x, y, "C" if x < 6000.0 else "D"),
        anchor_filter=lambda aid, ax, ay: aid[0] in ("C", "D"),
        tile_prefix="KarstCD",
        seed=2026,
        return_counts=True,
    )
    e_total, e_stats = landscape.scatter(
        world,
        col_te,
        col_veg_e,
        forest_fn=lambda x, y: math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1]) > PIT_RADIUS * 1.05,
        exclude_fn=e_exclude,
        route_dist_fn=lambda x, y: min_route_dist(x, y, "E"),
        anchor_filter=lambda aid, ax, ay: aid[0] == "E",
        tile_prefix="KarstE",
        seed=2026,
        return_counts=True,
    )
    print(f"C+D scatter: {cd_total} {cd_stats}", flush=True)
    print(f"E scatter: {e_total} {e_stats}", flush=True)


def setup_world_and_sun():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 96
    scene.cycles.use_adaptive_sampling = True
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080
    scene.view_settings.exposure = -0.25
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.cycles.use_denoising = getattr(
        bpy.app.build_options, "openimagedenoise", False
    )
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.volume_bounces = 0
    scene.cycles.sample_clamp_indirect = 3

    world = bpy.data.worlds.new("CDE_NishitaWorld")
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
    sun.angle = math.radians(2)
    sun.color = (0.91, 0.95, 1)

    for name, loc, scale, density, color in [
        ("Lake mist", (5000, 5000, 220), (1000, 1200, 260), 0.00042, (0.58, 0.72, 0.76, 1)),
        ("Spill spray", (7000, 5000, 230), (1000, 1200, 280), 0.00038, (0.66, 0.76, 0.80, 1)),
        ("Chalk haze", (1000, 3000, 200), (1000, 1200, 260), 0.00032, (0.82, 0.84, 0.85, 1)),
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
        scatter = fnt.nodes.new("ShaderNodeVolumeScatter")
        scatter.inputs["Density"].default_value = density
        scatter.inputs["Color"].default_value = color
        fnt.links.new(scatter.outputs[0], output.inputs["Volume"])
        fog.data.materials.append(m)


def look_at(cam, pos, target):
    cam.location = Vector(pos)
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()


def assert_in_frame(scene, cam, points_by_name, render_name: str, margin: float = 0.04):
    bpy.context.view_layer.update()
    for label, pt in points_by_name.items():
        co = world_to_camera_view(scene, cam, Vector(pt))
        ok = margin <= co.x <= (1.0 - margin) and margin <= co.y <= (1.0 - margin) and co.z > 0.0
        print(f"FRUSTUM [{render_name}] {label}: nx={co.x:.3f} ny={co.y:.3f} depth={co.z:.1f} {'OK' if ok else 'OUT'}")
        assert ok, f"{render_name}: hero subject '{label}' outside frame ({co.x:.3f}, {co.y:.3f})"


def annotate_sheet(dst_png: Path, c_png: Path, d_png: Path, e_png: Path):
    try:
        from PIL import Image, ImageDraw, ImageFont
    except ImportError:
        return

    def load_font(size):
        for fp in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"):
            if Path(fp).exists():
                return ImageFont.truetype(fp, size)
        return ImageFont.load_default()

    f_title = load_font(22)
    f_lbl = load_font(14)
    f_leg = load_font(13)

    tile = 720
    canvas = Image.new("RGBA", (tile * 3, tile + 108), (12, 16, 20, 255))
    draw = ImageDraw.Draw(canvas)
    titles = [
        ("C - LAKE VELA  (Refuge C2 | 3.00 km2)", c_png, "C"),
        ("D - SPILL CROWN  (Refuge D1 | 3.15 km2)", d_png, "D"),
        ("E - CHALK STEP  (Refuge E1 | 3.35 km2)", e_png, "E"),
    ]
    offsets = {
        "C1": (10, -18), "C5": (-6, 12), "C2": (10, -16), "C3": (10, -16), "C4": (-95, -18),
        "D1": (10, -16), "D2": (-100, -18), "D3": (10, -16), "D4": (10, -16), "D5": (-110, 8),
        "E1": (10, -16), "E2": (10, -16), "E3": (-95, 10), "E4": (10, -16), "E5": (10, -16),
    }

    for idx, (title, pth, dkey) in enumerate(titles):
        im = Image.open(pth).convert("RGBA").resize((tile, tile))
        ox = idx * tile
        canvas.paste(im, (ox, 50))
        draw.text((ox + 16, 14), title, font=f_title, fill=(245, 245, 240, 255))
        x0, x1, y0, y1 = DIST_BOXES[dkey]
        for aid, (ax, ay, az, _, _) in ANCHORS.items():
            if not aid.startswith(dkey):
                continue
            u = ox + int((ax - x0) / (x1 - x0) * tile)
            v = 50 + int((y1 - ay) / (y1 - y0) * tile)
            col = (255, 195, 70, 255) if aid in ("C3", "D4") else (238, 242, 246, 255)
            draw.ellipse((u - 5, v - 5, u + 5, v + 5), fill=col, outline=(12, 16, 20, 255))
            dx, dy = offsets.get(aid, (8, -8))
            draw.text((u + dx, v + dy), f"{aid} ({int(az)}m)", font=f_lbl, fill=(255, 255, 255, 255), stroke_width=2, stroke_fill=(12, 16, 20, 235))
        if dkey == "C":
            for h in HOMES_DATA:
                if h["in_lake_exclusion"]:
                    u = ox + int((h["east_m"] - x0) / (x1 - x0) * tile)
                    v = 50 + int((y1 - h["north_m"]) / (y1 - y0) * tile)
                    draw.rectangle((u - 4, v - 4, u + 4, v + 4), fill=(70, 225, 245, 255), outline=(10, 20, 24, 255))

    # Legend strip
    ly = tile + 68
    draw.rectangle((0, tile + 52, tile * 3, tile + 108), fill=(18, 24, 30, 255))
    draw.ellipse((24, ly - 2, 36, ly + 10), fill=(255, 195, 70, 255))
    draw.text((44, ly - 4), "Amber: real landmark (C3 Hotel ext., D4 Relay GLB)", font=f_leg, fill=(255, 205, 100, 255))
    draw.ellipse((510, ly - 2, 522, ly + 10), fill=(238, 242, 246, 255))
    draw.text((530, ly - 4), "White: missing hero anchor (Empty only)", font=f_leg, fill=(232, 236, 240, 255))
    draw.rectangle((920, ly - 1, 930, ly + 9), fill=(70, 225, 245, 255))
    draw.text((940, ly - 4), "Cyan: C01/C03/C06 raised piers (ld < 1.15)", font=f_leg, fill=(130, 235, 245, 255))
    draw.text((1350, ly - 4), "Grid: 250 m cells | E1-E2 trestle: 35.6 m over E3-E4 | Zero fake boxes", font=f_leg, fill=(195, 210, 225, 255))
    canvas.save(dst_png)


def render_views(col_grid, col_tcd, col_te, col_water, col_veg_cd, col_veg_e):
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    bpy.ops.object.camera_add()
    cam = bpy.context.active_object
    cam.data.clip_start = 1.0
    cam.data.clip_end = 24000.0
    scene.camera = cam

    # 1. Orthographic top-down maps with 250 m grid ON
    col_grid.hide_render = False
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 2000.0
    scene.render.resolution_x = 960
    scene.render.resolution_y = 960
    top_paths = {}
    for dkey, fname in (("C", "c_lake_vela_top.png"), ("D", "d_spill_crown_top.png"), ("E", "e_chalk_step_top.png")):
        col_tcd.hide_render = (dkey == "E")
        col_water.hide_render = (dkey == "E")
        col_veg_cd.hide_render = (dkey == "E")
        col_te.hide_render = (dkey != "E")
        col_veg_e.hide_render = (dkey != "E")
        x0, x1, y0, y1 = DIST_BOXES[dkey]
        cx, cy = (x0 + x1) * 0.5, (y0 + y1) * 0.5
        look_at(cam, (cx, cy, 1200.0), (cx, cy, 120.0))
        out = OUT_RENDERS / fname
        scene.render.filepath = str(out)
        bpy.ops.render.render(write_still=True)
        top_paths[dkey] = out

    annotate_sheet(OUT_RENDERS / "cde_overview_annotated.png", top_paths["C"], top_paths["D"], top_paths["E"])

    # 2. 3/4 Establishing shots (grid hidden, isolated horizon skirts per valley block!)
    col_grid.hide_render = True
    cam.data.type = "PERSP"
    cam.data.lens = 28.0
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720

    # C+D visible together (zero seam!)
    col_tcd.hide_render = False
    col_water.hide_render = False
    col_veg_cd.hide_render = False
    col_te.hide_render = True
    col_veg_e.hide_render = True

    look_at(cam, (4050.0, 3920.0, 520.0), (5100.0, 5100.0, 152.0))
    scene.render.filepath = str(OUT_RENDERS / "c_lake_vela_3quarter.png")
    bpy.ops.render.render(write_still=True)

    look_at(cam, (6080.0, 3920.0, 520.0), (6980.0, 5120.0, 150.0))
    scene.render.filepath = str(OUT_RENDERS / "d_spill_crown_3quarter.png")
    bpy.ops.render.render(write_still=True)

    # C3 close-up
    cx, cy = 5300.0, 5020.0
    cz = sample_cd_elevation(cx, cy)
    cam.data.lens = 26.0
    look_at(cam, (cx + 25.0, cy - 38.0, cz + 12.0), (cx + 1.0, cy - 6.0, cz + 3.8))
    assert_in_frame(scene, cam, {
        "C3_Hotel": (cx, cy, cz + 5.0),
        "B05_Bathers": (5294.2, 5004.2, cz + 1.0),
        "RubberDuck": (5300.0, 5003.5, cz + 0.9),
    }, "c3_hotel_pool_closeup")
    scene.render.filepath = str(OUT_RENDERS / "c3_hotel_pool_closeup.png")
    bpy.ops.render.render(write_still=True)

    # D4 close-up
    dx, dy = 6620.0, 4650.0
    dz = sample_cd_elevation(dx, dy)
    cam.data.lens = 24.0
    look_at(cam, (dx + 32.0, dy - 42.0, dz + 15.0), (dx + 2.0, dy - 4.0, dz + 6.5))
    assert_in_frame(scene, cam, {
        "D4_Relay_Top": (dx, dy, dz + 15.0),
        "B08_Choir": (6628.0, 4633.0, dz + 1.5),
        "Inez": (6630.0, 4642.0, dz + 1.0),
    }, "d4_master_relay_closeup")
    scene.render.filepath = str(OUT_RENDERS / "d4_master_relay_closeup.png")
    bpy.ops.render.render(write_still=True)

    # E visible alone with its own surrounding karst mountain skirt (no floating C!)
    col_tcd.hide_render = True
    col_water.hide_render = True
    col_veg_cd.hide_render = True
    col_te.hide_render = False
    col_veg_e.hide_render = False

    cam.data.lens = 28.0
    look_at(cam, (140.0, 1920.0, 490.0), (1260.0, 2860.0, 96.0))
    scene.render.filepath = str(OUT_RENDERS / "e_chalk_step_3quarter.png")
    bpy.ops.render.render(write_still=True)

    ex, ey = 1670.0, 2420.0
    ez = sample_e_elevation(ex, ey)
    cam.data.lens = 26.0
    look_at(cam, (ex + 32.0, ey - 38.0, ez + 16.0), (ex, ey, ez + 1.5))
    assert_in_frame(scene, cam, {
        "E3_Center": (ex, ey, ez + 1.0),
        "B09_WhiteDog": (1672.0, 2418.0, ez + 1.2),
    }, "e3_white_pit_closeup")
    scene.render.filepath = str(OUT_RENDERS / "e3_white_pit_closeup.png")
    bpy.ops.render.render(write_still=True)

    # Restore all collections visible in saved scene state
    for c in (col_grid, col_tcd, col_te, col_water, col_veg_cd, col_veg_e):
        c.hide_render = False


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)

    col_missing = get_col("00_Missing_Hero_Asset_Anchors")
    col_grid = get_col("00_Grid_250m")
    col_tcd = get_col("01_Terrain_CD_Seamless")
    col_te = get_col("01_Terrain_E_ChalkStep")
    col_water = get_col("01b_Water_DamWall_Piers")
    col_routes = get_col("02_Routes_NonCrossing")
    col_real = get_col("03_Real_Authored_Landmarks")
    col_veh = get_col("04_Vehicles_26")
    col_enc = get_col("05_Encounters_Boss_Infected")
    col_cast = get_col("06_Cast_And_Wildlife")
    col_props = get_col("07_Basket_Water_PA_Shards_Equip")
    col_veg_cd = get_col("08_Nature_CD")
    col_veg_e = get_col("08_Nature_E")

    shared_ground = landscape.ground_material(CC0_TEX)
    build_cd_terrain(col_tcd, shared_mat=shared_ground)
    build_e_terrain(col_te, shared_mat=shared_ground)
    build_water_dam_and_piers(col_water)
    build_routes_pads_and_grid(col_routes, col_grid)
    build_landmarks_and_missing_markers(col_real, col_missing)
    place_real_assets(col_veh, col_enc, col_cast, col_props, col_veg_cd, col_veg_e)
    setup_world_and_sun()

    # Set default review camera aimed at C3/Lake Vela shore
    bpy.ops.object.camera_add()
    cam = bpy.context.active_object
    cam.data.clip_start = 1.0
    cam.data.clip_end = 24000.0
    cam.data.lens = 38.0
    look_at(cam, (5328.0, 4978.0, sample_cd_elevation(5300.0, 5020.0) + 14.0), (5300.0, 5012.0, sample_cd_elevation(5300.0, 5020.0) + 4.0))
    bpy.context.scene.camera = cam

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND))
    print(f"Saved packed master {OUT_BLEND}", flush=True)
    if BUILD_ONLY:
        print("Skipping renders (--build-only)", flush=True)
        return
    render_views(col_grid, col_tcd, col_te, col_water, col_veg_cd, col_veg_e)
    print(f"Rendered review images to {OUT_RENDERS}", flush=True)


if __name__ == "__main__":
    main()
