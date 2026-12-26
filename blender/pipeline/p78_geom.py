"""Phase 7 & 8 shared Blender 5.2 LTS geometry, UV, LOD, rigging & export library.

Enforces clean manifold topology, real architectural recesses, overlapping roofs,
real-world metric scale (1 unit = 1 meter), box/smart UVs with consistent texel density,
LOD0-LOD3 generation, simplified collision meshes, and isolated GLB export with NO leaked actions.
"""

from __future__ import annotations

import json
import math
import random
from pathlib import Path
from typing import Dict, Iterable, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

from blender.pipeline.glb_materials import normalize_roughness

REPO_ROOT = Path(__file__).resolve().parents[2]
BLENDER_ROOT = REPO_ROOT / "blender"
TEX_DIR = BLENDER_ROOT / "textures"
CC0_DIR = TEX_DIR / "cc0"
HDRI_DIR = BLENDER_ROOT / "hdri"
MASTERS_P7 = BLENDER_ROOT / "masters" / "phase07_buildings"
MASTERS_P8 = BLENDER_ROOT / "masters" / "phase08_nature"
EXPORTS_P7 = BLENDER_ROOT / "exports" / "phase07_buildings"
EXPORTS_P8 = BLENDER_ROOT / "exports" / "phase08_nature"
RENDERS_P7 = BLENDER_ROOT / "renders" / "phase07"
RENDERS_P8 = BLENDER_ROOT / "renders" / "phase08"
MANIFESTS_DIR = BLENDER_ROOT / "manifests"

for _d in (
    MASTERS_P7, MASTERS_P8, EXPORTS_P7, EXPORTS_P8,
    RENDERS_P7, RENDERS_P8, TEX_DIR / "phase07", TEX_DIR / "phase08",
    MANIFESTS_DIR,
):
    _d.mkdir(parents=True, exist_ok=True)


def clear_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.render.fps = 30
    scene.frame_start = 1
    scene.frame_end = 120
    return scene


def ensure_node_tree(id_block):
    if bpy.app.version < (5, 0, 0):
        id_block.use_nodes = True
    return id_block.node_tree


def get_col(name: str, parent: Optional[bpy.types.Collection] = None) -> bpy.types.Collection:
    col = bpy.data.collections.get(name)
    if col is None:
        col = bpy.data.collections.new(name)
        tgt = parent if parent is not None else bpy.context.scene.collection
        tgt.children.link(col)
    return col


def set_gn_input(mod: bpy.types.NodesModifier, socket_name: str, value) -> None:
    tree = mod.node_group
    ident = next(
        item.identifier
        for item in tree.interface.items_tree
        if item.item_type == "SOCKET" and item.in_out == "INPUT" and item.name == socket_name
    )
    if bpy.app.version >= (5, 2, 0):
        getattr(mod.properties.inputs, ident).value = value
    else:
        mod[ident] = value


def box_uv(mesh: bpy.types.Mesh, scale: float = 0.5, layer_name: str = "UVMap") -> None:
    """Deterministic metric tri-planar box UV projection (1 UV unit = 1/scale meters)."""
    uv_layer = mesh.uv_layers.get(layer_name) or mesh.uv_layers.new(name=layer_name)
    uvs = uv_layer.data
    verts = mesh.vertices
    for poly in mesh.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            co = verts[mesh.loops[li].vertex_index].co
            if az >= ax and az >= ay:
                uvs[li].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                uvs[li].uv = (co.y * scale, co.z * scale)
            else:
                uvs[li].uv = (co.x * scale, co.z * scale)


def weld_and_clean(bm: bmesh.types.BMesh, merge_dist: float = 0.0) -> None:
    """Remove degenerate geometry and recalculate outward normals without welding distinct touching boxes into non-manifold T-junctions."""
    if len(bm.verts) == 0:
        return
    if merge_dist > 0.0:
        bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=merge_dist)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-6, edges=list(bm.edges))
    if len(bm.faces) > 0:
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))


def finalize_bm(
    bm: bmesh.types.BMesh,
    name: str,
    col: bpy.types.Collection,
    materials: Optional[Sequence[bpy.types.Material]] = None,
    uv_scale: float = 0.5,
    smooth: bool = False,
    clean: bool = True,
    apply_auto_smooth_angle_deg: float = 0.0,
) -> bpy.types.Object:
    if clean:
        weld_and_clean(bm)
    mesh = bpy.data.meshes.new(name)
    if materials:
        for m in materials:
            mesh.materials.append(m)
    if apply_auto_smooth_angle_deg > 0.0:
        cos_a = math.cos(math.radians(apply_auto_smooth_angle_deg))
        for f in bm.faces:
            f.smooth = True
        for e in bm.edges:
            if len(e.link_faces) == 2 and e.link_faces[0].normal.dot(e.link_faces[1].normal) < cos_a:
                e.smooth = False
            else:
                e.smooth = True
    else:
        for f in bm.faces:
            f.smooth = smooth
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    col.objects.link(obj)
    if len(mesh.polygons) > 0 and len(mesh.uv_layers) == 0:
        box_uv(mesh, scale=uv_scale)
    return obj


def bm_box(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    size: Sequence[float],
    rot: Sequence[float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    segments: int = 1,
    mat_idx: int = 0,
    smooth: bool = False,
    uv_project: bool = False,
) -> List[bmesh.types.BMVert]:
    """Add a closed manifold box with optional bevel (never produces non-manifold edges)."""
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    res = bmesh.ops.create_cube(bm, size=1.0)
    verts = res["verts"]
    bmesh.ops.transform(bm, matrix=Matrix.Diagonal((size[0], size[1], size[2], 1.0)), verts=verts)
    if bevel > 0.0 and segments > 0:
        max_b = min(size[0], size[1], size[2]) * 0.40
        bw = min(bevel, max_b)
        if bw > 1e-5:
            edges = list({e for v in verts for e in v.link_edges})
            bmesh.ops.bevel(
                bm, geom=edges, offset=bw, segments=segments,
                profile=0.5, affect="EDGES", clamp_overlap=True,
            )
    new_v = [v for v in bm.verts if v not in before_v]
    new_f = [f for f in bm.faces if f not in before_f]
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xf, verts=new_v)
    for f in new_f:
        f.material_index = mat_idx
        f.smooth = smooth
    return new_v


def bm_prism_gable(
    bm: bmesh.types.BMesh,
    cx: float, cy: float, z0: float,
    thickness_x: float, depth_y: float, height_z: float,
    mat_idx: int = 0,
    along_y: bool = False,
) -> List[bmesh.types.BMVert]:
    """Add a closed manifold solid triangular gable prism (fixes old 12 non-manifold edge bug!)."""
    before_f = set(bm.faces)
    ht = thickness_x * 0.5
    hd = depth_y * 0.5
    if not along_y:
        pts_l = [(-ht, -hd, 0.0), (-ht, hd, 0.0), (-ht, 0.0, height_z)]
        pts_r = [(ht, -hd, 0.0), (ht, hd, 0.0), (ht, 0.0, height_z)]
    else:
        pts_l = [(-hd, -ht, 0.0), (hd, -ht, 0.0), (0.0, -ht, height_z)]
        pts_r = [(-hd, ht, 0.0), (hd, ht, 0.0), (0.0, ht, height_z)]
    vl = [bm.verts.new((cx + p[0], cy + p[1], z0 + p[2])) for p in pts_l]
    vr = [bm.verts.new((cx + p[0], cy + p[1], z0 + p[2])) for p in pts_r]
    bm.faces.new((vl[0], vl[2], vl[1]))
    bm.faces.new((vr[0], vr[1], vr[2]))
    bm.faces.new((vl[0], vl[1], vr[1], vr[0]))
    bm.faces.new((vl[1], vl[2], vr[2], vr[1]))
    bm.faces.new((vl[2], vl[0], vr[0], vr[2]))
    new_f = [f for f in bm.faces if f not in before_f]
    for f in new_f:
        f.material_index = mat_idx
        f.smooth = False
    return vl + vr


def bm_cyl(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    r1: float, r2: float, depth: float,
    segments: int = 20,
    rot: Sequence[float] = (0.0, 0.0, 0.0),
    mat_idx: int = 0,
    smooth: bool = True,
    cap_ends: bool = True,
) -> List[bmesh.types.BMVert]:
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    bmesh.ops.create_cone(
        bm, cap_ends=cap_ends, cap_tris=False,
        segments=segments, radius1=r1, radius2=r2, depth=depth,
    )
    new_v = [v for v in bm.verts if v not in before_v]
    new_f = [f for f in bm.faces if f not in before_f]
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xf, verts=new_v)
    for f in new_f:
        f.material_index = mat_idx
        f.smooth = smooth
    return new_v


def bm_torus(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    major_r: float, minor_r: float,
    major_seg: int = 24, minor_seg: int = 10,
    rot: Sequence[float] = (0.0, 0.0, 0.0),
    mat_idx: int = 0,
) -> List[bmesh.types.BMVert]:
    rings = []
    for i in range(major_seg):
        th = 2.0 * math.pi * i / major_seg
        ct, st = math.cos(th), math.sin(th)
        ring = []
        for j in range(minor_seg):
            ph = 2.0 * math.pi * j / minor_seg
            cp, sp = math.cos(ph), math.sin(ph)
            r = major_r + minor_r * cp
            ring.append(bm.verts.new((r * ct, r * st, minor_r * sp)))
        rings.append(ring)
    for i in range(major_seg):
        r0, r1 = rings[i], rings[(i + 1) % major_seg]
        for j in range(minor_seg):
            jn = (j + 1) % minor_seg
            f = bm.faces.new((r0[j], r1[j], r1[jn], r0[jn]))
            f.material_index = mat_idx
            f.smooth = True
    verts = [v for r in rings for v in r]
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xf, verts=verts)
    return verts


def bm_tube(
    bm: bmesh.types.BMesh,
    points: Sequence[Sequence[float]],
    radii: Sequence[float],
    segments: int = 12,
    mat_idx: int = 0,
    cap_ends: bool = True,
    scale_xy: Tuple[float, float] = (1.0, 1.0),
    smooth: bool = True,
    uv_layer=None,
    uv_v_scale: float = 1.0,
) -> List[bmesh.types.BMVert]:
    """Loft a smooth variable-radius tube along a 3D polyline using parallel transport frames."""
    n = len(points)
    if n < 2:
        return []
    pts = [Vector(p) for p in points]
    rings = []
    cum_len = [0.0]
    for i in range(1, n):
        cum_len.append(cum_len[-1] + (pts[i] - pts[i - 1]).length)
    prev_n = None
    for i, p in enumerate(pts):
        if i == 0:
            t = pts[1] - pts[0]
        elif i == n - 1:
            t = pts[-1] - pts[-2]
        else:
            t = pts[i + 1] - pts[i - 1]
        t = t.normalized() if t.length > 1e-6 else Vector((0, 0, 1))
        if prev_n is None:
            ref = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
            nv = t.cross(ref).normalized()
        else:
            nv = prev_n - t * prev_n.dot(t)
            if nv.length < 1e-6:
                ref = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
                nv = t.cross(ref).normalized()
            else:
                nv.normalize()
        prev_n = nv
        bv = t.cross(nv).normalized()
        r = radii[i] if i < len(radii) else radii[-1]
        ring = []
        for s in range(segments):
            ang = 2.0 * math.pi * s / segments
            off = nv * (math.cos(ang) * r * scale_xy[0]) + bv * (math.sin(ang) * r * scale_xy[1])
            ring.append(bm.verts.new(p + off))
        rings.append(ring)
    for i in range(n - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(segments):
            sn = (s + 1) % segments
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mat_idx
            f.smooth = smooth
            if uv_layer is not None:
                u0 = s / segments
                u1 = (s + 1) / segments
                v0 = cum_len[i] * uv_v_scale
                v1 = cum_len[i + 1] * uv_v_scale
                for loop, uv in zip(f.loops, ((u0, v0), (u1, v0), (u1, v1), (u0, v1))):
                    loop[uv_layer].uv = uv
    if cap_ends:
        f0 = bm.faces.new(list(reversed(rings[0])))
        f0.material_index = mat_idx
        f0.smooth = False
        f1 = bm.faces.new(rings[-1])
        f1.material_index = mat_idx
        f1.smooth = False
    return [v for r in rings for v in r]


def bm_loft(
    bm: bmesh.types.BMesh,
    profiles: Sequence[Sequence[Sequence[float]]],
    closed_ring: bool = True,
    cap_ends: bool = True,
    mat_idx: int = 0,
    smooth: bool = True,
) -> List[bmesh.types.BMVert]:
    rings = [[bm.verts.new(Vector(p)) for p in prof] for prof in profiles]
    m = len(rings[0])
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        lim = m if closed_ring else m - 1
        for j in range(lim):
            jn = (j + 1) % m
            f = bm.faces.new((r0[j], r0[jn], r1[jn], r1[j]))
            f.material_index = mat_idx
            f.smooth = smooth
    if cap_ends and closed_ring and m >= 3:
        f0 = bm.faces.new(list(reversed(rings[0])))
        f0.material_index = mat_idx
        f0.smooth = False
        f1 = bm.faces.new(rings[-1])
        f1.material_index = mat_idx
        f1.smooth = False
    return [v for r in rings for v in r]


def bm_foliage_card(
    bm: bmesh.types.BMesh,
    uv_layer,
    origin: Vector,
    forward: Vector,
    up: Vector,
    width: float,
    length: float,
    bend: float = 0.14,
    v_fold: float = 0.12,
    mat_idx: int = 0,
    uv_rect: Tuple[float, float, float, float] = (0.0, 0.0, 1.0, 1.0),
) -> None:
    """Create a 3x2 curved V-folded alpha-cutout foliage spray card with clean UVs."""
    fwd = forward.normalized()
    right = fwd.cross(up)
    if right.length < 1e-4:
        right = fwd.cross(Vector((1, 0, 0)))
    right.normalize()
    up_n = right.cross(fwd).normalized()

    u0, v0, u1, v1 = uv_rect
    cols = [-0.5, 0.0, 0.5]
    rows = [0.0, 0.5, 1.0]
    grid = []
    for ri, rt in enumerate(rows):
        row_v = []
        drop = -bend * (rt * rt) * length
        for ci, ct in enumerate(cols):
            fold = abs(ct) * 2.0 * v_fold * width
            pos = origin + fwd * (rt * length) + right * (ct * width) + up_n * (drop + fold)
            row_v.append((bm.verts.new(pos), u0 + (ct + 0.5) * (u1 - u0), v0 + rt * (v1 - v0)))
        grid.append(row_v)
    for ri in range(2):
        for ci in range(2):
            p00, au0, av0 = grid[ri][ci]
            p10, au1, av1 = grid[ri][ci + 1]
            p11, au2, av2 = grid[ri + 1][ci + 1]
            p01, au3, av3 = grid[ri + 1][ci]
            f = bm.faces.new((p00, p10, p11, p01))
            f.material_index = mat_idx
            f.smooth = True
            for lp, uv in zip(f.loops, ((au0, av0), (au1, av1), (au2, av2), (au3, av3))):
                lp[uv_layer].uv = uv


def bm_wall_with_openings(
    bm: bmesh.types.BMesh,
    p_start: Sequence[float],
    p_end: Sequence[float],
    z_bot: float,
    z_top: float,
    thickness: float,
    openings: Sequence[Tuple[float, float, float, float]],
    mat_idx: int = 0,
    bevel: float = 0.006,
) -> None:
    """Build a watertight manifold wall segment pierced by arbitrary 2D rectangular openings.

    Uses exact 2D u-z interval splitting so vertically stacked multi-story windows/doors
    are carved with zero overlapping faces, zero blocked glass, and zero missing spandrels!
    """
    ps = Vector((p_start[0], p_start[1], 0.0))
    pe = Vector((p_end[0], p_end[1], 0.0))
    delta = pe - ps
    length = delta.length
    if length < 1e-4:
        return
    u_dir = delta / length
    ang = math.atan2(u_dir.y, u_dir.x)

    clipped = []
    u_cuts = {0.0, length}
    for uc, uw, zl, zh in openings:
        u0 = max(0.0, uc - uw * 0.5)
        u1 = min(length, uc + uw * 0.5)
        czl = max(z_bot, zl)
        czh = min(z_top, zh)
        if u1 - u0 > 1e-3 and czh - czl > 1e-3:
            clipped.append((u0, u1, czl, czh))
            u_cuts.add(round(u0, 5))
            u_cuts.add(round(u1, 5))

    us = sorted(u_cuts)
    z_all = {z_bot, z_top}
    for _, _, czl, czh in clipped:
        z_all.add(round(czl, 5))
        z_all.add(round(czh, 5))
    zs = sorted(z_all)
    nu, nz = len(us) - 1, len(zs) - 1
    if nu <= 0 or nz <= 0:
        return
    # Occupancy grid: True = solid wall cell, False = window/door opening
    solid = [[True for _ in range(nz)] for _ in range(nu)]
    for i in range(nu):
        umid = (us[i] + us[i + 1]) * 0.5
        for j in range(nz):
            zmid = (zs[j] + zs[j + 1]) * 0.5
            if any(u0 <= umid <= u1 and czl <= zmid <= czh for u0, u1, czl, czh in clipped):
                solid[i][j] = False

    n_dir = Vector((-u_dir.y, u_dir.x, 0.0))
    ht = thickness * 0.5
    vcache = {}

    def _gv(iu: int, iz: int, side: int):
        key = (iu, iz, side)
        v = vcache.get(key)
        if v is None:
            p = ps + u_dir * us[iu] + n_dir * (-ht if side == 0 else ht)
            v = bm.verts.new((p.x, p.y, zs[iz]))
            vcache[key] = v
        return v

    uv_layer = bm.loops.layers.uv.active

    def _add_face(verts):
        f = bm.faces.new(verts)
        f.material_index = mat_idx
        f.smooth = False
        if uv_layer is not None:
            f.normal_update()
            n = f.normal
            ax = max(range(3), key=lambda k: abs(n[k]))
            for lp in f.loops:
                co = lp.vert.co
                lp[uv_layer].uv = (co.y, co.z) if ax == 0 else ((co.x, co.z) if ax == 1 else (co.x, co.y))

    for i in range(nu):
        for j in range(nz):
            if not solid[i][j]:
                continue
            # Front (-n_dir) and Back (+n_dir) faces with outward winding
            _add_face((_gv(i, j, 0), _gv(i + 1, j, 0), _gv(i + 1, j + 1, 0), _gv(i, j + 1, 0)))
            _add_face((_gv(i + 1, j, 1), _gv(i, j, 1), _gv(i, j + 1, 1), _gv(i + 1, j + 1, 1)))
            # Boundary-only reveal/edge faces (zero internal seams!)
            if i == 0 or not solid[i - 1][j]:
                _add_face((_gv(i, j, 1), _gv(i, j, 0), _gv(i, j + 1, 0), _gv(i, j + 1, 1)))
            if i == nu - 1 or not solid[i + 1][j]:
                _add_face((_gv(i + 1, j, 0), _gv(i + 1, j, 1), _gv(i + 1, j + 1, 1), _gv(i + 1, j + 1, 0)))
            if j == 0 or not solid[i][j - 1]:
                _add_face((_gv(i, j, 1), _gv(i + 1, j, 1), _gv(i + 1, j, 0), _gv(i, j, 0)))
            if j == nz - 1 or not solid[i][j + 1]:
                _add_face((_gv(i, j + 1, 0), _gv(i + 1, j + 1, 0), _gv(i + 1, j + 1, 1), _gv(i, j + 1, 1)))



def bm_detailed_window(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    w: float,
    h: float,
    rot_z: float = 0.0,
    wall_thick: float = 0.30,
    mat_frame: int = 0,
    mat_sill: int = 0,
    mat_glass: int = 0,
    mullions_x: int = 2,
    mullions_y: int = 2,
    boarded: bool = False,
    mat_board: int = 0,
    shutters: bool = False,
    mat_shutter: int = 0,
    seed: int = 0,
) -> None:
    """Detailed architectural recessed window: stone sill, brick/precast lintel, outer jambs,
    double sash frames, mullions, glazing pane, optional wooden boards or open louvered shutters."""
    c = Vector(center)
    xf_rot = Euler((0.0, 0.0, rot_z), "XYZ").to_matrix()

    def _p(lx, ly, lz):
        v = xf_rot @ Vector((lx, ly, lz)) + c
        return (v.x, v.y, v.z)

    # Exterior direction is local -Y
    # Sloped stone/concrete drip sill
    bm_box(bm, _p(0, -wall_thick * 0.32, -h * 0.5 - 0.045), (w + 0.22, wall_thick + 0.16, 0.09), rot=(0.06, 0, rot_z), bevel=0.010, segments=2, mat_idx=mat_sill)
    # Precast lintel header slightly proud
    bm_box(bm, _p(0, -wall_thick * 0.12, h * 0.5 + 0.075), (w + 0.26, wall_thick + 0.08, 0.15), rot=(0, 0, rot_z), bevel=0.010, segments=2, mat_idx=mat_sill)
    # Outer jamb casing
    fw = 0.065
    for s in (-1, 1):
        bm_box(bm, _p(s * (w * 0.5 - fw * 0.5), 0.0, 0.0), (fw, wall_thick * 0.72, h), rot=(0, 0, rot_z), bevel=0.006, segments=1, mat_idx=mat_frame)
    bm_box(bm, _p(0, 0.0, h * 0.5 - fw * 0.5), (w - 2 * fw - 0.004, wall_thick * 0.70, fw), rot=(0, 0, rot_z), bevel=0.006, segments=1, mat_idx=mat_frame)
    bm_box(bm, _p(0, 0.0, -h * 0.5 + fw * 0.5), (w - 2 * fw - 0.004, wall_thick * 0.70, fw), rot=(0, 0, rot_z), bevel=0.006, segments=1, mat_idx=mat_frame)
    # Inner sash frame & meeting rail (offset slightly in depth for upper/lower sash realism!)
    bm_box(bm, _p(0, -0.02, 0.02), (w - 2 * fw - 0.006, 0.055, 0.048), rot=(0, 0, rot_z), bevel=0.004, segments=1, mat_idx=mat_frame)
    for ix in range(1, mullions_x):
        ux = -w * 0.5 + w * (ix / mullions_x)
        bm_box(bm, _p(ux, -0.015, 0.0), (0.028, 0.040, h - 2 * fw - 0.008), rot=(0, 0, rot_z), bevel=0.003, segments=1, mat_idx=mat_frame)
    for iy in range(1, mullions_y):
        uz = -h * 0.5 + h * (iy / mullions_y)
        if abs(uz - 0.02) < 0.08:
            continue
        bm_box(bm, _p(0, -0.015, uz), (w - 2 * fw - 0.008, 0.036, 0.026), rot=(0, 0, rot_z), bevel=0.003, segments=1, mat_idx=mat_frame)
    # Recessed glazing pane (thin beveled box so closed manifold with zero dup verts!)
    bm_box(bm, _p(0, 0.018, 0.0), (w - 2 * fw - 0.010, 0.014, h - 2 * fw - 0.010), rot=(0, 0, rot_z), bevel=0.001, segments=1, mat_idx=mat_glass)
    # Optional open louvered shutters flanking exterior face
    if shutters:
        sh_w = min(w * 0.48, 0.55)
        for s in (-1, 1):
            sx = s * (w * 0.5 + sh_w * 0.5 + 0.04)
            bm_box(bm, _p(sx, -wall_thick * 0.5 - 0.035, 0.0), (sh_w, 0.04, h - 0.02), rot=(0, 0, rot_z), bevel=0.005, segments=1, mat_idx=mat_shutter)
            n_slats = max(5, int(h * 7))
            for k in range(n_slats):
                sz = -h * 0.42 + (k / max(1, n_slats - 1)) * (h * 0.84)
                bm_box(bm, _p(sx, -wall_thick * 0.5 - 0.052, sz), (sh_w - 0.09, 0.022, 0.035), rot=(0.45, 0, rot_z), bevel=0.002, segments=1, mat_idx=mat_shutter)
    # Optional storm boards across damaged window
    if boarded:
        rng = random.Random(seed)
        for bi in range(4):
            bz = -h * 0.34 + bi * (h * 0.23) + rng.uniform(-0.04, 0.04)
            tilt = rng.uniform(-0.18, 0.18)
            bm_box(bm, _p(rng.uniform(-0.06, 0.06), -wall_thick * 0.5 - 0.04 - (bi % 2) * 0.025, bz), (w + 0.32, 0.028, 0.14), rot=(0, tilt, rot_z), bevel=0.004, segments=1, mat_idx=mat_board)


def bm_pitched_shingle_roof(
    bm: bmesh.types.BMesh,
    cx: float, cy: float, z_eave: float,
    w: float, d: float, h_ridge: float,
    overhang_x: float = 0.45,
    overhang_y: float = 0.45,
    mat_deck: int = 0,
    mat_slate: int = 0,
    mat_ridge: int = 0,
    mat_fascia: int = 0,
    mat_gable: int = 0,
    tile_courses: int = 8,
    corrugated: bool = False,
) -> None:
    """Real architectural pitched roof with solid gable prisms, rafter tails, fascia boards,
    ridge cap, and overlapping beveled slate tile courses (or corrugated standing-seam ribs!)."""
    # Solid closed manifold gables sealing attic at both ends
    for sx in (-1, 1):
        bm_prism_gable(bm, cx + sx * (w * 0.5 - 0.14), cy, z_eave, 0.28, d - 0.02, h_ridge, mat_idx=mat_gable)

    half_span = d * 0.5 + overhang_y
    slope_len = math.hypot(half_span, h_ridge)
    ang = math.atan2(h_ridge, half_span)
    rw = w + overhang_x * 2.0

    for s in (-1, 1):
        # Structural roof deck
        sy_c = cy + s * (half_span * 0.5)
        sz_c = z_eave + h_ridge * 0.5 - 0.05
        bm_box(bm, (cx, sy_c, sz_c), (rw, slope_len, 0.14), rot=(-s * ang, 0, 0), bevel=0.012, segments=1, mat_idx=mat_deck)
        # Fascia board at eave
        bm_box(bm, (cx, cy + s * half_span, z_eave - 0.08), (rw, 0.05, 0.20), bevel=0.006, segments=1, mat_idx=mat_fascia)
        # Exposed timber rafter tails under eave
        n_raf = max(6, int(rw / 0.85))
        for ri in range(n_raf):
            rx = cx - rw * 0.48 + (ri / max(1, n_raf - 1)) * (rw * 0.96)
            bm_box(bm, (rx, cy + s * (half_span - 0.18), z_eave - 0.10), (0.07, 0.55, 0.11), rot=(-s * ang, 0, 0), bevel=0.006, segments=1, mat_idx=mat_fascia)
        # Overlapping slate courses OR corrugated standing-seam ribs
        if corrugated:
            n_ribs = max(12, int(rw / 0.36))
            for ri in range(n_ribs):
                rx = cx - rw * 0.49 + (ri / max(1, n_ribs - 1)) * (rw * 0.98)
                bm_box(bm, (rx, sy_c, sz_c + 0.095), (0.045, slope_len, 0.055), rot=(-s * ang, 0, 0), bevel=0.008, segments=1, mat_idx=mat_slate)
        else:
            course_step = slope_len / max(1, tile_courses)
            for ci in range(tile_courses):
                t = (ci + 0.5) / tile_courses
                ty = cy + s * (half_span * (1.0 - t))
                tz = z_eave + h_ridge * t + 0.045 + 0.012
                # Slight tilt overlap creates crisp shadow lines across every course!
                bm_box(bm, (cx, ty, tz), (rw + 0.02, course_step * 1.18, 0.036), rot=(-s * (ang + 0.045), 0, 0), bevel=0.005, segments=1, mat_idx=mat_slate)
                # Vertical shingle split seams along course for realistic staggered silhouette
                n_cols = max(8, int(rw / 0.55))
                if ci % 2 == 1:
                    col_off = 0.27
                else:
                    col_off = 0.0
                for ki in range(n_cols):
                    kx = cx - rw * 0.48 + (ki / max(1, n_cols - 1)) * (rw * 0.96) + col_off
                    if abs(kx - cx) > rw * 0.485:
                        continue
                    bm_box(bm, (kx, ty, tz + 0.018), (0.018, course_step * 1.05, 0.018), rot=(-s * (ang + 0.045), 0, 0), bevel=0.0, segments=0, mat_idx=mat_deck)

    # Half-round ridge cap tiles
    n_rc = max(6, int(rw / 0.65))
    for ri in range(n_rc):
        rx = cx - rw * 0.5 + (ri + 0.5) * (rw / n_rc)
        bm_cyl(bm, (rx, cy, z_eave + h_ridge + 0.07), 0.13, 0.125, rw / n_rc - 0.015, segments=12, rot=(0, math.pi / 2, 0), mat_idx=mat_ridge)
    # Bargeboards on both gable ends (2mm X stagger prevents coincident apex vertices)
    for sx in (-1, 1):
        for s in (-1, 1):
            bx = cx + sx * (rw * 0.5 - 0.02) + s * 0.002
            bm_box(bm, (bx, cy + s * (half_span * 0.5), z_eave + h_ridge * 0.5 - 0.02), (0.06, slope_len + 0.08, 0.22), rot=(-s * ang, 0, 0), bevel=0.008, segments=1, mat_idx=mat_fascia)


def bm_gutter_and_downpipe(
    bm: bmesh.types.BMesh,
    x0: float, x1: float, y: float, z_eave: float,
    downpipe_x: float, z_ground: float = 0.0,
    side_sign_y: float = -1.0,
    mat_idx: int = 0,
) -> None:
    """Half-round eave gutter with brackets, hopper head, clipped vertical downpipe & shoe."""
    gw = abs(x1 - x0)
    gc = (x0 + x1) * 0.5
    gy = y + side_sign_y * 0.09
    bm_cyl(bm, (gc, gy, z_eave - 0.14), 0.065, 0.065, gw, segments=12, rot=(0, math.pi / 2, 0), mat_idx=mat_idx)
    n_brk = max(3, int(gw / 1.4))
    for i in range(n_brk):
        bx = min(x0, x1) + (i / max(1, n_brk - 1)) * gw
        bm_box(bm, (bx, y + side_sign_y * 0.04, z_eave - 0.16), (0.025, 0.12, 0.09), bevel=0.003, segments=1, mat_idx=mat_idx)
    # Hopper head & swan neck
    bm_box(bm, (downpipe_x, gy, z_eave - 0.24), (0.20, 0.16, 0.18), bevel=0.01, segments=1, mat_idx=mat_idx)
    pipe_h = max(0.2, z_eave - 0.28 - z_ground - 0.15)
    bm_cyl(bm, (downpipe_x, y + side_sign_y * 0.055, z_ground + 0.15 + pipe_h * 0.5), 0.046, 0.046, pipe_h, segments=12, mat_idx=mat_idx)
    # Wall clips every ~1.2m
    n_clips = max(2, int(pipe_h / 1.2))
    for ci in range(n_clips):
        cz = z_ground + 0.55 + ci * 1.15
        if cz < z_eave - 0.35:
            bm_box(bm, (downpipe_x, y + side_sign_y * 0.04, cz), (0.14, 0.09, 0.035), bevel=0.004, segments=1, mat_idx=mat_idx)
    # Kicked outlet shoe at bottom
    bm_cyl(bm, (downpipe_x, y + side_sign_y * 0.11, z_ground + 0.14), 0.048, 0.052, 0.18, segments=12, rot=(side_sign_y * 0.65, 0, 0), mat_idx=mat_idx)


def bm_staircase(
    bm: bmesh.types.BMesh,
    origin: Sequence[float],
    width: float,
    rise_total: float,
    run_total: float,
    n_steps: int,
    mat_tread: int = 0,
    mat_stringer: int = 0,
    mat_loose_tread: Optional[int] = None,
    loose_index: int = -1,
    railing_side: int = -1,
) -> None:
    """Real staircase with twin sloped stringers, risers, overhanging treads, newels, balusters & handrail."""
    ox, oy, oz = origin
    dy = run_total / n_steps
    dz = rise_total / n_steps
    slope_len = math.hypot(run_total, rise_total)
    ang = math.atan2(rise_total, run_total)

    # Twin stringers
    for sx in (-1, 1):
        bm_box(bm, (ox + sx * (width * 0.5 - 0.03), oy + run_total * 0.5, oz + rise_total * 0.5 - 0.08),
               (0.05, slope_len, 0.24), rot=(ang, 0, 0), bevel=0.006, segments=1, mat_idx=mat_stringer)
    for i in range(n_steps):
        sy = oy + (i + 0.5) * dy
        sz = oz + (i + 1) * dz
        tm = mat_loose_tread if (mat_loose_tread is not None and i == loose_index) else mat_tread
        bm_box(bm, (ox, sy, sz - 0.02), (width, dy + 0.035, 0.04), bevel=0.005, segments=1, mat_idx=tm)
        bm_box(bm, (ox, sy - dy * 0.45, sz - dz * 0.5), (width - 0.06, 0.028, dz + 0.02), bevel=0.002, segments=1, mat_idx=mat_stringer)
    if railing_side != 0:
        rx = ox + railing_side * (width * 0.5 - 0.035)
        bm_box(bm, (rx, oy, oz + 0.52), (0.09, 0.09, 1.04), bevel=0.01, segments=2, mat_idx=mat_stringer)
        bm_box(bm, (rx, oy + run_total, oz + rise_total + 0.52), (0.09, 0.09, 1.04), bevel=0.01, segments=2, mat_idx=mat_stringer)
        for i in range(0, n_steps):
            by = oy + (i + 0.5) * dy
            tread_top = oz + (i + 1) * dz
            rail_bot = oz + ((by - oy) / max(1e-4, run_total)) * rise_total + 0.89
            bh = max(0.20, rail_bot - tread_top)
            bm_box(bm, (rx, by, tread_top + bh * 0.5), (0.036, 0.036, bh), bevel=0.004, segments=1, mat_idx=mat_stringer)
        bm_box(bm, (rx, oy + run_total * 0.5, oz + rise_total * 0.5 + 0.92), (0.075, slope_len + 0.12, 0.055), rot=(ang, 0, 0), bevel=0.012, segments=2, mat_idx=mat_tread)


def create_armature(
    name: str,
    bone_defs: Sequence[Tuple[str, Sequence[float], Sequence[float], Optional[str]]],
    col: bpy.types.Collection,
) -> bpy.types.Object:
    arm_data = bpy.data.armatures.new(name)
    arm_obj = bpy.data.objects.new(name, arm_data)
    col.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    created = {}
    for bname, head, tail, parent_name in bone_defs:
        eb = arm_data.edit_bones.new(bname)
        eb.head = Vector(head)
        tv = Vector(tail)
        if (tv - eb.head).length < 1e-4:
            tv = eb.head + Vector((0, 0, 0.05))
        eb.tail = tv
        if parent_name and parent_name in created:
            eb.parent = created[parent_name]
        created[bname] = eb
    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def bind_rigid(obj: bpy.types.Object, arm_obj: bpy.types.Object, bone_name: str) -> None:
    bpy.context.view_layer.update()
    wm = obj.matrix_world.copy()
    obj.parent = arm_obj
    obj.parent_type = "BONE"
    obj.parent_bone = bone_name
    bone = arm_obj.data.bones[bone_name]
    bmat = arm_obj.matrix_world @ bone.matrix_local @ Matrix.Translation((0.0, bone.length, 0.0))
    obj.matrix_parent_inverse = bmat.inverted()
    obj.matrix_world = wm


def bind_skin_weights(obj: bpy.types.Object, arm_obj: bpy.types.Object, weight_fn, max_influences: int = 4) -> None:
    """Clean normalized skin weighting clamped to <= max_influences per vertex (0 unweighted verts!)."""
    mesh = obj.data
    bnames = [b.name for b in arm_obj.data.bones]
    groups = {k: obj.vertex_groups.get(k) or obj.vertex_groups.new(name=k) for k in bnames}
    mw = obj.matrix_world
    fallback = bnames[0]
    for v in mesh.vertices:
        wp = mw @ v.co
        wlist = [(b, float(w)) for b, w in weight_fn(wp) if w > 1e-4 and b in groups]
        if not wlist:
            groups[fallback].add([v.index], 1.0, "REPLACE")
            continue
        wlist.sort(key=lambda x: -x[1])
        wlist = wlist[:max_influences]
        tot = sum(w for _, w in wlist)
        for bn, w in wlist:
            groups[bn].add([v.index], w / tot, "REPLACE")
    mod = obj.modifiers.get("Armature") or obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm_obj
    bpy.context.view_layer.update()
    wm = obj.matrix_world.copy()
    obj.parent = arm_obj
    obj.matrix_parent_inverse = arm_obj.matrix_world.inverted()
    obj.matrix_world = wm


def create_action_slot(name: str, obj: bpy.types.Object, fake_user: bool = True) -> bpy.types.Action:
    act = bpy.data.actions.get(name)
    if act is not None:
        bpy.data.actions.remove(act)
    act = bpy.data.actions.new(name=name)
    act.use_fake_user = fake_user
    if obj.animation_data is None:
        obj.animation_data_create()
    obj.animation_data.action = act
    slot = act.slots.new(id_type="OBJECT", name=obj.name)
    obj.animation_data.action_slot = slot
    if bpy.app.version >= (5, 0, 0):
        from bpy_extras.anim_utils import action_ensure_channelbag_for_slot
        action_ensure_channelbag_for_slot(act, slot)
    else:
        layer = act.layers[0] if act.layers else act.layers.new("Layer")
        strip = layer.strips[0] if layer.strips else layer.strips.new(type="KEYFRAME")
        strip.channelbag(slot, ensure=True)
    return act


def set_pose_keys(
    arm_obj: bpy.types.Object,
    action_name: str,
    keyframes: Dict[int, Dict[str, Tuple[Optional[Sequence[float]], Optional[Sequence[float]]]]],
    markers: Optional[Dict[int, str]] = None,
    push_nla: bool = True,
) -> bpy.types.Action:
    act = create_action_slot(action_name, arm_obj)
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
        pb.scale = (1, 1, 1)
    for fr in sorted(keyframes.keys()):
        bpy.context.scene.frame_set(fr)
        for bname, (loc, rot) in keyframes[fr].items():
            pb = arm_obj.pose.bones.get(bname)
            if pb is None:
                continue
            pb.rotation_mode = "XYZ"
            if loc is not None:
                pb.location = Vector(loc)
                pb.keyframe_insert(data_path="location", frame=fr)
            if rot is not None:
                pb.rotation_euler = Euler(rot, "XYZ")
                pb.keyframe_insert(data_path="rotation_euler", frame=fr)
    if markers:
        for fr, lbl in markers.items():
            pm = act.pose_markers.new(lbl)
            pm.frame = fr
    if push_nla:
        tr = arm_obj.animation_data.nla_tracks.new()
        tr.name = action_name
        st = tr.strips.new(action_name, int(min(keyframes.keys())), act)
        st.action_slot = arm_obj.animation_data.action_slot
        tr.mute = True
    arm_obj.animation_data.action = None
    for pb in arm_obj.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
    bpy.context.scene.frame_set(1)
    return act


def set_obj_keys(
    obj: bpy.types.Object,
    action_name: str,
    keyframes: Dict[int, Dict[str, Sequence[float]]],
    push_nla: bool = True,
) -> bpy.types.Action:
    act = create_action_slot(action_name, obj)
    obj.rotation_mode = "XYZ"
    for fr in sorted(keyframes.keys()):
        for prop, val in keyframes[fr].items():
            setattr(obj, prop, val)
            obj.keyframe_insert(data_path=prop, frame=fr)
    if push_nla:
        tr = obj.animation_data.nla_tracks.new()
        tr.name = action_name
        st = tr.strips.new(action_name, int(min(keyframes.keys())), act)
        st.action_slot = obj.animation_data.action_slot
        tr.mute = True
    first = keyframes[min(keyframes.keys())]
    for prop, val in first.items():
        setattr(obj, prop, val)
    obj.animation_data.action = None
    return act


def make_socket(name: str, loc: Sequence[float], col: bpy.types.Collection, parent=None, rot=(0, 0, 0), size=0.12):
    e = bpy.data.objects.new(name, None)
    e.empty_display_type = "ARROWS"
    e.empty_display_size = size
    e.location = Vector(loc)
    e.rotation_euler = Euler(rot, "XYZ")
    col.objects.link(e)
    if parent is not None:
        e.parent = parent
    return e


def make_box_collision_hull(
    boxes: Sequence[Tuple[Sequence[float], Sequence[float]]],
    name: str,
    col: bpy.types.Collection,
) -> bpy.types.Object:
    """Build clean watertight convex-box collision geometry (UCX/COL) preserving open doorways."""
    bm = bmesh.new()
    for center, size in boxes:
        bm_box(bm, center, size, bevel=0.0, segments=0, mat_idx=0, smooth=False)
    obj = finalize_bm(bm, name, col, clean=False, smooth=False)
    obj.display_type = "WIRE"
    obj.hide_render = True
    return obj


def make_collision_copy(obj: bpy.types.Object, name: str, col: bpy.types.Collection, ratio: float = 0.08) -> bpy.types.Object:
    """Create a simplified bounding-box collision proxy mesh (COL_*) hidden from render (never shredded shards!)."""
    corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    mn = Vector((min(c.x for c in corners), min(c.y for c in corners), min(c.z for c in corners)))
    mx = Vector((max(c.x for c in corners), max(c.y for c in corners), max(c.z for c in corners)))
    return make_box_collision_hull([((mn + mx) * 0.5, mx - mn)], name, col)


def make_lod_tiers(
    src_obj: bpy.types.Object,
    col: bpy.types.Collection,
    ratios: Tuple[float, float, float] = (0.62, 0.38, 0.20),
    prefix: Optional[str] = None,
    smooth: bool = False,
) -> Dict[str, bpy.types.Object]:
    """Generate clean progressive LOD1, LOD2, LOD3 sibling objects with real tri reduction."""
    base_name = prefix or src_obj.name.replace("_LOD0", "")
    lods = {"LOD0": src_obj}
    bpy.context.view_layer.update()
    for idx, r in enumerate(ratios, start=1):
        me = src_obj.data.copy()
        lname = f"{base_name}_LOD{idx}"
        me.name = lname
        lo = bpy.data.objects.new(lname, me)
        lo.matrix_world = src_obj.matrix_world.copy()
        col.objects.link(lo)
        if len(me.polygons) > 32:
            mod_c = lo.modifiers.new("LODCol", "DECIMATE")
            mod_c.decimate_type = "COLLAPSE"
            mod_c.ratio = max(0.16, min(0.85, float(r)))
            mod_c.use_collapse_triangulate = True
            if hasattr(mod_c, "delimit"):
                mod_c.delimit = {"MATERIAL"}
            try:
                with bpy.context.temp_override(object=lo, active_object=lo, selected_objects=[lo]):
                    bpy.ops.object.modifier_apply(modifier=mod_c.name)
            except RuntimeError:
                pass
            bm = bmesh.new()
            bm.from_mesh(lo.data)
            for f in bm.faces:
                f.smooth = smooth
            bm.to_mesh(lo.data)
            bm.free()
            lo.data.update()
        lo.hide_render = True
        lo.hide_viewport = True
        lods[f"LOD{idx}"] = lo
    return lods


def tri_count(obj: bpy.types.Object, evaluated: bool = True) -> int:
    if obj.type != "MESH":
        return 0
    if evaluated:
        deps = bpy.context.evaluated_depsgraph_get()
        eo = obj.evaluated_get(deps)
        em = eo.to_mesh()
        em.calc_loop_triangles()
        cnt = len(em.loop_triangles)
        eo.to_mesh_clear()
        return cnt
    obj.data.calc_loop_triangles()
    return len(obj.data.loop_triangles)


def export_isolated_glb(
    filepath: Path,
    objs: Sequence[bpy.types.Object],
    only_action_prefix: Optional[str] = None,
    image_format: str = "JPEG",
    image_quality: int = 86,
) -> None:
    """Export strictly the selected objects + ONLY their own actions (ZERO leaked actions!)."""
    filepath.parent.mkdir(parents=True, exist_ok=True)
    allowed_actions = set()
    for o in objs:
        if o.animation_data:
            if o.animation_data.action:
                allowed_actions.add(o.animation_data.action.name)
            for tr in o.animation_data.nla_tracks:
                for st in tr.strips:
                    if st.action:
                        if only_action_prefix is None or st.action.name.startswith(only_action_prefix):
                            allowed_actions.add(st.action.name)

    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.hide_viewport = False
        o.select_set(True)
    kwargs = dict(
        filepath=str(filepath),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_animations=len(allowed_actions) > 0,
        export_nla_strips=len(allowed_actions) > 0,
        export_materials="EXPORT",
        export_cameras=False,
        export_lights=False,
        export_image_format=image_format,
        export_jpeg_quality=image_quality,
    )
    if len(allowed_actions) > 0:
        kwargs["export_animation_mode"] = "NLA_TRACKS"
    bpy.ops.export_scene.gltf(**kwargs)
    normalize_roughness(filepath, filepath)


def save_blend(filepath: Path, pack_images: bool = False) -> None:
    filepath.parent.mkdir(parents=True, exist_ok=True)
    if pack_images:
        try:
            bpy.ops.file.pack_all()
        except Exception:
            pass
        bpy.ops.wm.save_as_mainfile(filepath=str(filepath), compress=True)
    else:
        bpy.ops.wm.save_as_mainfile(filepath=str(filepath), compress=True)
        try:
            bpy.ops.file.make_paths_relative()
            bpy.ops.wm.save_as_mainfile(filepath=str(filepath), compress=True)
        except Exception:
            pass


def write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2), encoding="utf-8")


def add_scale_human_proxy(col: bpy.types.Collection, loc: Sequence[float] = (0, 0, 0), mat=None) -> bpy.types.Object:
    """Create an accurate 1.75m human silhouette stand-in for door/stair height checks ONLY."""
    bm = bmesh.new()
    # Legs (0.0 -> 0.88m)
    for sx in (-0.11, 0.11):
        bm_cyl(bm, (sx, 0.0, 0.44), 0.065, 0.085, 0.88, segments=10, mat_idx=0)
    # Torso (0.88 -> 1.46m)
    bm_box(bm, (0.0, 0.0, 1.17), (0.42, 0.24, 0.58), bevel=0.05, segments=2, mat_idx=0, smooth=True)
    # Arms (shoulder radius = 0.24)
    for sx in (-0.27, 0.27):
        bm_cyl(bm, (sx, 0.0, 1.14), 0.045, 0.058, 0.62, segments=10, mat_idx=0)
    # Head (1.50 -> 1.75m)
    res = bmesh.ops.create_uvsphere(bm, u_segments=14, v_segments=10, radius=0.115)
    bmesh.ops.transform(bm, matrix=Matrix.Translation((0, 0, 1.635)) @ Matrix.Diagonal((0.92, 1.0, 1.08, 1.0)), verts=res["verts"])
    obj = finalize_bm(bm, "REF_HumanScale_175cm", col, [mat] if mat else None, smooth=True)
    obj.location = Vector(loc)
    return obj
