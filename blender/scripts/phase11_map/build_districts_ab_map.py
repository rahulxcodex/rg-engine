"""Crown Mine and Pine Line. Pass -- --district-a to build Crown Mine alone."""

from __future__ import annotations

import json
import math
import random
import sys
from pathlib import Path

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector, Matrix

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))

LAYOUT_JSON = (
    ROOT
    / "games"
    / "zombie-survival"
    / "story-mode"
    / "data"
    / "districts_ab_layout.json"
)
EXPORTS = ROOT / "blender" / "exports"
CC0_TEX = ROOT / "blender" / "textures" / "cc0"
OUT_BLEND = (
    ROOT
    / "blender"
    / "masters"
    / "phase11_map"
    / "Districts_AB_CrownMine_PineLine.blend"
)
OUT_RENDERS = ROOT / "blender" / "renders" / "phase11_map" / "districts_ab"

from blender.scripts.phase11_map import landscape

A_ONLY = "--district-a" in sys.argv
X_MIN, X_MAX = 0, 2000 if A_ONLY else 4000
if A_ONLY:
    OUT_BLEND = OUT_BLEND.with_name("District_A_CrownMine.blend")
    OUT_RENDERS = OUT_RENDERS.parent / "district_a"
PHASE12 = EXPORTS / "phase12_ab_assets"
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
ANCHORS = {
    a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"], a["asset_status"])
    for a in LAYOUT["anchors"]
}
ROUTES_DATA = LAYOUT["routes"]
VEHICLES_DATA = LAYOUT["vehicles"]
ENCOUNTERS_DATA = LAYOUT["encounters"]
DEER_PAIR = LAYOUT["deer_pair"]


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def point_to_seg_dist(
    px: float, py: float, ax: float, ay: float, bx: float, by: float
) -> float:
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
            d = (
                point_to_seg_dist(
                    x,
                    y,
                    pts[i]["east_m"],
                    pts[i]["north_m"],
                    pts[i + 1]["east_m"],
                    pts[i + 1]["north_m"],
                )
                - hw
            )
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
        (
            (aid, math.hypot(x - ax, y - ay))
            for aid, (ax, ay, _, _, _) in ANCHORS.items()
        ),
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
    tex_rel: str | None = None,
    uv_scale: float = 1.0,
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


_image_cache = {}


def deduplicate_images():
    import hashlib

    for img in list(bpy.data.images):
        if img.get("cached") or not img.packed_file:
            continue
        key = (
            hashlib.sha256(img.packed_file.data).digest(),
            img.colorspace_settings.name,
        )
        if key in _image_cache:
            img.user_remap(_image_cache[key])
            bpy.data.images.remove(img)
        else:
            _image_cache[key] = img
            img["cached"] = True
            img.buffers_free()


def import_glb_mesh(
    glb_path: Path,
    proto_name: str,
    skip_prefixes=("COL_",),
    include_prefixes=None,
    preserve_origin=False,
):
    with glb_path.open("rb") as stream:
        if stream.read(4) != b"glTF":
            raise RuntimeError(f"Fetch Git LFS asset {glb_path}")
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    deduplicate_images()
    added = [o for o in bpy.data.objects if o not in before]
    bone_shapes = set()
    for o in added:
        if o.type == "ARMATURE" and o.pose:
            for pb in o.pose.bones:
                if pb.custom_shape is not None:
                    bone_shapes.add(pb.custom_shape)
    meshes = [
        o
        for o in added
        if o.type == "MESH"
        and o not in bone_shapes
        and not o.name.startswith("Icosphere")
        and not any(o.name.startswith(p) for p in skip_prefixes)
        and (
            include_prefixes is None
            or any(o.name.startswith(p) for p in include_prefixes)
        )
        and o.users_scene
    ]
    if not meshes:
        for o in added:
            bpy.data.objects.remove(o, do_unlink=True)
        raise ValueError(f"No renderable mesh in {glb_path}")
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
    if not preserve_origin:
        obj.data.transform(Matrix.Translation((-cx, -cy, -min_z)))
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

    pale_mat = make_mat(
        "MAT_Pale_Karst_Limestone",
        (0.58, 0.59, 0.55, 1.0),
        roughness=0.92,
        tex_rel="limestone/color.jpg",
        uv_scale=1.6,
    )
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


def build_overhead(col_routes):
    m_cable = make_mat(
        "MAT_AB_Chair_Cable", (0.14, 0.15, 0.17, 1.0), roughness=0.52, metallic=0.88
    )
    for r in ROUTES_DATA:
        rid, kind, width = r["id"], r["kind"], r["width_m"]
        pts2d = [(p["east_m"], p["north_m"]) for p in r["points"]]
        if kind == "overhead" and not A_ONLY:
            # Build steel wire-rope cable tubes strictly >= 13.0 m above terrain along entire span
            ax, ay = pts2d[0]
            bx, by = pts2d[-1]
            max_ground = max(
                sample_elevation(
                    ax + (bx - ax) * (k / 24.0), ay + (by - ay) * (k / 24.0)
                )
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
            assert (
                min_clearance >= 13.0
            ), f"Chairline clearance {min_clearance:.2f} m < 13.0 m!"
            print(
                f"Verified overhead {rid} minimum ground clearance = {min_clearance:.2f} m"
            )
            continue


def homes():
    for district in ("A" if A_ONLY else "AB"):
        for num, an, dist, ux, uy in HOMES_PATTERN:
            ax, ay, *_ = ANCHORS[district + an]
            yield district + num, ax + ux * dist, ay + uy * dist


def authored(pattern):
    (path,) = PHASE12.glob(pattern + ".glb")
    return path


def buildings(col):
    def put(pattern, x, y, origin=True):
        path = authored(pattern)
        mesh = import_glb_mesh(path, path.stem, preserve_origin=origin)
        place_mesh(path.stem, mesh, x, y, sample_elevation(x, y), col)

    for aid, (x, y, *_) in ANCHORS.items():
        if x < X_MAX:
            put(f"district_*/BLDG_{aid}_*", x, y)
    for key, x, y in homes():
        put(f"homes/HOME_{key}_*", x, y)
    for key, x, y in [
        ("B04", 920, 5302),
        ("R06", 1686, 5532),
        ("S17", 1220, 4610),
        ("S18", 932, 5292),
    ]:
        put(f"district_a/PROP_A_{key}_*", x, y, False)
    if not A_ONLY:
        # Local set dressing around the authored Pine Line sites.
        for key, x, y in [
            ("ForkedPine", 3174, 5578),
            ("Fallen", 3680, 4731),
            ("DeadSnag", 3702, 4709),
            ("S19", 2583, 4548),
            ("S20", 3157, 5564),
            ("ChairLine", 2250, 5291),
        ]:
            put(f"district_b/PROP_B_{key}_*", x, y, False)


def place_real_assets(col_veh, col_enc, col_cast, col_props):
    cache = {}

    def get_proto(rel_path: str, include_prefixes=None):
        key = (rel_path, include_prefixes)
        if key not in cache:
            cache[key] = import_glb_mesh(
                EXPORTS / rel_path,
                f"PROTO_{Path(rel_path).stem}",
                include_prefixes=include_prefixes,
            )
        return cache[key]

    # 16 vehicles from canonical Rust JSON
    for v in VEHICLES_DATA:
        if v["east_m"] >= X_MAX:
            continue
        rel = v["glb_rel_path"].replace("blender/exports/", "")
        if v["id"].endswith("_stripped"):
            rel = str(
                authored(
                    "vehicles_wildlife/" + v["id"][:6] + "_Stripped_*"
                ).relative_to(EXPORTS)
            )
        place_mesh(
            v["id"],
            get_proto(rel),
            v["east_m"],
            v["north_m"],
            sample_elevation(v["east_m"], v["north_m"]),
            col_veh,
            rot_z=v["rot_rad"],
        )

    # ALL encounter units from canonical Rust JSON (all 9 encounter groups!)
    rng_e = random.Random(77)
    for enc in ENCOUNTERS_DATA:
        ax, ay, _, _, _ = ANCHORS[enc["site"]]
        if ax >= X_MAX:
            continue
        idx = 0
        for code, count in enc["units"]:
            rel = INF_GLBS.get(code)
            if not rel:
                continue
            proto = get_proto(rel)
            for _ in range(count):
                ang = -1.1 + idx * 0.42 + rng_e.uniform(-0.08, 0.08)
                dist = (
                    24.0 + (idx % 3) * 6.5 if enc["site"] != "B4" else 38.0 + idx * 5.0
                )
                if enc["site"] == "B4":
                    ex, ey = ax + 24.0 + idx * 4.5, ay - 36.0 - idx * 4.0
                else:
                    ex, ey = ax + math.cos(ang) * dist, ay + math.sin(ang) * dist
                place_mesh(
                    f"INF_{enc['site']}_{enc['beat']}_{code}_{idx}",
                    proto,
                    ex,
                    ey,
                    sample_elevation(ex, ey),
                    col_enc,
                    rot_z=ang + 1.57,
                )
                idx += 1

    # Boss B04 at A3 lift staging
    place_mesh(
        "BOSS_B04_Rigger_A3",
        get_proto("p5_boss_b04_rigger.glb"),
        926.0,
        5268.0,
        sample_elevation(926.0, 5268.0),
        col_enc,
        rot_z=0.2,
    )

    # Named Cast NPCs
    for cname, rel, cx, cy, rot in CAST_NPCS:
        if cx >= X_MAX:
            continue
        place_mesh(
            cname, get_proto(rel), cx, cy, sample_elevation(cx, cy), col_cast, rot_z=rot
        )

    # Wildlife: PAIR of deer at B4 tree line (buck + pale-ear hind) + ambient crows at A3/B4
    if not A_ONLY:
        deer_proto = get_proto("phase08_nature/ANIM_ValleyDeer_B04.glb")
        place_mesh(
            "ANIM_ValleyDeer_B04_Buck",
            deer_proto,
            DEER_PAIR[0][0],
            DEER_PAIR[0][1],
            sample_elevation(DEER_PAIR[0][0], DEER_PAIR[0][1]),
            col_cast,
            rot_z=-0.8,
        )
        place_mesh(
            "ANIM_ValleyDeer_B04_Hind",
            get_proto(
                "phase12_ab_assets/vehicles_wildlife/ANIM_ValleyDeer_B04_Hind.glb"
            ),
            DEER_PAIR[1][0],
            DEER_PAIR[1][1],
            sample_elevation(DEER_PAIR[1][0], DEER_PAIR[1][1]),
            col_cast,
            rot_z=-1.1,
        )
    crow_proto = get_proto("phase08_nature/ANIM_CarrionCrow.glb")
    place_mesh(
        "AMBIENT_CarrionCrow_A3",
        crow_proto,
        932.0,
        5288.0,
        sample_elevation(932.0, 5288.0) + 0.15,
        col_cast,
        rot_z=1.1,
    )
    if not A_ONLY:
        place_mesh(
            "AMBIENT_CarrionCrow_B4",
            crow_proto,
            3716.0,
            4712.0,
            sample_elevation(3716.0, 4712.0) + 0.15,
            col_cast,
            rot_z=-0.7,
        )

    # PA Systems, R00 Shard LOD0 ONLY (no stacked decals/LODs!), and real Equipment GLBs
    place_mesh(
        "PA_A3_Facing_A4",
        get_proto(
            "phase12_ab_assets/shared_valley/P10_PA_Outdoor_Horn_Mast_Plinth.glb"
        ),
        932.0,
        5288.0,
        sample_elevation(932.0, 5288.0),
        col_props,
        rot_z=math.atan2(5540 - 5280, 1690 - 920),
    )
    if not A_ONLY:
        place_mesh(
            "PA_B2_Facing_B3",
            get_proto(
                "phase12_ab_assets/shared_valley/P10_PA_Outdoor_Horn_Mast_Plinth.glb"
            ),
            2610.0,
            4550.0,
            sample_elevation(2610.0, 4550.0),
            col_props,
            rot_z=math.atan2(5570 - 4540, 3160 - 2600),
        )
    shard_lod0 = get_proto(
        "phase03/R00_Shard_Master.glb", include_prefixes=("R00_Shard_LOD0",)
    )
    place_mesh(
        "SHARD_R06_A4",
        shard_lod0,
        1690.0,
        5528.0,
        sample_elevation(1690.0, 5528.0) + 0.25,
        col_props,
    )
    if not A_ONLY:
        place_mesh(
            "SHARD_R09_B4",
            shard_lod0,
            3700.0,
            4708.0,
            sample_elevation(3700.0, 4708.0) + 0.25,
            col_props,
        )
        place_mesh(
            "EQ_IC18_Hatchet_B1",
            get_proto("art16_hatchet.glb"),
            2258.0,
            5306.0,
            sample_elevation(2258.0, 5306.0) + 0.15,
            col_props,
            rot_z=0.3,
        )
        place_mesh(
            "EQ_B4_Flare",
            get_proto("phase03/P3_RoadFlare.glb"),
            3696.0,
            4724.0,
            sample_elevation(3696.0, 4724.0) + 0.2,
            col_props,
        )
        place_mesh(
            "EQ_B5_HeatingSachet",
            get_proto("phase03/P3_HeatingSachet.glb"),
            2604.0,
            4380.0,
            sample_elevation(2604.0, 4380.0) + 0.2,
            col_props,
        )


def setup_world_and_sun():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 96
    scene.cycles.use_adaptive_sampling = True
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
    for x, density, color in [
        (1000, 0.00024, (0.72, 0.79, 0.87, 1)),
        (3000, 0.00065, (0.48, 0.66, 0.64, 1)),
    ]:
        if x > X_MAX:
            continue
        bpy.ops.mesh.primitive_cube_add(location=(x, 5000, 300))
        fog = bpy.context.object
        fog.name = "Mine dust" if x == 1000 else "Pine mist"
        fog.scale = (1000, 1600, 350)
        fog.display_type = "WIRE"
        m = bpy.data.materials.new(fog.name)
        m.use_nodes = True
        nt = m.node_tree
        output = nt.nodes.get("Material Output")
        nt.nodes.remove(nt.nodes.get("Principled BSDF"))
        scatter = nt.nodes.new("ShaderNodeVolumeScatter")
        scatter.inputs["Density"].default_value = density
        scatter.inputs["Color"].default_value = color
        nt.links.new(scatter.outputs[0], output.inputs["Volume"])
        fog.data.materials.append(m)


def look_at(cam, pos, target):
    cam.location = Vector(pos)
    direction = Vector(target) - cam.location
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def assert_in_frame(scene, cam, points_by_name, render_name: str, margin: float = 0.05):
    bpy.context.view_layer.update()
    for label, pt in points_by_name.items():
        co = world_to_camera_view(scene, cam, Vector(pt))
        ok = (
            margin <= co.x <= (1.0 - margin)
            and margin <= co.y <= (1.0 - margin)
            and co.z > 0.0
        )
        print(
            f"FRUSTUM [{render_name}] {label}: nx={co.x:.3f} ny={co.y:.3f} depth={co.z:.1f} {'OK' if ok else 'OUT'}"
        )
        assert (
            ok
        ), f"{render_name}: hero subject '{label}' outside frame ({co.x:.3f}, {co.y:.3f})"


def annotate_overview(src_png: Path, dst_png: Path):
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        return
    im = Image.open(src_png).convert("RGBA")
    draw = ImageDraw.Draw(im)
    w, h = im.size

    def px(east, north):
        return int((east - X_MIN) / (X_MAX - X_MIN) * w), int(
            (Y_MAX - north) / (Y_MAX - Y_MIN) * h
        )

    for x in range(0, w, round(w / 16)):
        draw.line((x, 0, x, h), fill=(94, 127, 143, 255))
    for y in range(0, h, round(h / 8)):
        draw.line((0, y, w, y), fill=(94, 127, 143, 255))
    for aid, (ax, ay, az, name, _) in ANCHORS.items():
        u, v = px(ax, ay)
        color = (255, 195, 70, 255) if aid == "B2" else (240, 240, 240, 255)
        draw.ellipse(
            (u - 5, v - 5, u + 5, v + 5), fill=color, outline=(20, 20, 20, 255)
        )
        lbl = f"{aid} {name} ({int(az)}m)"
        if aid == "A1":
            draw.text(
                (u - 138, v - 22),
                lbl,
                fill=(255, 255, 255, 255),
                stroke_width=1,
                stroke_fill=(12, 16, 20, 220),
            )
        elif aid == "A5":
            draw.text(
                (u + 8, v + 8),
                lbl,
                fill=(255, 255, 255, 255),
                stroke_width=1,
                stroke_fill=(12, 16, 20, 220),
            )
        else:
            draw.text(
                (u + 8, v - 7),
                lbl,
                fill=(255, 255, 255, 255),
                stroke_width=1,
                stroke_fill=(12, 16, 20, 220),
            )

    # Feature callouts
    bx, by = px(BOWL_CENTER[0], BOWL_CENTER[1])
    draw.text(
        (bx - 42, by - 6),
        "SCORCHED BOWL",
        fill=(255, 210, 140, 255),
        stroke_width=1,
        stroke_fill=(12, 16, 20, 220),
    )
    lx, ly = px(1060, 4940)
    draw.text(
        (lx - 35, ly),
        "65 m LIFT",
        fill=(255, 170, 80, 255),
        stroke_width=1,
        stroke_fill=(12, 16, 20, 220),
    )
    cx, cy = px(2425, 4925)
    draw.text(
        (cx + 8, cy - 8),
        "CHAIR LINE >=13m",
        fill=(255, 230, 120, 255),
        stroke_width=1,
        stroke_fill=(12, 16, 20, 220),
    )

    # Cell index border labels
    for c in range(0, 16, 2):
        u, _ = px(c * 250 + 125, Y_MAX)
        draw.text(
            (u - 10, 6),
            f"X{c:02d}",
            fill=(170, 225, 245, 255),
            stroke_width=1,
            stroke_fill=(12, 16, 20, 220),
        )
    for r in range(16, 24):
        _, v = px(0, r * 250 + 125)
        draw.text(
            (6, v - 6),
            f"Y{r:02d}",
            fill=(170, 225, 245, 255),
            stroke_width=1,
            stroke_fill=(12, 16, 20, 220),
        )

    draw.rectangle((w - 300, h - 78, w - 12, h - 12), fill=(15, 20, 24, 210))
    draw.text(
        (w - 288, h - 70),
        "Second Bell — Districts A & B (4x2 km)",
        fill=(255, 255, 255, 255),
    )
    draw.text(
        (w - 288, h - 52),
        "Amber dot: real B2 Lookout exterior",
        fill=(255, 195, 70, 255),
    )
    draw.text(
        (w - 288, h - 34), "White dots: Phase 12 landmarks", fill=(225, 225, 225, 255)
    )
    im.save(dst_png)


def render_views():
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    bpy.ops.object.camera_add()
    cam = bpy.context.active_object
    cam.data.clip_start = 1.0
    cam.data.clip_end = 16000.0
    scene.camera = cam

    # 1. Tight orthographic top-down 4 x 2 km map sheet (ZERO grey margin!) with 250 m grid ON
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 4000.0
    look_at(cam, (2000.0, 5000.0, 1400.0), (2000.0, 5000.0, 190.0))
    scene.render.resolution_x = 3200
    scene.render.resolution_y = 1600
    ov_path = OUT_RENDERS / "ab_overview_top.png"
    scene.render.filepath = str(ov_path)
    bpy.ops.render.render(write_still=True)
    annotate_overview(ov_path, OUT_RENDERS / "ab_overview_annotated.png")

    cam.data.type = "PERSP"
    cam.data.lens = 28.0
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080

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
    assert_in_frame(
        scene,
        cam,
        {
            "B2_MastTop": (bx + 1.85, by + 1.85, bz + 16.9),
            "B2_Base": (bx, by, bz + 0.5),
            "Deni": (2608.0, 4546.0, bz + 1.0),
            "PA_B2": (2610.0, 4550.0, bz + 1.0),
            "Jeep_B2": (2620.0, 4544.0, bz + 1.0),
        },
        "b2_lookout_closeup",
    )
    scene.render.filepath = str(OUT_RENDERS / "b2_lookout_closeup.png")
    bpy.ops.render.render(write_still=True)

    # 5. A3 40 m ridge plateau staging (B04 Rigger + Tavi + PA + Salvage truck flush!)
    ax, ay, az = 920.0, 5280.0, sample_elevation(920.0, 5280.0)
    cam.data.lens = 28.0
    look_at(cam, (ax + 26.0, ay - 46.0, az + 14.0), (ax - 2.0, ay + 4.0, az + 2.2))
    assert_in_frame(
        scene,
        cam,
        {
            "B04_Rigger": (926.0, 5268.0, az + 1.2),
            "Tavi": (914.0, 5286.0, az + 1.0),
            "SalvageTruck": (896.0, 5298.0, az + 1.5),
            "PA_A3": (932.0, 5288.0, az + 1.0),
        },
        "a3_ridge_staging",
    )
    scene.render.filepath = str(OUT_RENDERS / "a3_ridge_staging.png")
    bpy.ops.render.render(write_still=True)

    # 6. B4 Deer pair + Taxi pullout pad + M35C approach + Scorched limestone bowl!
    dz = sample_elevation(3722.0, 4738.0)
    cam.data.lens = 22.0
    look_at(cam, (3718.0, 4778.0, dz + 20.0), (3708.0, 4712.0, dz - 2.0))
    assert_in_frame(
        scene,
        cam,
        {
            "Deer_Buck": (
                DEER_PAIR[0][0],
                DEER_PAIR[0][1],
                sample_elevation(*DEER_PAIR[0]) + 1.0,
            ),
            "Deer_Hind": (
                DEER_PAIR[1][0],
                DEER_PAIR[1][1],
                sample_elevation(*DEER_PAIR[1]) + 0.9,
            ),
            "Taxi_B4": (3674.0, 4710.0, sample_elevation(3674.0, 4710.0) + 1.0),
            "Shard_R09": (3700.0, 4708.0, sample_elevation(3700.0, 4708.0) + 0.4),
        },
        "b4_bowl_and_deer",
    )
    scene.render.filepath = str(OUT_RENDERS / "b4_bowl_and_deer.png")
    bpy.ops.render.render(write_still=True)


def main():
    _image_cache.clear()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)

    col_terrain = get_col("01_Terrain")
    col_routes = get_col("02_Routes_NonCrossing")
    col_real = get_col("03_Real_Authored_Landmarks")
    col_veh = get_col("04_Vehicles")
    col_enc = get_col("05_Encounters_Boss_Infected")
    col_cast = get_col("06_Cast_And_Wildlife")
    col_props = get_col("07_PA_Shards_Equipment")
    col_veg = get_col("08_Nature_Pines_Birch_Rocks")

    build_overhead(col_routes)
    buildings(col_real)
    place_real_assets(col_veh, col_enc, col_cast, col_props)
    world = sys.modules[__name__]
    print("Building terrain", flush=True)
    landscape.terrain(world, col_terrain, X_MAX)
    landscape.mountains(world, col_terrain, X_MAX)
    bpy.context.view_layer.update()
    # Resolve actual contact against the finished triangles, including drainage.
    tiles = {
        tuple(map(int, o.name.split("_")[1:3])): o
        for o in col_terrain.objects
        if o.name.startswith("Karst_")
    }
    for group in (col_veh, col_cast, col_enc, col_props, col_real):
        for obj in group.objects:
            x, y, z = obj.location
            tile = tiles[int(x // 100) * 100, int(y // 100) * 100]
            ok, point, _, _ = tile.ray_cast((x, y, 800), (0, 0, -1))
            if not ok:
                raise ValueError(obj.name)
            obj.location.z += point.z - sample_elevation(x, y)
    print("Scattering vegetation", flush=True)
    landscape.scatter(world, col_terrain, col_veg)
    setup_world_and_sun()

    scene = bpy.context.scene
    bpy.ops.object.camera_add()
    cam = bpy.context.object
    scene.camera = cam
    cam.data.clip_end = 12000
    cam.data.lens = 38
    z = ANCHORS["A1"][2]
    look_at(cam, (533, 4287, z + 4.3), (550, 4310, z + 4.1))
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(OUT_RENDERS / "a1_extractor.png")
    scene.render.resolution_percentage = 100
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(
        filepath=str(OUT_BLEND), compress=True, relative_remap=True
    )
    if "--build-only" in sys.argv:
        return
    if "--review-seconds" in sys.argv:
        scene.cycles.time_limit = float(
            sys.argv[sys.argv.index("--review-seconds") + 1]
        )
    bpy.ops.render.render(write_still=True)
    if not A_ONLY:
        render_views()


if __name__ == "__main__":
    main()
