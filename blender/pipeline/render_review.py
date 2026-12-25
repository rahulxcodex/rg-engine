#!/usr/bin/env python3
"""Standardized multi-angle & wireframe review renderer for DEADZONE / Second Bell.

Uses real CC0 2K Poly Haven HDRIs for reflections and physically-based ambient light,
paired with grounded shadow-receiving studio/asphalt floors and clean camera backdrops
(zero floating boards, zero living-room backgrounds, zero rectangular light-card reflections).
"""

from __future__ import annotations

import math
from pathlib import Path
from typing import Sequence

import bmesh
import bpy
from mathutils import Vector

from .pbr_materials_cc0 import get_cc0_material
from .studio_lookdev import LOOK_PRESETS, _aim_at, _clear_studio_lights, configure_cycles_cpu


HDRI_DIR = Path(__file__).resolve().parents[1] / "assets_cc0" / "hdris"

HDRI_MAP = {
    "overcast": ("overcast_overcast_industrial_courtyard_2k.hdr", 1.15, 0.0),
    "cold_dawn": ("cold_dawn_klippad_dawn_1_2k.hdr", 0.90, 0.85),
    "sodium_dusk": ("sodium_dusk_modern_evening_street_2k.hdr", 0.55, 1.40),
    "moonlit_rain": ("moonlit_rain_clarens_night_01_2k.hdr", 0.65, -0.35),
    "studio": ("studio_studio_small_09_2k.hdr", 1.15, 0.25),
}

# Clean desaturated mood backdrops seen by the camera (HDRI still drives ALL glossy reflections!)
BG_COLORS = {
    "overcast": (0.19, 0.21, 0.23, 1.0),
    "cold_dawn": (0.075, 0.115, 0.185, 1.0),
    "sodium_dusk": (0.045, 0.055, 0.095, 1.0),
    "moonlit_rain": (0.018, 0.032, 0.068, 1.0),
    "studio": (0.055, 0.060, 0.066, 1.0),
}


def setup_hdri_world(
    scene: bpy.types.Scene,
    look: str = "studio",
    strength_mult: float = 1.0,
    rot_offset: float = 0.0,
    clean_camera_bg: bool = True,
) -> bpy.types.World:
    fname, base_strength, base_rot = HDRI_MAP.get(look, HDRI_MAP["studio"])
    hdri_path = HDRI_DIR / fname
    world = bpy.data.worlds.get(f"HDRIWorld_{look}") or bpy.data.worlds.new(f"HDRIWorld_{look}")
    scene.world = world
    if bpy.app.version < (5, 0, 0):
        world.use_nodes = True
    nt = world.node_tree
    nodes = nt.nodes
    links = nt.links
    nodes.clear()

    out = nodes.new("ShaderNodeOutputWorld")
    out.location = (820, 0)

    bg_hdri = nodes.new("ShaderNodeBackground")
    bg_hdri.location = (300, 120)
    bg_hdri.inputs["Strength"].default_value = base_strength * strength_mult

    if hdri_path.exists():
        tex_coord = nodes.new("ShaderNodeTexCoord")
        tex_coord.location = (-520, 120)
        mapping = nodes.new("ShaderNodeMapping")
        mapping.location = (-300, 120)
        mapping.inputs["Rotation"].default_value = (0.0, 0.0, base_rot + rot_offset)
        env = nodes.new("ShaderNodeTexEnvironment")
        env.location = (-20, 120)
        img = bpy.data.images.load(str(hdri_path), check_existing=True)
        env.image = img
        links.new(tex_coord.outputs["Generated"], mapping.inputs["Vector"])
        links.new(mapping.outputs["Vector"], env.inputs["Vector"])
        links.new(env.outputs["Color"], bg_hdri.inputs["Color"])
    else:
        preset = LOOK_PRESETS.get(look, LOOK_PRESETS["studio"])
        bg_hdri.inputs["Color"].default_value = preset["bg_color"]

    if clean_camera_bg:
        # Use Light Path -> Is Camera Ray so HDRI powers ALL lighting & reflections,
        # while the camera sees a clean, grounded dark atmospheric backdrop!
        lp = nodes.new("ShaderNodeLightPath")
        lp.location = (300, 320)
        bg_cam = nodes.new("ShaderNodeBackground")
        bg_cam.location = (300, -120)
        bg_cam.inputs["Color"].default_value = BG_COLORS.get(look, BG_COLORS["studio"])
        bg_cam.inputs["Strength"].default_value = 1.0
        mix = nodes.new("ShaderNodeMixShader")
        mix.location = (580, 40)
        links.new(lp.outputs["Is Camera Ray"], mix.inputs["Fac"])
        links.new(bg_hdri.outputs["Background"], mix.inputs[1])
        links.new(bg_cam.outputs["Background"], mix.inputs[2])
        links.new(mix.outputs["Shader"], out.inputs["Surface"])
    else:
        links.new(bg_hdri.outputs["Background"], out.inputs["Surface"])

    return world


def _add_grounded_floor(col: bpy.types.Collection, center: Vector, radius: float, floor_z: float, look: str) -> bpy.types.Object:
    bm = bmesh.new()
    s = max(radius * 8.0, 12.0)
    v0 = bm.verts.new((center.x - s, center.y - s, floor_z))
    v1 = bm.verts.new((center.x + s, center.y - s, floor_z))
    v2 = bm.verts.new((center.x + s, center.y + s, floor_z))
    v3 = bm.verts.new((center.x - s, center.y + s, floor_z))
    f = bm.faces.new((v0, v1, v2, v3))
    uv = bm.loops.layers.uv.new("UVMap")
    rep = max(2.0, s / 2.2)
    for loop, coords in zip(f.loops, [(0, 0), (rep, 0), (rep, rep), (0, rep)]):
        loop[uv].uv = coords
    mesh = bpy.data.meshes.new("LD_GroundFloor")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("LD_GroundFloor", mesh)
    if look == "moonlit_rain":
        obj.data.materials.append(get_cc0_material("asphalt", wet=0.90))
    elif look in ("sodium_dusk", "cold_dawn"):
        obj.data.materials.append(get_cc0_material("asphalt", wet=0.45))
    elif look == "overcast":
        obj.data.materials.append(get_cc0_material("concrete", wet=0.25))
    else:
        obj.data.materials.append(get_cc0_material("pedestal_dark"))
    col.objects.link(obj)
    return obj


def setup_hdri_lookdev(
    scene: bpy.types.Scene,
    look: str = "studio",
    center: Sequence[float] = (0.0, 0.0, 0.5),
    radius: float = 2.0,
    exposure: float = 0.0,
    add_sun_accent: bool = True,
    add_floor: bool = False,
    floor_z: float = 0.0,
    clean_camera_bg: bool = True,
) -> bpy.types.Collection:
    col = _clear_studio_lights()
    ctr = Vector(center)
    setup_hdri_world(scene, look=look, clean_camera_bg=clean_camera_bg)

    if add_sun_accent:
        # Distinct, unmistakable key-to-fill mood per review look!
        sun_specs = {
            "overcast": ((0.94, 0.96, 1.0), 1.2, 46.0, -38.0, 18.0),
            "cold_dawn": ((1.0, 0.72, 0.48), 3.0, 14.0, -58.0, 3.8),
            "sodium_dusk": ((1.0, 0.48, 0.14), 4.6, 16.0, 118.0, 5.5),
            "moonlit_rain": ((0.40, 0.62, 1.0), 1.15, 32.0, 138.0, 4.5),
            "studio": ((1.0, 0.97, 0.94), 1.9, 34.0, -42.0, 12.0),
        }
        color, energy, elev_deg, azim_deg, angle_deg = sun_specs.get(look, sun_specs["studio"])
        ldata = bpy.data.lights.new(name=f"LD_Sun_{look}", type="SUN")
        ldata.color = color
        ldata.energy = energy
        ldata.angle = math.radians(angle_deg)
        lobj = bpy.data.objects.new(name=f"LD_Sun_{look}", object_data=ldata)
        el = math.radians(elev_deg)
        az = math.radians(azim_deg)
        lobj.location = ctr + Vector((math.cos(el) * math.sin(az) * 10.0, -math.cos(el) * math.cos(az) * 10.0, math.sin(el) * 10.0))
        _aim_at(lobj, ctr)
        if look == "moonlit_rain":
            lobj.visible_glossy = False
        col.objects.link(lobj)

    if add_floor:
        _add_grounded_floor(col, ctr, radius, floor_z, look)

    scene.view_settings.exposure = exposure
    return col


def render_hdri_view(
    scene: bpy.types.Scene,
    filepath: Path,
    center: Sequence[float],
    size: Sequence[float],
    azimuth_deg: float = -35.0,
    elevation_deg: float = 20.0,
    lens_mm: float = 50.0,
    width: int = 1280,
    height: int = 720,
    samples: int = 32,
    look: str = "studio",
    distance_mult: float = 1.45,
    exposure: float = 0.0,
    transparent: bool = False,
    dof_fstop: float | None = None,
    add_floor: bool = False,
    floor_z: float = 0.0,
    clean_camera_bg: bool = True,
) -> Path:
    ctr = Vector(center)
    rad = max(Vector(size).length * 0.5, 0.10)
    fov = 2.0 * math.atan(18.0 / lens_mm)
    dist = (rad / math.sin(fov * 0.5)) * distance_mult

    col = setup_hdri_lookdev(
        scene,
        look=look,
        center=ctr,
        radius=rad,
        exposure=exposure,
        add_floor=add_floor,
        floor_z=floor_z,
        clean_camera_bg=clean_camera_bg,
    )
    cdata = bpy.data.cameras.new("LD_Camera")
    cdata.lens = lens_mm
    cdata.clip_start = 0.01
    cdata.clip_end = max(dist * 25.0, 500.0)
    cobj = bpy.data.objects.new("LD_Camera", cdata)
    az = math.radians(azimuth_deg)
    el = math.radians(elevation_deg)
    cobj.location = ctr + Vector((
        dist * math.cos(el) * math.sin(az),
        -dist * math.cos(el) * math.cos(az),
        dist * math.sin(el),
    ))
    _aim_at(cobj, ctr)
    if dof_fstop is not None:
        cdata.dof.use_dof = True
        cdata.dof.focus_distance = (ctr - cobj.location).length
        cdata.dof.aperture_fstop = dof_fstop
    col.objects.link(cobj)
    scene.camera = cobj

    configure_cycles_cpu(scene, width=width, height=height, samples=samples, transparent=transparent)
    if "AgX" in [i.identifier for i in scene.view_settings.bl_rna.properties["view_transform"].enum_items]:
        scene.view_settings.view_transform = "AgX"
        avail_looks = [i.identifier for i in scene.view_settings.bl_rna.properties["look"].enum_items]
        for pref in ("AgX - Medium High Contrast", "AgX - Punchy", "None"):
            if pref in avail_looks:
                scene.view_settings.look = pref
                break

    filepath.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(filepath)
    bpy.ops.render.render(write_still=True)
    return filepath


def render_turntable_strip_angles(
    scene: bpy.types.Scene,
    out_dir: Path,
    stem: str,
    center: Sequence[float],
    size: Sequence[float],
    look: str = "studio",
    samples: int = 24,
) -> list[Path]:
    views = [
        ("front", 0.0, 6.0, 55.0, 1.35),
        ("side", -90.0, 4.0, 60.0, 1.30),
        ("back", 180.0, 8.0, 55.0, 1.35),
        ("three_quarter", -38.0, 18.0, 50.0, 1.35),
        ("closeup", -28.0, 14.0, 85.0, 0.72),
    ]
    paths = []
    for tag, az, el, lens, dmult in views:
        p = render_hdri_view(
            scene,
            out_dir / f"{stem}_{tag}.png",
            center=center,
            size=size,
            azimuth_deg=az,
            elevation_deg=el,
            lens_mm=lens,
            width=1024,
            height=576,
            samples=samples,
            look=look,
            distance_mult=dmult,
        )
        paths.append(p)
    return paths
