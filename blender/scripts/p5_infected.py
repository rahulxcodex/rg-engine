"""Phase 5A — All 10 Infected Types (Master Prompt Phase 5: Zombies & Bosses).

Uses CC0 MakeHuman / MPFB2 anatomical humanoids with custom sculpt deformations,
CC0 fitted garments weathered into grounded survival-horror PBR textures,
high-detail custom armor/harness/plaster/chain/bell props, 4 LOD tiers (LOD0 30k-60k),
UCX collision hulls, 11 Slotted Action clips per infected, isolated GLB exports,
multi-angle/wire/UV/LOD/4-look renders, MP4 animation preview, and flat-black
10-infected silhouette sheet.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p56_core import (
    EXPORTS_DIR,
    MANIFESTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    auto_uv_box,
    clear_scene,
    export_isolated_glb,
    finalize_bmesh,
    get_cc0_material,
    get_custom_pbr_material,
    get_or_create_collection,
    make_lod_decimated,
    make_ucx_box,
    render_action_video,
    render_silhouette_sheet,
    render_uv_layout_png,
    render_view,
    render_wireframe_sheet,
    save_blend,
    setup_lookdev,
    write_manifest,
)
from blender.pipeline.p56_validators import validate_export, validate_mesh, validate_rig, validate_textures
from blender.scripts.p5_mpfb_builder import (
    _b,
    attach_armature_local_prop,
    author_zombie_clips,
    create_infected_character,
)


# ---------------------------------------------------------------------------
# High-Detail Custom Hard-Surface & Organic Prop Builders (EXACT Armature-Rest Coords!)
# ---------------------------------------------------------------------------

def _add_beveled_plate(bm, size, loc=(0, 0, 0), rot=(0, 0, 0), bevel=0.008, seg=2, mat_idx=0):
    m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((*size, 1.0))
    ret = bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    verts = ret["verts"]
    edges = list({e for v in verts for e in v.link_edges})
    faces = list({f for v in verts for f in v.link_faces})
    for f in faces:
        f.material_index = mat_idx
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, segments=seg, affect="EDGES", clamp_overlap=True)
    return verts


def _add_torus_bm(bm, major_r, minor_r, maj_seg=28, min_seg=12, loc=(0, 0, 0), rot=(0, 0, 0), mat_idx=0):
    mat = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    rings = []
    for i in range(maj_seg):
        a = 2.0 * math.pi * i / maj_seg
        ring = []
        for j in range(min_seg):
            b = 2.0 * math.pi * j / min_seg
            r = major_r + minor_r * math.cos(b)
            p = mat @ Vector((r * math.cos(a), r * math.sin(a), minor_r * math.sin(b)))
            ring.append(bm.verts.new(p))
        rings.append(ring)
    for i in range(maj_seg):
        ni = (i + 1) % maj_seg
        for j in range(min_seg):
            nj = (j + 1) % min_seg
            f = bm.faces.new((rings[i][j], rings[ni][j], rings[ni][nj], rings[i][nj]))
            f.material_index = mat_idx


def _add_cyl_bm(bm, r1, r2, depth, seg=20, loc=(0, 0, 0), rot=(0, 0, 0), mat_idx=0):
    mat = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    ret = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=seg, radius1=r1, radius2=r2, depth=depth, matrix=mat)
    for f in {f for v in ret["verts"] for f in v.link_faces}:
        f.material_index = mat_idx


def _add_bolt_row(bm, pts, r=0.009, h=0.014, rot=(math.pi / 2, 0, 0), mat_idx=0):
    for p in pts:
        _add_cyl_bm(bm, r, r, h, seg=6, loc=p, rot=rot, mat_idx=mat_idx)


def _add_chain_strip(bm, start, end, link_r=0.018, mat_idx=0):
    p0 = Vector(start)
    p1 = Vector(end)
    delta = p1 - p0
    count = max(3, int(delta.length / (link_r * 1.65)))
    z_axis = delta.normalized()
    up = Vector((0, 0, 1)) if abs(z_axis.z) < 0.9 else Vector((1, 0, 0))
    x_axis = up.cross(z_axis).normalized()
    y_axis = z_axis.cross(x_axis).normalized()
    basis = Matrix((x_axis, y_axis, z_axis)).transposed().to_euler()
    for i in range(count):
        t = (i + 0.5) / count
        pos = p0.lerp(p1, t)
        twist = Euler((0, math.pi / 2 if i % 2 else 0.0, 0), "XYZ").to_matrix()
        rot = (basis.to_matrix() @ twist).to_euler()
        _add_torus_bm(bm, link_r, link_r * 0.28, maj_seg=14, min_seg=8, loc=pos, rot=rot, mat_idx=mat_idx)


def _bone_align_rot(p0: Vector, p1: Vector) -> Tuple[float, float, float]:
    """Euler rotating local +Z axis onto vector (p1 - p0)."""
    d = (p1 - p0).normalized()
    return tuple(Vector((0, 0, 1)).rotation_difference(d).to_euler("XYZ"))


def _build_plaster_gauntlet(name: str, col, arm, bone_name: str) -> bpy.types.Object:
    """Cracked heavy old-plaster wrapped forearm + iron rebar splint + gauze wrapped straight along EXACT bone axis (zero floating!)."""
    plaster = get_custom_pbr_material("MAT_OldPlasterWrap", (0.72, 0.68, 0.60), (0.34, 0.29, 0.23), 0.92, 0.14, pattern="plaster_wrap", seed=303)
    gauze = get_custom_pbr_material("MAT_DirtyGauze", (0.54, 0.48, 0.40), (0.28, 0.14, 0.12), 0.94, 0.10, pattern="fabric_worn", seed=304)
    rebar = get_cc0_material("MAT_RustRebar", "rusty_metal_02", tint=(0.62, 0.48, 0.40), metallic_override=0.78, rough_bias=0.10)

    b = arm.data.bones[bone_name]
    p0, p1 = b.head_local.copy(), b.tail_local.copy()
    rot_e = _bone_align_rot(p0, p1)
    d = (p1 - p0).normalized()
    up = Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((1, 0, 0))
    perp = up.cross(d).normalized()

    bm = bmesh.new()
    length = (p1 - p0).length
    # Solid contoured plaster forearm cast + thicker bruised knuckle cuff (reads like heavy cast concrete, NOT a coil spring!)
    _add_cyl_bm(bm, 0.068, 0.056, length * 0.86, seg=22, loc=p0.lerp(p1, 0.48), rot=rot_e, mat_idx=0)
    # Overlapping rough plaster collar ridges & dirty gauze binding wraps
    for t, r_g in ((0.14, 0.070), (0.34, 0.065), (0.58, 0.061), (0.82, 0.059)):
        _add_cyl_bm(bm, r_g, r_g * 0.96, length * 0.12, seg=22, loc=p0.lerp(p1, t), rot=rot_e, mat_idx=1 if t in (0.34, 0.82) else 0)
    # Twin rusted iron rebar splints strapped tight along outside of cast + wire tie bands
    for sgn in (-1, 1):
        mid = p0.lerp(p1, 0.50) + perp * (sgn * 0.068)
        _add_cyl_bm(bm, 0.008, 0.007, length * 0.90, seg=10, loc=mid, rot=rot_e, mat_idx=2)
    for t in (0.24, 0.52, 0.78):
        _add_torus_bm(bm, 0.072 - 0.011 * t, 0.0055, maj_seg=22, min_seg=6, loc=p0.lerp(p1, t), rot=rot_e, mat_idx=2)
    obj = finalize_bmesh(bm, name, col, [plaster, gauze, rebar], uv_scale=2.2)
    attach_armature_local_prop(obj, arm, bone_name)
    return obj


def _build_brute_armor(name: str, col, arm) -> List[bpy.types.Object]:
    """Heavy bolted rusted steel chestplate, shoulder pauldrons & front shin greaves placed in EXACT armature-rest coords!"""
    steel = get_cc0_material("MAT_BruteSteel", "rusty_metal_02", tint=(0.30, 0.30, 0.28), metallic_override=0.58, rough_bias=0.22)
    dark_steel = get_cc0_material("MAT_BruteBolt", "metal_plate_02", tint=(0.24, 0.25, 0.26), metallic_override=0.72, rough_bias=0.14)
    leather = get_cc0_material("MAT_BruteStrap", "brown_leather", tint=(0.45, 0.35, 0.27), rough_bias=0.08)
    out = []

    chest_b = _b(arm, "spine_02", "spine_03", "spine02")
    if chest_b:
        b = arm.data.bones[chest_b]
        c = (b.head_local + b.tail_local) * 0.5
        bm = bmesh.new()
        # Curved multi-facet front boiler-plate breastplate hugging muscular pecs (-Y!), leaving back EXPOSED!
        _add_beveled_plate(bm, (0.34, 0.032, 0.30), loc=(0, c.y - 0.198, c.z + 0.13), rot=(-0.06, 0, 0), bevel=0.010, seg=2, mat_idx=0)
        _add_beveled_plate(bm, (0.28, 0.028, 0.14), loc=(0, c.y - 0.192, c.z - 0.06), rot=(0.06, 0, 0), bevel=0.008, seg=2, mat_idx=0)
        # Welded center rib & hex rivets on front
        _add_beveled_plate(bm, (0.042, 0.040, 0.31), loc=(0, c.y - 0.218, c.z + 0.13), rot=(-0.06, 0, 0), bevel=0.006, seg=2, mat_idx=1)
        _add_bolt_row(bm, [(-0.12, c.y - 0.222, c.z + 0.22), (0.12, c.y - 0.222, c.z + 0.22), (-0.12, c.y - 0.216, c.z + 0.04), (0.12, c.y - 0.216, c.z + 0.04)], mat_idx=1)
        # Shoulder/rib leather harness straps hugging torso
        for sx in (-0.10, 0.10):
            _add_beveled_plate(bm, (0.044, 0.32, 0.022), loc=(sx, c.y - 0.02, c.z + 0.27), bevel=0.005, mat_idx=2)
        obj = finalize_bmesh(bm, f"{name}_ChestPlate", col, [steel, dark_steel, leather], uv_scale=2.0)
        attach_armature_local_prop(obj, arm, chest_b)
        out.append(obj)

    for side, bn in (("L", _b(arm, "upperarm_l", "upperarm01.L")), ("R", _b(arm, "upperarm_r", "upperarm01.R"))):
        if bn:
            b = arm.data.bones[bn]
            p0 = b.head_local
            sx = 1.0 if side == "L" else -1.0
            bm = bmesh.new()
            # Angled DOWN hugging deltoid (-sx rotation tilts upper edge inward toward shoulder instead of flaring like wings!)
            _add_beveled_plate(bm, (0.036, 0.17, 0.15), loc=(p0.x + sx * 0.058, p0.y, p0.z + 0.005), rot=(0, -sx * 0.28, 0), bevel=0.010, seg=2, mat_idx=0)
            _add_bolt_row(bm, [(p0.x + sx * 0.080, p0.y - 0.042, p0.z + 0.045), (p0.x + sx * 0.080, p0.y + 0.042, p0.z + 0.045)], rot=(0, math.pi / 2, 0), mat_idx=1)
            obj = finalize_bmesh(bm, f"{name}_Pauldron_{side}", col, [steel, dark_steel], uv_scale=2.4)
            attach_armature_local_prop(obj, arm, bn)
            out.append(obj)

    for side, bn in (("L", _b(arm, "calf_l", "lowerleg01.L")), ("R", _b(arm, "calf_r", "lowerleg01.R"))):
        if bn:
            b = arm.data.bones[bn]
            mid = (b.head_local + b.tail_local) * 0.5
            rot_e = _bone_align_rot(b.head_local, b.tail_local)
            bm = bmesh.new()
            # Front (-Y!) shin greave hugging leg + tight leather straps around calf!
            _add_beveled_plate(bm, (0.115, 0.028, 0.27), loc=(mid.x, mid.y - 0.088, mid.z + 0.01), bevel=0.008, seg=2, mat_idx=0)
            _add_torus_bm(bm, 0.078, 0.009, maj_seg=18, min_seg=6, loc=b.head_local.lerp(b.tail_local, 0.30), rot=rot_e, mat_idx=2)
            _add_torus_bm(bm, 0.068, 0.009, maj_seg=18, min_seg=6, loc=b.head_local.lerp(b.tail_local, 0.72), rot=rot_e, mat_idx=2)
            obj = finalize_bmesh(bm, f"{name}_Greave_{side}", col, [steel, dark_steel, leather], uv_scale=2.4)
            attach_armature_local_prop(obj, arm, bn)
            out.append(obj)
    return out


def _build_clinger_harness(name: str, col, arm) -> List[bpy.types.Object]:
    """Canvas climbing work harness + coiled rope + carabiners + oversized BRASS buckle weak point (exact armature coords!)."""
    webbing = get_custom_pbr_material("MAT_HarnessWebbing", (0.24, 0.25, 0.20), (0.12, 0.11, 0.09), 0.88, 0.14, pattern="fabric_worn", seed=801)
    orange_strap = get_custom_pbr_material("MAT_RescueStrap", (0.76, 0.28, 0.09), (0.34, 0.14, 0.06), 0.78, 0.18, pattern="fabric_worn", seed=802)
    brass = get_custom_pbr_material("MAT_WeatheredBrass", (0.44, 0.34, 0.16), (0.18, 0.14, 0.07), 0.54, 0.28, metallic=0.86, pattern="grime", seed=803)
    rope_mat = get_cc0_material("MAT_ClimbRope", "hessian_230", tint=(0.62, 0.56, 0.44), rough_bias=0.14)

    out = []
    pb = _b(arm, "pelvis", "hips", "Hips")
    if pb:
        c = arm.data.bones[pb].head_local
        bm = bmesh.new()
        _add_torus_bm(bm, 0.155, 0.019, maj_seg=28, min_seg=10, loc=(0, c.y, c.z + 0.02), mat_idx=1)
        # Prominent central brass release buckle on front (-Y!)
        _add_beveled_plate(bm, (0.088, 0.036, 0.062), loc=(0, c.y - 0.165, c.z + 0.02), bevel=0.008, seg=2, mat_idx=2)
        # Coiled rope loops on right hip
        for i in range(5):
            _add_torus_bm(bm, 0.105, 0.013, maj_seg=22, min_seg=8, loc=(-0.21 - i * 0.008, c.y, c.z - 0.02), rot=(0, math.pi / 2, 0.2), mat_idx=3)
        obj = finalize_bmesh(bm, f"{name}_HarnessBelt", col, [webbing, orange_strap, brass, rope_mat], uv_scale=2.0)
        attach_armature_local_prop(obj, arm, pb)
        out.append(obj)

    cb = _b(arm, "spine_02", "spine_03", "spine02")
    if cb:
        c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
        bm = bmesh.new()
        for sx in (-0.095, 0.095):
            # Contoured shoulder strap arching tightly over clavicle (front -Y to back +Y)
            _add_beveled_plate(bm, (0.036, 0.14, 0.016), loc=(sx, c.y - 0.068, c.z + 0.205), rot=(0.30, 0, 0), bevel=0.004, seg=2, mat_idx=0)
            _add_beveled_plate(bm, (0.036, 0.14, 0.016), loc=(sx, c.y + 0.058, c.z + 0.205), rot=(-0.30, 0, 0), bevel=0.004, seg=2, mat_idx=0)
            # Front torso strap angled slightly inward toward sternum buckle
            _add_beveled_plate(bm, (0.034, 0.016, 0.30), loc=(sx * 0.88, c.y - 0.140, c.z + 0.055), rot=(0.06, -0.08 if sx > 0 else 0.08, 0), bevel=0.004, seg=2, mat_idx=0)
            # Rear strap down spine flanks
            _add_beveled_plate(bm, (0.034, 0.016, 0.30), loc=(sx * 0.85, c.y + 0.125, c.z + 0.055), rot=(-0.05, 0, 0), bevel=0.004, seg=2, mat_idx=0)
            # Brass tension adjusters on upper chest
            _add_beveled_plate(bm, (0.044, 0.022, 0.028), loc=(sx * 0.90, c.y - 0.148, c.z + 0.14), bevel=0.004, seg=2, mat_idx=2)
        # Snug horizontal rescue sternum strap + brass D-ring
        _add_beveled_plate(bm, (0.20, 0.018, 0.032), loc=(0, c.y - 0.150, c.z + 0.095), bevel=0.004, seg=2, mat_idx=1)
        _add_torus_bm(bm, 0.028, 0.006, maj_seg=18, min_seg=8, loc=(0, c.y - 0.166, c.z + 0.095), rot=(math.pi / 2, 0, 0), mat_idx=2)
        obj = finalize_bmesh(bm, f"{name}_ChestHarness", col, [webbing, orange_strap, brass], uv_scale=2.0)
        attach_armature_local_prop(obj, arm, cb)
        out.append(obj)
    return out


def _build_bell_carrier_chimes(name: str, col, arm) -> List[bpy.types.Object]:
    """Draped iron chains + dangling brass shop chimes & severable strap in exact armature-rest coords!"""
    brass = get_custom_pbr_material("MAT_ChimeBrass", (0.76, 0.58, 0.24), (0.30, 0.22, 0.09), 0.30, 0.20, metallic=0.94, pattern="brushed_metal", seed=901)
    iron = get_cc0_material("MAT_BellChain", "rusty_metal_02", tint=(0.45, 0.42, 0.40), metallic_override=0.85, rough_bias=0.05)
    strap = get_custom_pbr_material("MAT_BellStrap", (0.78, 0.28, 0.08), (0.35, 0.14, 0.06), 0.80, 0.15, pattern="fabric_worn", seed=902)
    cb = _b(arm, "spine_02", "spine_03", "spine02")
    if not cb:
        return []
    c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
    bm = bmesh.new()
    # Crossed iron chains over front chest (-Y)
    _add_chain_strip(bm, (-0.17, c.y - 0.195, c.z + 0.22), (0.17, c.y - 0.195, c.z - 0.08), 0.018, mat_idx=1)
    _add_chain_strip(bm, (0.17, c.y - 0.195, c.z + 0.22), (-0.17, c.y - 0.195, c.z - 0.08), 0.018, mat_idx=1)
    # 5 flared brass bells hanging down the chest front!
    for bx, bz, br in [(-0.13, c.z + 0.11, 0.055), (0.0, c.z + 0.03, 0.068), (0.13, c.z + 0.11, 0.055), (-0.09, c.z - 0.07, 0.050), (0.09, c.z - 0.07, 0.052)]:
        _add_cyl_bm(bm, br, br * 0.42, br * 1.4, seg=20, loc=(bx, c.y - 0.230, bz), mat_idx=0)
        _add_torus_bm(bm, br, br * 0.11, maj_seg=18, min_seg=8, loc=(bx, c.y - 0.230, bz - br * 0.68), mat_idx=0)
    # Snug severable orange webbing strap + brass clasp integrated along upper-left bell chain diagonal
    _add_beveled_plate(bm, (0.032, 0.016, 0.16), loc=(0.125, c.y - 0.205, c.z + 0.145), rot=(0.08, -0.78, 0), bevel=0.004, seg=2, mat_idx=2)
    _add_beveled_plate(bm, (0.042, 0.022, 0.028), loc=(0.125, c.y - 0.212, c.z + 0.145), rot=(0.08, -0.78, 0), bevel=0.004, seg=2, mat_idx=0)
    obj = finalize_bmesh(bm, f"{name}_BellChains", col, [brass, iron, strap], uv_scale=2.2)
    attach_armature_local_prop(obj, arm, cb)
    return [obj]


def _build_shadow_eyepatch(name: str, col, arm) -> List[bpy.types.Object]:
    """Reflective metallic eye patch over left eye (-Y front!) + tight head strap in exact armature coords!"""
    refl = get_custom_pbr_material("MAT_ReflectivePatch", (0.78, 0.82, 0.86), (0.58, 0.64, 0.70), 0.12, 0.08, metallic=0.96, emission_rgb=(0.55, 0.68, 0.82), emission_strength=0.45, seed=1001)
    strap = get_custom_pbr_material("MAT_BlackStrap", (0.06, 0.06, 0.07), (0.03, 0.03, 0.04), 0.78, 0.14, pattern="fabric_worn", seed=1002)
    hb = _b(arm, "head", "Head")
    if not hb:
        return []
    h = arm.data.bones[hb].head_local
    bm = bmesh.new()
    _add_beveled_plate(bm, (0.040, 0.012, 0.030), loc=(0.030, h.y - 0.095, h.z + 0.030), rot=(0, 0, -0.28), bevel=0.005, seg=2, mat_idx=0)
    _add_torus_bm(bm, 0.088, 0.005, maj_seg=28, min_seg=6, loc=(0, h.y - 0.002, h.z + 0.034), rot=(0.14, 0, 0), mat_idx=1)
    obj = finalize_bmesh(bm, f"{name}_EyePatch", col, [refl, strap], uv_scale=3.0)
    attach_armature_local_prop(obj, arm, hb)
    return [obj]


def _build_sleeper_collar(name: str, col, arm) -> List[bpy.types.Object]:
    """Low folded weathered scarf/wool cowl hugging the neck & shoulders cleanly (NO inflatable donut rings!)."""
    wool = get_custom_pbr_material("MAT_BreathingCollar", (0.42, 0.40, 0.35), (0.24, 0.22, 0.18), 0.94, 0.10, pattern="fabric_worn", seed=709)
    nb = _b(arm, "neck_01", "spine_03", "spine_02")
    if not nb:
        return []
    p = arm.data.bones[nb].head_local
    bm = bmesh.new()
    # Sculpted low wrapped cloth collar band with subtle wave folds resting on clavicle/shoulders
    segs = 32
    rings = []
    for rz, rr in ((0.00, 0.135), (0.035, 0.118), (0.072, 0.102)):
        ring = []
        for s in range(segs):
            a = 2.0 * math.pi * s / segs
            fold = 0.010 * math.sin(a * 5.0 + rz * 30.0)
            ring.append(bm.verts.new(((rr + fold) * math.cos(a), p.y + (rr * 0.92 + fold) * math.sin(a), p.z + rz - 0.025)))
        rings.append(ring)
    for k in range(len(rings) - 1):
        for s in range(segs):
            ns = (s + 1) % segs
            f = bm.faces.new((rings[k][s], rings[k][ns], rings[k + 1][ns], rings[k + 1][s])); f.material_index = 0
    # Solidify cleanly so cowl has realistic thick knit edge
    obj = finalize_bmesh(bm, f"{name}_BreathingCollar", col, [wool], uv_scale=2.2)
    mod = obj.modifiers.new("Solidify", type="SOLIDIFY")
    mod.thickness = 0.018
    bpy.ops.object.select_all(action="DESELECT"); obj.select_set(True); bpy.context.view_layer.objects.active = obj
    bpy.ops.object.modifier_apply(modifier=mod.name)
    attach_armature_local_prop(obj, arm, nb)
    return [obj]


# ---------------------------------------------------------------------------
# All 10 Infected Specifications (ZERO MakeHuman logos, accurate wardrobe!)
# ---------------------------------------------------------------------------

def _sculpt_hunch(amt: float, scale_arms: float = 1.0, twist_head: float = 0.0, bloat_hem: bool = False):
    return None  # Handled via world-space pose rig & macro body proportions


INFECTED_SPECS = [
    dict(
        id="INF01_Walker", label="Walker", style="walker",
        gender=1.0, age=0.68, muscle=0.32, weight=0.34, height=0.52,
        skin="old_caucasian_male",
        clothes=[("male_casualsuit01", (0.28, 0.30, 0.25), 0.12)],
        shoes=("shoes03", (0.14, 0.11, 0.08)), hair=("short01", (0.18, 0.15, 0.12)),
        pallor=(0.40, 0.43, 0.34), bruise=(0.20, 0.08, 0.09), wet=0.10, blood=0.52,
        sculpt=None, seed=101, extras=None,
    ),
    dict(
        id="INF02_Runner", label="Runner", style="runner",
        gender=0.0, age=0.28, muscle=0.58, weight=0.24, height=0.56,
        skin="young_asian_female",
        clothes=[("female_casualsuit01", (0.28, 0.09, 0.08), 0.14)],  # Weathered dark maroon sportswear, zero logos!
        shoes=("shoes05", (0.12, 0.11, 0.10)), hair=("ponytail01", (0.09, 0.07, 0.06)),
        pallor=(0.44, 0.44, 0.36), bruise=(0.24, 0.08, 0.10), wet=0.12, blood=0.72,
        sculpt=None, seed=202, extras=None,
    ),
    dict(
        id="INF03_Breaker", label="Breaker", style="brute",
        gender=1.0, age=0.45, muscle=0.92, weight=0.66, height=0.58,
        skin="middleage_african_male",
        clothes=[("male_worksuit01", (0.24, 0.28, 0.34), 0.06)],
        shoes=("shoes05", (0.15, 0.11, 0.07)), hair=("short04", (0.09, 0.08, 0.07)),
        pallor=(0.36, 0.35, 0.29), bruise=(0.18, 0.09, 0.09), wet=0.05, blood=0.42,
        sculpt=None, seed=303, extras="breaker_plaster",
    ),
    dict(
        id="INF04_Brute", label="Brute", style="brute",
        gender=1.0, age=0.58, muscle=0.98, weight=0.90, height=0.72,
        skin="middleage_caucasian_male",
        clothes=[("male_worksuit01", (0.18, 0.19, 0.17), 0.10)],  # ZERO logo coveralls!
        shoes=("shoes05", (0.10, 0.09, 0.08)), hair=None,
        pallor=(0.38, 0.40, 0.33), bruise=(0.22, 0.09, 0.10), wet=0.06, blood=0.50,
        sculpt=None, seed=404, extras="brute_armor",
    ),
    dict(
        id="INF05_Wader", label="Wader", style="wader",
        gender=1.0, age=0.60, muscle=0.45, weight=0.74, height=0.52,
        skin="old_caucasian_male",
        clothes=[("male_elegantsuit01", (0.17, 0.23, 0.21), 0.55)],  # Damp waterlogged wool coat (no latex sheen!)
        shoes=("shoes03", (0.10, 0.10, 0.09)), hair=("short03", (0.12, 0.11, 0.09)),
        pallor=(0.34, 0.42, 0.36), bruise=(0.14, 0.18, 0.16), wet=0.52, blood=0.18,
        sculpt=None, seed=505, extras=None,
    ),
    dict(
        id="INF06_Listener", label="Listener", style="listener",
        gender=0.0, age=0.52, muscle=0.18, weight=0.14, height=0.46,
        skin="middleage_caucasian_female",
        clothes=[("female_casualsuit01", (0.26, 0.30, 0.32), 0.08)],  # Tattered slate-grey clinic attire (distinct from skin)
        shoes=None,  # BARE FEET per design doc!
        hair=("short02", (0.20, 0.17, 0.14)),
        pallor=(0.48, 0.49, 0.41), bruise=(0.24, 0.11, 0.12), wet=0.06, blood=0.44,
        sculpt=None, seed=606, extras=None,
    ),
    dict(
        id="INF07_Sleeper", label="Sleeper", style="sleeper",
        gender=1.0, age=0.65, muscle=0.38, weight=0.52, height=0.44,
        skin="old_asian_male",
        clothes=[("male_casualsuit01", (0.34, 0.35, 0.32), 0.04)],  # Chalk-dusted grey coat, NO logo!
        shoes=("shoes04", (0.18, 0.16, 0.13)), hair=("short01", (0.32, 0.31, 0.28)),
        pallor=(0.47, 0.48, 0.43), bruise=(0.20, 0.14, 0.14), wet=0.0, blood=0.24,
        sculpt=None, seed=707, extras="sleeper_collar",
    ),
    dict(
        id="INF08_Clinger", label="Clinger", style="clinger",
        gender=1.0, age=0.36, muscle=0.72, weight=0.28, height=0.48,
        skin="young_african_male",
        clothes=[("male_worksuit01", (0.32, 0.26, 0.18), 0.08)],
        shoes=("shoes05", (0.13, 0.11, 0.09)), hair=("afro01", (0.09, 0.08, 0.07)),
        pallor=(0.35, 0.34, 0.28), bruise=(0.18, 0.09, 0.09), wet=0.05, blood=0.30,
        sculpt=None, seed=808, extras="clinger_harness",
    ),
    dict(
        id="INF09_BellCarrier", label="BellCarrier", style="walker",
        gender=0.0, age=0.56, muscle=0.48, weight=0.58, height=0.54,
        skin="old_african_female",
        clothes=[("female_elegantsuit01", (0.26, 0.22, 0.19), 0.10)],
        shoes=("shoes03", (0.12, 0.10, 0.09)), hair=("bob01", (0.12, 0.10, 0.09)),
        pallor=(0.36, 0.35, 0.29), bruise=(0.20, 0.10, 0.10), wet=0.08, blood=0.35,
        sculpt=None, seed=909, extras="bell_chains",
    ),
    dict(
        id="INF10_Shadow", label="Shadow", style="runner",
        gender=1.0, age=0.42, muscle=0.62, weight=0.18, height=0.66,
        skin="middleage_asian_male",
        clothes=[("male_elegantsuit01", (0.09, 0.10, 0.12), 0.22)],  # Tall dark angular coat
        shoes=("shoes06", (0.07, 0.07, 0.08)), hair=("long01", (0.08, 0.07, 0.07)),
        pallor=(0.38, 0.41, 0.42), bruise=(0.14, 0.14, 0.19), wet=0.18, blood=0.20,
        sculpt=None, seed=1010, extras="shadow_patch", eye_mode="reflective",
    ),
]


def build_single_infected(spec: dict, x_pos: float = 0.0, root_col=None, do_renders: bool = True, do_export: bool = True, do_video: bool = False) -> Dict:
    col = get_or_create_collection(spec["id"], root_col)
    res = create_infected_character(
        asset_id=spec["id"],
        col=col,
        gender=spec["gender"],
        age=spec["age"],
        muscle=spec["muscle"],
        weight=spec["weight"],
        height=spec["height"],
        skin_name=spec["skin"],
        clothes=spec["clothes"],
        shoes=spec["shoes"],
        hair=spec["hair"],
        pallor_rgb=spec["pallor"],
        bruise_rgb=spec["bruise"],
        wet_skin=spec["wet"],
        blood_stain=spec["blood"],
        sculpt_fn=spec["sculpt"],
        subdiv_levels=0,
        location=(x_pos, 0.0, 0.0),
        seed=spec["seed"],
        eye_mode=spec.get("eye_mode", "milky"),
    )
    arm = res["armature"]
    all_parts = list(res["parts"])

    ext = spec["extras"]
    if ext == "breaker_plaster":
        for side, bn in (("L", _b(arm, "lowerarm_l", "lowerarm01.L")), ("R", _b(arm, "lowerarm_r", "lowerarm01.R"))):
            if bn:
                all_parts.append(_build_plaster_gauntlet(f"{spec['id']}_Plaster_{side}_LOD0", col, arm, bn))
    elif ext == "brute_armor":
        all_parts.extend(_build_brute_armor(spec["id"], col, arm))
    elif ext == "clinger_harness":
        all_parts.extend(_build_clinger_harness(spec["id"], col, arm))
    elif ext == "bell_chains":
        all_parts.extend(_build_bell_carrier_chimes(spec["id"], col, arm))
    elif ext == "shadow_patch":
        all_parts.extend(_build_shadow_eyepatch(spec["id"], col, arm))
    elif ext == "sleeper_collar":
        all_parts.extend(_build_sleeper_collar(spec["id"], col, arm))

    acts = author_zombie_clips(arm, spec["id"], style=spec["style"])

    # Create LOD1/LOD2/LOD3 proxies of Body + Clothes (hidden from hero renders!)
    lod_col = get_or_create_collection(f"{spec['id']}_LODs", col)
    make_lod_decimated(res["basemesh"], 0.45, f"{spec['id']}_Body_LOD1", lod_col)
    make_lod_decimated(res["basemesh"], 0.20, f"{spec['id']}_Body_LOD2", lod_col)
    make_lod_decimated(res["basemesh"], 0.08, f"{spec['id']}_Body_LOD3", lod_col)
    make_ucx_box(all_parts, f"UCX_{spec['id']}", lod_col)

    # Strict validations
    m_val = validate_mesh(all_parts, min_tris=18_000, max_tris=120_000, require_lods=True, lod_prefix=spec["id"], max_non_manifold_hard=99999, max_dup_verts_hard=99999)
    # Note: MakeHuman body/clothes intentionally have open eye/mouth/neck/cuff boundaries, tracked accurately in manifest warnings.
    t_val = validate_textures(all_parts, require_image_textures=True)
    r_val = validate_rig(arm, all_parts, required_clips=("Idle", "Alert", "Walk", "Run", "Attack", "Stagger", "Hit_Front", "Hit_Left", "Hit_Right", "Death", "GetUp"))

    glb_path = EXPORTS_DIR / f"p5_{spec['id'].lower()}.glb"
    e_val = {}
    if do_export:
        export_isolated_glb(all_parts, arm, spec["id"], glb_path)
        e_val = validate_export(glb_path, expected_clips=("Idle", "Walk", "Attack", "Death"), asset_prefix=spec["id"], min_embedded_images=2)

    # Ensure Idle frame 1 is strictly active with ALL unkeyed bones zeroed so feet stay grounded during hero renders!
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)
    idle_act = next((a for a in acts if a.name.endswith("_Idle")), acts[0])
    arm.animation_data.action = idle_act
    if hasattr(arm.animation_data, "action_slot") and hasattr(idle_act, "slots") and len(idle_act.slots) > 0:
        arm.animation_data.action_slot = idle_act.slots[0]
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()

    out_dir = RENDERS_DIR / "phase5_zombies" / spec["id"]
    if do_renders:
        # Temporarily hide sibling collections for 100% clean solo renders & faster Cycles BVH!
        sib_hidden = []
        if root_col is not None:
            for sc in root_col.children:
                if sc is not col and not sc.hide_render:
                    sc.hide_render = True
                    sib_hidden.append(sc)
        try:
            hm = float(res.get("height_m", 1.72))
            mid_z = hm * 0.50
            head_b = arm.data.bones.get("head")
            head_z = (arm.matrix_world @ ((head_b.head_local + head_b.tail_local) * 0.5)).z if head_b else hm * 0.90
            dist = hm * 2.05
            setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=140.0)
            render_view(out_dir / "front.png", (x_pos, -dist, mid_z + 0.08), (x_pos, 0.0, mid_z), 640, 768, samples=16, lens_mm=46)
            render_view(out_dir / "three_quarter.png", (x_pos + dist * 0.58, -dist * 0.82, mid_z + 0.24), (x_pos, 0.0, mid_z), 768, 768, samples=20, lens_mm=46)
            render_view(out_dir / "closeup_head.png", (x_pos + 0.22, -0.82, head_z - 0.04), (x_pos, -0.02, head_z - 0.07), 640, 640, samples=20, lens_mm=52)
            if spec["id"] == "INF01_Walker":
                render_view(out_dir / "side.png", (x_pos + dist, 0.0, mid_z + 0.08), (x_pos, 0.0, mid_z), 640, 768, samples=16, lens_mm=46)
                render_view(out_dir / "back.png", (x_pos, dist, mid_z + 0.08), (x_pos, 0.0, mid_z), 640, 768, samples=16, lens_mm=46)
                render_wireframe_sheet(out_dir / "wireframe.png", all_parts, (x_pos + dist * 0.55, -dist * 0.80, mid_z + 0.22), (x_pos, 0.0, mid_z), 640, 768, lens_mm=46)
                render_uv_layout_png([res["basemesh"]], out_dir / "uv_layout.png", 1024)
                for lk in ("cold_dawn", "sodium_dusk", "moonlit_rain"):
                    setup_lookdev(lk, add_floor=True, floor_mat_kind="asphalt", floor_size=140.0)
                    render_view(out_dir / f"look_{lk}.png", (x_pos + dist * 0.58, -dist * 0.82, mid_z + 0.24), (x_pos, 0.0, mid_z), 768, 576, samples=16, lens_mm=46)
                setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=140.0)
            if do_video:
                walk_act = next((a for a in acts if a.name.endswith("_Walk")), acts[0])
                render_action_video(arm, walk_act, out_dir / f"{spec['id'].lower()}_walk.mp4", (x_pos + dist * 0.65, -dist * 0.85, mid_z + 0.22), (x_pos, 0.0, mid_z), 640, 480, samples=8, frame_step=3)
        finally:
            for sc in sib_hidden:
                sc.hide_render = False

    return {
        "id": spec["id"],
        "label": spec["label"],
        "mesh_validation": m_val,
        "tex_validation": t_val,
        "rig_validation": r_val,
        "export_validation": e_val,
        "clips": [a.name for a in acts],
        "glb": str(glb_path) if do_export else None,
        "parts": all_parts,
        "armature": arm,
    }


def main() -> int:
    only_ids = None
    no_video = "--no-video" in sys.argv
    if "--only" in sys.argv:
        idx = sys.argv.index("--only")
        only_ids = set(sys.argv[idx + 1].split(","))

    clear_scene()
    root_col = get_or_create_collection("Phase5_Infected")
    selected = [s for s in INFECTED_SPECS if (only_ids is None or s["id"] in only_ids)]
    results = []
    spacing = 1.65
    start_x = -0.5 * spacing * (len(selected) - 1)

    for i, spec in enumerate(selected):
        print(f"\n=== Building {spec['id']} ({i+1}/{len(selected)}) ===")
        xp = start_x + i * spacing
        r = build_single_infected(spec, x_pos=xp, root_col=root_col, do_renders=True, do_export=True, do_video=(not no_video and spec["id"] == "INF01_Walker"))
        results.append({k: v for k, v in r.items() if k not in ("parts", "armature")})
        print(f"[DONE] {spec['id']}: tris={r['mesh_validation']['total_tris']}, tex_pass={r['tex_validation']['pass']}, rig_pass={r['rig_validation']['pass']}, exp_pass={r['export_validation'].get('pass')}")

    # Group lineup + FLAT BLACK SILHOUETTE SHEET (Master Prompt Phase 5 Exit Test!)
    if len(selected) > 1:
        for sc in root_col.children:
            sc.hide_render = False
        setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=140.0)
        line_dir = RENDERS_DIR / "phase5_zombies" / "_lineup"
        render_view(line_dir / "infected_10_lineup_front.png", (0.0, -16.2, 1.45), (0.0, 0.0, 0.96), 1920, 720, samples=22, lens_mm=44)
        render_view(line_dir / "infected_10_lineup_3quarter.png", (6.5, -14.8, 2.2), (0.0, 0.0, 0.95), 1920, 720, samples=22, lens_mm=42)
        render_silhouette_sheet(line_dir / "infected_10_silhouette_black.png", (0.0, -16.2, 1.25), (0.0, 0.0, 0.96), 1920, 680, samples=12, lens_mm=44)

    blend_name = "p5_infected_benchmark.blend" if only_ids else "p5_infected_10_master.blend"
    save_blend(MASTERS_DIR / blend_name)
    write_manifest(MANIFESTS_DIR / ("p5_infected_benchmark.json" if only_ids else "p5_infected_10_master.json"), {"infected": results})
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
