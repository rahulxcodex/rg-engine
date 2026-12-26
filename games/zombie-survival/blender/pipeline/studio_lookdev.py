"""Look-dev lighting rigs and Cycles CPU render verification helpers for DEADZONE / Second Bell.

Implements the four review looks from story-mode/plan/master/09-Art-and-production.md:
- overcast
- cold_dawn
- sodium_dusk
- moonlit_rain
Plus a transparent neutral studio rig for the 60 equipment icons (ART07 / ART19).
"""

from __future__ import annotations

import math
from pathlib import Path
from typing import Optional, Sequence, Tuple

import bpy
from mathutils import Vector

from .scene_utils import ensure_node_tree


LOOK_PRESETS = {
    "overcast": {
        "bg_color": (0.44, 0.49, 0.54, 1.0),
        "bg_strength": 1.15,
        "key_color": (0.94, 0.96, 1.0),
        "key_energy": 180.0,
        "fill_color": (0.76, 0.84, 0.96),
        "fill_energy": 85.0,
        "rim_color": (0.85, 0.90, 1.0),
        "rim_energy": 110.0,
    },
    "cold_dawn": {
        "bg_color": (0.28, 0.36, 0.48, 1.0),
        "bg_strength": 0.9,
        "key_color": (1.0, 0.84, 0.68),
        "key_energy": 240.0,
        "fill_color": (0.55, 0.72, 1.0),
        "fill_energy": 70.0,
        "rim_color": (0.68, 0.82, 1.0),
        "rim_energy": 140.0,
    },
    "sodium_dusk": {
        "bg_color": (0.09, 0.11, 0.18, 1.0),
        "bg_strength": 0.65,
        "key_color": (1.0, 0.60, 0.24),
        "key_energy": 280.0,
        "fill_color": (0.35, 0.48, 0.78),
        "fill_energy": 65.0,
        "rim_color": (1.0, 0.72, 0.38),
        "rim_energy": 160.0,
    },
    "moonlit_rain": {
        "bg_color": (0.035, 0.055, 0.095, 1.0),
        "bg_strength": 0.55,
        "key_color": (0.56, 0.72, 1.0),
        "key_energy": 190.0,
        "fill_color": (0.22, 0.32, 0.52),
        "fill_energy": 55.0,
        "rim_color": (0.76, 0.88, 1.0),
        "rim_energy": 220.0,
    },
    "studio": {
        "bg_color": (0.14, 0.15, 0.17, 1.0),
        "bg_strength": 0.85,
        "key_color": (1.0, 0.96, 0.92),
        "key_energy": 260.0,
        "fill_color": (0.72, 0.82, 0.96),
        "fill_energy": 110.0,
        "rim_color": (1.0, 0.98, 0.94),
        "rim_energy": 190.0,
    },
}


def configure_cycles_cpu(
    scene: bpy.types.Scene,
    width: int = 800,
    height: int = 600,
    samples: int = 24,
    transparent: bool = False,
) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.03
    scene.cycles.use_denoising = True
    scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 6
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 3
    scene.cycles.transmission_bounces = 4
    scene.cycles.transparent_max_bounces = 4
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = transparent
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA" if transparent else "RGB"
    scene.view_settings.view_transform = "AgX" if "AgX" in [i.identifier for i in scene.view_settings.bl_rna.properties["view_transform"].enum_items] else "Standard"
    scene.view_settings.look = "None"


def _clear_studio_lights(col_name: str = "_LookDevRig") -> bpy.types.Collection:
    old = bpy.data.collections.get(col_name)
    if old is not None:
        for obj in list(old.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.collections.remove(old)
    col = bpy.data.collections.new(col_name)
    bpy.context.scene.collection.children.link(col)
    return col


def _aim_at(obj: bpy.types.Object, target: Vector) -> None:
    direction = target - obj.location
    obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def setup_lookdev(
    scene: bpy.types.Scene,
    look: str = "studio",
    center: Sequence[float] = (0.0, 0.0, 0.5),
    radius: float = 2.0,
    add_floor: bool = False,
    floor_z: float = 0.0,
) -> bpy.types.Collection:
    preset = LOOK_PRESETS.get(look, LOOK_PRESETS["studio"])
    col = _clear_studio_lights()
    ctr = Vector(center)
    dist = max(radius * 2.6, 1.5)

    # World shader
    world = bpy.data.worlds.get(f"World_{look}") or bpy.data.worlds.new(f"World_{look}")
    scene.world = world
    nt = ensure_node_tree(world)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputWorld")
    bg = nodes.new("ShaderNodeBackground")
    bg.inputs["Color"].default_value = preset["bg_color"]
    bg.inputs["Strength"].default_value = preset["bg_strength"]
    links.new(bg.outputs["Background"], out.inputs["Surface"])

    # Three-point area light rig scaled cleanly to asset radius
    scale_e = (dist / 3.0) ** 1.65
    lights_spec = [
        ("Key", (ctr.x + dist * 0.8, ctr.y - dist * 0.75, ctr.z + dist * 0.9), preset["key_color"], preset["key_energy"] * scale_e, dist * 0.45),
        ("Fill", (ctr.x - dist * 0.95, ctr.y - dist * 0.55, ctr.z + dist * 0.45), preset["fill_color"], preset["fill_energy"] * scale_e, dist * 0.65),
        ("Rim", (ctr.x - dist * 0.25, ctr.y + dist * 1.0, ctr.z + dist * 0.85), preset["rim_color"], preset["rim_energy"] * scale_e, dist * 0.45),
    ]
    for lname, loc, color, energy, size in lights_spec:
        ldata = bpy.data.lights.new(name=f"LD_{lname}", type="AREA")
        ldata.color = color
        ldata.energy = energy
        ldata.size = size
        lobj = bpy.data.objects.new(name=f"LD_{lname}", object_data=ldata)
        lobj.location = Vector(loc)
        _aim_at(lobj, ctr)
        col.objects.link(lobj)

    if add_floor:
        import bmesh
        from .materials_lib import get_material
        bm = bmesh.new()
        s = max(radius * 12.0, 20.0)
        v0 = bm.verts.new((ctr.x - s, ctr.y - s, floor_z))
        v1 = bm.verts.new((ctr.x + s, ctr.y - s, floor_z))
        v2 = bm.verts.new((ctr.x + s, ctr.y + s, floor_z))
        v3 = bm.verts.new((ctr.x - s, ctr.y + s, floor_z))
        bm.faces.new((v0, v1, v2, v3))
        mesh = bpy.data.meshes.new("LD_Floor")
        bm.to_mesh(mesh)
        bm.free()
        fobj = bpy.data.objects.new("LD_Floor", mesh)
        wet = 0.75 if look in ("moonlit_rain", "sodium_dusk") else 0.15
        fobj.data.materials.append(get_material("asphalt", wet=wet))
        col.objects.link(fobj)
    return col


def render_asset_view(
    scene: bpy.types.Scene,
    filepath: Path,
    center: Sequence[float],
    size: Sequence[float],
    azimuth_deg: float = -35.0,
    elevation_deg: float = 22.0,
    lens_mm: float = 50.0,
    width: int = 800,
    height: int = 600,
    samples: int = 20,
    look: str = "studio",
    transparent: bool = False,
    add_floor: bool = False,
    floor_z: float = 0.0,
    distance_mult: float = 1.65,
) -> Path:
    ctr = Vector(center)
    rad = max(Vector(size).length * 0.5, 0.12)
    fov = 2.0 * math.atan(18.0 / lens_mm)
    dist = (rad / math.sin(fov * 0.5)) * distance_mult

    setup_lookdev(scene, look=look, center=ctr, radius=rad, add_floor=add_floor, floor_z=floor_z)
    cam_col = bpy.data.collections.get("_LookDevRig") or scene.collection
    cdata = bpy.data.cameras.new("LD_Camera")
    cdata.lens = lens_mm
    cdata.clip_start = 0.01
    cdata.clip_end = max(dist * 20.0, 500.0)
    cobj = bpy.data.objects.new("LD_Camera", cdata)
    az = math.radians(azimuth_deg)
    el = math.radians(elevation_deg)
    offset = Vector((
        dist * math.cos(el) * math.sin(az),
        -dist * math.cos(el) * math.cos(az),
        dist * math.sin(el),
    ))
    cobj.location = ctr + offset
    _aim_at(cobj, ctr)
    cam_col.objects.link(cobj)
    scene.camera = cobj

    configure_cycles_cpu(scene, width=width, height=height, samples=samples, transparent=transparent)
    filepath.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(filepath)
    bpy.ops.render.render(write_still=True)
    return filepath


def compute_bounds_for_objects(objs) -> Tuple[Vector, Vector, float]:
    mn = Vector((1e9, 1e9, 1e9))
    mx = Vector((-1e9, -1e9, -1e9))
    found = False
    for o in objs:
        if o.type != "MESH" or o.hide_render:
            continue
        found = True
        for corner in o.bound_box:
            wc = o.matrix_world @ Vector(corner)
            mn.x, mn.y, mn.z = min(mn.x, wc.x), min(mn.y, wc.y), min(mn.z, wc.z)
            mx.x, mx.y, mx.z = max(mx.x, wc.x), max(mx.y, wc.y), max(mx.z, wc.z)
    if not found:
        return Vector((0, 0, 0)), Vector((1, 1, 1)), 0.0
    return (mn + mx) * 0.5, (mx - mn), mn.z
