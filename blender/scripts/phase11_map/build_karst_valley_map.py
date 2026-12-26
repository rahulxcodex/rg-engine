"""Karst Valley 8x6 km map builder — Pass 3 (Authored Blender Assets Edition).

Replaces procedural compound shells with the actual authored assets from the repo:
- games/zombie-survival/story-mode/pkg/catalog.glb (66 authored buildings from P7_66_Buildings_Catalog)
- blender/exports/phase07_buildings/ART09_I1_WestRoad_Clinic.glb (I1)
- blender/exports/phase07_buildings/ART11_I4_Deni_Cottage.glb (I4)
- blender/exports/phase07_buildings/BLDG_D4_Master_relay.glb (D4)
- blender/exports/phase08_nature/P8_Tree_ScotsPine_Hero.glb, P8_Tree_Birch.glb, P8_Karst_Rocks.glb
- blender/exports/phase08_nature/ANIM_*.glb (RescueDog, ValleyDeer, CarrionCrow, RiverEel, RiverTrout)
- blender/exports/p6_*.glb (all hero vehicles, rail coach, cart, signals, skiff, pontoons, tug)
- blender/exports/phase09_water_vfx/P9_Water_Systems.glb (dam spillway, pool drain basin)
- blender/exports/phase10_props_icons/P10_PA_System.glb (PA boxes at refuge thresholds)

Run:
  blender --background --python blender/scripts/phase11_map/build_karst_valley_map.py
"""
import csv
import math
import random
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[3]
PLAN_DIR = ROOT / "games/zombie-survival/story-mode/plan/master"
EXPORTS = ROOT / "blender/exports"
CATALOG_GLB = ROOT / "games/zombie-survival/story-mode/pkg/catalog.glb"
OUT_BLEND = ROOT / "blender/masters/phase11_map/Karst_Valley_8x6km.blend"

WORLD_W = 8000.0
WORLD_H = 6000.0

ELEV_ANCHORS = [
    (6850.0, 1500.0, 0.0, 900.0),    # L2 tide datum 0 m
    (7390.0, 560.0, -2.5, 650.0),    # L3 channel
    (7710.0, 1280.0, 2.5, 500.0),    # L4 lock
    (6220.0, 950.0, 2.0, 500.0),     # L1 boathouse
    (4890.0, 1190.0, 9.0, 950.0),    # K Rail End +9 m
    (2880.0, 1190.0, 15.0, 950.0),   # J Ration Row +15 m
    (1000.0, 1000.0, 18.0, 1000.0),  # I West Road +18 m
    (6900.0, 3000.0, 32.0, 1000.0),  # H East Works +32 m
    (3100.0, 3200.0, 58.0, 1050.0),  # F Civic Steps +45..72 m
    (4950.0, 3200.0, 53.0, 1050.0),  # G Crosswire +40..66 m
    (1410.0, 3140.0, 120.0, 850.0),  # E Chalk Step rim +120 m
    (1670.0, 2420.0, 52.0, 360.0),   # E3 White pit floor +52 m
    (550.0, 4310.0, 160.0, 650.0),   # A1 Extractor +160 m
    (920.0, 5280.0, 225.0, 750.0),   # A3 Ridge shelter +225 m
    (2900.0, 5050.0, 210.0, 1100.0), # B Pine Line saddle +210 m
    (5000.0, 5100.0, 148.0, 1050.0), # C Lake Vela +148 m
    (6850.0, 5100.0, 166.0, 1000.0), # D Spill Crown crest +166 m
]

OUTPOSTS = [
    ("A5", "A1", 180.0, 0.0, "Fan hut"),
    ("B5", "B2", 0.0, -160.0, "Needle hut"),
    ("C5", "C1", -130.0, 0.0, "Lost luggage"),
    ("D5", "D3", -190.0, 0.0, "Gauge shed"),
    ("E5", "E3", 0.0, 150.0, "Lime weighbridge"),
    ("F5", "F2", 0.0, -170.0, "Copy booth"),
    ("G5", "G1", -140.0, 0.0, "Splice kiosk"),
    ("H5", "H1", 0.0, 120.0, "Tire bay"),
    ("I5", "I3", 180.0, 0.0, "Garden pump"),
    ("J5", "J3", 165.0, 0.0, "Milk stop"),
    ("K5", "K2", 0.0, -140.0, "Signal hut"),
    ("L5", "L2", -175.0, 0.0, "Bait shop"),
]

REFUGES = ["A3", "B2", "C2", "D1", "E1", "F1", "G2", "H1", "I1", "J1", "K2", "L2"]

CROSS_EDGES = [
    ("I4", "J1"), ("J2", "K1"), ("K2", "L1"),
    ("L4", "H1"), ("H3", "G1"), ("G2", "F1"),
    ("F4", "E2"), ("E4", "A1"), ("A4", "B1"),
    ("B4", "C1"), ("C4", "D1"), ("D3", "H4"),
    ("G3", "F3"), ("F3", "J4"), ("J4", "K3"),
    ("I2", "E1"), ("E1", "A3"), ("G2", "K2"),
]

# Fleet dispatch GLBs from blender/exports/p6_*.glb
VEHICLE_GLBS = [
    ("VEH_I1_Hatchback", "p6_art10_west_road_hatchback.glb", "I1", (-18, -14), 0.2),
    ("VEH_H1_UtilityVan", "p6_art20_utility_van.glb", "H1", (24, -10), 0.0),
    ("VEH_I4_UtilityVan_Dup", "p6_art20_utility_van.glb", "I4", (22, -8), 1.5),
    ("VEH_E1_Pickup", "p6_art20_service_pickup.glb", "E1", (20, 16), 0.6),
    ("VEH_E2_Pickup_Dup", "p6_art20_service_pickup.glb", "E2", (-18, 12), -0.8),
    ("VEH_J3_DeliveryVan", "p6_art20_delivery_van.glb", "J3", (-22, -12), 0.0),
    ("VEH_F1_Taxi", "p6_art20_taxi.glb", "F1", (16, -20), 0.4),
    ("VEH_C2_Ambulance", "p6_art20_ambulance.glb", "C2", (22, -16), 1.2),
    ("VEH_H3_Flatbed", "p6_art20_flatbed_truck.glb", "H3", (-26, 18), 0.0),
    ("VEH_H1_SalvageTruck", "p6_art20_salvage_truck.glb", "H1", (-28, 14), 0.5),
    ("VEH_B2_Jeep", "p6_art20_maintenance_jeep.glb", "B2", (18, 14), -0.4),
    ("VEH_K1_Wreck", "p6_art20_stripped_wreck.glb", "K1", (-18, 16), 0.9),
    ("VEH_K2_RailCoach", "p6_art21_rail_coach.glb", "K2", (0, -28), 0.0),
    ("VEH_J1_RailCart", "p6_art21_rail_service_cart.glb", "J1", (18, -12), 0.0),
    ("VEH_K4_CrossingSignals", "p6_art21_rail_crossing_signals.glb", "K4", (-20, -14), 0.0),
    ("VEH_L1_Skiff", "p6_art21_rowable_skiff.glb", "L1", (28, -14), 0.3),
    ("VEH_L2_Pontoon_1", "p6_art21_pontoon_mooring.glb", "L2", (24, -18), 0.0),
    ("VEH_L2_Pontoon_2", "p6_art21_pontoon_mooring.glb", "L2", (-24, -18), 1.57),
    ("VEH_L2_Pontoon_3", "p6_art21_pontoon_mooring.glb", "L2", (24, 18), 3.14),
    ("VEH_L2_Pontoon_4", "p6_art21_pontoon_mooring.glb", "L2", (-24, 18), -1.57),
    ("VEH_L3_GroundedTug", "p6_art21_grounded_tug.glb", "L3", (0, 0), 0.4),
]

WILDLIFE_GLBS = [
    ("ANIM_RescueDog_E1", "phase08_nature/ANIM_RescueDog_E1.glb", "E1", (10, -12)),
    ("ANIM_ValleyDeer_B04", "phase08_nature/ANIM_ValleyDeer_B04.glb", "B4", (22, 18)),
    ("ANIM_Crow_K2", "phase08_nature/ANIM_CarrionCrow.glb", "K2", (8, -22)),
    ("ANIM_Crow_H1", "phase08_nature/ANIM_CarrionCrow.glb", "H1", (-12, 16)),
    ("ANIM_Crow_F4", "phase08_nature/ANIM_CarrionCrow.glb", "F4", (14, -8)),
    ("ANIM_RiverEel_L4", "phase08_nature/ANIM_RiverEel_L4.glb", "L4", (12, -14)),
    ("ANIM_RiverTrout_C1", "phase08_nature/ANIM_RiverTrout.glb", "C1", (18, 12)),
]


def lake_vela_dist(x: float, y: float) -> float:
    dx = (x - 4980.0) / 560.0
    dy = (y - 5050.0) / 420.0
    ang = math.atan2(dy, dx)
    wobble = 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
    return math.hypot(dx, dy) + wobble


def sample_elevation(x: float, y: float) -> float:
    num = 0.0
    den = 0.0
    for ax, ay, az, rad in ELEV_ANCHORS:
        d2 = (x - ax) ** 2 + (y - ay) ** 2
        w = 1.0 / (1.0 + d2 / (rad * rad)) ** 1.8
        num += w * az
        den += w
    base = num / den if den > 0 else 20.0
    und = (
        math.sin(x * 0.0024) * math.cos(y * 0.0022) * 14.0
        + math.sin(x * 0.0062 + y * 0.0048) * 5.0
        + math.cos(x * 0.011 - y * 0.009) * 2.1
    )
    ld = lake_vela_dist(x, y)
    if ld < 1.15:
        t = max(0.0, 1.0 - ld / 1.15)
        return base * (1.0 - t * 0.15) - 18.0 * (t ** 1.6)
    if x > 5900 and y < 1900:
        und *= 0.25
    return base + und


def get_or_make_collection(name: str):
    if name in bpy.data.collections:
        return bpy.data.collections[name]
    col = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(col)
    return col


def make_mat(name: str, rgba, roughness: float = 0.75, metallic: float = 0.0):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
    return mat


def load_locations():
    locs = {}
    with (PLAN_DIR / "Locations.csv").open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            lid = row["ID"].strip()
            locs[lid] = {
                "id": lid,
                "name": row["Landmark"].strip(),
                "x": float(row["East km"]) * 1000.0,
                "y": float(row["North km"]) * 1000.0,
            }
    return locs


def downscale_images(max_dim=512):
    """Keep headless CPU renders and .blend size lean without losing color/albedo fidelity."""
    for img in bpy.data.images:
        if img.size[0] > max_dim or img.size[1] > max_dim:
            ratio = max_dim / max(img.size[0], img.size[1])
            nw = max(1, round(img.size[0] * ratio))
            nh = max(1, round(img.size[1] * ratio))
            try:
                img.scale(nw, nh)
                img.pack()
            except Exception:
                pass


def import_glb_joined_mesh(glb_path: Path, proto_name: str, skip_prefixes=("COL_",)):
    """Import a GLB once, join its visible meshes into a single reusable Mesh datablock."""
    if not glb_path.exists():
        print(f"WARN missing GLB: {glb_path}")
        return None
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    added = [o for o in bpy.data.objects if o not in before]
    meshes = [
        o for o in added
        if o.type == "MESH" and not any(o.name.startswith(p) for p in skip_prefixes)
    ]
    if not meshes:
        for o in added:
            bpy.data.objects.remove(o, do_unlink=True)
        return None

    # Apply transforms & bake into world origin relative to bottom center
    bpy.ops.object.select_all(action="DESELECT")
    for o in meshes:
        o.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM")
    if len(meshes) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = proto_name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    # Shift origin to bottom center (min Z, avg XY) so placement grounds cleanly on terrain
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

    # Remove imported helper objects & prototype object (we keep the Mesh datablock!)
    mesh.use_fake_user = True
    for o in list(bpy.data.objects):
        if o not in before:
            bpy.data.objects.remove(o, do_unlink=True)
    return mesh


def place_mesh(name, mesh, x, y, z, col, rot_z=0.0, scale=1.0):
    if mesh is None:
        return None
    obj = bpy.data.objects.new(name, mesh)
    obj.location = (x, y, z)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    obj.scale = (scale, scale, scale)
    col.objects.link(obj)
    return obj


def import_catalog_buildings(col, locs):
    """Import P7 66-building catalog GLB if present, returning (placed_ids, home_meshes)."""
    placed = set()
    home_meshes = {}
    if not CATALOG_GLB.exists():
        print(f"INFO: {CATALOG_GLB} not found — using individual phase07 GLBs + fallback kit.")
        return placed, home_meshes
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(CATALOG_GLB))
    added = [o for o in bpy.data.objects if o not in before]
    for o in added:
        if o.type != "MESH":
            continue
        # Match BLDG_<ID>_...
        parts = o.name.split("_")
        if len(parts) >= 2 and parts[0] == "BLDG" and parts[1] in locs:
            lid = parts[1]
            info = locs[lid]
            x, y = info["x"], info["y"]
            if lid == "C3" and lake_vela_dist(x, y) < 1.05:
                x, y = 5520.0, 5220.0
            z = sample_elevation(x, y)
            o.location = (x, y, z)
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
            placed.add(lid)
        elif o.name.startswith("HOME_"):
            # Keep home mesh as reusable prototype keyed by exact catalog name
            o.data.use_fake_user = True
            home_meshes[o.name] = o.data
            bpy.data.objects.remove(o, do_unlink=True)
        else:
            bpy.data.objects.remove(o, do_unlink=True)
    print(f"Placed {len(placed)} authored landmarks and cached {len(home_meshes)} home variants from catalog.glb")
    return placed, home_meshes


def build_terrain(col):
    nx, ny = 200, 150
    verts, faces = [], []
    for j in range(ny + 1):
        y = WORLD_H * j / ny
        for i in range(nx + 1):
            x = WORLD_W * i / nx
            verts.append((x, y, sample_elevation(x, y)))
    stride = nx + 1
    for j in range(ny):
        for i in range(nx):
            a = j * stride + i
            faces.append((a, a + 1, a + stride + 1, a + stride))

    mesh = bpy.data.meshes.new("KarstValley_TerrainMesh")
    mesh.from_pydata(verts, [], faces)
    mesh.update()

    vcol = mesh.color_attributes.new(name="Biome", type="FLOAT_COLOR", domain="CORNER")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            vi = mesh.loops[li].vertex_index
            vx, vy, vz = verts[vi]
            n = 0.5 + 0.5 * math.sin(vx * 0.004 + vy * 0.003)
            r, g, b = 0.24 + 0.08 * n, 0.32 + 0.09 * n, 0.19 + 0.05 * n
            de = math.hypot((vx - 1250.0) / 1000.0, (vy - 2900.0) / 1000.0)
            if de < 1.3:
                w = (1.0 - de / 1.3) ** 2
                r = r * (1 - w) + 0.62 * w
                g = g * (1 - w) + 0.60 * w
                b = b * (1 - w) + 0.52 * w
            if vz > 140.0:
                w = min(1.0, (vz - 140.0) / 90.0)
                r = r * (1 - w) + (0.28 + 0.10 * n) * w
                g = g * (1 - w) + (0.33 + 0.06 * n) * w
                b = b * (1 - w) + (0.26 + 0.06 * n) * w
            vcol.data[li].color = (r, g, b, 1.0)

    obj = bpy.data.objects.new("KarstValley_Terrain", mesh)
    col.objects.link(obj)
    for p in mesh.polygons:
        p.use_smooth = True

    mat = make_mat("MAT_Karst_Terrain", (0.30, 0.36, 0.24, 1.0), roughness=0.92)
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    bsdf = nodes.get("Principled BSDF")
    attr = nodes.new("ShaderNodeVertexColor")
    attr.layer_name = "Biome"
    links.new(attr.outputs["Color"], bsdf.inputs["Base Color"])
    obj.data.materials.append(mat)


def build_organic_lake(name, cx, cy, z, rx, ry, col, mat):
    segs = 48
    verts = [(cx, cy, z)]
    for i in range(segs):
        ang = 2.0 * math.pi * i / segs
        wob = 1.0 + 0.14 * math.sin(ang * 3.0 + 0.7) + 0.08 * math.cos(ang * 5.0)
        verts.append((cx + math.cos(ang) * rx * wob, cy + math.sin(ang) * ry * wob, z))
    faces = [(0, i + 1, (i + 1) % segs + 1) for i in range(segs)]
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)


def build_water(col, locs):
    wmat = make_mat("MAT_Valley_Water", (0.08, 0.26, 0.34, 1.0), roughness=0.08, metallic=0.15)
    build_organic_lake("WATER_C_LakeVela", 4980.0, 5050.0, 146.0, 540.0, 410.0, col, wmat)
    build_organic_lake("WATER_L_ReedPort", 7150.0, 880.0, 0.0, 950.0, 820.0, col, wmat)
    build_organic_lake("WATER_E4_Sump", 510.0, 3680.0, 53.0, 85.0, 70.0, col, wmat)

    # Import P9 Water Systems (dam spillway structure & pool drain basin)
    p9_path = EXPORTS / "phase09_water_vfx/P9_Water_Systems.glb"
    p9_mesh = import_glb_joined_mesh(p9_path, "P9_Water_Systems")
    if p9_mesh:
        dx, dy = locs["D3"]["x"], locs["D3"]["y"]
        place_mesh("P9_Dam_Spillway_D3", p9_mesh, dx, dy, sample_elevation(dx, dy), col, scale=1.5)


def make_road_ribbon(name, p1, p2, width, z_offset, mat, col, segs=20):
    dx, dy = p2[0] - p1[0], p2[1] - p1[1]
    length = math.hypot(dx, dy)
    if length < 1.0:
        return
    nx, ny = -dy / length * (width * 0.5), dx / length * (width * 0.5)
    verts, faces = [], []
    for k in range(segs + 1):
        t = k / segs
        x, y = p1[0] + dx * t, p1[1] + dy * t
        z = sample_elevation(x, y) + z_offset
        verts.append((x + nx, y + ny, z))
        verts.append((x - nx, y - ny, z))
    for k in range(segs):
        a = k * 2
        faces.append((a, a + 1, a + 3, a + 2))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)


def build_roads_and_rail(locs, col):
    asphalt = make_mat("MAT_Road_Asphalt", (0.14, 0.14, 0.15, 1.0), roughness=0.78)
    rail_mat = make_mat("MAT_Rail_Bed", (0.34, 0.24, 0.16, 1.0), roughness=0.88)
    for d in "ABCDEFGHIJKL":
        ids = [f"{d}1", f"{d}2", f"{d}3", f"{d}4"]
        if all(i in locs for i in ids):
            for idx in range(4):
                a, b = locs[ids[idx]], locs[ids[(idx + 1) % 4]]
                make_road_ribbon(f"ROAD_{a['id']}_{b['id']}", (a["x"], a["y"]), (b["x"], b["y"]), 9.0, 0.45, asphalt, col)
    for ida, idb in CROSS_EDGES:
        if ida in locs and idb in locs:
            a, b = locs[ida], locs[idb]
            make_road_ribbon(f"LINK_{ida}_{idb}", (a["x"], a["y"]), (b["x"], b["y"]), 10.0, 0.5, asphalt, col, segs=24)
    rail_nodes = ["I2", "J1", "K2", "L2", "H1"]
    for idx in range(len(rail_nodes) - 1):
        a, b = locs[rail_nodes[idx]], locs[rail_nodes[idx + 1]]
        make_road_ribbon(f"RAIL_{a['id']}_{b['id']}", (a["x"], a["y"]), (b["x"], b["y"]), 5.0, 0.65, rail_mat, col, segs=22)


def add_box(name, x, y, z, w, d, h, mat, col, rot_z=0.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(x, y, z + h * 0.5))
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = (w, d, h)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    bpy.context.scene.collection.objects.unlink(obj)
    return obj


def build_landmarks(locs, col):
    # 1. Hero authored GLBs
    clinic_mesh = import_glb_joined_mesh(EXPORTS / "phase07_buildings/ART09_I1_WestRoad_Clinic.glb", "ART09_Clinic")
    cottage_mesh = import_glb_joined_mesh(EXPORTS / "phase07_buildings/ART11_I4_Deni_Cottage.glb", "ART11_Cottage")
    relay_mesh = import_glb_joined_mesh(EXPORTS / "phase07_buildings/BLDG_D4_Master_relay.glb", "BLDG_D4_Relay")

    placed = set()
    if clinic_mesh:
        x, y = locs["I1"]["x"], locs["I1"]["y"]
        place_mesh("BLDG_I1_WestRoad_Clinic_Authored", clinic_mesh, x, y, sample_elevation(x, y), col)
        placed.add("I1")
    if cottage_mesh:
        x, y = locs["I4"]["x"], locs["I4"]["y"]
        place_mesh("BLDG_I4_Deni_Cottage_Authored", cottage_mesh, x, y, sample_elevation(x, y), col)
        placed.add("I4")
    if relay_mesh:
        x, y = locs["D4"]["x"], locs["D4"]["y"]
        place_mesh("BLDG_D4_Master_Relay_Authored", relay_mesh, x, y, sample_elevation(x, y), col)
        placed.add("D4")

    # 2. All other authored landmarks + 18 home variants from catalog.glb (if built)
    cat_placed, home_meshes = import_catalog_buildings(col, locs)
    placed |= cat_placed

    # 3. Ensure every remaining landmark has a compound footprint with ground apron
    dcolors = {
        "A": (0.60, 0.60, 0.58, 1.0), "B": (0.48, 0.34, 0.22, 1.0),
        "C": (0.30, 0.56, 0.58, 1.0), "D": (0.78, 0.78, 0.76, 1.0),
        "E": (0.72, 0.70, 0.54, 1.0), "F": (0.56, 0.40, 0.48, 1.0),
        "G": (0.68, 0.52, 0.42, 1.0), "H": (0.56, 0.28, 0.22, 1.0),
        "I": (0.76, 0.72, 0.62, 1.0), "J": (0.70, 0.44, 0.22, 1.0),
        "K": (0.46, 0.48, 0.50, 1.0), "L": (0.62, 0.58, 0.34, 1.0),
    }
    roof_mat = make_mat("MAT_Roof_Slate", (0.17, 0.19, 0.22, 1.0), roughness=0.72)
    courtyard_mat = make_mat("MAT_Courtyard", (0.36, 0.35, 0.32, 1.0), roughness=0.90)
    for lid, info in locs.items():
        if lid in placed:
            continue
        x, y = info["x"], info["y"]
        if lid == "C3" and lake_vela_dist(x, y) < 1.05:
            x, y = 5520.0, 5220.0
        z = sample_elevation(x, y)
        wmat = make_mat(f"MAT_District_{lid[0]}", dcolors.get(lid[0], (0.5, 0.5, 0.5, 1.0)), roughness=0.75)
        add_box(f"PLAZA_{lid}", x, y, z - 0.5, 58.0, 48.0, 1.0, courtyard_mat, col)
        add_box(f"BLDG_{lid}_Main", x, y, z, 28.0, 20.0, 12.0, wmat, col)
        add_box(f"BLDG_{lid}_MainRoof", x, y, z + 12.0, 29.4, 21.4, 1.6, roof_mat, col)
        add_box(f"BLDG_{lid}_Wing", x + 18.0, y - 6.0, z, 14.0, 12.0, 8.5, wmat, col)
        add_box(f"BLDG_{lid}_WingRoof", x + 18.0, y - 6.0, z + 8.5, 15.0, 13.0, 1.2, roof_mat, col)

    return cottage_mesh, home_meshes


def build_outposts_and_pa(locs, col_out, col_pa):
    wmat = make_mat("MAT_Outpost_Wall", (0.68, 0.42, 0.20, 1.0), roughness=0.68)
    rmat = make_mat("MAT_Outpost_Roof", (0.20, 0.22, 0.24, 1.0), roughness=0.70)
    for oid, anchor, dx, dy, label in OUTPOSTS:
        if anchor not in locs:
            continue
        x, y = locs[anchor]["x"] + dx, locs[anchor]["y"] + dy
        z = sample_elevation(x, y)
        add_box(f"OUTPOST_{oid}", x, y, z, 9.0, 5.0, 3.8, wmat, col_out)
        add_box(f"OUTPOST_{oid}_Roof", x, y, z + 3.8, 10.0, 6.0, 0.8, rmat, col_out)

    # Authored PA system at every district refuge threshold
    pa_mesh = import_glb_joined_mesh(EXPORTS / "phase10_props_icons/P10_PA_System.glb", "P10_PA_System")
    if pa_mesh:
        for rid in REFUGES:
            x, y = locs[rid]["x"] + 16.0, locs[rid]["y"] + 14.0
            place_mesh(f"PA_{rid}", pa_mesh, x, y, sample_elevation(x, y), col_pa)


DISTRICT_HOUSEHOLD = {
    "A": "Quarry_Terrace", "E": "Quarry_Terrace",
    "B": "Keeper_Cabin",   "D": "Keeper_Cabin",
    "C": "Flood_House",    "L": "Flood_House",
    "F": "WalkUp_Flat",    "G": "WalkUp_Flat",
    "H": "Rail_Lodging",   "K": "Rail_Lodging",
    "I": "TwoUp_Cottage",  "J": "TwoUp_Cottage",
}


def build_homes(locs, cottage_mesh, home_meshes, col):
    pattern = [
        ("01", "1", "Authored", 90.0, -0.707, -0.707),
        ("02", "2", "Adapted", 140.0, 1.0, 0.0),
        ("03", "3", "Adapted", 110.0, 0.0, -1.0),
        ("04", "4", "Adapted", 180.0, -1.0, 0.0),
        ("05", "1", "Damaged", 130.0, 0.0, 1.0),
        ("06", "2", "Damaged", 160.0, 0.707, -0.707),
    ]
    cond_mats = {
        "Authored": make_mat("MAT_Home_Authored", (0.76, 0.72, 0.60, 1.0), roughness=0.75),
        "Adapted": make_mat("MAT_Home_Adapted", (0.58, 0.56, 0.50, 1.0), roughness=0.80),
        "Damaged": make_mat("MAT_Home_Damaged", (0.40, 0.36, 0.33, 1.0), roughness=0.88),
    }
    rmat = make_mat("MAT_Home_Roof", (0.22, 0.20, 0.19, 1.0), roughness=0.82)
    for d in "ABCDEFGHIJKL":
        arch = DISTRICT_HOUSEHOLD[d]
        for num, an, cond, dist, ux, uy in pattern:
            anchor = f"{d}{an}"
            if anchor not in locs:
                continue
            x = locs[anchor]["x"] + ux * dist
            y = locs[anchor]["y"] + uy * dist
            if lake_vela_dist(x, y) < 1.04:
                continue
            z = sample_elevation(x, y)
            key = f"HOME_{arch}_{cond}"
            mesh = home_meshes.get(key) or cottage_mesh
            if mesh:
                place_mesh(f"HOME_{d}{num}_{arch}_{cond}", mesh, x, y, z, col, rot_z=0.12)
            else:
                add_box(f"HOME_{d}{num}_{cond}", x, y, z, 11.0, 13.0, 6.4, cond_mats[cond], col, rot_z=0.12)
                add_box(f"HOME_{d}{num}_Roof", x, y, z + 6.4, 12.2, 14.2, 1.2, rmat, col, rot_z=0.12)


def build_vehicles_and_wildlife(locs, col_v, col_w):
    mesh_cache = {}
    for vname, rel, anchor, (dx, dy), rot in VEHICLE_GLBS:
        if anchor not in locs:
            continue
        if rel not in mesh_cache:
            mesh_cache[rel] = import_glb_joined_mesh(EXPORTS / rel, f"PROTO_{rel[:-4]}")
        x, y = locs[anchor]["x"] + dx, locs[anchor]["y"] + dy
        place_mesh(vname, mesh_cache[rel], x, y, sample_elevation(x, y), col_v, rot_z=rot)

    for wname, rel, anchor, (dx, dy) in WILDLIFE_GLBS:
        if anchor not in locs:
            continue
        if rel not in mesh_cache:
            mesh_cache[rel] = import_glb_joined_mesh(EXPORTS / rel, f"PROTO_{Path(rel).stem}")
        x, y = locs[anchor]["x"] + dx, locs[anchor]["y"] + dy
        place_mesh(wname, mesh_cache[rel], x, y, sample_elevation(x, y), col_w)


def build_vegetation(col):
    rng = random.Random(108)
    pine_mesh = import_glb_joined_mesh(EXPORTS / "phase08_nature/P8_Tree_ScotsPine_Hero.glb", "P8_Pine_Hero")
    birch_mesh = import_glb_joined_mesh(EXPORTS / "phase08_nature/P8_Tree_Birch.glb", "P8_Birch")
    rock_mesh = import_glb_joined_mesh(EXPORTS / "phase08_nature/P8_Karst_Rocks.glb", "P8_Karst_Rock")

    for i in range(1100):
        if i < 450:
            x, y = rng.uniform(1600.0, 4200.0), rng.uniform(3800.0, 5850.0)
        else:
            x, y = rng.uniform(120.0, WORLD_W - 120.0), rng.uniform(120.0, WORLD_H - 120.0)
        if lake_vela_dist(x, y) < 1.06 or (x > 6250 and y < 1650):
            continue
        z = sample_elevation(x, y)
        s = rng.uniform(0.9, 1.8)
        place_mesh(f"TREE_Pine_{i:04d}", pine_mesh, x, y, z, col, rot_z=rng.uniform(0, 6.28), scale=s)

    if birch_mesh:
        for i in range(180):
            # Birch isolated at I and C per atlas
            if i < 90:
                x, y = rng.uniform(250.0, 1950.0), rng.uniform(250.0, 1950.0)
            else:
                x, y = rng.uniform(4100.0, 5900.0), rng.uniform(4200.0, 5850.0)
            if lake_vela_dist(x, y) < 1.06:
                continue
            place_mesh(f"TREE_Birch_{i:03d}", birch_mesh, x, y, sample_elevation(x, y), col, rot_z=rng.uniform(0, 6.28), scale=rng.uniform(0.9, 1.6))

    if rock_mesh:
        for i in range(220):
            if i < 140:
                x, y = rng.uniform(150.0, 2100.0), rng.uniform(2100.0, 5850.0)
            else:
                x, y = rng.uniform(2000.0, 7800.0), rng.uniform(200.0, 5800.0)
            if lake_vela_dist(x, y) < 1.06:
                continue
            place_mesh(f"ROCK_Karst_{i:03d}", rock_mesh, x, y, sample_elevation(x, y), col, rot_z=rng.uniform(0, 6.28), scale=rng.uniform(0.7, 1.8))


def setup_lighting():
    scene = bpy.context.scene
    world = bpy.data.worlds.new("KarstWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.52, 0.62, 0.72, 1.0)
        bg.inputs["Strength"].default_value = 0.75
    bpy.ops.object.light_add(type="SUN", location=(4000.0, 3000.0, 1200.0))
    sun = bpy.context.active_object
    sun.name = "SUN_LowAngleRelief"
    sun.data.energy = 3.8
    sun.rotation_euler = (math.radians(62.0), math.radians(15.0), math.radians(38.0))


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
    locs = load_locations()

    c_terrain = get_or_make_collection("01_Terrain_Water")
    c_roads = get_or_make_collection("02_Roads_Rail")
    c_bldgs = get_or_make_collection("03_Landmarks_48")
    c_outposts = get_or_make_collection("04_Outposts_12")
    c_homes = get_or_make_collection("05_Homes_72")
    c_vehicles = get_or_make_collection("06_Vehicles")
    c_wildlife = get_or_make_collection("07_Wildlife")
    c_pa = get_or_make_collection("08_PA_System")
    c_veg = get_or_make_collection("09_Vegetation_Rocks")

    build_terrain(c_terrain)
    build_water(c_terrain, locs)
    build_roads_and_rail(locs, c_roads)
    cottage_mesh, home_meshes = build_landmarks(locs, c_bldgs)
    build_outposts_and_pa(locs, c_outposts, c_pa)
    build_homes(locs, cottage_mesh, home_meshes, c_homes)
    build_vehicles_and_wildlife(locs, c_vehicles, c_wildlife)
    build_vegetation(c_veg)
    downscale_images(512)
    setup_lighting()

    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND))
    print(f"Pass 3 saved {OUT_BLEND}")


if __name__ == "__main__":
    main()
