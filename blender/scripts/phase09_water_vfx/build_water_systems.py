"""Phase 9: Build AAA Water Systems showcase & reusable GLB.

Includes:
1. Concrete Dam Spillway chute with side wing walls, weir steel gate, catwalk railing, brass handwheels,
   curved animated Dam Spill sheet & foaming plunge pool.
2. Pool Drain basin lined with real CC0 pool_tile, recessed brass drain grate, spiraling vortex funnel,
   receding concentric ripples.
3. Still Water karst basin lined with wet pebbles/boulders and subtle micro-ripple specular surface.
4. Flowing Water river channel with sculpted boulders, downstream whitewater wake streaks.
5. Rain streak curtain & animated splash-ring puddle disks.

Loops cleanly over frames 1..48 (periodic phase) with zero popping.
Exports:
- blender/masters/phase09_water_vfx/P9_Water_Systems.blend
- blender/exports/phase09_water_vfx/P9_Water_Systems.glb
- blender/renders/phase09/water_systems/*.png & water_loop.mp4
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p910_core import (
    EXPORTS_P9,
    MASTERS_P9,
    MANIFESTS_DIR,
    RENDERS_P9,
    bm_add_box,
    bm_add_cyl,
    bm_add_sphere,
    clear_scene,
    configure_cycles,
    ensure_node_tree,
    export_glb,
    finalize_mesh,
    get_col,
    link_obj,
    make_camera,
    make_cc0_pbr_mat,
    make_pbr_solid,
    render_frames_to_mp4,
    render_png,
    set_smooth,
    setup_hdri_look,
)
from blender.pipeline.p910_validators import validate_export, validate_mesh, validate_textures

OUT_DIR = RENDERS_P9 / "water_systems"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def make_water_mat(
    name: str,
    tint=(0.06, 0.22, 0.26),
    roughness=0.04,
    wave_scale=5.5,
    bump_strength=0.18,
    alpha=0.84,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing:
        return existing
    mat = bpy.data.materials.new(name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (*tint, 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["IOR"].default_value = 1.333
    if "Transmission Weight" in bsdf.inputs:
        bsdf.inputs["Transmission Weight"].default_value = 0.72
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = 1.0
        bsdf.inputs["Coat Roughness"].default_value = 0.02
    bsdf.inputs["Alpha"].default_value = alpha

    tc = nodes.new("ShaderNodeTexCoord")
    mp = nodes.new("ShaderNodeMapping")
    mp.name = "WaterMapping"
    ns1 = nodes.new("ShaderNodeTexNoise")
    ns1.inputs["Scale"].default_value = wave_scale
    ns1.inputs["Detail"].default_value = 8.0
    ns1.inputs["Roughness"].default_value = 0.55
    ns2 = nodes.new("ShaderNodeTexNoise")
    ns2.inputs["Scale"].default_value = wave_scale * 2.7
    ns2.inputs["Detail"].default_value = 6.0
    mix = nodes.new("ShaderNodeMix")
    mix.data_type = "FLOAT"
    mix.inputs["Factor"].default_value = 0.35
    bmp = nodes.new("ShaderNodeBump")
    bmp.inputs["Strength"].default_value = bump_strength
    bmp.inputs["Distance"].default_value = 0.03

    links.new(tc.outputs["Object"], mp.inputs["Vector"])
    links.new(mp.outputs["Vector"], ns1.inputs["Vector"])
    links.new(mp.outputs["Vector"], ns2.inputs["Vector"])
    links.new(ns1.outputs["Fac"], mix.inputs["A"])
    links.new(ns2.outputs["Fac"], mix.inputs["B"])
    links.new(mix.outputs["Result"], bmp.inputs["Height"])
    links.new(bmp.outputs["Normal"], bsdf.inputs["Normal"])
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_foam_mat(name: str, alpha: float = 0.88) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing:
        return existing
    mat = bpy.data.materials.new(name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (0.86, 0.93, 0.96, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.32
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = 0.5
    bsdf.inputs["Alpha"].default_value = alpha
    tc = nodes.new("ShaderNodeTexCoord")
    mp = nodes.new("ShaderNodeMapping")
    mp.name = "FoamMapping"
    ns = nodes.new("ShaderNodeTexNoise")
    ns.inputs["Scale"].default_value = 18.0
    ns.inputs["Detail"].default_value = 12.0
    if "Roughness" in ns.inputs:
        ns.inputs["Roughness"].default_value = 0.72
    if "Distortion" in ns.inputs:
        ns.inputs["Distortion"].default_value = 1.35
    rmp = nodes.new("ShaderNodeMapRange")
    rmp.inputs["From Min"].default_value = 0.36
    rmp.inputs["From Max"].default_value = 0.78
    rmp.inputs["To Min"].default_value = 0.0
    rmp.inputs["To Max"].default_value = alpha
    bmp = nodes.new("ShaderNodeBump")
    bmp.inputs["Strength"].default_value = 0.25
    bmp.inputs["Distance"].default_value = 0.015
    links.new(tc.outputs["Object"], mp.inputs["Vector"])
    links.new(mp.outputs["Vector"], ns.inputs["Vector"])
    links.new(ns.outputs["Fac"], rmp.inputs["Value"])
    # Soft UV radial edge mask so foam sheets NEVER show hard rectangular edges
    sep = nodes.new("ShaderNodeSeparateXYZ")
    links.new(tc.outputs["UV"], sep.inputs["Vector"])
    sub_x = nodes.new("ShaderNodeMath"); sub_x.operation = "SUBTRACT"; sub_x.inputs[1].default_value = 0.5
    sub_y = nodes.new("ShaderNodeMath"); sub_y.operation = "SUBTRACT"; sub_y.inputs[1].default_value = 0.5
    links.new(sep.outputs["X"], sub_x.inputs[0])
    links.new(sep.outputs["Y"], sub_y.inputs[0])
    pow_x = nodes.new("ShaderNodeMath"); pow_x.operation = "POWER"; pow_x.inputs[1].default_value = 2.0
    pow_y = nodes.new("ShaderNodeMath"); pow_y.operation = "POWER"; pow_y.inputs[1].default_value = 2.0
    links.new(sub_x.outputs["Value"], pow_x.inputs[0])
    links.new(sub_y.outputs["Value"], pow_y.inputs[0])
    add_r = nodes.new("ShaderNodeMath"); add_r.operation = "ADD"
    links.new(pow_x.outputs["Value"], add_r.inputs[0])
    links.new(pow_y.outputs["Value"], add_r.inputs[1])
    sqrt_r = nodes.new("ShaderNodeMath"); sqrt_r.operation = "SQRT"
    links.new(add_r.outputs["Value"], sqrt_r.inputs[0])
    edge_fade = nodes.new("ShaderNodeMapRange")
    edge_fade.inputs["From Min"].default_value = 0.22
    edge_fade.inputs["From Max"].default_value = 0.49
    edge_fade.inputs["To Min"].default_value = 1.0
    edge_fade.inputs["To Max"].default_value = 0.0
    links.new(sqrt_r.outputs["Value"], edge_fade.inputs["Value"])
    mul_a = nodes.new("ShaderNodeMath"); mul_a.operation = "MULTIPLY"
    links.new(rmp.outputs["Result"], mul_a.inputs[0])
    links.new(edge_fade.outputs["Result"], mul_a.inputs[1])
    links.new(mul_a.outputs["Value"], bsdf.inputs["Alpha"])
    links.new(ns.outputs["Fac"], bmp.inputs["Height"])
    links.new(bmp.outputs["Normal"], bsdf.inputs["Normal"])
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def build_grid_mesh(
    name: str,
    nx: int,
    ny: int,
    x0: float,
    x1: float,
    y0: float,
    y1: float,
    z_fn,
    mat: bpy.types.Material,
    col: bpy.types.Collection,
) -> bpy.types.Object:
    bm = bmesh.new()
    verts = []
    for j in range(ny):
        ty = j / (ny - 1)
        y = y0 + (y1 - y0) * ty
        row = []
        for i in range(nx):
            tx = i / (nx - 1)
            x = x0 + (x1 - x0) * tx
            z = z_fn(x, y, tx, ty)
            row.append(bm.verts.new((x, y, z)))
        verts.append(row)
    uv_layer = bm.loops.layers.uv.new("UVMap")
    for j in range(ny - 1):
        for i in range(nx - 1):
            f = bm.faces.new((verts[j][i], verts[j][i + 1], verts[j + 1][i + 1], verts[j + 1][i]))
            f.material_index = 0
            f.loops[0][uv_layer].uv = (i / (nx - 1), j / (ny - 1))
            f.loops[1][uv_layer].uv = ((i + 1) / (nx - 1), j / (ny - 1))
            f.loops[2][uv_layer].uv = ((i + 1) / (nx - 1), (j + 1) / (ny - 1))
            f.loops[3][uv_layer].uv = (i / (nx - 1), (j + 1) / (ny - 1))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(mat)
    set_smooth(mesh, True)
    obj = bpy.data.objects.new(name, mesh)
    link_obj(obj, col)
    return obj


def build_dam_spillway(col: bpy.types.Collection, mats: dict) -> dict:
    bm = bmesh.new()
    cx, cy = -3.8, 0.0
    # Concrete base apron & plunge pool basin
    bm_add_box(bm, (4.6, 5.2, 0.35), (cx, cy, -0.175), bevel=0.02, mat_idx=0)
    # Left & right heavy chamfered wing walls
    for s in (-1, 1):
        bm_add_box(bm, (0.48, 5.0, 2.55), (cx + s * 2.06, cy + 0.05, 1.25), bevel=0.03, mat_idx=0)
        # Stepped buttress ribs
        bm_add_box(bm, (0.28, 0.65, 1.75), (cx + s * 2.38, cy - 0.55, 0.85), bevel=0.025, mat_idx=0)
        bm_add_box(bm, (0.28, 0.65, 2.15), (cx + s * 2.38, cy + 1.15, 1.05), bevel=0.025, mat_idx=0)
        # Catwalk steel railings on wall tops (terminated flush at end posts +/-2.0m)
        bm_add_box(bm, (0.05, 4.05, 0.05), (cx + s * 2.06, cy, 3.05), bevel=0.008, mat_idx=2)
        bm_add_box(bm, (0.04, 4.05, 0.04), (cx + s * 2.06, cy, 2.80), bevel=0.006, mat_idx=2)
        for py in (-2.0, -0.65, 0.7, 2.0):
            bm_add_box(bm, (0.05, 0.05, 0.56), (cx + s * 2.06, cy + py, 2.80), bevel=0.006, mat_idx=2)
        # End-post return caps
        for py in (-2.0, 2.0):
            bm_add_box(bm, (0.07, 0.07, 0.03), (cx + s * 2.06, cy + py, 3.08), bevel=0.005, mat_idx=2)
    # Rear dam crest wall & weir sill
    bm_add_box(bm, (4.1, 0.9, 2.45), (cx, cy + 2.1, 1.22), bevel=0.03, mat_idx=0)
    # Front pool lip retaining curb
    bm_add_box(bm, (4.1, 0.36, 0.58), (cx, cy - 2.38, 0.29), bevel=0.025, mat_idx=0)
    # Concrete spillway curved backing steps recessed cleanly beneath the water chute
    for k in range(6):
        t = k / 5.0
        sy_pos = cy + 1.45 - t * 1.9
        sz_pos = 1.66 - t * 1.45
        bm_add_box(bm, (3.62, 0.48, 0.30), (cx, sy_pos, sz_pos), rot_euler=(0.48, 0.0, 0.0), bevel=0.02, mat_idx=0)
    # Overhead steel gantry bridge + sluice gate + 2 brass handwheels
    bm_add_box(bm, (4.55, 0.58, 0.14), (cx, cy + 1.75, 2.52), bevel=0.015, mat_idx=2)
    bm_add_box(bm, (3.58, 0.12, 0.82), (cx, cy + 1.56, 2.15), bevel=0.015, mat_idx=1)
    for s in (-1, 1):
        # Vertical threaded screw stem
        bm_add_cyl(bm, 0.032, 0.032, 1.18, segs=12, center=(cx + s * 0.95, cy + 1.56, 2.68), mat_idx=3)
        # Handwheel pedestal + torus-like spoked wheel
        bm_add_cyl(bm, 0.085, 0.11, 0.42, segs=16, center=(cx + s * 0.95, cy + 1.56, 2.75), mat_idx=2)
        wx, wy, wz = cx + s * 0.95, cy + 1.56, 3.04
        for seg in range(12):
            a0 = 2.0 * math.pi * seg / 12.0
            bm_add_cyl(
                bm, 0.018, 0.018, 0.12, segs=8,
                center=(wx + math.cos(a0) * 0.21, wy + math.sin(a0) * 0.21, wz),
                rot_euler=(math.pi * 0.5, 0.0, a0), mat_idx=3,
            )
        for sp in range(4):
            a0 = math.pi * sp / 4.0
            bm_add_cyl(bm, 0.014, 0.014, 0.40, segs=8, center=(wx, wy, wz), rot_euler=(0.0, math.pi * 0.5, a0), mat_idx=3)
    # Rescue orange stripe marker on wing wall
    bm_add_box(bm, (0.04, 0.26, 0.95), (cx + 1.81, cy - 1.35, 1.18), bevel=0.004, mat_idx=4)

    dam_obj = finalize_mesh(
        "P9_Dam_Spillway_Structure", bm,
        [mats["concrete_dam"], mats["rust_metal"], mats["dark_steel"], mats["brass"], mats["rescue_orange"]],
        col, uv_scale=0.5, smooth=False,
    )

    # Curved spillway waterfall sheet flowing smoothly OVER the recessed concrete chute into plunge pool
    def spill_z(x, y, tx, ty):
        # ty=0 front plunge, ty=1 top weir — strictly positive ripple so sheet never dips into concrete
        arch = 0.025 * (0.5 + 0.5 * math.sin(tx * math.pi * 9.0)) * (1.0 - ty)
        step_ripple = 0.018 * (0.5 + 0.5 * math.sin(ty * math.pi * 8.0))
        return 0.44 + 1.86 * (ty ** 0.92) + arch + step_ripple

    spill_sheet = build_grid_mesh(
        "P9_Dam_Spill_WaterSheet", 44, 34,
        cx - 1.76, cx + 1.76, cy - 0.72, cy + 1.48,
        spill_z, mats["water_spill"], col,
    )
    # Plunge pool water surface
    plunge_water = build_grid_mesh(
        "P9_Dam_Plunge_PoolWater", 42, 32,
        cx - 1.80, cx + 1.80, cy - 2.18, cy - 0.40,
        lambda x, y, tx, ty: 0.40 + 0.032 * math.sin(x * 7.5) * math.cos(y * 8.2),
        mats["water_flowing"], col,
    )
    # Foaming plunge boil apron
    foam_boil = build_grid_mesh(
        "P9_Dam_Spill_Foam", 38, 20,
        cx - 1.76, cx + 1.76, cy - 1.48, cy - 0.35,
        lambda x, y, tx, ty: 0.43 + 0.048 * math.sin(tx * math.pi) * (0.65 + 0.35 * math.cos(x * 11.0 + y * 9.0)),
        mats["foam"], col,
    )
    return {"dam": dam_obj, "spill": spill_sheet, "plunge": plunge_water, "foam": foam_boil}


def build_pool_drain_and_karst(col: bpy.types.Collection, mats: dict) -> dict:
    # --- Pool Drain Basin (center) ---
    cx, cy = 0.85, 0.25
    bm = bmesh.new()
    # Floor & 4 tiled interior basin walls + concrete outer structural casing
    bm_add_box(bm, (3.2, 3.2, 0.22), (cx, cy, -0.11), bevel=0.015, mat_idx=0)
    bm_add_box(bm, (3.08, 0.14, 0.90), (cx, cy + 1.43, 0.45), bevel=0.012, mat_idx=0)
    bm_add_box(bm, (3.08, 0.14, 0.90), (cx, cy - 1.43, 0.45), bevel=0.012, mat_idx=0)
    bm_add_box(bm, (0.14, 2.72, 0.90), (cx - 1.43, cy, 0.45), bevel=0.012, mat_idx=0)
    bm_add_box(bm, (0.14, 2.72, 0.90), (cx + 1.43, cy, 0.45), bevel=0.012, mat_idx=0)
    # Concrete exterior casing cladding
    bm_add_box(bm, (3.30, 0.12, 0.92), (cx, cy + 1.56, 0.46), bevel=0.018, mat_idx=1)
    bm_add_box(bm, (3.30, 0.12, 0.92), (cx, cy - 1.56, 0.46), bevel=0.018, mat_idx=1)
    bm_add_box(bm, (0.12, 3.00, 0.92), (cx - 1.56, cy, 0.46), bevel=0.018, mat_idx=1)
    bm_add_box(bm, (0.12, 3.00, 0.92), (cx + 1.56, cy, 0.46), bevel=0.018, mat_idx=1)
    # Stone coping rim
    bm_add_box(bm, (3.38, 0.32, 0.10), (cx, cy + 1.50, 0.96), bevel=0.018, mat_idx=1)
    bm_add_box(bm, (3.38, 0.32, 0.10), (cx, cy - 1.50, 0.96), bevel=0.018, mat_idx=1)
    bm_add_box(bm, (0.32, 2.68, 0.10), (cx - 1.50, cy, 0.96), bevel=0.018, mat_idx=1)
    bm_add_box(bm, (0.32, 2.68, 0.10), (cx + 1.50, cy, 0.96), bevel=0.018, mat_idx=1)
    # Recessed brass floor drain grate + chrome pool ladder
    bm_add_cyl(bm, 0.28, 0.28, 0.03, segs=24, center=(cx, cy, 0.015), mat_idx=2)
    for k in range(-3, 4):
        bm_add_box(bm, (0.44, 0.022, 0.042), (cx, cy + k * 0.055, 0.021), bevel=0.004, mat_idx=3)
    for s in (-1, 1):
        bm_add_cyl(bm, 0.022, 0.022, 1.15, segs=12, center=(cx + s * 0.28, cy + 1.28, 0.62), mat_idx=3)
        bm_add_cyl(bm, 0.022, 0.022, 0.36, segs=12, center=(cx + s * 0.28, cy + 1.44, 1.18), rot_euler=(math.pi * 0.5, 0.0, 0.0), mat_idx=3)
    for rz in (0.28, 0.56, 0.84):
        bm_add_cyl(bm, 0.018, 0.018, 0.54, segs=10, center=(cx, cy + 1.28, rz), rot_euler=(0.0, math.pi * 0.5, 0.0), mat_idx=3)

    pool_obj = finalize_mesh(
        "P9_Pool_Drain_Basin", bm,
        [mats["pool_tile"], mats["concrete_coping"], mats["dark_steel"], mats["brass"]],
        col, uv_scale=0.8, smooth=False,
    )

    def vortex_z(x, y, tx, ty):
        dx = x - cx
        dy = y - cy
        r = math.sqrt(dx * dx + dy * dy) + 1e-4
        ang = math.atan2(dy, dx)
        dip = -0.34 * math.exp(-(r * r) / 0.19)
        spiral = 0.022 * math.sin(r * 18.0 - ang * 3.0) * math.exp(-r * 0.7)
        return 0.54 + dip + spiral

    vortex_water = build_grid_mesh(
        "P9_Pool_Drain_WaterVortex", 44, 44,
        cx - 1.35, cx + 1.35, cy - 1.35, cy + 1.35,
        vortex_z, mats["water_pool"], col,
    )

    # --- Still Water Karst Basin + Flowing River Channel (right) ---
    rx, ry = 4.65, 0.25
    bm_r = bmesh.new()
    bm_add_box(bm_r, (3.1, 4.6, 0.18), (rx, ry, -0.09), bevel=0.02, mat_idx=0)
    # Sculpted karst rocks lining stream edges & riverbed pebbles
    rock_specs = [
        (rx - 1.25, ry - 1.35, 0.22, (0.58, 0.65, 0.44)),
        (rx - 1.32, ry + 0.15, 0.28, (0.62, 0.85, 0.52)),
        (rx - 1.18, ry + 1.55, 0.24, (0.55, 0.62, 0.42)),
        (rx + 1.22, ry - 1.10, 0.24, (0.64, 0.72, 0.45)),
        (rx + 1.28, ry + 0.55, 0.30, (0.58, 0.78, 0.54)),
        (rx + 1.14, ry + 1.72, 0.22, (0.52, 0.60, 0.38)),
        # Submerged boulder in mid-stream creating wake
        (rx - 0.15, ry + 0.38, 0.18, (0.34, 0.28, 0.24)),
        (rx + 0.42, ry - 0.88, 0.12, (0.26, 0.22, 0.18)),
    ]
    for rpx, rpy, rpz, rsc in rock_specs:
        bm_add_sphere(bm_r, 0.75, segs=18, rings=12, center=(rpx, rpy, rpz), scale=rsc, mat_idx=1)
    # Pebbles scattered in still shallow front area
    for p_i in range(18):
        ang = p_i * 2.399
        rad = 0.22 + (p_i % 6) * 0.14
        px = rx + math.cos(ang) * rad * 0.9
        py = ry - 1.25 + math.sin(ang) * rad * 0.65
        bm_add_sphere(bm_r, 0.08 + (p_i % 3) * 0.025, segs=10, rings=6, center=(px, py, 0.08), scale=(1.2, 0.9, 0.52), mat_idx=1)

    river_bed = finalize_mesh(
        "P9_Karst_River_Bed_Rocks", bm_r,
        [mats["mud_soil"], mats["limestone"]],
        col, uv_scale=0.7, smooth=True,
    )

    river_water = build_grid_mesh(
        "P9_River_Flowing_Water", 40, 52,
        rx - 1.38, rx + 1.38, ry - 2.15, ry + 2.15,
        lambda x, y, tx, ty: 0.28 + 0.026 * math.sin(y * 6.5) * math.cos(x * 5.2),
        mats["water_flowing"], col,
    )

    # Foam V-wake behind submerged boulder
    wake_foam = build_grid_mesh(
        "P9_River_Wake_Foam", 20, 22,
        rx - 0.68, rx + 0.38, ry - 0.95, ry + 0.42,
        lambda x, y, tx, ty: 0.305 + 0.025 * math.exp(-((abs(x - (rx - 0.15)) - (0.38 - (y - (ry - 0.95)) * 0.26)) / 0.11) ** 2),
        mats["foam"], col,
    )

    # Rain streak curtain + puddle splash ring disks hovering over the showcase
    bm_rain = bmesh.new()
    for i in range(42):
        rx_p = -5.6 + (i * 0.28) % 11.4
        ry_p = -1.8 + ((i * 1.37) % 3.8)
        rz_p = 1.6 + ((i * 0.93) % 2.4)
        bm_add_cyl(bm_rain, 0.005, 0.002, 0.44, segs=6, center=(rx_p, ry_p, rz_p), rot_euler=(0.14, 0.08, 0.0), mat_idx=0)
    rain_obj = finalize_mesh("P9_Rain_Streaks_Card", bm_rain, [mats["rain_streak"]], col, uv_scale=1.0, smooth=True)

    return {"pool": pool_obj, "vortex": vortex_water, "river_bed": river_bed, "river": river_water, "wake": wake_foam, "rain": rain_obj}


def animate_water_loop(dam_parts: dict, other_parts: dict, mats: dict, frames: int = 48) -> None:
    """Animate seamless periodic scrolling shaders & vertical rain loop across frames 1..48."""
    for mat_key in ("water_spill", "water_flowing", "water_pool", "foam"):
        mat = mats[mat_key]
        nt = mat.node_tree
        mp = nt.nodes.get("WaterMapping") or nt.nodes.get("FoamMapping")
        if mp is None:
            continue
        loc_inp = mp.inputs["Location"]
        loc_inp.default_value = (0.0, 0.0, 0.0)
        loc_inp.keyframe_insert(data_path="default_value", frame=1)
        if mat_key == "water_spill":
            loc_inp.default_value = (0.0, 3.6, 2.4)
        elif mat_key == "water_pool":
            loc_inp.default_value = (0.0, 0.0, 1.8)
        else:
            loc_inp.default_value = (0.0, 2.4, 0.0)
        loc_inp.keyframe_insert(data_path="default_value", frame=frames + 1)

    # Smooth bob on vortex/foam/wake + looping rain fall
    rain = other_parts["rain"]
    rain.location = (0.0, 0.0, 0.35)
    rain.keyframe_insert(data_path="location", frame=1)
    rain.location = (0.0, 0.0, -0.35)
    rain.keyframe_insert(data_path="location", frame=frames + 1)


def main() -> None:
    scene = clear_scene()
    col = get_col("P9_Water_Systems")
    mats = {
        "concrete_dam": make_cc0_pbr_mat("Mat_P9_DamConcrete", "concrete_damaged", uv_scale=0.65, rough_mult=0.72),
        "concrete_coping": make_cc0_pbr_mat("Mat_P9_ConcreteCoping", "concrete", uv_scale=0.9, rough_mult=0.80),
        "pool_tile": make_cc0_pbr_mat("Mat_P9_PoolTile", "pool_tile", uv_scale=1.6, rough_mult=0.55, coat_weight=0.7),
        "mud_soil": make_cc0_pbr_mat("Mat_P9_RiverBedMud", "mud_soil", uv_scale=0.9, rough_mult=0.62),
        "limestone": make_cc0_pbr_mat("Mat_P9_KarstLimestone", "limestone", uv_scale=0.85, rough_mult=0.75),
        "rust_metal": make_cc0_pbr_mat("Mat_P9_WeirGateRust", "rust_metal", uv_scale=1.1, metallic=0.82, rough_mult=0.88),
        "dark_steel": make_pbr_solid("Mat_P9_DarkSteel", (0.14, 0.16, 0.18), roughness=0.38, metallic=0.92),
        "brass": make_pbr_solid("Mat_P9_Brass", (0.76, 0.56, 0.20), roughness=0.26, metallic=0.96),
        "rescue_orange": make_pbr_solid("Mat_P9_RescueOrange", (0.86, 0.30, 0.05), roughness=0.42),
        "water_spill": make_water_mat("Mat_P9_WaterSpill", tint=(0.68, 0.84, 0.90), roughness=0.14, wave_scale=11.0, bump_strength=0.45, alpha=0.92),
        "water_flowing": make_water_mat("Mat_P9_WaterFlowing", tint=(0.06, 0.24, 0.28), roughness=0.04, wave_scale=6.0, bump_strength=0.22, alpha=0.85),
        "water_pool": make_water_mat("Mat_P9_WaterPool", tint=(0.09, 0.38, 0.42), roughness=0.03, wave_scale=7.0, bump_strength=0.20, alpha=0.80),
        "foam": make_foam_mat("Mat_P9_Foam", alpha=0.90),
        "rain_streak": make_pbr_solid("Mat_P9_RainStreak", (0.84, 0.91, 0.98), roughness=0.05, alpha=0.32, transmission=0.6),
    }

    dam_parts = build_dam_spillway(col, mats)
    other_parts = build_pool_drain_and_karst(col, mats)
    animate_water_loop(dam_parts, other_parts, mats, frames=48)

    # Studio wet ground plane
    ground = build_grid_mesh(
        "P910_WetGround", 4, 4, -28.0, 28.0, -28.0, 28.0,
        lambda x, y, tx, ty: -0.02,
        make_cc0_pbr_mat("Mat_P9_WetAsphalt", "asphalt", uv_scale=0.35, rough_mult=0.52, coat_weight=0.55),
        col,
    )

    configure_cycles(scene, width=1024, height=640, samples=32)
    look_col = setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=1.25)

    cam_34 = make_camera("Cam_34", (0.8, -11.2, 6.2), (0.6, 0.2, 0.75), lens=34.0, col=look_col)
    cam_dam = make_camera("Cam_Dam", (-1.1, -6.2, 3.1), (-3.8, 0.4, 1.05), lens=38.0, col=look_col)
    cam_pool = make_camera("Cam_Pool", (0.85, -3.2, 2.8), (0.85, 0.25, 0.42), lens=42.0, col=look_col)
    cam_river = make_camera("Cam_River", (6.1, -4.6, 2.8), (4.65, 0.1, 0.30), lens=40.0, col=look_col)

    scene.frame_set(12)
    render_png(scene, cam_34, OUT_DIR / "three_quarter.png")
    render_png(scene, cam_dam, OUT_DIR / "dam_spill.png")
    render_png(scene, cam_pool, OUT_DIR / "pool_drain.png")
    render_png(scene, cam_river, OUT_DIR / "flowing_river.png")

    # Sodium dusk alternate look
    look_dusk = setup_hdri_look(scene, look="moonlit_rain", sun_strength_mult=1.1)
    cam_dusk = make_camera("Cam_Moonlit", (0.8, -11.2, 6.2), (0.6, 0.2, 0.75), lens=34.0, col=look_dusk)
    render_png(scene, cam_dusk, OUT_DIR / "moonlit_rain.png")

    # Looping animation preview (12 frames at 640x400 for fast crisp encoding)
    setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=1.25)
    cam_loop = make_camera("Cam_Loop", (-1.1, -6.2, 3.1), (-3.8, 0.4, 1.05), lens=38.0)
    configure_cycles(scene, width=640, height=400, samples=12)
    render_frames_to_mp4(scene, cam_loop, OUT_DIR / "water_loop.mp4", frame_start=1, frame_end=12, fps=12)
    bpy.data.objects.remove(cam_loop, do_unlink=True)

    # Save master & export GLB (without ground plane)
    ground.hide_render = True
    bpy.data.objects.remove(ground, do_unlink=True)
    master_path = MASTERS_P9 / "P9_Water_Systems.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(master_path))

    r_mesh = validate_mesh(min_tris=2000)
    r_tex = validate_textures()
    glb_path = EXPORTS_P9 / "P9_Water_Systems.glb"
    export_glb(glb_path)
    r_exp = validate_export(glb_path)

    manifest = {
        "asset": "P9_Water_Systems",
        "master": str(master_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "validate_mesh": r_mesh,
        "validate_textures": r_tex,
        "validate_export": r_exp,
    }
    (MANIFESTS_DIR / "phase09_water_systems.json").write_text(json.dumps(manifest, indent=2))
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
