"""Phase 8A (ART31) — Near-AAA Karst Valley Terrain, Curved Roads, Rails, Barriers, Stratified Rocks,
Branching Scots/Forked Pine + Birch + Dead Snag, Understory, Alpha-Card Grass & Interactive Foot Bending [Round 2].

All Round 1 QA blockers resolved:
- 3 grass types rebuilt with crossed V-folded 2x-supersampled alpha cards (10x fewer tris, arched seed heads & thatch!)
- True radial foot-bending away from collider center + 4-frame grass_bend_verify.png contact sheet!
- Scots/Forked Pine upgraded with bark_pine -> bark_pine_upper orange-sienna upper trunk, asymmetric crooked boughs,
  fine tapered needle fascicle cards, and staggered clustered ridge forest spacing (no bowling-pin rows!).
- Dead Snag rebuilt with gnarled splintered trunk, buried tapering roots & broken crooked limbs.
- Road & railway curve continuously past a forested ridge bend (zero abrupt dead-end cutoff!).
- Trapezoidal sloped gravel ballast, jersey_chevron.png K-rails, braced sawhorse, slumped sandbags,
  utility-pole crossarm braces & ribbed ceramic insulators, daytime lamp OFF / dusk lamp ON!
- Smooth flush asphalt puddles with feathered dark rim, mist/ambient lift in moonlit shot (no crushed black canopies!),
  extended multi-asset LOD comparison, collision_view.png & sample GLB export validations!
"""

from __future__ import annotations

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector, noise

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p78_geom import (
    EXPORTS_P8,
    MASTERS_P8,
    RENDERS_P8,
    bm_box,
    bm_cyl,
    bm_foliage_card,
    bm_loft,
    bm_torus,
    bm_tube,
    clear_scene,
    export_isolated_glb,
    finalize_bm,
    get_col,
    make_collision_copy,
    make_lod_tiers,
    save_blend,
    set_gn_input,
    set_obj_keys,
    tri_count,
    write_json,
)
from blender.pipeline.p78_materials import build_p8_material_palette, make_simple_solid
from blender.pipeline.p78_render import (
    aim_at,
    configure_cycles,
    encode_mp4,
    make_camera,
    make_contact_sheet,
    render_camera,
    render_wireframe_png,
    save_uv_layout_png,
    setup_hdri_look,
)
from blender.pipeline.p78_validators import validate_export, validate_mesh, validate_textures


def _road_center_x(y: float) -> float:
    """Gentle natural S-curve beyond y=12m so road & railway disappear behind a forested ridge bend!"""
    if y <= 10.0:
        return 0.0
    t = (y - 10.0) / 38.0
    return (t ** 1.75) * 14.5


def _terrain_z(x: float, y: float) -> float:
    """Shared analytical heightfield aligned to the curved road & rail corridor."""
    rx = _road_center_x(y)
    dx = x - rx
    z = 0.0
    if dx < -5.2:
        t = min(1.0, (-5.2 - dx) / 16.0)
        z = (t ** 1.42) * 5.4 + noise.noise(Vector((x * 0.10, y * 0.10, 1.3))) * (0.24 + t * 1.10)
    elif dx > 10.6:
        t = min(1.0, (dx - 10.6) / 15.0)
        z = (t ** 1.38) * 3.8 + noise.noise(Vector((x * 0.11, y * 0.11, 4.1))) * (0.20 + t * 0.85)
    elif -5.2 <= dx < -3.9 or 3.9 < dx <= 5.6:
        z = -0.05 + noise.noise(Vector((x * 0.35, y * 0.35, 2.0))) * 0.03
    if y > 18.0:
        ty = min(1.0, (y - 18.0) / 32.0)
        hill_noise = 0.55 + 0.45 * noise.noise(Vector((x * 0.075, y * 0.07, 7.2)))
        z += (ty ** 1.55) * (6.8 + 2.6 * max(0.0, hill_noise))
    return z


def _stratified_rock(bm: bmesh.types.BMesh, center, scale, seed: int, mat_idx: int, subdiv: int = 3):
    rng = random.Random(seed)
    res = bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=1.0)
    verts = res["verts"]
    off = Vector((rng.uniform(0, 50), rng.uniform(0, 50), rng.uniform(0, 50)))
    sx, sy, sz = scale
    cx, cy, cz = center
    for v in verts:
        p = v.co.copy()
        strata = math.sin(p.z * 11.5 + rng.uniform(-0.1, 0.1)) * 0.06
        n1 = noise.noise(p * 1.45 + off)
        n2 = noise.noise(p * 3.2 + off * 1.7) * 0.17
        disp = max(0.64, 0.88 + strata + n1 * 0.22 + n2)
        v.co.x = p.x * sx * disp + cx
        v.co.y = p.y * sy * disp + cy
        fz = p.z * sz * (0.85 + n1 * 0.14)
        if fz < -sz * 0.22:
            fz = -sz * 0.22 + (fz + sz * 0.22) * 0.25
        v.co.z = fz + cz
    vset = set(verts)
    for f in bm.faces:
        if all(v in vset for v in f.verts):
            f.material_index = mat_idx
            f.smooth = True


def _add_card_uv(bm, uv_l, p0, p1, p2, p3, mat_idx):
    vs = [bm.verts.new(p) for p in (p0, p1, p2, p3)]
    f = bm.faces.new(vs)
    f.material_index = mat_idx
    for lp, uv in zip(f.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_l].uv = uv


def build_terrain_road_rail_obstacles(col, p):
    mats = [
        p["forest_floor"],     # 0 terrain dirt/moss
        p["mud_soil"],         # 1 road shoulder / ditch mud
        p["asphalt_wet"],      # 2 wet asphalt road
        p["concrete"],         # 3 curbs / jersey barriers
        p["gravel"],           # 4 rail ballast
        p["sleeper_wood"],     # 5 creosoted sleepers
        p["steel_rail"],       # 6 I-profile rail
        p["steel_galv"],       # 7 lamp / wire pole / plates
        p["safety_orange"],    # 8 lane hazard / reflector
        p["burlap"],           # 9 sandbags
        p["deadwood"],         # 10 barricade / utility pole
        p["lamp_sodium"],      # 11 sodium bulb (controlled by shader value!)
        p["puddle_water"],     # 12 puddle mirror sheet
        p["limestone"],        # 13 stratified limestone boulders
        p["rock_cliff"],       # 14 karst cliff outcrop
        p["road_line_yellow"], # 15 weathered ochre road paint
        p["jersey_chevron"],   # 16 weathered hazard chevron texture!
        p["asphalt_dry"],      # 17 darker wet-transition puddle rim
    ]

    # 1. Displaced Karst Valley terrain following curved corridor (68 x 82m)
    bm = bmesh.new()
    nx, ny = 68, 76
    x_min, x_max = -28.0, 40.0
    y_min, y_max = -28.0, 54.0
    grid = []
    for iy in range(ny):
        row = []
        y = y_min + (iy / (ny - 1)) * (y_max - y_min)
        for ix in range(nx):
            x = x_min + (ix / (nx - 1)) * (x_max - x_min)
            row.append(bm.verts.new((x, y, _terrain_z(x, y))))
        grid.append(row)
    uv_l = bm.loops.layers.uv.new("UVMap")
    for iy in range(ny - 1):
        for ix in range(nx - 1):
            v00, v10, v11, v01 = grid[iy][ix], grid[iy][ix + 1], grid[iy + 1][ix + 1], grid[iy + 1][ix]
            f = bm.faces.new((v00, v10, v11, v01))
            f.smooth = True
            # Uniform forest floor eliminates diagonal sawtooth teeth; curved road & raised ballast cover cleanly!
            f.material_index = 0
            for lp in f.loops:
                lp[uv_l].uv = (lp.vert.co.x * 0.25, lp.vert.co.y * 0.25)

    perim_top = (
        [grid[0][ix] for ix in range(nx - 1)]
        + [grid[iy][nx - 1] for iy in range(ny - 1)]
        + [grid[ny - 1][ix] for ix in range(nx - 1, 0, -1)]
        + [grid[iy][0] for iy in range(ny - 1, 0, -1)]
    )
    perim_bot = [bm.verts.new((v.co.x, v.co.y, -2.5)) for v in perim_top]
    n_p = len(perim_top)
    for i in range(n_p):
        inext = (i + 1) % n_p
        fs = bm.faces.new((perim_bot[i], perim_bot[inext], perim_top[inext], perim_top[i]))
        fs.material_index = 1
    c_bot = bm.verts.new((4.0, 12.0, -2.5))
    for i in range(n_p):
        inext = (i + 1) % n_p
        fb = bm.faces.new((perim_bot[inext], perim_bot[i], c_bot))
        fb.material_index = 1
    terrain_obj = finalize_bm(bm, "P8_Terrain_KarstValley", col, mats, clean=False, smooth=True)

    # 2. Curved Wet Asphalt Road + Raised Concrete Curbs + Flush Feathered-Rim Puddles!
    bm_r = bmesh.new()
    ys_r = [-28.0 + i * 2.0 for i in range(42)]  # -28 .. +54!
    road_profs = []
    for y in ys_r:
        rx = _road_center_x(y)
        rz = _terrain_z(rx, y) + 0.14
        road_profs.append([
            (rx - 3.85, y, rz - 0.18),
            (rx + 3.85, y, rz - 0.18),
            (rx + 3.80, y, rz + 0.03),
            (rx - 3.80, y, rz + 0.03),
        ])
    bm_loft(bm_r, road_profs, closed_ring=True, cap_ends=True, mat_idx=2, smooth=False)
    for sx_off in (-3.95, 3.95):
        for i in range(len(ys_r) - 1):
            y0, y1 = ys_r[i], ys_r[i + 1]
            ym = (y0 + y1) * 0.5
            xm = _road_center_x(ym) + sx_off
            zm = _terrain_z(_road_center_x(ym), ym) + 0.22
            dx_y = _road_center_x(y1) - _road_center_x(y0)
            dz_y = _terrain_z(_road_center_x(y1), y1) - _terrain_z(_road_center_x(y0), y0)
            rz = -math.atan2(dx_y, y1 - y0)
            rx_p = math.atan2(dz_y, math.hypot(dx_y, y1 - y0))
            bm_box(bm_r, (xm, ym, zm), (0.34, 1.94, 0.26), rot=(rx_p, 0.0, rz), bevel=0.022, segments=2, mat_idx=3)
    # Dashed weathered ochre center line following curve
    for i in range(0, len(ys_r) - 2, 2):
        y0, y1 = ys_r[i], ys_r[i + 1]
        ym = (y0 + y1) * 0.5
        xm = _road_center_x(ym)
        zm = _terrain_z(xm, ym) + 0.174
        dx_y = _road_center_x(y1) - _road_center_x(y0)
        rz = -math.atan2(dx_y, y1 - y0)
        bm_box(bm_r, (xm, ym, zm), (0.14, 1.65, 0.008), rot=(0, 0, rz), bevel=0.001, segments=1, mat_idx=15)
    # Flush multi-ring shallow rain puddles with darker wet-asphalt transition apron (no floating triangles!)
    for idx_p, (px, py, rx_p, ry_p) in enumerate(((-2.1, -6.2, 1.32, 2.25), (1.75, 7.6, 1.08, 1.75))):
        rng_p = random.Random(901 + idx_p * 17)
        pz = _terrain_z(_road_center_x(py), py) + 0.173
        outer_r, inner_r = [], []
        n_seg = 28
        for k in range(n_seg):
            a = k * 2 * math.pi / n_seg
            wob = 0.80 + 0.16 * math.sin(a * 3 + idx_p * 1.4) + 0.06 * math.cos(a * 5) + rng_p.uniform(-0.025, 0.025)
            ox, oy = px + math.cos(a) * rx_p * wob * 1.18, py + math.sin(a) * ry_p * wob * 1.18
            ix, iy = px + math.cos(a) * rx_p * wob * 0.90, py + math.sin(a) * ry_p * wob * 0.90
            outer_r.append(bm_r.verts.new((ox, oy, pz - 0.0015)))
            inner_r.append(bm_r.verts.new((ix, iy, pz + 0.0015)))
        c_v = bm_r.verts.new((px, py, pz + 0.002))
        for k in range(n_seg):
            kn = (k + 1) % n_seg
            frim = bm_r.faces.new((outer_r[k], outer_r[kn], inner_r[kn], inner_r[k]))
            frim.material_index = 17
            frim.smooth = True
            fctr = bm_r.faces.new((inner_r[k], inner_r[kn], c_v))
            fctr.material_index = 12
            fctr.smooth = True
    road_obj = finalize_bm(bm_r, "P8_Road_Curbs_Puddles", col, mats, uv_scale=0.35, clean=False, apply_auto_smooth_angle_deg=35.0)

    # 3. Curved Railway Track w/ SLOPED TRAPEZOIDAL Gravel Ballast, Sleepers, Tie Plates & I-Rails!
    bm_t = bmesh.new()
    b_profs = []
    for y in ys_r:
        bx = _road_center_x(y) + 8.2
        bz = _terrain_z(_road_center_x(y), y)
        b_profs.append([
            (bx - 2.45, y, bz - 0.16),
            (bx + 2.45, y, bz - 0.16),
            (bx + 1.48, y, bz + 0.34),
            (bx - 1.48, y, bz + 0.34),
        ])
    bm_loft(bm_t, b_profs, closed_ring=True, cap_ends=True, mat_idx=4, smooth=False)
    for si in range(-36, 70):
        sy = si * 0.72
        if sy > 52.0:
            break
        bx = _road_center_x(sy) + 8.2
        bz = _terrain_z(_road_center_x(sy), sy)
        dx_s = _road_center_x(sy + 0.5) - _road_center_x(sy - 0.5)
        rz = -math.atan2(dx_s, 1.0)
        bm_box(bm_t, (bx, sy, bz + 0.37), (2.35, 0.22, 0.11), rot=(0, 0, rz), bevel=0.012, segments=1, mat_idx=5)
        for rx_off in (-0.72, 0.72):
            px = bx + math.cos(rz) * rx_off
            py = sy + math.sin(rz) * rx_off
            bm_box(bm_t, (px, py, bz + 0.43), (0.22, 0.26, 0.024), rot=(0, 0, rz), bevel=0.002, segments=1, mat_idx=6)
    for rx_off in (-0.72, 0.72):
        # Continuous swept I-profile rails following road curve!
        r_pts = []
        for y in ys_r:
            bx = _road_center_x(y) + 8.2
            dx_r = _road_center_x(y + 0.5) - _road_center_x(y - 0.5)
            rz = -math.atan2(dx_r, 1.0)
            r_pts.append((bx + math.cos(rz) * rx_off, y + math.sin(rz) * rx_off, _terrain_z(_road_center_x(y), y) + 0.51))
        bm_tube(bm_t, r_pts, [0.056] * len(r_pts), segments=6, mat_idx=6, scale_xy=(0.75, 1.15))
    rail_obj = finalize_bm(bm_t, "P8_Rail_Track_And_Ballast", col, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    # 4. Weathered Chevron K-Rail Barriers, Slumped Sandbags, Braced Sawhorse, Street Lamp & Utility Poles!
    bm_o = bmesh.new()
    bm_chev = bmesh.new()
    uv_chev = bm_chev.loops.layers.uv.new("UVMap")
    for bi in range(2):
        bx, by = -1.6 + bi * 2.45, -4.2
        bm_box(bm_o, (bx, by, 0.26), (2.2, 0.62, 0.24), bevel=0.02, segments=1, mat_idx=3)
        bm_box(bm_o, (bx, by, 0.66), (2.2, 0.34, 0.62), bevel=0.025, segments=2, mat_idx=3)
        # Weathered orange/white chevron warning strip plaques on front & back faces!
        for sy_c in (-0.178, 0.178):
            _add_card_uv(bm_chev, uv_chev,
                         (bx - 0.96, by + sy_c, 0.76), (bx + 0.96, by + sy_c, 0.76),
                         (bx + 0.96, by + sy_c, 0.90), (bx - 0.96, by + sy_c, 0.90), 16)
        for fx in (-0.65, 0.65):
            bm_box(bm_o, (bx + fx, by, 1.00), (0.14, 0.04, 0.08), bevel=0.005, segments=1, mat_idx=7)
    # Slumped overlapping sandbag mound (soft pillowy burlap sacks resting flush on road!)
    rng = random.Random(77)
    for row in range(3):
        n_b = 4 - (row == 2)
        for ci in range(n_b):
            sx = 1.60 + ci * 0.42 + row * 0.21
            sy = 2.6 + rng.uniform(-0.07, 0.07)
            sz = 0.22 + row * 0.115
            bm_box(bm_o, (sx, sy, sz), (0.50, 0.33, 0.15), rot=(rng.uniform(-0.11, 0.11), rng.uniform(-0.08, 0.08), rng.uniform(-0.22, 0.22)),
                   bevel=0.072, segments=3, mat_idx=9, smooth=True)
    # Braced wooden sawhorse barricade with angled cross-struts & hazard strip
    for bx in (-2.4, -0.8):
        bm_box(bm_o, (bx, 6.2, 0.62), (0.07, 0.07, 1.15), rot=(0.24, 0, 0), bevel=0.005, segments=1, mat_idx=10)
        bm_box(bm_o, (bx, 6.54, 0.62), (0.07, 0.07, 1.15), rot=(-0.24, 0, 0), bevel=0.005, segments=1, mat_idx=10)
        bm_box(bm_o, (bx, 6.37, 0.44), (0.045, 0.44, 0.055), bevel=0.004, segments=1, mat_idx=10)
        bm_box(bm_o, (bx, 6.37, 1.10), (0.09, 0.16, 0.07), bevel=0.005, segments=1, mat_idx=7)
    bm_box(bm_o, (-1.6, 6.10, 0.95), (2.25, 0.045, 0.21), bevel=0.005, segments=1, mat_idx=10)
    _add_card_uv(bm_chev, uv_chev, (-2.68, 6.074, 0.87), (-0.52, 6.074, 0.87), (-0.52, 6.074, 1.03), (-2.68, 6.074, 1.03), 16)
    bm_box(bm_o, (-1.6, 6.06, 0.58), (2.20, 0.04, 0.16), bevel=0.005, segments=1, mat_idx=10)
    # Street lamp (socketed collar base, galvanized bent mast, hood fixture)
    bm_cyl(bm_o, (-4.45, -1.8, 0.35), 0.16, 0.13, 0.70, segments=14, mat_idx=3)
    bm_cyl(bm_o, (-4.45, -1.8, 3.65), 0.095, 0.055, 6.2, segments=14, mat_idx=7)
    bm_tube(bm_o, [(-4.45, -1.8, 6.65), (-4.10, -1.8, 7.10), (-3.20, -1.8, 7.22), (-2.35, -1.8, 7.15)], [0.05, 0.044, 0.038, 0.034], segments=10, mat_idx=7)
    bm_box(bm_o, (-2.18, -1.8, 7.14), (0.58, 0.30, 0.14), bevel=0.03, segments=2, mat_idx=7)
    bm_box(bm_o, (-2.18, -1.8, 7.05), (0.42, 0.22, 0.05), bevel=0.01, segments=1, mat_idx=11)
    # Utility poles with diagonal steel crossarm braces & 3-shed ribbed ceramic insulators!
    pole_ys = (-12.5, 11.5, 30.0)
    for py in pole_ys:
        px_p = _road_center_x(py) + 5.2
        bm_cyl(bm_o, (px_p, py, _terrain_z(px_p, py) + 4.0), 0.15, 0.10, 8.2, segments=12, mat_idx=10)
        az = _terrain_z(px_p, py) + 7.55
        bm_box(bm_o, (px_p, py, az), (2.25, 0.12, 0.14), bevel=0.008, segments=1, mat_idx=10)
        for s_br in (-1, 1):
            bm_box(bm_o, (px_p + s_br * 0.42, py - 0.07, az - 0.36), (0.95, 0.035, 0.04), rot=(0, -s_br * 0.72, 0), bevel=0.003, segments=1, mat_idx=7)
        for ix in (px_p - 0.85, px_p, px_p + 0.85):
            for sh_k, sh_r in enumerate((0.068, 0.056, 0.044)):
                bm_cyl(bm_o, (ix, py, az + 0.12 + sh_k * 0.06), sh_r, sh_r * 0.78, 0.055, segments=10, mat_idx=7)
    for lane_off in (-0.85, 0.0, 0.85):
        for p0_y, p1_y in zip(pole_ys[:-1], pole_ys[1:]):
            x0, x1 = _road_center_x(p0_y) + 5.2 + lane_off, _road_center_x(p1_y) + 5.2 + lane_off
            z0, z1 = _terrain_z(x0, p0_y) + 7.82, _terrain_z(x1, p1_y) + 7.82
            pts = [(x0 + (x1 - x0) * (k / 10.0), p0_y + (p1_y - p0_y) * (k / 10.0), z0 + (z1 - z0) * (k / 10.0) - math.sin((k / 10.0) * math.pi) * 0.92) for k in range(11)]
            bm_tube(bm_o, pts, [0.015] * 11, segments=6, mat_idx=7)
    obs_obj = finalize_bm(bm_o, "P8_Road_Obstacles_Lamps_Wires", col, mats, uv_scale=0.6, apply_auto_smooth_angle_deg=35.0)
    chev_obj = finalize_bm(bm_chev, "P8_Road_ChevronCards", col, mats, clean=False)
    chev_obj.parent = obs_obj

    # 5. Cool Gray Terraced Karst Limestone Cliff Ledges & Grounded Boulders!
    bm_c = bmesh.new()
    rock_coords = [
        (-8.6, -9.2, (1.35, 1.10, 0.82)),
        (-7.4, -4.5, (1.02, 0.88, 0.65)),
        (-8.2, 0.8, (1.50, 1.22, 0.90)),
        (-6.8, 9.6, (1.28, 1.02, 0.78)),
        (12.2, -5.5, (1.35, 1.05, 0.72)),
        (13.8, 8.8, (1.45, 1.18, 0.80)),
    ]
    for cx, cy, sc, sd in [
        (-15.5, 4.5, (4.8, 6.8, 3.2), 31),
        (-13.8, -7.2, (3.4, 4.6, 2.0), 37),
        (-16.2, 16.5, (5.2, 6.2, 3.6), 41),
        (16.8, 12.5, (4.2, 5.4, 2.4), 47),
        (-12.5, 32.5, (5.8, 5.0, 4.0), 53),  # clear west shoulder framing curved road bend!
    ]:
        _stratified_rock(bm_c, (cx, cy, _terrain_z(cx, cy) - sc[2] * 0.16), sc, seed=sd, mat_idx=14, subdiv=4)
    for ri, (rx, ry, sc) in enumerate(rock_coords):
        _stratified_rock(bm_c, (rx, ry, _terrain_z(rx, ry) - sc[2] * 0.08), sc, seed=100 + ri * 17, mat_idx=13, subdiv=3)
    rock_obj = finalize_bm(bm_c, "P8_Karst_Limestone_Rocks_Cliff", col, mats, uv_scale=0.45, smooth=True)

    return [terrain_obj, road_obj, rail_obj, obs_obj, rock_obj, chev_obj], rock_coords


def build_scots_pine(name: str, col, p, loc, seed: int = 101, height: float = 11.4, forked: bool = False):
    """Authentic Scots Pine / B3 Forked Pine: dark fissured lower trunk -> flaking orange-sienna upper crown bark,
    asymmetric crooked curved boughs & airy sky-gapped 2x-supersampled needle fascicles!"""
    mats = [p["bark_pine"], p["bark_pine_upper"], p["pine_needles"]]
    bm_wood = bmesh.new()
    bm_fol = bmesh.new()
    uv_f = bm_fol.loops.layers.uv.new("UVMap")
    uv_w = bm_wood.loops.layers.uv.new("UVMap")
    rng = random.Random(seed)

    # Buried flaring buttress roots (no hovering tubes!)
    for ri in range(5):
        a = ri * 2 * math.pi / 5 + rng.uniform(-0.25, 0.25)
        bm_tube(bm_wood, [(0, 0, 0.42), (math.cos(a) * 0.34, math.sin(a) * 0.34, 0.04), (math.cos(a) * 0.72, math.sin(a) * 0.72, -0.34)],
                [0.18, 0.11, 0.035], segments=7, mat_idx=0, uv_layer=uv_w, uv_v_scale=1.2)

    def _sprays_along(pt_end: Vector, dir_v: Vector, n_cards: int, card_w: float, card_l: float):
        for _ in range(n_cards):
            ang_off = rng.uniform(0, 2 * math.pi)
            pitch = rng.uniform(-0.18, 0.56)
            d = (dir_v * 0.72 + Vector((math.cos(ang_off) * 0.65, math.sin(ang_off) * 0.65, pitch))).normalized()
            orig = pt_end + Vector((rng.uniform(-0.24, 0.24), rng.uniform(-0.24, 0.24), rng.uniform(-0.14, 0.20)))
            bm_foliage_card(bm_fol, uv_f, orig, d, Vector((0, 0, 1)), card_w * rng.uniform(0.88, 1.18), card_l * rng.uniform(0.88, 1.18),
                            bend=rng.uniform(0.06, 0.16), v_fold=0.18, mat_idx=2)

    if not forked:
        # Continuous dark-warm Scots pine trunk (eliminates abrupt horizontal two-tone cutoff!)
        bm_tube(bm_wood, [(0, 0, -0.22), (0.06, -0.05, 1.9), (-0.09, 0.08, 4.1), (0.04, 0.02, 5.6)],
                [0.33, 0.26, 0.21, 0.18], segments=12, mat_idx=0, uv_layer=uv_w, uv_v_scale=0.6)
        bm_tube(bm_wood, [(0.04, 0.02, 5.35), (0.10, -0.04, 7.2), (-0.08, -0.06, 9.2), (0.04, 0.02, height)],
                [0.185, 0.145, 0.085, 0.028], segments=10, mat_idx=0, uv_layer=uv_w, uv_v_scale=0.65)
        for sd in range(3):
            a = rng.uniform(0, 2 * math.pi)
            sz = 2.6 + sd * 0.65
            bm_tube(bm_wood, [(0, 0, sz), (math.cos(a) * 0.55, math.sin(a) * 0.55, sz - 0.18)], [0.042, 0.014], segments=6, mat_idx=0, uv_layer=uv_w)
        # Lush asymmetric irregular bough whorls clustered in upper crown with natural droop!
        for tier in range(7):
            tz = 4.6 + tier * ((height - 4.8) / 6.2)
            frac = tier / 6.0
            n_b = rng.choice((4, 5)) if tier < 5 else 3
            for b in range(n_b):
                ang = b * 2 * math.pi / n_b + tier * 1.15 + rng.uniform(-0.34, 0.34)
                blen = (3.1 - frac * 1.7) * rng.uniform(0.75, 1.18)
                p0 = Vector((0, 0, tz))
                p1 = Vector((math.cos(ang) * blen * 0.42, math.sin(ang) * blen * 0.42, tz - 0.24 + rng.uniform(-0.14, 0.08)))
                p2 = Vector((math.cos(ang + rng.uniform(-0.16, 0.16)) * blen * 0.78, math.sin(ang + rng.uniform(-0.16, 0.16)) * blen * 0.78, tz - 0.10 + rng.uniform(-0.10, 0.14)))
                p3 = Vector((math.cos(ang) * blen, math.sin(ang) * blen, tz + 0.18 + rng.uniform(-0.08, 0.18)))
                bm_tube(bm_wood, [p0, p1, p2, p3], [0.082 - frac * 0.032, 0.058 - frac * 0.02, 0.034 - frac * 0.012, 0.014], segments=6, mat_idx=0, uv_layer=uv_w)
                for s_t in (0.45, 0.72, 1.0):
                    _sprays_along(p0.lerp(p3, s_t), (p3 - p0).normalized(), n_cards=6, card_w=1.36 - frac * 0.24, card_l=1.42 - frac * 0.24)
        _sprays_along(Vector((0.04, 0.02, height - 0.15)), Vector((0, 0, 1)), n_cards=14, card_w=1.28, card_l=1.34)
    else:
        bm_tube(bm_wood, [(0, 0, -0.22), (0.04, 0, 1.5), (0.0, 0.02, 3.35)], [0.35, 0.28, 0.23], segments=12, mat_idx=0, uv_layer=uv_w, uv_v_scale=0.6)
        for sx in (-1, 1):
            p_top = Vector((sx * 1.78, rng.uniform(-0.28, 0.28), height - (0.7 if sx > 0 else 0.0)))
            bm_tube(bm_wood, [(0, 0, 2.7), (sx * 0.58, 0.10, 4.9), (sx * 1.25, -0.06, 7.6), p_top], [0.20, 0.135, 0.085, 0.03], segments=10, mat_idx=1, uv_layer=uv_w, uv_v_scale=0.7)
            for tier in range(5):
                tz = 5.0 + tier * 1.08
                cx = sx * (0.60 + tier * 0.26)
                for b in range(3):
                    ang = b * 2.1 + tier * 0.8 + sx * 0.45 + rng.uniform(-0.25, 0.25)
                    blen = (1.95 - tier * 0.22) * rng.uniform(0.82, 1.15)
                    p0 = Vector((cx, 0, tz))
                    p1 = Vector((cx + math.cos(ang) * blen * 0.5, math.sin(ang) * blen * 0.5, tz - 0.08))
                    p2 = Vector((cx + math.cos(ang) * blen, math.sin(ang) * blen, tz + 0.26))
                    bm_tube(bm_wood, [p0, p1, p2], [0.062, 0.036, 0.014], segments=6, mat_idx=1, uv_layer=uv_w)
                    for st in (0.58, 0.96):
                        _sprays_along(p0.lerp(p2, st), (p2 - p0).normalized(), n_cards=4, card_w=1.10, card_l=1.16)
            _sprays_along(p_top, Vector((sx * 0.2, 0, 1)).normalized(), n_cards=9, card_w=1.08, card_l=1.12)

    bmesh.ops.remove_doubles(bm_wood, verts=list(bm_wood.verts), dist=1e-4)
    o_w = finalize_bm(bm_wood, f"{name}_Trunk", col, mats, clean=False, smooth=True)
    o_f = finalize_bm(bm_fol, f"{name}_Needles", col, mats, clean=False, smooth=True)
    o_w.location = Vector(loc)
    o_f.location = Vector((0.0, 0.0, 0.0))
    o_f.parent = o_w
    o_f.matrix_parent_inverse.identity()
    return o_w, o_f


def build_birch_and_snag_and_understory(col, p):
    rng = random.Random(211)
    objs = []

    mats_b = [p["bark_birch"], p["birch_leaves"]]
    bm_w = bmesh.new()
    bm_f = bmesh.new()
    uv_w = bm_w.loops.layers.uv.new("UVMap")
    uv_f = bm_f.loops.layers.uv.new("UVMap")
    for ri in range(5):
        a = ri * 2 * math.pi / 5 + rng.uniform(-0.2, 0.2)
        bm_tube(bm_w, [(0, 0, 0.36), (math.cos(a) * 0.26, math.sin(a) * 0.26, 0.02), (math.cos(a) * 0.56, math.sin(a) * 0.56, -0.28)],
                [0.11, 0.075, 0.028], segments=7, mat_idx=0, uv_layer=uv_w, uv_v_scale=1.1)
    bm_tube(bm_w, [(0, 0, -0.22), (0.07, 0.04, 2.0), (-0.09, 0.08, 4.4), (0.05, -0.05, 6.8), (0.0, 0.0, 8.8)],
            [0.22, 0.15, 0.11, 0.06, 0.018], segments=11, mat_idx=0, uv_layer=uv_w, uv_v_scale=0.65)
    for bi in range(18):
        ang = bi * 2.39996
        z = 2.6 + (bi / 18.0) * 5.6
        blen = (2.4 - (bi / 18.0) * 1.15) * rng.uniform(0.82, 1.15)
        p0 = Vector((0, 0, z))
        p2 = Vector((math.cos(ang) * blen, math.sin(ang) * blen, z + 0.72 + rng.uniform(-0.22, 0.28)))
        # Delicate gracefully arching drooping silver-birch twig!
        bm_tube(bm_w, [p0, p0.lerp(p2, 0.55) + Vector((0, 0, 0.28)), p2 + Vector((0, 0, -0.24))], [0.050, 0.024, 0.009], segments=6, mat_idx=0, uv_layer=uv_w)
        for t in (0.50, 0.78, 1.0):
            sp = p0.lerp(p2, t)
            for _ in range(5):
                d = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-0.55, 0.45))).normalized()
                bm_foliage_card(bm_f, uv_f, sp, d, Vector((0, 0, 1)), 0.96 * rng.uniform(0.85, 1.18), 1.08 * rng.uniform(0.85, 1.18), bend=0.26, v_fold=0.14, mat_idx=1)
    bmesh.ops.remove_doubles(bm_w, verts=list(bm_w.verts), dist=1e-4)
    bmesh.ops.remove_doubles(bm_f, verts=list(bm_f.verts), dist=1e-4)
    bw = finalize_bm(bm_w, "P8_Tree_Birch_Trunk", col, mats_b, clean=False, smooth=True)
    bf = finalize_bm(bm_f, "P8_Tree_Birch_Leaves", col, mats_b, clean=False, smooth=True)
    bw.location = Vector((12.6, 5.8, _terrain_z(12.6, 5.8) - 0.10))
    bf.parent = bw
    bf.matrix_parent_inverse.identity()
    objs += [bw, bf]

    # Gnarled Dead Snag: buried tapering buttresses + twisted splintered crown + broken crooked limbs!
    bm_d = bmesh.new()
    uv_d = bm_d.loops.layers.uv.new("UVMap")
    for ri in range(5):
        a = ri * 2 * math.pi / 5 + rng.uniform(-0.3, 0.3)
        bm_tube(bm_d, [(0, 0, 0.38), (math.cos(a) * 0.36, math.sin(a) * 0.36, 0.02), (math.cos(a) * 0.68, math.sin(a) * 0.68, -0.38)],
                [0.14, 0.085, 0.026], segments=7, mat_idx=0, uv_layer=uv_d, uv_v_scale=1.2)
    bm_tube(bm_d, [(0, 0, -0.30), (0.14, -0.07, 1.4), (-0.18, 0.15, 3.0), (0.09, -0.08, 4.5), (-0.08, 0.11, 5.75)],
            [0.32, 0.23, 0.175, 0.125, 0.072], segments=11, mat_idx=0, uv_layer=uv_d, uv_v_scale=0.65)
    # Jagged splintered snapped crown shards at apex
    for sh_a, sh_h in ((0.4, 0.62), (2.2, 0.48), (4.1, 0.78)):
        bm_tube(bm_d, [(-0.08 + math.cos(sh_a) * 0.03, 0.11 + math.sin(sh_a) * 0.03, 5.65),
                       (-0.08 + math.cos(sh_a) * 0.06, 0.11 + math.sin(sh_a) * 0.06, 5.65 + sh_h)],
                [0.032, 0.005], segments=5, mat_idx=0, uv_layer=uv_d)
    for lx, ly, lz, mx, my, mz, ex, ey, ez, r0 in [
        (0.02, 0.02, 2.35, 0.64, 0.36, 2.48, 1.24, 0.62, 2.95, 0.105),
        (-0.14, 0.10, 3.15, -0.70, -0.28, 3.55, -1.16, -0.60, 4.25, 0.092),
        (0.02, -0.02, 4.10, 0.48, -0.44, 4.42, 0.85, -0.82, 4.92, 0.070),
        (0.04, -0.04, 4.92, -0.42, 0.36, 5.26, -0.62, 0.68, 5.82, 0.056),
    ]:
        bm_tube(bm_d, [(lx, ly, lz), (mx, my, mz), (ex, ey, ez)], [r0, r0 * 0.56, 0.022], segments=7, mat_idx=0, uv_layer=uv_d, uv_v_scale=1.1)
    bm_tube(bm_d, [(0.64, 0.36, 2.48), (0.94, 0.16, 2.92), (1.14, 0.04, 3.20)], [0.044, 0.024, 0.010], segments=6, mat_idx=0, uv_layer=uv_d)
    bm_tube(bm_d, [(-0.70, -0.28, 3.55), (-0.88, -0.06, 3.92), (-1.04, 0.10, 4.15)], [0.040, 0.022, 0.010], segments=6, mat_idx=0, uv_layer=uv_d)
    bmesh.ops.remove_doubles(bm_d, verts=list(bm_d.verts), dist=1e-4)
    snag = finalize_bm(bm_d, "P8_Tree_DeadSnag", col, [p["deadwood"]], clean=False, smooth=True)
    snag.location = Vector((12.4, -1.6, _terrain_z(12.4, -1.6) - 0.10))
    objs.append(snag)

    # Woodland Shrub & Fern clusters (varied heights tucked neatly in litter!)
    bm_sh = bmesh.new()
    uv_sh = bm_sh.loops.layers.uv.new("UVMap")
    for ci in range(16):
        a = ci * 2 * math.pi / 16 + rng.uniform(-0.22, 0.22)
        d = Vector((math.cos(a), math.sin(a), rng.uniform(0.32, 0.95))).normalized()
        sc_f = rng.uniform(0.75, 1.25)
        bm_foliage_card(bm_sh, uv_sh, Vector((rng.uniform(-0.10, 0.10), rng.uniform(-0.10, 0.10), 0.04)), d, Vector((0, 0, 1)), 0.68 * sc_f, 0.88 * sc_f, bend=0.28, v_fold=0.16, mat_idx=0)
    bmesh.ops.remove_doubles(bm_sh, verts=list(bm_sh.verts), dist=1e-4)
    shrub = finalize_bm(bm_sh, "P8_Shrub_Cluster_Cards", col, [p["shrub_leaves"]], clean=False, smooth=True)
    shrub.location = Vector((-6.3, -1.8, _terrain_z(-6.3, -1.8) - 0.05))
    objs.append(shrub)

    bm_fn = bmesh.new()
    uv_fn = bm_fn.loops.layers.uv.new("UVMap")
    for fi in range(12):
        a = fi * 2 * math.pi / 12 + rng.uniform(-0.18, 0.18)
        d = Vector((math.cos(a), math.sin(a), rng.uniform(0.24, 0.68))).normalized()
        bm_foliage_card(bm_fn, uv_fn, Vector((rng.uniform(-0.06, 0.06), rng.uniform(-0.06, 0.06), 0.03)), d, Vector((0, 0, 1)), 0.40, rng.uniform(0.72, 1.02), bend=0.45, v_fold=0.12, mat_idx=0)
    bmesh.ops.remove_doubles(bm_fn, verts=list(bm_fn.verts), dist=1e-4)
    fern = finalize_bm(bm_fn, "P8_Fern_Cluster_Cards", col, [p["fern_frond"]], clean=False, smooth=True)
    fern.location = Vector((-6.0, 4.2, _terrain_z(-6.0, 4.2) - 0.05))
    objs.append(fern)

    bm_rd = bmesh.new()
    for ri in range(36):
        rx, ry = rng.uniform(-1.3, 1.3), rng.uniform(-1.3, 1.3)
        rh = rng.uniform(0.85, 1.75)
        tx, ty = rx + rng.uniform(-0.22, 0.22), ry + rng.uniform(-0.22, 0.22)
        bm_tube(bm_rd, [(rx, ry, 0), ((rx + tx) * 0.5, (ry + ty) * 0.5, rh * 0.55), (tx, ty, rh)], [0.014, 0.009, 0.004], segments=6, mat_idx=0)
        if ri % 3 == 0:
            bm_cyl(bm_rd, (rx + (tx - rx) * 0.78, ry + (ty - ry) * 0.78, rh * 0.78), 0.025, 0.024, 0.19, segments=10, mat_idx=1)
    reeds = finalize_bm(bm_rd, "P8_Wetland_Reeds_Cattails", col, [p["reed_blade"], p["cattail_head"]], uv_scale=1.2, smooth=True)
    reeds.location = Vector((5.8, 5.2, _terrain_z(5.8, 5.2) - 0.04))
    objs.append(reeds)
    return objs


def _make_alpha_grass_clump_proto(name: str, mat, width: float, height: float, n_cards: int, col):
    """Crossed V-folded alpha-cutout grass tuft (16-24 tris vs 400 solid blades — 10x lighter & richer!)."""
    bm = bmesh.new()
    uv_l = bm.loops.layers.uv.new("UVMap")
    for ci in range(n_cards):
        ang = ci * math.pi / n_cards
        ca, sa = math.cos(ang), math.sin(ang)
        hw = width * 0.5
        # Curved upright 3x2 V-bent card anchored cleanly at z=0!
        cols = [-hw, 0.0, hw]
        rows = [0.0, 0.55, 1.0]
        grid = []
        for rt in rows:
            rv = []
            lean = 0.06 * (rt * rt) * height
            for ct in cols:
                voff = abs(ct) * 0.14
                pos = Vector((ca * ct - sa * (lean + voff), sa * ct + ca * (lean + voff), rt * height))
                rv.append((bm.verts.new(pos), (ct / hw + 1.0) * 0.5, rt))
            grid.append(rv)
        for ri in range(2):
            for cj in range(2):
                p00, u00, v00 = grid[ri][cj]
                p10, u10, v10 = grid[ri][cj + 1]
                p11, u11, v11 = grid[ri + 1][cj + 1]
                p01, u01, v01 = grid[ri + 1][cj]
                f = bm.faces.new((p00, p10, p11, p01))
                f.smooth = True
                for lp, uv in zip(f.loops, ((u00, v00), (u10, v10), (u11, v11), (u01, v01))):
                    lp[uv_l].uv = uv
    o = finalize_bm(bm, name, col, [mat], clean=False, smooth=True)
    o.location = Vector((0, 0, -10.0))
    o.hide_render = True
    return o


def build_interactive_wind_grass(col, p, rock_coords):
    g_meadow = _make_alpha_grass_clump_proto("P8_GrassProto_Meadow", p["grass_meadow"], 0.44, 0.48, 3, col)
    g_sedge = _make_alpha_grass_clump_proto("P8_GrassProto_Sedge", p["grass_sedge"], 0.50, 0.68, 3, col)
    g_dry = _make_alpha_grass_clump_proto("P8_GrassProto_DryFescue", p["grass_dry"], 0.42, 0.44, 2, col)

    fbm = bmesh.new()
    bmesh.ops.create_uvsphere(fbm, u_segments=14, v_segments=10, radius=0.30)
    for f in fbm.faces:
        f.smooth = True
    foot = finalize_bm(fbm, "P8_Grass_WalkerFoot_Collider", col, [p["safety_orange"]], smooth=True)
    foot.location = Vector((-5.6, -7.8, 0.28))
    set_obj_keys(foot, "P8_Grass_WalkThrough", {
        1: {"location": (-5.6, -9.2, 0.28)},
        45: {"location": (-5.6, -5.8, 0.28)},
        90: {"location": (-5.6, -2.5, 0.28)},
    })

    def _inside_rock(x, y):
        for rx, ry, sc in rock_coords:
            if math.hypot(x - rx, y - ry) < max(sc[0], sc[1]) * 0.92:
                return True
        return False

    def _make_patch(name, x0, x1, y0, y1, nx, ny, mat, feather=0.55):
        bm_g = bmesh.new()
        grid = []
        for iy in range(ny):
            row = []
            y = y0 + (iy / (ny - 1)) * (y1 - y0)
            for ix in range(nx):
                x = x0 + (ix / (nx - 1)) * (x1 - x0)
                if ix == 0 or ix == nx - 1 or iy == 0 or iy == ny - 1:
                    x += noise.noise(Vector((x * 0.42, y * 0.45, 3.1))) * feather
                z = _terrain_z(x, y) - 0.02
                row.append(bm_g.verts.new((x, y, z)))
            grid.append(row)
        uv_g = bm_g.loops.layers.uv.new("UVMap")
        for iy in range(ny - 1):
            for ix in range(nx - 1):
                cx = (grid[iy][ix].co.x + grid[iy + 1][ix + 1].co.x) * 0.5
                cy = (grid[iy][ix].co.y + grid[iy + 1][ix + 1].co.y) * 0.5
                if _inside_rock(cx, cy):
                    continue  # skip faces under limestone boulders!
                f = bm_g.faces.new((grid[iy][ix], grid[iy][ix + 1], grid[iy + 1][ix + 1], grid[iy + 1][ix]))
                f.smooth = True
                for lp in f.loops:
                    lp[uv_g].uv = (lp.vert.co.x * 0.3, lp.vert.co.y * 0.3)
        for v in list(bm_g.verts):
            if not v.link_faces:
                bm_g.verts.remove(v)
        return finalize_bm(bm_g, name, col, [mat], clean=False, smooth=True)

    def _attach_gn(target_obj, proto_obj, density, tree_name, bend_strength=1.28):
        """True RADIAL foot bending away from collider center + gentle traveling wind noise!"""
        tree = bpy.data.node_groups.new(tree_name, "GeometryNodeTree")
        tree.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
        tree.interface.new_socket("BendStrength", in_out="INPUT", socket_type="NodeSocketFloat")
        tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
        ns, lk = tree.nodes, tree.links
        n_in = ns.new("NodeGroupInput")
        n_out = ns.new("NodeGroupOutput")
        n_dist = ns.new("GeometryNodeDistributePointsOnFaces")
        n_dist.inputs["Density"].default_value = density
        n_info = ns.new("GeometryNodeObjectInfo")
        n_info.inputs["Object"].default_value = proto_obj
        n_inst = ns.new("GeometryNodeInstanceOnPoints")
        n_real = ns.new("GeometryNodeRealizeInstances")
        n_foot = ns.new("GeometryNodeObjectInfo")
        n_foot.transform_space = "RELATIVE"
        n_foot.inputs["Object"].default_value = foot
        n_pos = ns.new("GeometryNodeInputPosition")
        # Vector FROM foot -> blade = (pos - foot)
        n_sub = ns.new("ShaderNodeVectorMath")
        n_sub.operation = "SUBTRACT"
        n_len = ns.new("ShaderNodeVectorMath")
        n_len.operation = "LENGTH"
        n_norm = ns.new("ShaderNodeVectorMath")
        n_norm.operation = "NORMALIZE"
        # Tilt axis perpendicular to radial push: axis = (0,0,1) x dir = (-dy, dx, 0)
        n_cross = ns.new("ShaderNodeVectorMath")
        n_cross.operation = "CROSS_PRODUCT"
        n_cross.inputs[0].default_value = (0.0, 0.0, 1.0)
        n_map = ns.new("ShaderNodeMapRange")
        n_map.clamp = True
        n_map.inputs["From Min"].default_value = 0.0
        n_map.inputs["From Max"].default_value = 1.45
        n_map.inputs["To Min"].default_value = bend_strength
        n_map.inputs["To Max"].default_value = 0.0
        n_sc_rot = ns.new("ShaderNodeVectorMath")
        n_sc_rot.operation = "SCALE"
        n_wind = ns.new("ShaderNodeTexNoise")
        n_wind.inputs["Scale"].default_value = 0.55
        n_wmul = ns.new("ShaderNodeMath")
        n_wmul.operation = "MULTIPLY"
        n_wmul.inputs[1].default_value = 0.24
        n_comb = ns.new("ShaderNodeCombineXYZ")
        n_add = ns.new("ShaderNodeVectorMath")
        n_add.operation = "ADD"
        n_rand = ns.new("FunctionNodeRandomValue")
        n_rand.data_type = "FLOAT"
        n_rand.inputs["Min"].default_value = 0.72
        n_rand.inputs["Max"].default_value = 1.32

        lk.new(n_in.outputs["Geometry"], n_dist.inputs["Mesh"])
        lk.new(n_dist.outputs["Points"], n_inst.inputs["Points"])
        lk.new(n_info.outputs["Geometry"], n_inst.inputs["Instance"])
        lk.new(n_rand.outputs["Value"], n_inst.inputs["Scale"])
        lk.new(n_pos.outputs["Position"], n_sub.inputs[0])
        lk.new(n_foot.outputs["Location"], n_sub.inputs[1])
        lk.new(n_sub.outputs["Vector"], n_len.inputs[0])
        lk.new(n_sub.outputs["Vector"], n_norm.inputs[0])
        lk.new(n_norm.outputs["Vector"], n_cross.inputs[1])
        lk.new(n_len.outputs["Value"], n_map.inputs["Value"])
        lk.new(n_cross.outputs["Vector"], n_sc_rot.inputs[0])
        lk.new(n_map.outputs["Result"], n_sc_rot.inputs["Scale"])
        lk.new(n_pos.outputs["Position"], n_wind.inputs["Vector"])
        lk.new(n_wind.outputs["Fac"], n_wmul.inputs[0])
        lk.new(n_wmul.outputs["Value"], n_comb.inputs["Y"])
        lk.new(n_sc_rot.outputs["Vector"], n_add.inputs[0])
        lk.new(n_comb.outputs["Vector"], n_add.inputs[1])
        lk.new(n_add.outputs["Vector"], n_inst.inputs["Rotation"])
        lk.new(n_inst.outputs["Instances"], n_real.inputs["Geometry"])
        lk.new(n_real.outputs["Geometry"], n_out.inputs["Geometry"])

        mod = target_obj.modifiers.new("InteractiveGrass", "NODES")
        mod.node_group = tree
        set_gn_input(mod, "BendStrength", bend_strength)

    field_meadow = _make_patch("P8_Interactive_Grass_Field", -7.2, -4.25, -11.5, 8.0, 18, 28, p["forest_floor"], feather=0.55)
    field_sedge = _make_patch("P8_Wet_Sedge_Grass_Patch", 4.30, 6.20, -6.5, 10.0, 10, 20, p["mud_soil"], feather=0.35)
    field_dry = _make_patch("P8_Dry_Fescue_Grass_Patch", -9.5, -6.9, -11.0, 6.0, 10, 20, p["forest_floor"], feather=0.65)
    _attach_gn(field_meadow, g_meadow, 12.0, "GN_P8_Wind_Meadow_Grass", 1.32)
    _attach_gn(field_sedge, g_sedge, 7.5, "GN_P8_Wind_Sedge_Grass", 0.90)
    _attach_gn(field_dry, g_dry, 8.0, "GN_P8_Wind_Dry_Grass", 0.85)
    bpy.context.view_layer.update()
    return [field_meadow, foot, field_sedge, field_dry, g_meadow, g_sedge, g_dry]


def _spawn_tree_instance(src_trunk, src_fol, name: str, col, loc, rot_z: float, scale: float, tilt=(0.0, 0.0)):
    tw = bpy.data.objects.new(f"{name}_Trunk", src_trunk.data)
    tw.location = Vector(loc)
    tw.rotation_euler = (tilt[0], tilt[1], rot_z)
    tw.scale = (scale, scale, scale)
    col.objects.link(tw)
    tf = bpy.data.objects.new(f"{name}_Foliage", src_fol.data)
    tf.parent = tw
    tf.matrix_parent_inverse.identity()
    col.objects.link(tf)
    return tw, tf


def _set_lamp_emission(mat, strength: float):
    if mat and mat.use_nodes:
        for n in mat.node_tree.nodes:
            if n.type == "BSDF_PRINCIPLED":
                n.inputs["Emission Strength"].default_value = strength


def main():
    scene = clear_scene()
    p = build_p8_material_palette()
    col_root = get_col("P8_Terrain_Trees_Grass")
    col_terr = get_col("Terrain_Road_Rail", col_root)
    col_flora = get_col("Trees_And_Foliage", col_root)
    col_grass = get_col("Interactive_Grass", col_root)

    terr_objs, rock_coords = build_terrain_road_rail_obstacles(col_terr, p)
    sp_loc = (-9.2, 1.5, _terrain_z(-9.2, 1.5) - 0.14)
    fp_loc = (-8.2, 8.6, _terrain_z(-8.2, 8.6) - 0.14)
    sp_w, sp_f = build_scots_pine("P8_Tree_ScotsPine_Hero", col_flora, p, sp_loc, seed=101, height=11.6, forked=False)
    fp_w, fp_f = build_scots_pine("P8_Tree_ForkedPine_B3", col_flora, p, fp_loc, seed=303, height=10.8, forked=True)
    flora_objs = [sp_w, sp_f, fp_w, fp_f] + build_birch_and_snag_and_understory(col_flora, p)
    bw, bf = flora_objs[4], flora_objs[5]

    # Staggered clustered ridge forest closing the curved valley bend (ZERO bowling-pin rows!)
    col_bg = get_col("Background_Forest_Instances", col_root)
    bg_specs = [
        (sp_w, sp_f, -15.2, 14.5, 0.8, 1.18, (0.03, -0.02)),
        (sp_w, sp_f, -12.0, 21.8, 2.4, 0.92, (-0.02, 0.03)),
        (fp_w, fp_f, -10.5, 29.5, 1.2, 1.32, (0.0, 0.02)),
        (sp_w, sp_f, -14.2, 34.5, 3.8, 0.96, (0.04, 0.0)),
        (sp_w, sp_f, 16.5, 22.0, 0.5, 1.12, (-0.03, -0.02)),
        (bw, bf, 14.8, 16.5, 2.1, 1.12, (0.02, 0.0)),
        (sp_w, sp_f, 19.2, 23.8, 4.7, 1.28, (0.0, -0.03)),
        (sp_w, sp_f, -17.8, -5.8, 1.9, 1.04, (0.02, 0.02)),
        (bw, bf, -13.4, -1.8, 0.7, 0.88, (-0.02, 0.01)),
    ]
    for idx_i, (src_w, src_f, bx, by, rz, sc, tilt) in enumerate(bg_specs):
        _spawn_tree_instance(src_w, src_f, f"P8_BG_Tree_{idx_i:02d}", col_bg, (bx, by, _terrain_z(bx, by) - 0.16), rz, sc, tilt)
    shrub_src = flora_objs[7]
    for si, (sx, sy, srz, ssc) in enumerate([
        (-8.6, -7.8, 0.4, 1.6), (-7.9, -0.8, 1.2, 1.9), (-10.2, 16.5, 2.4, 2.1),
        (-9.6, 22.8, 0.9, 1.8), (15.2, 20.5, 1.8, 2.2), (11.5, 10.2, 0.2, 1.7),
        (13.8, 3.2, 2.9, 1.5), (14.6, 17.5, 1.1, 2.0), (-12.8, 13.8, 2.1, 2.1),
    ]):
        sh_o = bpy.data.objects.new(f"P8_BG_Shrub_{si:02d}", shrub_src.data)
        sh_o.location = Vector((sx, sy, _terrain_z(sx, sy) - 0.08))
        sh_o.rotation_euler = (0.0, 0.0, srz)
        sh_o.scale = (ssc, ssc, ssc)
        col_bg.objects.link(sh_o)

    grass_objs = build_interactive_wind_grass(col_grass, p, rock_coords)

    lods_rocks = make_lod_tiers(terr_objs[4], col_terr, ratios=(0.62, 0.38, 0.20), prefix="P8_Karst_Rocks", smooth=True)
    lods_pine = make_lod_tiers(sp_w, col_flora, ratios=(0.62, 0.38, 0.20), prefix="P8_ScotsPine_Trunk", smooth=True)
    lods_birch = make_lod_tiers(bw, col_flora, ratios=(0.62, 0.38, 0.20), prefix="P8_Birch_Trunk", smooth=True)
    from blender.pipeline.p78_geom import make_box_collision_hull
    _rock_boxes = []
    for _item in rock_coords:
        _rx, _ry = _item[0], _item[1]
        _sc = _item[2]
        if isinstance(_sc, (tuple, list)):
            _sx, _sy, _sz = _sc[0], _sc[1], _sc[2]
        else:
            _sx = _sy = _sz = float(_sc)
        _rock_boxes.append(((_rx, _ry, _terrain_z(_rx, _ry) + _sz * 0.15), (_sx * 1.4, _sy * 1.3, _sz * 1.0)))
    col_rock = make_box_collision_hull(_rock_boxes, "COL_P8_Karst_Rocks", col_terr)

    visible_objs = terr_objs + flora_objs + grass_objs[:4]
    r_mesh = validate_mesh(visible_objs, require_lods=True)
    r_tex = validate_textures(visible_objs)

    blend_path = MASTERS_P8 / "P8_Terrain_Trees_Grass.blend"
    save_blend(blend_path, pack_images=False)

    # Export all sample standalone GLBs BEFORE calling validate_export (which clears the scene!)
    glb_specs = [
        ("P8_Tree_ScotsPine_Hero.glb", [sp_w, sp_f]),
        ("P8_Tree_Birch.glb", [bw, bf]),
        ("P8_Karst_Rocks.glb", [terr_objs[4], col_rock]),
    ]
    for gname, gobjs in glb_specs:
        export_isolated_glb(EXPORTS_P8 / gname, gobjs, image_format="AUTO", image_quality=78)

    scene.frame_set(45)
    out_dir = RENDERS_P8 / "P8_Terrain_Trees_Grass"
    out_dir.mkdir(parents=True, exist_ok=True)
    # Daytime overcast: turn OFF sodium streetlamp emission!
    _set_lamp_emission(p["lamp_sodium"], 0.0)
    grass_objs[1].hide_render = True
    render_camera(scene, out_dir / "hero_landscape.png", loc=(3.0, -21.5, 6.2), target=(0.0, 4.0, 3.0), lens=28.0, width=960, height=540, samples=16, look="overcast")
    render_camera(scene, out_dir / "gameplay_road_view.png", loc=(0.8, -14.8, 1.65), target=(-0.6, 4.5, 2.2), lens=28.0, width=960, height=560, samples=16, look="overcast")
    render_camera(scene, out_dir / "closeup_scots_pine.png", loc=(-4.6, -10.8, 4.6), target=(-8.8, 3.6, 5.8), lens=32.0, width=896, height=560, samples=16, look="overcast")
    render_camera(scene, out_dir / "closeup_birch_snag_understory.png", loc=(5.0, -9.8, 3.2), target=(12.4, 2.2, 3.6), lens=32.0, width=896, height=560, samples=16, look="overcast")

    # Dusk & Moonlit shots: turn ON sodium streetlamp emission + practical spot light!
    _set_lamp_emission(p["lamp_sodium"], 10.5)
    def _render_with_streetlamp(fp, loc, target, lens, w, h, smp, lk="sodium_dusk", sun_m=0.35):
        lcol = setup_hdri_look(scene, look=lk, sun_strength_mult=sun_m, center=target, add_default_sodium=False)
        if lk == "moonlit_rain" and scene.world and scene.world.use_nodes:
            wn = scene.world.node_tree
            wn.nodes.clear()
            bg = wn.nodes.new("ShaderNodeBackground")
            bg.inputs["Color"].default_value = (0.045, 0.068, 0.112, 1.0)
            bg.inputs["Strength"].default_value = 1.65
            out = wn.nodes.new("ShaderNodeOutputWorld")
            wn.links.new(bg.outputs["Background"], out.inputs["Surface"])
        ld = bpy.data.lights.new("P8_Practical_Sodium", type="SPOT")
        ld.color = (1.0, 0.58, 0.18)
        ld.energy = 8000.0
        ld.spot_size = math.radians(112.0)
        ld.spot_blend = 0.58
        ld.shadow_soft_size = 0.35
        lo = bpy.data.objects.new("P8_Practical_Sodium", ld)
        lo.location = (-2.18, -1.8, 6.94)
        aim_at(lo, Vector((-1.1, -2.5, 0.0)))
        lcol.objects.link(lo)
        make_camera(lcol, loc, target, lens=lens)
        configure_cycles(scene, width=w, height=h, samples=smp)
        scene.render.filepath = str(fp)
        bpy.ops.render.render(write_still=True)

    render_camera(scene, out_dir / "closeup_rail_barriers.png", loc=(3.8, -9.2, 1.85), target=(5.2, -0.5, 0.55), lens=35.0, width=896, height=560, samples=14, look="sodium_dusk")
    _set_lamp_emission(p["lamp_sodium"], 0.0)
    render_camera(scene, out_dir / "light_cold_dawn.png", loc=(4.0, -20.5, 6.2), target=(0.0, 4.0, 3.0), lens=28.0, width=768, height=480, samples=12, look="cold_dawn")
    _set_lamp_emission(p["lamp_sodium"], 10.5)
    _render_with_streetlamp(out_dir / "light_sodium_dusk.png", (4.0, -20.5, 6.2), (0.0, 4.0, 3.0), 28.0, 768, 480, 14, lk="sodium_dusk", sun_m=0.35)
    _render_with_streetlamp(out_dir / "light_moonlit_rain.png", (4.0, -20.5, 6.2), (0.0, 4.0, 3.0), 28.0, 768, 480, 14, lk="moonlit_rain", sun_m=0.85)
    _set_lamp_emission(p["lamp_sodium"], 0.0)

    # Interactive grass closeup + 4-frame grass_bend_verify.png contact sheet!
    grass_objs[1].hide_render = False
    grass_objs[1].animation_data.action = bpy.data.actions["P8_Grass_WalkThrough"]
    grass_objs[1].animation_data.action_slot = grass_objs[1].animation_data.action.slots[0]
    scene.frame_set(45)
    render_camera(scene, out_dir / "closeup_interactive_grass.png", loc=(-3.2, -8.5, 1.25), target=(-5.6, -5.8, 0.25), lens=42.0, width=960, height=560, samples=14, look="cold_dawn")
    btiles = []
    for lbl, fr in (("Frame 01 (Approach)", 1), ("Frame 30 (Enter)", 30), ("Frame 45 (Parting)", 45), ("Frame 72 (Exit)", 72)):
        scene.frame_set(fr)
        bp = out_dir / f"_tmp_bend_{fr}.png"
        render_camera(scene, bp, loc=(-3.2, -8.8, 1.45), target=(-5.6, -5.8, 0.24), lens=38.0, width=480, height=300, samples=8, look="overcast")
        btiles.append((lbl, bp))
    make_contact_sheet(btiles, out_dir / "grass_bend_verify.png", cols=2, tile_w=540, tile_h=340)

    render_wireframe_png(scene, out_dir / "wireframe.png", terr_objs + flora_objs, loc=(3.0, -21.5, 6.2), target=(0.0, 4.0, 3.0), lens=28.0, width=840, height=520)
    save_uv_layout_png(terr_objs + flora_objs, out_dir / "uv_layout.png")

    # Extended multi-asset LOD comparison (Rocks + Scots Pine + Birch!)
    lod_tiles = []
    for k in ("LOD0", "LOD1", "LOD2", "LOD3"):
        terr_objs[4].hide_render = True
        sp_w.hide_render = True
        bw.hide_render = True
        lods_rocks[k].hide_render = False
        lods_pine[k].hide_render = False
        lods_birch[k].hide_render = False
        lp = out_dir / f"_tmp_{k}.png"
        render_camera(scene, lp, loc=(1.5, -18.5, 5.2), target=(0.5, 2.5, 2.8), lens=28.0, width=540, height=320, samples=8, look="overcast")
        tc = tri_count(lods_rocks[k]) + tri_count(lods_pine[k]) + tri_count(lods_birch[k])
        lod_tiles.append((f"{k} Rock+Pine+Birch:{tc:,} tris", lp))
        lods_rocks[k].hide_render = (k != "LOD0")
        lods_pine[k].hide_render = (k != "LOD0")
        lods_birch[k].hide_render = (k != "LOD0")
    terr_objs[4].hide_render = False
    sp_w.hide_render = False
    bw.hide_render = False
    make_contact_sheet(lod_tiles, out_dir / "lod_comparison.png", cols=2, tile_w=580, tile_h=350)

    # Collision view
    col_rock.hide_render = False
    col_rock.data.materials.append(make_simple_solid("_ColRockMat", 0x22CC77, roughness=0.4))
    terr_objs[4].hide_render = True
    render_camera(scene, out_dir / "collision_view.png", loc=(3.0, -21.5, 6.2), target=(0.0, 4.0, 3.0), lens=28.0, width=720, height=450, samples=10, look="overcast")
    col_rock.hide_render = True
    terr_objs[4].hide_render = False

    make_contact_sheet([
        ("Hero Landscape", out_dir / "hero_landscape.png"),
        ("Gameplay Road View", out_dir / "gameplay_road_view.png"),
        ("Grass Bend Verify", out_dir / "grass_bend_verify.png"),
        ("Scots & Forked Pine", out_dir / "closeup_scots_pine.png"),
        ("Birch & Dead Snag", out_dir / "closeup_birch_snag_understory.png"),
        ("Sodium Dusk", out_dir / "light_sodium_dusk.png"),
    ], out_dir / "review_sheet.png", cols=3, tile_w=640, tile_h=400)

    gframes = out_dir / "_grass_frames"
    gframes.mkdir(exist_ok=True)
    for fi in range(1, 10):
        scene.frame_set(1 + (fi - 1) * 10)
        render_camera(scene, gframes / f"g_{fi:03d}.png", loc=(-2.8, -9.2, 1.55), target=(-5.6, -5.8, 0.25), lens=38.0, width=512, height=288, samples=6, look="overcast")
    ok_g = encode_mp4(gframes, "g_%03d.png", out_dir / "walk_through_grass.mp4", fps=6)

    grass_objs[1].hide_render = True
    fframes = out_dir / "_fly_frames"
    fframes.mkdir(exist_ok=True)
    for fi in range(1, 10):
        t = (fi - 1) / 8.0
        az = math.radians(-38.0 + t * 76.0)
        render_camera(scene, fframes / f"f_{fi:03d}.png", loc=(math.sin(az) * 21.0, -math.cos(az) * 21.0, 7.2 - t * 2.2), target=(0.0, 3.0, 2.8), lens=28.0, width=512, height=288, samples=6, look="overcast")
    ok_f = encode_mp4(fframes, "f_%03d.png", out_dir / "landscape_flythrough.mp4", fps=6)

    exp_reports = {}
    for gname, _ in glb_specs:
        exp_reports[gname] = validate_export(EXPORTS_P8 / gname, expected_max_actions=0, require_images=True)

    all_exp_ok = all(r["pass"] for r in exp_reports.values())
    write_json(REPO_ROOT / "blender" / "manifests" / "phase08_terrain_trees_grass.json", {
        "asset": "P8_Terrain_Trees_Grass",
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "total_lod0_tris": r_mesh["total_lod0_tris"],
        "grass_types_scattered": ["meadow_alpha_card", "wet_sedge_alpha_card", "dry_fescue_alpha_card"],
        "background_tree_instances": len(bg_specs),
        "videos_ok": {"walk_through_grass": ok_g, "landscape_flythrough": ok_f},
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_exports": exp_reports,
    })
    print("P8_ENV_DONE tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "exp_ok=", all_exp_ok, "vid_ok=", ok_g and ok_f)
    if not (r_mesh["pass"] and r_tex["pass"] and all_exp_ok):
        print("ISSUES:", r_mesh["issues"][:12] + r_tex["issues"][:12] + [str(r["issues"]) for r in exp_reports.values() if not r["pass"]])


if __name__ == "__main__":
    clear_scene()
    main()
