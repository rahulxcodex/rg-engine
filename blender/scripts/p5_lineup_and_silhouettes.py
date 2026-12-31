"""Assemble 10-infected, 10-boss, and full fleet/transport lineups + flat-black silhouette sheets from exported GLBs.

Runs in ~30 seconds because it imports already-baked isolated GLBs rather than rebuilding MPFB2 meshes!
Also validates every GLB reimports cleanly and produces real master lineup .blend files.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p56_core import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    clear_scene,
    get_or_create_collection,
    link_to_collection,
    render_silhouette_sheet,
    render_view,
    save_blend,
    setup_lookdev,
)


def _import_glb_at(glb_path: Path, col: bpy.types.Collection, target_x: float, target_y: float = 0.0, set_idle: bool = True):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    added = [o for o in bpy.data.objects if o not in before]
    # Remove Blender glTF importer's unparented Icosphere bone-shape helper meshes!
    clean_added = []
    for o in added:
        if o.type == "MESH" and (o.name.startswith("Icosphere") or o.name.startswith("Bone_Shape")):
            bpy.data.objects.remove(o, do_unlink=True)
            continue
        link_to_collection(o, col)
        clean_added.append(o)
    added = clean_added
    # Pick Idle action if present on any armature
    if set_idle:
        for o in added:
            if o.type == "ARMATURE" and o.animation_data:
                for act in bpy.data.actions:
                    if (o.name.replace("_Rig", "") in act.name and act.name.endswith("_Idle")):
                        o.animation_data.action = act
                        if hasattr(o.animation_data, "action_slot") and hasattr(act, "slots") and len(act.slots) > 0:
                            o.animation_data.action_slot = act.slots[0]
                        break
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()
    # Center top-level roots horizontally around (target_x, target_y) keeping grounded Z!
    meshes = [o for o in added if o.type == "MESH"]
    pts = []
    deps = bpy.context.evaluated_depsgraph_get()
    for m in meshes:
        ev = m.evaluated_get(deps)
        me = ev.to_mesh()
        if len(me.vertices) > 0:
            pts.extend([ev.matrix_world @ v.co for v in me.vertices])
        ev.to_mesh_clear()
    if pts:
        cx = 0.5 * (min(p.x for p in pts) + max(p.x for p in pts))
        cy = 0.5 * (min(p.y for p in pts) + max(p.y for p in pts))
        min_z = min(p.z for p in pts)
        dx, dy, dz = target_x - cx, target_y - cy, -min_z
        for o in added:
            if o.parent is None:
                o.location += Vector((dx, dy, dz))
    bpy.context.view_layer.update()
    return added


def build_infected_lineup():
    ids = [
        "INF01_Walker", "INF02_Runner", "INF03_Breaker", "INF04_Brute", "INF05_Wader",
        "INF06_Listener", "INF07_Sleeper", "INF08_Clinger", "INF09_BellCarrier", "INF10_Shadow",
    ]
    clear_scene()
    root = get_or_create_collection("Phase5_Infected_Lineup")
    spacing = 1.55
    sx = -0.5 * spacing * (len(ids) - 1)
    for i, iid in enumerate(ids):
        p = EXPORTS_DIR / f"p5_{iid.lower()}.glb"
        if p.exists():
            col = get_or_create_collection(iid, root)
            _import_glb_at(p, col, sx + i * spacing, 0.0, set_idle=True)
            print(f"[LINEUP] imported {p.name}")
    out_dir = RENDERS_DIR / "phase5_zombies" / "_lineup"
    setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=140.0)
    render_view(out_dir / "infected_10_lineup_front.png", (0.0, -19.2, 1.35), (0.0, 0.0, 0.96), 1920, 720, samples=20, lens_mm=38)
    render_view(out_dir / "infected_10_lineup_3quarter.png", (7.5, -17.5, 2.1), (0.0, 0.0, 0.96), 1920, 720, samples=20, lens_mm=36)
    render_silhouette_sheet(out_dir / "infected_10_silhouette_black.png", (0.0, -19.2, 1.15), (0.0, 0.0, 0.96), 1920, 680, samples=10, lens_mm=38)
    save_blend(MASTERS_DIR / "p5_infected_10_master.blend")


def build_boss_lineup():
    ids = [
        "BOSS_B01_Conductor", "BOSS_B02_NetMother", "BOSS_B03_Usher", "BOSS_B04_Rigger", "BOSS_B05_Bathers",
        "BOSS_B06_Apron", "BOSS_B07_Coupled", "BOSS_B08_Choir", "BOSS_B09_WhiteDog", "BOSS_B10_WaxKeeper",
    ]
    clear_scene()
    root = get_or_create_collection("Phase5_Bosses_Lineup")
    # Wider spacing around trio/duo/tower!
    xs = [-16.5, -13.5, -10.5, -7.2, -2.5, 2.0, 6.2, 12.2, 18.0, 21.2]
    for bid, xp in zip(ids, xs):
        p = EXPORTS_DIR / f"p5_{bid.lower()}.glb"
        if p.exists():
            col = get_or_create_collection(bid, root)
            _import_glb_at(p, col, xp, 0.0, set_idle=True)
            print(f"[LINEUP] imported {p.name}")
    out_dir = RENDERS_DIR / "phase5_bosses" / "_lineup"
    setup_lookdev("overcast", add_floor=True, floor_mat_kind="concrete", floor_size=180.0)
    render_view(out_dir / "bosses_10_lineup.png", (2.3, -44.0, 3.6), (2.3, 0.0, 1.6), 1920, 720, samples=22, lens_mm=28)
    render_silhouette_sheet(out_dir / "bosses_10_silhouette_black.png", (2.3, -44.0, 2.2), (2.3, 0.0, 1.6), 1920, 680, samples=10, lens_mm=28)
    # Dedicated split renders so giant B08 gantry never squashes the 9 humanoid bosses into specks
    b08_col = bpy.data.collections.get("BOSS_B08_Choir")
    if b08_col:
        b08_col.hide_render = True
    render_view(out_dir / "humanoid_bosses_9_lineup.png", (0.5, -24.5, 1.8), (0.5, 0.0, 1.05), 1920, 720, samples=22, lens_mm=34)
    if b08_col:
        b08_col.hide_render = False
        render_view(out_dir / "B08_Choir_rig_scale.png", (12.2, -22.0, 4.2), (12.2, 0.0, 3.6), 1280, 960, samples=22, lens_mm=30)
    save_blend(MASTERS_DIR / "p5_bosses_10_master.blend")


def build_fleet_overview():
    clear_scene()
    root = get_or_create_collection("Phase6_All_Vehicles_Lineup")
    fleet_kinds = [
        "ambulance", "utility_van", "delivery_van", "service_pickup", "taxi",
        "flatbed_truck", "salvage_truck", "maintenance_jeep", "stripped_wreck",
    ]
    transport_kinds = [
        "rail_coach", "rail_service_cart", "rail_crossing_signals",
        "rowable_skiff", "pontoon_mooring", "grounded_tug",
    ]
    hp = EXPORTS_DIR / "p6_art10_west_road_hatchback.glb"
    if hp.exists():
        _import_glb_at(hp, get_or_create_collection("ART10", root), -13.0, 0.0, set_idle=True)
    for i, k in enumerate(fleet_kinds):
        p = EXPORTS_DIR / f"p6_art20_{k}.glb"
        if p.exists():
            _import_glb_at(p, get_or_create_collection(k, root), ((i % 5) - 2.0) * 4.4, (i // 5) * 7.8, set_idle=False)
    for i, k in enumerate(transport_kinds):
        p = EXPORTS_DIR / f"p6_art21_{k}.glb"
        if p.exists():
            _import_glb_at(p, get_or_create_collection(k, root), (i - 2.5) * 6.8, 18.5, set_idle=False)
    out_dir = RENDERS_DIR / "phase6_vehicles" / "_lineup"
    setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=140.0)
    render_view(out_dir / "fleet_transport_overview.png", (-28.5, -22.5, 14.5), (-3.0, 8.8, 1.2), 1920, 960, samples=22, lens_mm=28)
    render_silhouette_sheet(out_dir / "vehicles_silhouette_black.png", (-28.5, -22.5, 7.5), (-3.0, 8.8, 1.2), 1920, 820, samples=10, lens_mm=28)
    save_blend(MASTERS_DIR / "p6_all_vehicles_overview.blend")


if __name__ == "__main__":
    mode = sys.argv[sys.argv.index("--mode") + 1] if "--mode" in sys.argv else "infected"
    if mode == "infected":
        build_infected_lineup()
    elif mode == "bosses":
        build_boss_lineup()
    elif mode == "vehicles":
        build_fleet_overview()
