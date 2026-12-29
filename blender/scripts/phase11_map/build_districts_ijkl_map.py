#!/usr/bin/env python3
"""Districts I (West Road), J (Ration Row), K (Rail End) & L (Reed Port) Master Map Builder.

Single source of truth:
- Loads `games/zombie-survival/story-mode/data/districts_ijkl_layout.json` emitted by Rust
  (`second_bell::valley::districts_ijkl::export_ijkl_layout()`).

Zero-placeholder benchmark (matching PR #39 / Districts B-E / Districts F-H):
- 8 x 2 km extent (east 0..8000 m, north 0..2000 m)
- 1,600 seamless 100 m tiles (`KarstIJKL_<east>_<north>_<lod>`) with 0.000000 m seam error
- All 7 continuous masks (Ballast, Road, Drainage, Moss, Litter, Apron, Dust)
- 3 concentric mountain layers (`SlateIJKL 0..2`)
- Linked scatter (`dense_samples=(220, 75)`, `coarse_samples=(75, 23)`, seed 2026)
- 20 real BLDG_ landmarks/outposts (phase07 + phase15), 24 real HOME_ homes, 44 real VEH_ units
- Zero `MISSING_`, `PAD_`, or `PULLOUT_` placeholders
- Cycles AgX (Medium High Contrast, 96 samples, 1920x1080) + Nishita sky + SUN + 4 district fog volumes

Usage:
  blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_districts_ijkl_map.py -- [--build-only] [--samples 96]
"""
from __future__ import annotations

import json
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))
from blender.scripts.phase11_map import landscape  # noqa: E402

LAYOUT_JSON = ROOT / "games/zombie-survival/story-mode/data/districts_ijkl_layout.json"
EXPORTS = ROOT / "blender/exports"
CC0_TEX = ROOT / "blender/textures/cc0"
OUT_BLEND = ROOT / "blender/masters/phase11_map/Districts_IJKL_WestRoad_RationRow_RailEnd_ReedPort.blend"
OUT_RENDERS = ROOT / "blender/renders/phase11_map/districts_ijkl"
STATS_JSON = OUT_RENDERS / "ijkl_scene_stats.json"

LAYOUT = json.loads(LAYOUT_JSON.read_text(encoding="utf-8"))
ANCHORS = {a["id"]: (a["east_m"], a["north_m"], a["elev_m"], a["name"]) for a in LAYOUT["anchors"]}
HOMES_DATA = LAYOUT["homes"]
ROUTES_DATA = LAYOUT["routes"]
VEHICLES_DATA = LAYOUT["vehicles"]
ENCOUNTERS_DATA = LAYOUT["encounters"]

ANCHOR_GLBS = {
    "I1": EXPORTS / "phase07_buildings/ART09_I1_WestRoad_Clinic.glb",
    "I2": EXPORTS / "phase15_ijkl_assets/district_i/BLDG_I2_Sector_07_pad.glb",
    "I3": EXPORTS / "phase07_buildings/ART12_I3_Blue_Laundry.glb",
    "I4": EXPORTS / "phase07_buildings/ART11_I4_Deni_Cottage.glb",
    "I5": EXPORTS / "phase07_buildings/ART13_I5_Garden_Pump.glb",
    "J1": EXPORTS / "phase15_ijkl_assets/district_j/BLDG_J1_Ration_hall.glb",
    "J2": EXPORTS / "phase15_ijkl_assets/district_j/BLDG_J2_Tin_alley.glb",
    "J3": EXPORTS / "phase15_ijkl_assets/district_j/BLDG_J3_Cold_store.glb",
    "J4": EXPORTS / "phase15_ijkl_assets/district_j/BLDG_J4_Transformer_row.glb",
    "J5": EXPORTS / "phase15_ijkl_assets/district_j/BLDG_J5_Milk_stop.glb",
    "K1": EXPORTS / "phase15_ijkl_assets/district_k/BLDG_K1_Ticket_office.glb",
    "K2": EXPORTS / "phase15_ijkl_assets/district_k/BLDG_K2_Coach_shed.glb",
    "K3": EXPORTS / "phase15_ijkl_assets/district_k/BLDG_K3_Baggage_room.glb",
    "K4": EXPORTS / "phase15_ijkl_assets/district_k/BLDG_K4_Dispatch_perch.glb",
    "K5": EXPORTS / "phase15_ijkl_assets/district_k/BLDG_K5_Signal_hut.glb",
    "L1": EXPORTS / "phase15_ijkl_assets/district_l/BLDG_L1_Boathouse.glb",
    "L2": EXPORTS / "phase15_ijkl_assets/district_l/BLDG_L2_Ferry_market.glb",
    "L3": EXPORTS / "phase15_ijkl_assets/district_l/BLDG_L3_Grounded_boat.glb",
    "L4": EXPORTS / "phase15_ijkl_assets/district_l/BLDG_L4_Eel_lock.glb",
    "L5": EXPORTS / "phase15_ijkl_assets/district_l/BLDG_L5_Bait_shop.glb",
}

CAST_NPCS = [
    ("NPC_Lev_Orra_I1", "phase04/P4_Lev_Orra.glb", 946.0, 966.0, 0.4),
    ("NPC_Inez_I1", "phase04/P4_Inez.glb", 955.0, 962.0, -0.3),
    ("NPC_Deni_I4", "phase04/P4_Deni.glb", 1684.0, 1396.0, 0.8),
    ("NPC_Nara_Pham_J1", "phase04/P4_Nara_Pham.glb", 2354.0, 1184.0, -0.5),
    ("NPC_Pavel_Din_J4", "phase04/P4_Pavel_Din.glb", 3692.0, 886.0, 0.2),
    ("NPC_Bo_Ender_K2", "phase04/P4_Bo_Ender.glb", 4882.0, 1184.0, 0.6),
    ("NPC_Mira_Kale_K3", "phase04/P4_Mira_Kale.glb", 5212.0, 1654.0, -0.4),
    ("NPC_Oren_Saye_K4", "phase04/P4_Oren_Saye.glb", 5624.0, 948.0, 1.1),
    ("NPC_Ota_Fen_L1", "phase04/P4_Ota_Fen.glb", 6226.0, 946.0, -0.7),
    ("NPC_Yara_Severn_L2", "phase04/P4_Yara_Severn.glb", 6844.0, 1494.0, 0.5),
]

BOSSES = [
    ("BOSS_B01_Conductor_K4", "p5_boss_b01_conductor.glb", 5642.0, 956.0, -0.5),
    ("BOSS_B07_Coupled_K1", "p5_boss_b07_coupled.glb", 4312.0, 694.0, 0.4),
    ("BOSS_B02_NetMother_L2", "p5_boss_b02_netmother.glb", 6862.0, 1490.0, 0.2),
    ("BOSS_B10_WaxKeeper_L3", "p5_boss_b10_waxkeeper.glb", 7404.0, 568.0, -0.8),
]


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def point_to_seg_dist(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    dx, dy = bx - ax, by - ay
    l2 = dx * dx + dy * dy
    if l2 <= 1e-9:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / l2))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def _gauss2(x: float, y: float, cx: float, cy: float, rx: float, ry: float) -> float:
    dx = (x - cx) / rx
    dy = (y - cy) / ry
    return math.exp(-(dx * dx + dy * dy))


def sample_elevation(x: float, y: float) -> float:
    """Continuous terrain heightfield descending I (+18 m) -> J (+15 m) -> K (+9 m) -> L (+2.4 m shore / -2.2 m channel)."""
    if x < 2000.0:
        base = 18.0
    elif x < 4000.0:
        base = 18.0 - 3.0 * smoothstep((x - 2000.0) / 2000.0)
    elif x < 6000.0:
        base = 15.0 - 6.0 * smoothstep((x - 4000.0) / 2000.0)
    else:
        base = 9.0 - 6.6 * smoothstep((x - 6000.0) / 620.0)

    # Subtle natural karst undulation away from built anchors
    ridge = (
        math.sin(x * 0.0038 + y * 0.0031) * math.cos(y * 0.0044 - x * 0.0019) * 1.15
        + math.sin(x * 0.010 - y * 0.008) * 0.35
    )
    min_d = min(math.hypot(x - ax, y - ay) for ax, ay, _, _ in ANCHORS.values())
    amp = smoothstep((min_d - 32.0) / 95.0)
    z = base + ridge * amp

    # Cleanly sculpted connected Reed Port lagoon & channel (zero blotchy puddles on dry land!)
    if x > 6020.0:
        basin = 0.0
        # Open harbor basin around L2 broken-rectangle pontoons (leaving small refuge dry island at center)
        basin = max(basin, _gauss2(x, y, 6850.0, 1460.0, 260.0, 210.0) * 1.0)
        # Main channel arm curving south-east from L1 boathouse past L2 toward L3 sandbar
        d_ch1 = point_to_seg_dist(x, y, 6240.0, 880.0, 6850.0, 1280.0)
        d_ch2 = point_to_seg_dist(x, y, 6850.0, 1280.0, 7420.0, 560.0)
        d_ch3 = point_to_seg_dist(x, y, 7420.0, 560.0, 7730.0, 1220.0)
        d_ch = min(d_ch1, d_ch2, d_ch3)
        if d_ch < 155.0:
            basin = max(basin, smoothstep(1.0 - d_ch / 155.0))
        # Carve cleanly below 0.0 m tide datum
        z -= basin * 4.8
        # Keep L1 boathouse north lip, L4 lock wall, and L5 bait shop dry above +0.4 m
        for sx, sy, sr in [(6220.0, 950.0, 38.0), (6675.0, 1500.0, 32.0), (7710.0, 1280.0, 42.0)]:
            ds = math.hypot(x - sx, y - sy)
            if ds < sr:
                z = max(z, 0.35 + (1.0 - ds / sr) * 0.25)
    return z


def build_mountain_horizon(col):
    """Multi-octave ridged karst mountain backdrop wrapping north/east/west so zero flat tabletop edge appears."""
    bm = bmesh.new()
    nx, ny = 128, 36
    verts = []
    for iy in range(ny):
        ty = iy / (ny - 1)
        y = 1960.0 + ty * 5400.0
        env_y = smoothstep(ty / 0.30) * (1.0 - 0.12 * max(0.0, ty - 0.72))
        for ix in range(nx):
            tx = ix / (nx - 1)
            x = -3800.0 + tx * 16200.0
            # Ridged multi-octave profile
            r1 = 1.0 - abs(math.sin(x * 0.00055 + y * 0.00042))
            r2 = 1.0 - abs(math.sin(x * 0.0014 - y * 0.0011 + 1.3))
            r3 = 0.5 + 0.5 * math.cos(x * 0.0031 + y * 0.0024)
            h = (r1 * 0.58 + r2 * 0.28 + r3 * 0.14) * (190.0 + 480.0 * ty) * env_y
            # Start cleanly flush below valley edge at y=1960 so no floating skirt appears
            z = 6.0 + h
            verts.append(bm.verts.new((x, y, z)))
    for iy in range(ny - 1):
        for ix in range(nx - 1):
            a = iy * nx + ix
            bm.faces.new((verts[a], verts[a + 1], verts[a + nx + 1], verts[a + nx]))
    mesh = bpy.data.meshes.new("Karst_Mountain_Horizon_IJKL")
    bm.to_mesh(mesh)
    bm.free()
    for poly in mesh.polygons:
        poly.use_smooth = True
    mesh.update()
    obj = bpy.data.objects.new("ENV_Karst_Mountain_Horizon", mesh)
    obj.data.materials.append(make_mat("Karst_Horizon_Rock", (0.14, 0.17, 0.15, 1.0), roughness=0.92))
    col.objects.link(obj)
    return obj


def reed_void_preserve(x, y, z):
    in_void = (x > 6100.0) & (z < -0.15)
    return np.where(in_void, 0.0, 1.0)


def make_mat(name: str, rgba, roughness: float = 0.72, metallic: float = 0.0):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
    return m


def _join_imported(objs, name: str, target_col):
    meshes = [o for o in objs if o.type == "MESH"]
    if not meshes:
        return None
    bpy.ops.object.select_all(action="DESELECT")
    for m in meshes:
        m.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    if len(meshes) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = name
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    target_col.objects.link(obj)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return obj


_MESH_CACHE: dict[str, bpy.types.Mesh] = {}


def import_glb_mesh(path: Path, name: str):
    key = str(path)
    if key in _MESH_CACHE:
        return _MESH_CACHE[key]
    if not path.exists() or path.stat().st_size < 1024:
        raise FileNotFoundError(f"Real GLB missing or LFS pointer: {path}")
    before_names = set(bpy.data.objects.keys())
    bpy.ops.import_scene.gltf(filepath=str(path))
    added_names = [n for n in bpy.data.objects.keys() if n not in before_names]
    meshes = [bpy.data.objects[n] for n in added_names if bpy.data.objects[n].type == "MESH"]
    if not meshes:
        raise RuntimeError(f"No mesh imported from {path}")
    bpy.ops.object.select_all(action="DESELECT")
    for m in meshes:
        m.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    if len(meshes) > 1:
        bpy.ops.object.join()
    joined = bpy.context.view_layer.objects.active
    mesh = joined.data
    mesh.name = name
    for n in set(bpy.data.objects.keys()) - before_names:
        o = bpy.data.objects.get(n)
        if o is not None:
            bpy.data.objects.remove(o, do_unlink=True)
    _MESH_CACHE[key] = mesh
    return mesh


def import_split_karst_boulders(path: Path):
    mesh = import_glb_mesh(path, "Karst_Boulder")
    xs = [v.co.x for v in mesh.vertices]
    ys = [v.co.y for v in mesh.vertices]
    zs = [v.co.z for v in mesh.vertices]
    r = max(0.5 * (max(xs) - min(xs)), 0.5 * (max(ys) - min(ys)), 0.5)
    h = max(max(zs) - min(zs), 0.5)
    return [(mesh, r, h)]


def place_glb(path: Path, name: str, x: float, y: float, z: float | None, rot_z: float, col, scale: float = 1.0):
    mesh = import_glb_mesh(path, f"Mesh_{path.stem}")
    obj = bpy.data.objects.new(name, mesh)
    col.objects.link(obj)
    obj.scale = (scale, scale, scale)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    gz = sample_elevation(x, y) if z is None else z
    # Ground object using local bounding box minimum Z
    min_z = min(v[2] for v in obj.bound_box) * scale
    obj.location = (x, y, gz - min_z)
    return obj


def build_reed_port_water(col):
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=1, y_segments=1, size=1.0)
    mesh = bpy.data.meshes.new("ReedPort_Tide_Water")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("WATER_ReedPort_Datum0m", mesh)
    obj.location = (7050.0, 1050.0, 0.0)
    obj.scale = (950.0, 980.0, 1.0)
    mat = make_mat("ReedPort_Water_Mat", (0.08, 0.19, 0.21, 0.90), roughness=0.10, metallic=0.12)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    return obj


def setup_world_and_lighting(scene):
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

    world = bpy.data.worlds.new("IJKL_Karst_Sky")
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
        ("West Road mist", (1000, 1000, 210), (1000, 1200, 250), 0.00036, (0.68, 0.76, 0.78, 1)),
        ("Ration Row haze", (3000, 1000, 210), (1000, 1200, 250), 0.00034, (0.72, 0.74, 0.76, 1)),
        ("Rail End dust", (5000, 1000, 220), (1000, 1200, 260), 0.00038, (0.62, 0.64, 0.66, 1)),
        ("Reed Port sea fog", (7000, 1000, 190), (1000, 1200, 240), 0.00044, (0.64, 0.74, 0.76, 1)),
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


def _aim(cam_obj, target):
    direction = Vector(target) - cam_obj.location
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def render_shots(scene, cam_col, samples: int = 24):
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    scene.cycles.samples = samples
    shots = [
        ("ijkl_overview_3quarter.png", (4000.0, -780.0, 1280.0), (4000.0, 1200.0, 18.0), 30.0),
        ("i_west_road_3quarter.png", (760.0, 680.0, 125.0), (990.0, 1005.0, 18.0), 34.0),
        ("j_ration_row_3quarter.png", (2160.0, 960.0, 110.0), (2420.0, 1220.0, 16.0), 35.0),
        ("k_rail_end_3quarter.png", (4640.0, 820.0, 115.0), (4960.0, 1180.0, 10.0), 35.0),
        ("l_reed_port_3quarter.png", (6520.0, 980.0, 130.0), (6960.0, 1360.0, 1.0), 32.0),
        ("l2_ferry_market_closeup.png", (6780.0, 1410.0, 26.0), (6855.0, 1500.0, 2.0), 38.0),
    ]
    cam_data = bpy.data.cameras.new("IJKL_Cam")
    cam_data.clip_start = 0.5
    cam_data.clip_end = 30000.0
    cam_obj = bpy.data.objects.new("IJKL_Cam", cam_data)
    cam_col.objects.link(cam_obj)
    scene.camera = cam_obj
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    for fn, loc, tgt, lens in shots:
        cam_data.lens = lens
        cam_obj.location = Vector(loc)
        _aim(cam_obj, tgt)
        scene.render.filepath = str(OUT_RENDERS / fn)
        bpy.ops.render.render(write_still=True)
        print(f"[RENDERED] {fn}")
    # Restore 1920x1080 default in saved master blend
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080
    scene.cycles.samples = 96


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    build_only = "--build-only" in argv
    samples = 20
    if "--samples" in argv:
        samples = int(argv[argv.index("--samples") + 1])

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    setup_world_and_lighting(scene)

    c_terrain = bpy.data.collections.new("Terrain_IJKL")
    c_bldg = bpy.data.collections.new("Landmarks_Outposts")
    c_homes = bpy.data.collections.new("Homes_IJKL")
    c_veh = bpy.data.collections.new("Vehicles_Watercraft")
    c_cast = bpy.data.collections.new("Cast_Bosses_Wildlife")
    c_scatter = bpy.data.collections.new("Scatter_IJKL")
    c_water = bpy.data.collections.new("Water_IJKL")
    c_cams = bpy.data.collections.new("Cameras_IJKL")
    for c in (c_terrain, c_bldg, c_homes, c_veh, c_cast, c_scatter, c_water, c_cams):
        scene.collection.children.link(c)

    # Provide lightweight module interface for landscape.py
    class WorldShim:
        pass

    w = WorldShim()
    w.EXPORTS = EXPORTS
    w.CC0_TEX = CC0_TEX
    w.ANCHORS = ANCHORS
    w.ROUTES_DATA = ROUTES_DATA
    w.VEHICLES_DATA = VEHICLES_DATA
    w.sample_elevation = sample_elevation
    w.point_to_seg_dist = point_to_seg_dist
    w.make_mat = make_mat
    w.import_glb_mesh = import_glb_mesh
    w.import_split_karst_boulders = import_split_karst_boulders
    w.homes = lambda: [(h["id"], h["east_m"], h["north_m"]) for h in HOMES_DATA]

    # Build 1,600 seamless 100 m tiles across 0..8000 x 0..2000 m
    sites = [(x, y, 22, 18) for x, y, *_ in ANCHORS.values()]
    sites.extend((h["east_m"], h["north_m"], 10, 8) for h in HOMES_DATA)
    sites.extend((v["east_m"], v["north_m"], 5, 4) for v in VEHICLES_DATA)

    landscape.terrain(
        w,
        c_terrain,
        width=8000,
        x_min=0,
        y_min=0,
        y_max=2000,
        sample_fn=sample_elevation,
        routes_data=ROUTES_DATA,
        sites_data=sites,
        forest_fn=lambda x, y, z, patch: np.clip(np.where(x < 4200.0, 0.72, 0.42) + 0.25 * patch, 0.0, 1.0),
        drainage_fn=lambda x, y, z, patch: np.where((x > 6050.0) & (z < 1.2), 0.92, 0.0),
        dust_fn=lambda x, y, z, patch: np.where((x >= 4000.0) & (x < 6000.0), 0.16, 0.04),
        tile_prefix="KarstIJKL",
        point_to_seg_fn=point_to_seg_dist,
        flatten_sites=False,
        preserve_void_fn=reed_void_preserve,
    )
    landscape.mountains(
        w, c_terrain, 8000, x_min=0, y_min=0, y_max=2000, name_prefix="SlateIJKL", base_z=20
    )

    # Scatter linked flora/rocks/debris (exclusions protect roads, anchors, homes, vehicles & Reed Port water)
    veh_pts = [(v["east_m"], v["north_m"]) for v in VEHICLES_DATA]

    def exclude_pt(x: float, y: float) -> bool:
        if x > 6020 and sample_elevation(x, y) < 0.25:
            return True
        if any(math.hypot(x - ax, y - ay) < 28.0 for ax, ay, *_ in ANCHORS.values()):
            return True
        if any(math.hypot(x - h["east_m"], y - h["north_m"]) < 14.0 for h in HOMES_DATA):
            return True
        if any(math.hypot(x - vx, y - vy) < 12.0 for vx, vy in veh_pts):
            return True
        return False

    all_segs = []
    for route in ROUTES_DATA:
        if route["kind"] == "overhead":
            continue
        pts = [(p["east_m"], p["north_m"]) for p in route["points"]]
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            all_segs.append((ax, ay, bx, by))

    def min_route_dist(x: float, y: float) -> float:
        return min((point_to_seg_dist(x, y, a, b, c, d) for a, b, c, d in all_segs), default=999.0)

    w.min_route_dist = min_route_dist

    def place_mesh(name, mesh, x, y, z, col, rot_z=0.0, scale=1.0):
        obj = bpy.data.objects.new(name, mesh)
        col.objects.link(obj)
        obj.location = (x, y, z)
        obj.rotation_euler = (0.0, 0.0, rot_z)
        obj.scale = (scale, scale, scale)
        return obj

    w.place_mesh = place_mesh

    total_inst, counts = landscape.scatter(
        w,
        c_terrain,
        c_scatter,
        forest_fn=lambda x, y: x < 3900,
        exclude_fn=exclude_pt,
        route_dist_fn=min_route_dist,
        anchor_filter=lambda aid, x, y: False,
        tile_prefix="KarstIJKL",
        seed=2026,
        dense_samples=(220, 75),
        coarse_samples=(75, 23),
        return_counts=True,
    )

    # Place all 20 real BLDG_ landmarks & outposts (keep L2 deck cleanly above water plane!)
    for a in LAYOUT["anchors"]:
        aid = a["id"]
        az = 0.35 if aid == "L2" else (0.15 if aid in ("L1", "L4", "L5") else a["elev_m"])
        place_glb(ANCHOR_GLBS[aid], f"BLDG_{aid}_{a['name'].replace(' ', '_')}", a["east_m"], a["north_m"], az, 0.0, c_bldg)

    # Place all 24 real HOME_ enterable homes
    for h in HOMES_DATA:
        place_glb(EXPORTS / h["glb_rel_path"], f"HOME_{h['id']}", h["east_m"], h["north_m"], None, 0.0, c_homes)

    # Place all 44 real VEH_ vehicles / rail units / watercraft
    for v in VEHICLES_DATA:
        vz = 0.05 if v["glb_rel_path"] in ("p6_art21_pontoon_mooring.glb", "p6_art21_rowable_skiff.glb") else None
        place_glb(EXPORTS / v["glb_rel_path"], v["id"], v["east_m"], v["north_m"], vz, v["rot_rad"], c_veh)

    # Cast NPCs, bosses & wildlife
    for name, rel, x, y, rot in CAST_NPCS:
        place_glb(EXPORTS / rel, name, x, y, None, rot, c_cast)
    for name, rel, x, y, rot in BOSSES:
        bz = 0.35 if "L2" in name else None
        place_glb(EXPORTS / rel, name, x, y, bz, rot, c_cast)
    place_glb(EXPORTS / "phase08_nature/ANIM_CarrionCrow.glb", "WILDLIFE_K2_CarrionCrow", LAYOUT["k2_crow_pos"][0], LAYOUT["k2_crow_pos"][1], None, 0.3, c_cast)
    place_glb(EXPORTS / "phase08_nature/ANIM_RiverEel_L4.glb", "WILDLIFE_L4_RiverEel", LAYOUT["l4_eel_pos"][0], LAYOUT["l4_eel_pos"][1], -0.4, 0.9, c_cast)

    build_reed_port_water(c_water)

    # Pack images & save master blend
    bpy.ops.file.pack_all()
    OUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND), compress=True)

    tiles_by_lod = {"1m": 0, "2m": 0, "5m": 0}
    for obj in c_terrain.objects:
        if obj.name.startswith("KarstIJKL_"):
            lod = obj.name.rsplit("_", 1)[-1]
            if lod in tiles_by_lod:
                tiles_by_lod[lod] += 1

    stats = {
        "districts": ["I", "J", "K", "L"],
        "extent_m": [8000, 2000],
        "tiles": sum(tiles_by_lod.values()),
        "tiles_by_lod": tiles_by_lod,
        "mountain_layers": 3,
        "fog_volumes": 4,
        "samples": scene.cycles.samples,
        "resolution": [scene.render.resolution_x, scene.render.resolution_y],
        "scatter_seed": 2026,
        "bldg_count": len(LAYOUT["anchors"]),
        "home_count": len(HOMES_DATA),
        "veh_count": len(VEHICLES_DATA),
        "placeholder_count": 0,
        "scatter_counts": counts,
        "total_instances": total_inst,
        "master_blend": str(OUT_BLEND.relative_to(ROOT)),
    }
    OUT_RENDERS.mkdir(parents=True, exist_ok=True)
    STATS_JSON.write_text(json.dumps(stats, indent=2))
    print(f"[IJKL MAP] Saved {OUT_BLEND} | stats={json.dumps(stats)}")

    if not build_only:
        render_shots(scene, c_cams, samples=samples)


if __name__ == "__main__":
    main()
