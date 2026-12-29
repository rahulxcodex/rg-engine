#!/usr/bin/env python3
"""District A (Crown Mine) & District B (Pine Line) 4x2 km Real-Asset Map Builder (Round 2 AAA Pass).

Toolchain: Verified on Blender 4.0.2 (apt Ubuntu 24.04); compatible with Blender 4.x/5.x
           (`Principled BSDF` v4 socket names, `ShaderNodeMix` RGBA, evaluated mesh baking).
           Note: repo `ASSET_AUDIT_LEDGER.md` uses Blender 5.2.6 LTS for authoring animated masters.

Single source of truth:
- Loads `games/zombie-survival/story-mode/data/districts_ab_layout.json` emitted directly
  from Rust (`second_bell::valley::districts_ab::export_ab_layout()`).

Zero-placeholder policy:
- Places ONLY real authored binary GLBs (plus sculpted `BLDG_B2_Lookout` from P7 catalog).
- Missing hero landmarks/outposts/homes appear strictly as non-renderable Empty locators
  inside `00_Missing_Hero_Asset_Anchors`.
- Generic `stripped_wreck.glb` stand-ins are tagged `GenericStandIn` in JSON (pending ART10 variants).
- Ambient crows at A3/B4 are labeled ambient (separate from authored perches at K2, H1, F4).

Run:
  blender --background --python-exit-code 1 --python blender/scripts/phase11_map/build_districts_ab_map.py
"""
from __future__ import annotations

import json
import math
import random
import sys
from pathlib import Path

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))

LAYOUT_JSON = ROOT / "games" / "zombie-survival" / "story-mode" / "data" / "districts_ab_layout.json"
EXPORTS = ROOT / "blender" / "exports"
CC0_TEX = ROOT / "blender" / "textures" / "cc0"
OUT_BLEND = ROOT / "blender" / "masters" / "phase11_map" / "Districts_AB_CrownMine_PineLine.blend"
OUT_RENDERS = ROOT / "blender" / "renders" / "phase11_map" / "districts_ab"

X_MIN, X_MAX = 0.0, 4000.0
Y_MIN, Y_MAX = 4000.0, 6000.0

BOWL_CENTER = (3820.0, 4520.0)
BOWL_RADIUS = 195.0

INF_GLBS = {
    "INF01": "p5_inf01_walker.glb",
    "INF02": "p5_inf02_runner.glb",
    "INF06": "p5_inf06_listener.glb",
    "INF07": "p5_inf07_sleeper.glb",
    "INF08": "p5_inf08_clinger.glb",
}

CAST_NPCS = [
    ("NPC_Ana_Orra_A2", "phase04/P4_Ana_Orra.glb", 1236.0, 4602.0, 1.57),
    ("NPC_Tavi_Moss_A3", "phase04/P4_Tavi_Moss.glb", 914.0, 5286.0, -0.6),
    ("NPC_Deni_B2", "phase04/P4_Deni.glb", 2608.0, 4546.0, 0.4),
    ("NPC_Sal_Mendel_B3", "phase04/P4_Sal_Mendel.glb", 3168.0, 5572.0, -1.2),
]

HOMES_PATTERN = [
    ("01", "1", 90.0, -0.707, -0.707),
    ("02", "2", 140.0, 1.0, 0.0),
    ("03", "3", 110.0, 0.0, -1.0),
    ("04", "4", 180.0, -1.0, 0.0),
    ("05", "1", 130.0, 0.0, 1.0),
    ("06", "2", 160.0, 0.707, -0.707),
]

LAYOUT = json.loads(LAYOUT_JSON.read_text(encoding="utf-8"))
ANCHORS = {a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"], a["asset_status"]) for a in LAYOUT["anchors"]}
ROUTES_DATA = LAYOUT["routes"]
VEHICLES_DATA = LAYOUT["vehicles"]
ENCOUNTERS_DATA = LAYOUT["encounters"]
DEER_PAIR = LAYOUT["deer_pair"]


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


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
            d = point_to_seg_dist(x, y, pts[i]["east_m"], pts[i]["north_m"], pts[i + 1]["east_m"], pts[i + 1]["north_m"]) - hw
            if d < best:
                best = d
    return best


def sample_elevation(x: float, y: float) -> float:
    num = 0.0
    den = 0.0
    for aid, (ax, ay, az, _, _) in ANCHORS.items():
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        if d2 < 4.0:
            return az
        rad = 540.0 if aid in ("A2", "A3") else 680.0
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 2.2
        num += w * az
        den += w
    base = num / den if den > 0 else 190.0

    # Smooth escarpment shelf between A3 (920,5280,225) and A2 (1230,4600,160) — ZERO vertical discontinuity!
    a3x, a3y = 920.0, 5280.0
    ux_s, uy_s = (1230.0 - a3x), (4600.0 - a3y)
    ul_s = math.hypot(ux_s, uy_s)
    ux_s, uy_s = ux_s / ul_s, uy_s / ul_s
    dx, dy = x - a3x, y - a3y
    along = dx * ux_s + dy * uy_s  # + toward A2
    d_a3 = math.hypot(dx, dy)
    if d_a3 < 520.0:
        radial = 1.0 - smoothstep((d_a3 - 140.0) / 280.0)
        dir_blend = smoothstep((along + 140.0) / 260.0)
        shelf = radial * dir_blend * 0.72
        base = base * (1.0 - shelf) + 225.0 * shelf

    # Subtle rolling relief away from anchor pads
    near_id, near_d = min(
        ((aid, math.hypot(x - ax, y - ay)) for aid, (ax, ay, _, _, _) in ANCHORS.items()),
        key=lambda t: t[1],
    )
    und = (
        math.sin(x * 0.0042) * math.cos(y * 0.0045) * 9.0
        + math.sin(x * 0.011 + y * 0.008) * 3.0
    ) * smoothstep((near_d - 36.0) / 95.0)

    # Carve B4 scorched limestone bowl east/south of B4
    db = math.hypot(x - BOWL_CENTER[0], y - BOWL_CENTER[1])
    bowl = 0.0
    if db < BOWL_RADIUS:
        t = 1.0 - (db / BOWL_RADIUS)
        bowl = (t * t) * 24.0

    # Gently carve A1-A2 compressed fan tunnel trough
    d_tun = point_to_seg_dist(x, y, 550.0, 4310.0, 1230.0, 4600.0)
    tunnel_cut = 0.0
    if d_tun < 70.0 and 580.0 < x < 1200.0:
        tunnel_cut = (1.0 - d_tun / 70.0) ** 2 * 6.5

    h = base + und - bowl - tunnel_cut

    # Wide level plateau pad (radius 40 m) around every anchor so towers, NPCs & ALL pullout vehicles sit flush!
    if near_d < 78.0:
        pad_z = ANCHORS[near_id][2]
        s = smoothstep((near_d - 40.0) / 38.0)
        h = pad_z + (h - pad_z) * s
    return h


def clip_segment_to_box(p0, p1):
    """Liang-Barsky exact parametric clipping against [X_MIN, X_MAX] x [Y_MIN, Y_MAX]."""
    x0, y0 = p0
    x1, y1 = p1
    dx, dy = x1 - x0, y1 - y0
    t0, t1 = 0.0, 1.0
    for p, q in ((-dx, x0 - X_MIN), (dx, X_MAX - x0), (-dy, y0 - Y_MIN), (dy, Y_MAX - y0)):
        if abs(p) < 1e-12:
            if q < 0:
                return None
        else:
            r = q / p
            if p < 0:
                if r > t1:
                    return None
                if r > t0:
                    t0 = r
            else:
                if r < t0:
                    return None
                if r < t1:
                    t1 = r
    return (x0 + t0 * dx, y0 + t0 * dy), (x0 + t1 * dx, y0 + t1 * dy)


def get_col(name: str):
    if name in bpy.data.collections:
        return bpy.data.collections[name]
    col = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(col)
    return col


def make_mat(name: str, rgba, roughness: float = 0.85, metallic: float = 0.0, tex_rel: str | None = None, uv_scale: float = 1.0):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if tex_rel:
        img_path = CC0_TEX / tex_rel
        if img_path.exists():
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = bpy.data.images.load(str(img_path), check_existing=True)
            uv = nt.nodes.new("ShaderNodeTexCoord")
            mp = nt.nodes.new("ShaderNodeMapping")
            mp.inputs["Scale"].default_value = (uv_scale, uv_scale, 1.0)
            nt.links.new(uv.outputs["UV"], mp.inputs["Vector"])
            nt.links.new(mp.outputs["Vector"], tex.inputs["Vector"])
            nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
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
    """Split P8_Karst_Rocks.glb into individual grounded boulder meshes tinted pale karst limestone."""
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

    pale_mat = make_mat("MAT_Pale_Karst_Limestone", (0.58, 0.59, 0.55, 1.0), roughness=0.92, tex_rel="limestone/color.jpg", uv_scale=1.6)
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


def build_terrain_and_horizon(col):
    nx, ny = 220, 110
    verts, faces, uvs = [], [], []
    for j in range(ny + 1):
        y = Y_MIN + (Y_MAX - Y_MIN) * j / ny
        for i in range(nx + 1):
            x = X_MIN + (X_MAX - X_MIN) * i / nx
            verts.append((x, y, sample_elevation(x, y)))
            uvs.append((x / 32.0, y / 32.0))
    stride = nx + 1
    for j in range(ny):
        for i in range(nx):
            a = j * stride + i
            faces.append((a, a + 1, a + stride + 1, a + stride))

    mesh = bpy.data.meshes.new("AB_TerrainMesh")
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        poly.use_smooth = True
        for li in poly.loop_indices:
            vi = mesh.loops[li].vertex_index
            uv_layer.data[li].uv = uvs[vi]

    vcol = mesh.color_attributes.new(name="Biome", type="FLOAT_COLOR", domain="CORNER")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            vi = mesh.loops[li].vertex_index
            vx, vy, vz = verts[vi]
            n = 0.5 + 0.5 * math.sin(vx * 0.008 + vy * 0.007)
            n2 = 0.5 + 0.5 * math.cos(vx * 0.022 - vy * 0.017)

            # District A: cold limestone, rust frost, pale quarry scree
            ar, ag, ab = 0.44 + 0.10 * n, 0.44 + 0.08 * n, 0.39 + 0.06 * n
            if vz > 213.0:
                wf = min(1.0, (vz - 213.0) / 18.0)
                ar = ar * (1 - wf) + 0.66 * wf
                ag = ag * (1 - wf) + 0.69 * wf
                ab = ab * (1 - wf) + 0.72 * wf
            d_tun = point_to_seg_dist(vx, vy, 550.0, 4310.0, 1230.0, 4600.0)
            if d_tun < 95.0:
                wt = (1.0 - d_tun / 95.0) ** 1.5
                ar = ar * (1 - wt) + 0.70 * wt
                ag = ag * (1 - wt) + 0.68 * wt
                ab = ab * (1 - wt) + 0.61 * wt

            # District B: rich dark conifer needle loam & warm pine shadow
            br, bg, bb = 0.12 + 0.06 * n, 0.23 + 0.07 * n, 0.11 + 0.04 * n
            db = math.hypot(vx - BOWL_CENTER[0], vy - BOWL_CENTER[1])
            if db < BOWL_RADIUS:
                wb = (1.0 - db / BOWL_RADIUS) ** 1.2
                br = br * (1 - wb) + 0.52 * wb
                bg = bg * (1 - wb) + 0.46 * wb
                bb = bb * (1 - wb) + 0.37 * wb

            jitter = 140.0 * (n2 - 0.5)
            s = smoothstep((vx + jitter - 1620.0) / 760.0)
            r = ar * (1 - s) + br * s
            g = ag * (1 - s) + bg * s
            b = ab * (1 - s) + bb * s
            vcol.data[li].color = (r, g, b, 1.0)

    obj = bpy.data.objects.new("Districts_AB_Terrain", mesh)
    col.objects.link(obj)
    mat = make_mat("MAT_AB_Terrain", (0.35, 0.40, 0.30, 1.0), roughness=0.95)
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    vc = nt.nodes.new("ShaderNodeVertexColor")
    vc.layer_name = "Biome"
    tex_path = CC0_TEX / "forest_floor" / "color.jpg"
    if tex_path.exists():
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(str(tex_path), check_existing=True)
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs["Factor"].default_value = 0.55
        nt.links.new(vc.outputs["Color"], mix.inputs["A"])
        nt.links.new(tex.outputs["Color"], mix.inputs["B"])
        nt.links.new(mix.outputs["Result"], bsdf.inputs["Base Color"])
    else:
        nt.links.new(vc.outputs["Color"], bsdf.inputs["Base Color"])
    obj.data.materials.append(mat)

    # Extended distant karst mountain skirt around the 4x2 km playable map so no razor void edge appears
    snx, sny = 64, 48
    sverts, sfaces = [], []
    sx0, sx1, sy0, sy1 = -2200.0, 6200.0, 1800.0, 8200.0
    for j in range(sny + 1):
        y = sy0 + (sy1 - sy0) * j / sny
        for i in range(snx + 1):
            x = sx0 + (sx1 - sx0) * i / snx
            dx_in = max(0.0, X_MIN - x, x - X_MAX)
            dy_in = max(0.0, Y_MIN - y, y - Y_MAX)
            d_out = math.hypot(dx_in, dy_in)
            if d_out == 0.0:
                z = sample_elevation(x, y) - 48.0
            else:
                ridge = (math.sin(x * 0.0018) * math.cos(y * 0.0016) * 0.5 + 0.5) * 165.0
                z = 165.0 + min(290.0, d_out * 0.11 + ridge * smoothstep(d_out / 850.0))
                if d_out < 160.0:
                    edge_z = sample_elevation(min(X_MAX, max(X_MIN, x)), min(Y_MAX, max(Y_MIN, y))) - 6.0
                    z = edge_z + (z - edge_z) * smoothstep(d_out / 160.0)
            sverts.append((x, y, z))
    sstride = snx + 1
    for j in range(sny):
        for i in range(snx):
            a = j * sstride + i
            sfaces.append((a, a + 1, a + sstride + 1, a + sstride))
    smesh = bpy.data.meshes.new("AB_HorizonSkirtMesh")
    smesh.from_pydata(sverts, [], sfaces)
    for p in smesh.polygons:
        p.use_smooth = True
    sobj = bpy.data.objects.new("AB_Horizon_Karst_Mountains", smesh)
    sobj.data.materials.append(make_mat("MAT_AB_Horizon", (0.11, 0.14, 0.13, 1.0), roughness=0.97))
    col.objects.link(sobj)
    return obj


def terrain_mesh_height_upper(x: float, y: float, nx: int = 220, ny: int = 110) -> float:
    """Upper height of the rendered AB_TerrainMesh quad triangles at (x, y)."""
    fx = max(0.0, min(float(nx) - 1e-6, (x - X_MIN) / (X_MAX - X_MIN) * nx))
    fy = max(0.0, min(float(ny) - 1e-6, (y - Y_MIN) / (Y_MAX - Y_MIN) * ny))
    i, j = int(fx), int(fy)
    u, v = fx - i, fy - j
    x0 = X_MIN + (X_MAX - X_MIN) * i / nx
    x1 = X_MIN + (X_MAX - X_MIN) * (i + 1) / nx
    y0 = Y_MIN + (Y_MAX - Y_MIN) * j / ny
    y1 = Y_MIN + (Y_MAX - Y_MIN) * (j + 1) / ny
    z00 = sample_elevation(x0, y0)
    z10 = sample_elevation(x1, y0)
    z01 = sample_elevation(x0, y1)
    z11 = sample_elevation(x1, y1)
    # Match both possible quad triangulations conservatively by taking max of bilinear and diagonal lerp
    z_bilin = (1 - u) * (1 - v) * z00 + u * (1 - v) * z10 + (1 - u) * v * z01 + u * v * z11
    z_tri_a = z00 + u * (z10 - z00) + v * (z01 - z00) if u + v <= 1.0 else z11 + (1 - u) * (z01 - z11) + (1 - v) * (z10 - z11)
    z_tri_b = z10 + (1 - u) * (z00 - z10) + v * (z11 - z10) if u >= v else z01 + u * (z11 - z01) + (1 - v) * (z00 - z01)
    return max(z_bilin, z_tri_a, z_tri_b)


def build_skirted_ribbon(name: str, pts_2d, width: float, z_off: float, skirt_drop: float, mat, col, seg_step_m=5.0):
    """Builds a terrain-hugging road/path ribbon strictly above rendered terrain quads with downward skirts."""
    sampled = []
    for i in range(len(pts_2d) - 1):
        seg = clip_segment_to_box(pts_2d[i], pts_2d[i + 1])
        if seg is None:
            continue
        (ax, ay), (bx, by) = seg
        length = math.hypot(bx - ax, by - ay)
        steps = max(2, int(math.ceil(length / seg_step_m)))
        for s in range(steps):
            t = s / steps
            p = (ax + (bx - ax) * t, ay + (by - ay) * t)
            if not sampled or math.hypot(p[0] - sampled[-1][0], p[1] - sampled[-1][1]) > 0.5:
                sampled.append(p)
        end_p = (bx, by)
        if not sampled or math.hypot(end_p[0] - sampled[-1][0], end_p[1] - sampled[-1][1]) > 0.5:
            sampled.append(end_p)
    if len(sampled) < 2:
        return None

    verts, faces, uvs = [], [], []
    dist_acc = 0.0
    for i, (x, y) in enumerate(sampled):
        if i > 0:
            dist_acc += math.hypot(x - sampled[i - 1][0], y - sampled[i - 1][1])
        tx, ty = (sampled[i + 1][0] - x, sampled[i + 1][1] - y) if i < len(sampled) - 1 else (x - sampled[i - 1][0], y - sampled[i - 1][1])
        tl = max(1e-4, math.hypot(tx, ty))
        nx, ny = -ty / tl * (width * 0.5), tx / tl * (width * 0.5)
        zl = max(sample_elevation(x + nx, y + ny), terrain_mesh_height_upper(x + nx, y + ny))
        zr = max(sample_elevation(x - nx, y - ny), terrain_mesh_height_upper(x - nx, y - ny))
        zc = max(sample_elevation(x, y), terrain_mesh_height_upper(x, y))
        zt = max(zc, zl, zr) + z_off
        # 4 verts per cross-section: left skirt bottom, left top, right top, right skirt bottom
        verts.extend([
            (x + nx, y + ny, zt - skirt_drop),
            (x + nx, y + ny, zt),
            (x - nx, y - ny, zt),
            (x - nx, y - ny, zt - skirt_drop),
        ])
        uvs.extend([
            (0.0, dist_acc / 8.0),
            (0.0, dist_acc / 8.0),
            (width / 8.0, dist_acc / 8.0),
            (width / 8.0, dist_acc / 8.0),
        ])
    for i in range(len(sampled) - 1):
        a = i * 4
        b = (i + 1) * 4
        faces.extend([
            (a + 0, a + 1, b + 1, b + 0),  # left skirt
            (a + 1, a + 2, b + 2, b + 1),  # top deck
            (a + 2, a + 3, b + 3, b + 2),  # right skirt
        ])
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    uvl = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            uvl.data[li].uv = uvs[mesh.loops[li].vertex_index]
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    return obj


def build_disc_pad(name: str, cx: float, cy: float, radius: float, z_off: float, mat, col, segs=32, skirt_drop=0.65):
    zc = sample_elevation(cx, cy) + z_off
    verts = [(cx, cy, zc)]
    uvs = [(0.5, 0.5)]
    for i in range(segs):
        a = 2.0 * math.pi * i / segs
        x, y = cx + math.cos(a) * radius, cy + math.sin(a) * radius
        z_top = max(sample_elevation(x, y), terrain_mesh_height_upper(x, y)) + z_off
        verts.append((x, y, z_top))
        uvs.append((0.5 + 0.5 * math.cos(a), 0.5 + 0.5 * math.sin(a)))
    for i in range(segs):
        a = 2.0 * math.pi * i / segs
        x, y = cx + math.cos(a) * radius, cy + math.sin(a) * radius
        z_top = verts[1 + i][2]
        verts.append((x, y, z_top - skirt_drop))
        uvs.append((0.5 + 0.5 * math.cos(a), 0.5 + 0.5 * math.sin(a)))
    faces = [(0, i + 1, (i + 1) % segs + 1) for i in range(segs)]
    for i in range(segs):
        ni = (i + 1) % segs
        faces.append((1 + i, 1 + segs + i, 1 + segs + ni, 1 + ni))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    uvl = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            uvl.data[li].uv = uvs[mesh.loops[li].vertex_index]
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    return obj


def build_routes_pads_and_grid(col_routes, col_grid):
    m_road = make_mat("MAT_AB_Road_Asphalt", (0.12, 0.12, 0.13, 1.0), roughness=0.82, tex_rel="asphalt/color.jpg", uv_scale=1.0)
    m_serv = make_mat("MAT_AB_Service_Gravel", (0.24, 0.22, 0.19, 1.0), roughness=0.92, tex_rel="gravel/color.jpg", uv_scale=1.0)
    m_foot = make_mat("MAT_AB_Footpath_Limestone", (0.44, 0.41, 0.35, 1.0), roughness=0.90)
    m_lift = make_mat("MAT_AB_Lift_Corridor", (0.72, 0.36, 0.11, 1.0), roughness=0.62)
    m_cable = make_mat("MAT_AB_Chair_Cable", (0.14, 0.15, 0.17, 1.0), roughness=0.52, metallic=0.88)
    m_grid = make_mat("MAT_AB_Grid_250m", (0.16, 0.48, 0.62, 1.0), roughness=0.92)
    # Darken gravel texture slightly so pads do not blow out under physical sunlight
    if m_serv.use_nodes:
        nt = m_serv.node_tree
        bsdf = nt.nodes.get("Principled BSDF")
        bc = bsdf.inputs["Base Color"]
        if bc.is_linked:
            src = bc.links[0].from_socket
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 1.0
            mix.inputs["B"].default_value = (0.46, 0.44, 0.39, 1.0)
            nt.links.new(src, mix.inputs["A"])
            nt.links.new(mix.outputs["Result"], bc)

    for r in ROUTES_DATA:
        rid, kind, width = r["id"], r["kind"], r["width_m"]
        pts2d = [(p["east_m"], p["north_m"]) for p in r["points"]]
        if kind == "overhead":
            # Build steel wire-rope cable tubes strictly >= 13.0 m above terrain along entire span
            ax, ay = pts2d[0]
            bx, by = pts2d[-1]
            max_ground = max(
                sample_elevation(ax + (bx - ax) * (k / 24.0), ay + (by - ay) * (k / 24.0))
                for k in range(25)
            )
            min_clearance = 1e9
            for side in (-1.2, 1.2):
                curve = bpy.data.curves.new(f"CURVE_{rid}_{side:+.1f}", "CURVE")
                curve.dimensions = "3D"
                curve.bevel_depth = 0.06
                curve.bevel_resolution = 2
                spl = curve.splines.new("POLY")
                spl.points.add(16)
                for k in range(17):
                    t = k / 16.0
                    cx = ax + (bx - ax) * t + side
                    cy = ay + (by - ay) * t
                    cz = max_ground + 16.2 - 1.8 * math.sin(math.pi * t)
                    min_clearance = min(min_clearance, cz - sample_elevation(cx, cy))
                    spl.points[k].co = (cx, cy, cz, 1.0)
                cobj = bpy.data.objects.new(f"OVERHEAD_{rid}_{side:+.1f}", curve)
                cobj.data.materials.append(m_cable)
                col_routes.objects.link(cobj)
            assert min_clearance >= 13.0, f"Chairline clearance {min_clearance:.2f} m < 13.0 m!"
            print(f"Verified overhead {rid} minimum ground clearance = {min_clearance:.2f} m")
            continue
        mat = {"road": m_road, "service": m_serv, "lift": m_lift}.get(kind, m_foot)
        z_off = {"road": 0.34, "service": 0.25, "lift": 0.42 if rid == "A2_A3_lift_65m" else 0.36}.get(kind, 0.20)
        build_skirted_ribbon(f"{kind.upper()}_{rid}", pts2d, width, z_off, 1.5, mat, col_routes, seg_step_m=5.0)

    # Junction gravel turnaround pads at every anchor + pullout pads under every vehicle
    for aid, (ax, ay, _, _, _) in ANCHORS.items():
        rad = 15.0 if aid[1] in "1234" else 9.0
        build_disc_pad(f"PAD_{aid}", ax, ay, rad, 0.12, m_serv, col_routes, segs=32)
    for v in VEHICLES_DATA:
        build_disc_pad(f"PULLOUT_{v['id']}", v["east_m"], v["north_m"], 6.2, 0.14, m_serv, col_routes, segs=32)

    # Rendered thin-ribbon 250 m cell grid (visible in Cycles ab_overview_top.png!)
    for cx in range(0, 4001, 250):
        build_skirted_ribbon(f"GRID_X_{cx}", [(float(cx), Y_MIN), (float(cx), Y_MAX)], 2.4, 0.55, 1.0, m_grid, col_grid, seg_step_m=20.0)
    for cy in range(4000, 6001, 250):
        build_skirted_ribbon(f"GRID_Y_{cy}", [(X_MIN, float(cy)), (X_MAX, float(cy))], 2.4, 0.55, 1.0, m_grid, col_grid, seg_step_m=20.0)


def build_landmarks_and_missing_markers(col_real, col_missing):
    from blender.pipeline.p78_materials import build_p7_material_palette
    from blender.scripts.phase07_buildings.build_50plus_buildings_catalog import _add_landmark_mesh

    p = build_p7_material_palette()
    timber_vert = p.get("wood_post_vert", p["wood_dark"])
    mats = [
        p["plaster_cream"], p["plaster_plum"], p["plaster_peach"], p["brick_red"], p["concrete"], p["concrete_dark"],
        p["limestone"], p["slate_roof"], p["corrugated_galv"], p["corrugated_rust"], timber_vert, p["wood_weathered"],
        p["steel_dark"], p["steel_galv"], p["oxide_red"], p["enamel_green"], p["enamel_blue"], p["safety_orange"],
        p["pool_tile"], p["glass_clear"], p["glass_clear"], p["rust_iron"], p["fabric_orange"], p["plaster_damaged"],
        p["helipad_pad"], p["emissive_lamp"], p["wood_timber"],
    ]
    bx, by, _, _, _ = ANCHORS["B2"]
    b2 = _add_landmark_mesh("B2", "Lookout", mats, col_real, 5)
    b2.location = (bx, by, sample_elevation(bx, by))

    for aid, (ax, ay, _, label, status) in ANCHORS.items():
        if aid != "B2":
            make_empty_marker(f"MISSING_HERO_{aid}_{label.replace(' ', '_')}", ax, ay, sample_elevation(ax, ay), col_missing, "ARROWS", 18.0)

    for d in ("A", "B"):
        for num, an, dist, ux, uy in HOMES_PATTERN:
            ax, ay, _, _, _ = ANCHORS[f"{d}{an}"]
            hx, hy = ax + ux * dist, ay + uy * dist
            make_empty_marker(f"MISSING_HOME_{d}{num}", hx, hy, sample_elevation(hx, hy), col_missing, "PLAIN_AXES", 10.0)


def place_real_assets(col_veh, col_enc, col_cast, col_props, col_veg):
    cache = {}

    def get_proto(rel_path: str, include_prefixes=None):
        key = (rel_path, include_prefixes)
        if key not in cache:
            cache[key] = import_glb_mesh(EXPORTS / rel_path, f"PROTO_{Path(rel_path).stem}", include_prefixes=include_prefixes)
        return cache[key]

    # 16 vehicles from canonical Rust JSON
    for v in VEHICLES_DATA:
        rel = v["glb_rel_path"].replace("blender/exports/", "")
        place_mesh(v["id"], get_proto(rel), v["east_m"], v["north_m"], sample_elevation(v["east_m"], v["north_m"]) + 0.14, col_veh, rot_z=v["rot_rad"])

    # ALL encounter units from canonical Rust JSON (all 9 encounter groups!)
    rng_e = random.Random(77)
    for enc in ENCOUNTERS_DATA:
        ax, ay, _, _, _ = ANCHORS[enc["site"]]
        idx = 0
        for code, count in enc["units"]:
            rel = INF_GLBS.get(code)
            if not rel:
                continue
            proto = get_proto(rel)
            for _ in range(count):
                ang = -1.1 + idx * 0.42 + rng_e.uniform(-0.08, 0.08)
                dist = 24.0 + (idx % 3) * 6.5 if enc["site"] != "B4" else 38.0 + idx * 5.0
                if enc["site"] == "B4":
                    ex, ey = ax + 24.0 + idx * 4.5, ay - 36.0 - idx * 4.0
                else:
                    ex, ey = ax + math.cos(ang) * dist, ay + math.sin(ang) * dist
                place_mesh(f"INF_{enc['site']}_{enc['beat']}_{code}_{idx}", proto, ex, ey, sample_elevation(ex, ey), col_enc, rot_z=ang + 1.57)
                idx += 1

    # Boss B04 at A3 lift staging
    place_mesh("BOSS_B04_Rigger_A3", get_proto("p5_boss_b04_rigger.glb"), 926.0, 5268.0, sample_elevation(926.0, 5268.0) + 0.14, col_enc, rot_z=0.2)

    # Named Cast NPCs
    for cname, rel, cx, cy, rot in CAST_NPCS:
        place_mesh(cname, get_proto(rel), cx, cy, sample_elevation(cx, cy) + 0.14, col_cast, rot_z=rot)

    # Wildlife: PAIR of deer at B4 tree line (buck + pale-ear hind) + ambient crows at A3/B4
    deer_proto = get_proto("phase08_nature/ANIM_ValleyDeer_B04.glb")
    place_mesh("ANIM_ValleyDeer_B04_Buck", deer_proto, DEER_PAIR[0][0], DEER_PAIR[0][1], sample_elevation(DEER_PAIR[0][0], DEER_PAIR[0][1]), col_cast, rot_z=-0.8)
    place_mesh("ANIM_ValleyDeer_B04_Hind", deer_proto, DEER_PAIR[1][0], DEER_PAIR[1][1], sample_elevation(DEER_PAIR[1][0], DEER_PAIR[1][1]), col_cast, rot_z=-1.1, scale=0.88)
    crow_proto = get_proto("phase08_nature/ANIM_CarrionCrow.glb")
    place_mesh("AMBIENT_CarrionCrow_A3", crow_proto, 932.0, 5288.0, sample_elevation(932.0, 5288.0) + 0.15, col_cast, rot_z=1.1)
    place_mesh("AMBIENT_CarrionCrow_B4", crow_proto, 3716.0, 4712.0, sample_elevation(3716.0, 4712.0) + 0.15, col_cast, rot_z=-0.7)

    # PA Systems, R00 Shard LOD0 ONLY (no stacked decals/LODs!), and real Equipment GLBs
    place_mesh("PA_A3_Facing_A4", get_proto("phase10_props_icons/P10_PA_System.glb"), 932.0, 5288.0, sample_elevation(932.0, 5288.0) + 0.14, col_props, rot_z=math.atan2(5540 - 5280, 1690 - 920))
    place_mesh("PA_B2_Facing_B3", get_proto("phase10_props_icons/P10_PA_System.glb"), 2610.0, 4550.0, sample_elevation(2610.0, 4550.0) + 0.14, col_props, rot_z=math.atan2(5570 - 4540, 3160 - 2600))
    shard_lod0 = get_proto("phase03/R00_Shard_Master.glb", include_prefixes=("R00_Shard_LOD0",))
    place_mesh("SHARD_R06_A4", shard_lod0, 1690.0, 5528.0, sample_elevation(1690.0, 5528.0) + 0.25, col_props)
    place_mesh("SHARD_R09_B4", shard_lod0, 3700.0, 4708.0, sample_elevation(3700.0, 4708.0) + 0.25, col_props)
    place_mesh("EQ_IC18_Hatchet_B1", get_proto("art16_hatchet.glb"), 2258.0, 5306.0, sample_elevation(2258.0, 5306.0) + 0.15, col_props, rot_z=0.3)
    place_mesh("EQ_B4_Flare", get_proto("phase03/P3_RoadFlare.glb"), 3696.0, 4724.0, sample_elevation(3696.0, 4724.0) + 0.2, col_props)
    place_mesh("EQ_B5_HeatingSachet", get_proto("phase03/P3_HeatingSachet.glb"), 2604.0, 4380.0, sample_elevation(2604.0, 4380.0) + 0.2, col_props)

    # Dense conifer saddle in District B (~600 trees/km2 via linked mesh instancing!)
    pine = get_proto("phase08_nature/P8_Tree_ScotsPine_Hero.glb")
    birch = get_proto("phase08_nature/P8_Tree_Birch.glb")
    boulders = import_split_karst_boulders(EXPORTS / "phase08_nature/P8_Karst_Rocks.glb")
    print(f"Split P8_Karst_Rocks.glb into {len(boulders)} individual grounded pale-limestone boulders")
    rng = random.Random(2026)

    def clear_for_tree(x: float, y: float) -> bool:
        if min_route_dist(x, y) < 8.5:
            return False
        if any(math.hypot(x - ax, y - ay) < 34.0 for ax, ay, _, _, _ in ANCHORS.values()):
            return False
        if any(math.hypot(x - v["east_m"], y - v["north_m"]) < 10.0 for v in VEHICLES_DATA):
            return False
        if math.hypot(x - DEER_PAIR[0][0], y - DEER_PAIR[0][1]) < 24.0:
            return False
        if math.hypot(x - 3718.0, y - 4760.0) < 26.0:
            return False
        if math.hypot(x - BOWL_CENTER[0], y - BOWL_CENTER[1]) < BOWL_RADIUS * 0.78:
            return False
        return True

    placed_pines = 0
    for _ in range(4200):
        if placed_pines >= 2200:
            break
        if rng.random() < 0.86:
            x, y = rng.uniform(1950.0, 3960.0), rng.uniform(4040.0, 5960.0)
        else:
            x, y = rng.uniform(60.0, 1950.0), rng.uniform(4040.0, 5960.0)
        if not clear_for_tree(x, y):
            continue
        place_mesh(f"PINE_{placed_pines:04d}", pine, x, y, sample_elevation(x, y) - 0.18, col_veg, rot_z=rng.uniform(0, 6.28), scale=rng.uniform(1.3, 2.5))
        placed_pines += 1

    placed_birch = 0
    for _ in range(280):
        if placed_birch >= 110:
            break
        x, y = rng.uniform(120.0, 3880.0), rng.uniform(4040.0, 4700.0)
        if not clear_for_tree(x, y):
            continue
        place_mesh(f"BIRCH_{placed_birch:03d}", birch, x, y, sample_elevation(x, y) - 0.12, col_veg, rot_z=rng.uniform(0, 6.28), scale=rng.uniform(1.0, 1.8))
        placed_birch += 1

    # Individual boulders sunk 35-40% below lowest surrounding corner elevation (ZERO floating rocks!)
    placed_rocks = 0
    if boulders:
        for i in range(480):
            if placed_rocks >= 210:
                break
            if i < 290:
                x, y = rng.uniform(250.0, 1750.0), rng.uniform(4220.0, 5580.0)
            else:
                ang = rng.uniform(0, 6.28)
                r = rng.uniform(BOWL_RADIUS * 0.84, BOWL_RADIUS * 1.18)
                x = min(X_MAX - 40.0, BOWL_CENTER[0] + math.cos(ang) * r)
                y = max(Y_MIN + 40.0, min(Y_MAX - 40.0, BOWL_CENTER[1] + math.sin(ang) * r))
            bmesh_data, base_rad, base_h = rng.choice(boulders)
            scale = rng.uniform(0.55, 1.15)
            eff_r = base_rad * scale
            if min_route_dist(x, y) < eff_r + 6.0:
                continue
            if any(math.hypot(x - ax, y - ay) < eff_r + 36.0 for ax, ay, _, _, _ in ANCHORS.values()):
                continue
            if math.hypot(x - DEER_PAIR[0][0], y - DEER_PAIR[0][1]) < eff_r + 18.0:
                continue
            # Sample center + 4 perimeter corners and sink below the LOWEST sample so slopes never expose an air gap!
            low_z = min(
                sample_elevation(x, y),
                sample_elevation(x + eff_r, y),
                sample_elevation(x - eff_r, y),
                sample_elevation(x, y + eff_r),
                sample_elevation(x, y - eff_r),
            )
            sink = base_h * scale * 0.36
            place_mesh(f"BOULDER_Karst_{placed_rocks:03d}", bmesh_data, x, y, low_z - sink, col_veg, rot_z=rng.uniform(0, 6.28), scale=scale)
            placed_rocks += 1
    print(f"Placed {placed_pines} pines, {placed_birch} birches, {placed_rocks} grounded pale-limestone boulders")


def setup_world_and_sun():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 40
    scene.cycles.use_adaptive_sampling = True
    scene.view_settings.exposure = -0.5
    try:
        scene.cycles.use_denoising = True
        scene.cycles.denoiser = "OPENIMAGEDENOISE"
    except Exception:
        scene.cycles.use_denoising = False

    world = bpy.data.worlds.new("AB_NishitaWorld")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = 0.16
    sky = nt.nodes.new("ShaderNodeTexSky")
    sky.sky_type = "NISHITA"
    sky.sun_disc = True
    sky.sun_elevation = math.radians(24.0)
    sky.sun_rotation = math.radians(135.0)
    sky.air_density = 1.6
    sky.dust_density = 1.8
    nt.links.new(sky.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])


def look_at(cam, pos, target):
    cam.location = Vector(pos)
    direction = Vector(target) - cam.location
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def assert_in_frame(scene, cam, points_by_name, render_name: str, margin: float = 0.05):
    bpy.context.view_layer.update()
    for label, pt in points_by_name.items():
        co = world_to_camera_view(scene, cam, Vector(pt))
        ok = margin <= co.x <= (1.0 - margin) and margin <= co.y <= (1.0 - margin) and co.z > 0.0
        print(f"FRUSTUM [{render_name}] {label}: nx={co.x:.3f} ny={co.y:.3f} depth={co.z:.1f} {'OK' if ok else 'OUT'}")
        assert ok, f"{render_name}: hero subject '{label}' outside frame ({co.x:.3f}, {co.y:.3f})"


def annotate_overview(src_png: Path, dst_png: Path):
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        return
    im = Image.open(src_png).convert("RGBA")
    draw = ImageDraw.Draw(im)
    w, h = im.size

    def px(east, north):
        return int((east - X_MIN) / (X_MAX - X_MIN) * w), int((Y_MAX - north) / (Y_MAX - Y_MIN) * h)

    for aid, (ax, ay, az, name, _) in ANCHORS.items():
        u, v = px(ax, ay)
        color = (255, 195, 70, 255) if aid == "B2" else (240, 240, 240, 255)
        draw.ellipse((u - 5, v - 5, u + 5, v + 5), fill=color, outline=(20, 20, 20, 255))
        lbl = f"{aid} {name} ({int(az)}m)"
        if aid == "A1":
            draw.text((u - 138, v - 22), lbl, fill=(255, 255, 255, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))
        elif aid == "A5":
            draw.text((u + 8, v + 8), lbl, fill=(255, 255, 255, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))
        else:
            draw.text((u + 8, v - 7), lbl, fill=(255, 255, 255, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))

    # Feature callouts
    bx, by = px(BOWL_CENTER[0], BOWL_CENTER[1])
    draw.text((bx - 42, by - 6), "SCORCHED BOWL", fill=(255, 210, 140, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))
    lx, ly = px(1060, 4940)
    draw.text((lx - 35, ly), "65 m LIFT", fill=(255, 170, 80, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))
    cx, cy = px(2425, 4925)
    draw.text((cx + 8, cy - 8), "CHAIR LINE >=13m", fill=(255, 230, 120, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))

    # Cell index border labels
    for c in range(0, 16, 2):
        u, _ = px(c * 250 + 125, Y_MAX)
        draw.text((u - 10, 6), f"X{c:02d}", fill=(170, 225, 245, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))
    for r in range(16, 24):
        _, v = px(0, r * 250 + 125)
        draw.text((6, v - 6), f"Y{r:02d}", fill=(170, 225, 245, 255), stroke_width=1, stroke_fill=(12, 16, 20, 220))

    draw.rectangle((w - 300, h - 78, w - 12, h - 12), fill=(15, 20, 24, 210))
    draw.text((w - 288, h - 70), "Second Bell — Districts A & B (4x2 km)", fill=(255, 255, 255, 255))
    draw.text((w - 288, h - 52), "Amber dot: real B2 Lookout exterior", fill=(255, 195, 70, 255))
    draw.text((w - 288, h - 34), "White dot: Empty anchor (no fake box)", fill=(225, 225, 225, 255))
    im.save(dst_png)


def render_views(col_grid):
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    bpy.ops.object.camera_add()
    cam = bpy.context.active_object
    cam.data.clip_start = 1.0
    cam.data.clip_end = 16000.0
    scene.camera = cam

    # 1. Tight orthographic top-down 4 x 2 km map sheet (ZERO grey margin!) with 250 m grid ON
    col_grid.hide_render = False
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 4000.0
    look_at(cam, (2000.0, 5000.0, 1400.0), (2000.0, 5000.0, 190.0))
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 800
    ov_path = OUT_RENDERS / "ab_overview_top.png"
    scene.render.filepath = str(ov_path)
    bpy.ops.render.render(write_still=True)
    annotate_overview(ov_path, OUT_RENDERS / "ab_overview_annotated.png")

    # Hide 250 m grid ribbons for all 3D perspective shots (no floating blue walls/shadows!)
    col_grid.hide_render = True
    cam.data.type = "PERSP"
    cam.data.lens = 28.0
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720

    # 2. District A (Crown Mine) 3/4 establishing shot
    look_at(cam, (160.0, 3860.0, 580.0), (1120.0, 4960.0, 190.0))
    scene.render.filepath = str(OUT_RENDERS / "a_crown_mine_3quarter.png")
    bpy.ops.render.render(write_still=True)

    # 3. District B (Pine Line) 3/4 establishing shot
    look_at(cam, (2020.0, 3880.0, 560.0), (3050.0, 4980.0, 200.0))
    scene.render.filepath = str(OUT_RENDERS / "b_pine_line_3quarter.png")
    bpy.ops.render.render(write_still=True)

    # 4. B2 Lookout real-asset close-up (full red beacon mast + Deni + PA + Jeep!)
    bx, by, bz = 2600.0, 4540.0, sample_elevation(2600.0, 4540.0)
    cam.data.lens = 26.0
    look_at(cam, (bx + 36.0, by - 36.0, bz + 12.5), (bx + 6.0, by + 5.0, bz + 7.2))
    assert_in_frame(scene, cam, {
        "B2_MastTop": (bx + 1.85, by + 1.85, bz + 16.9),
        "B2_Base": (bx, by, bz + 0.5),
        "Deni": (2608.0, 4546.0, bz + 1.0),
        "PA_B2": (2610.0, 4550.0, bz + 1.0),
        "Jeep_B2": (2620.0, 4544.0, bz + 1.0),
    }, "b2_lookout_closeup")
    scene.render.filepath = str(OUT_RENDERS / "b2_lookout_closeup.png")
    bpy.ops.render.render(write_still=True)

    # 5. A3 40 m ridge plateau staging (B04 Rigger + Tavi + PA + Salvage truck flush!)
    ax, ay, az = 920.0, 5280.0, sample_elevation(920.0, 5280.0)
    cam.data.lens = 28.0
    look_at(cam, (ax + 26.0, ay - 46.0, az + 14.0), (ax - 2.0, ay + 4.0, az + 2.2))
    assert_in_frame(scene, cam, {
        "B04_Rigger": (926.0, 5268.0, az + 1.2),
        "Tavi": (914.0, 5286.0, az + 1.0),
        "SalvageTruck": (896.0, 5298.0, az + 1.5),
        "PA_A3": (932.0, 5288.0, az + 1.0),
    }, "a3_ridge_staging")
    scene.render.filepath = str(OUT_RENDERS / "a3_ridge_staging.png")
    bpy.ops.render.render(write_still=True)

    # 6. B4 Deer pair + Taxi pullout pad + M35C approach + Scorched limestone bowl!
    dz = sample_elevation(3722.0, 4738.0)
    cam.data.lens = 22.0
    look_at(cam, (3718.0, 4778.0, dz + 20.0), (3708.0, 4712.0, dz - 2.0))
    assert_in_frame(scene, cam, {
        "Deer_Buck": (DEER_PAIR[0][0], DEER_PAIR[0][1], sample_elevation(*DEER_PAIR[0]) + 1.0),
        "Deer_Hind": (DEER_PAIR[1][0], DEER_PAIR[1][1], sample_elevation(*DEER_PAIR[1]) + 0.9),
        "Taxi_B4": (3674.0, 4710.0, sample_elevation(3674.0, 4710.0) + 1.0),
        "Shard_R09": (3700.0, 4708.0, sample_elevation(3700.0, 4708.0) + 0.4),
    }, "b4_bowl_and_deer")
    scene.render.filepath = str(OUT_RENDERS / "b4_bowl_and_deer.png")
    bpy.ops.render.render(write_still=True)
    col_grid.hide_render = False


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)

    col_missing = get_col("00_Missing_Hero_Asset_Anchors")
    col_grid = get_col("00_Grid_250m")
    col_terrain = get_col("01_Terrain_4x2km")
    col_routes = get_col("02_Routes_NonCrossing")
    col_real = get_col("03_Real_Authored_Landmarks")
    col_veh = get_col("04_Vehicles_16")
    col_enc = get_col("05_Encounters_Boss_Infected")
    col_cast = get_col("06_Cast_And_Wildlife")
    col_props = get_col("07_PA_Shards_Equipment")
    col_veg = get_col("08_Nature_Pines_Birch_Rocks")

    build_terrain_and_horizon(col_terrain)
    build_routes_pads_and_grid(col_routes, col_grid)
    build_landmarks_and_missing_markers(col_real, col_missing)
    place_real_assets(col_veh, col_enc, col_cast, col_props, col_veg)
    setup_world_and_sun()

    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND))
    print(f"Saved {OUT_BLEND}")
    render_views(col_grid)
    print(f"Rendered 7 review images (incl. annotated overview) to {OUT_RENDERS}")


if __name__ == "__main__":
    main()
