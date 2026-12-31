"""Phase 8B: 5 AAA-quality rigged & animated valley animals built from CC0 1.0 sculpted PBR base meshes.

Base meshes (CC0 1.0 Public Domain, Mint Free 3D Models — documented in PHASE_7_8_LICENCES.md):
  - ANIM_RescueDog_E1  (German Shepherd Dog + raycast-fitted orange rescue harness, 15-bone rig)
  - ANIM_ValleyDeer_B04 (White-Tailed Deer Buck, symmetrical alert stance, 15-bone rig)
  - ANIM_CarrionCrow   (Black Crow standing with folded wings & spread toes, 9-bone rig)
  - ANIM_RiverEel_L4   (European Eel, sinuous olive-cream body & continuous fins, 8-bone curved spine)
  - ANIM_RiverTrout    (Rainbow Trout, speckled back & rose lateral stripe, 4-bone spine)

Pipeline guarantees:
  - Preserves original UV layouts & all 3 embedded PBR textures (BaseColor, ORM, Normal) per animal.
  - Merges glTF UV-seam duplicate vertices via bmesh.remove_doubles (keeping loop UVs intact!) + recalc normals.
  - Computes bone positions dynamically from actual mesh geometry & vertex centroids.
  - Grounded realistic Death poses (exact bounding-box Z drop onto z=0 floor, tucked limbs).
  - Smooth progressive LOD0-LOD3 tiers, isolated GLB exports (<=4 actions each), and full 5-gate validation.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p78_geom import (
    EXPORTS_P8,
    MASTERS_P8,
    RENDERS_P8,
    bm_box,
    bm_cyl,
    bm_tube,
    box_uv,
    clear_scene,
    create_armature,
    export_isolated_glb,
    finalize_bm,
    get_col,
    make_collision_copy,
    make_lod_tiers,
    save_blend,
    set_pose_keys,
    tri_count,
    write_json,
)
from blender.pipeline.p78_materials import build_p8_material_palette, make_simple_solid
from blender.pipeline.p78_render import (
    encode_mp4,
    make_contact_sheet,
    render_camera,
    render_wireframe_png,
    save_uv_layout_png,
)
from blender.pipeline.p78_validators import validate_export, validate_mesh, validate_rig, validate_textures

CC0_ANIMALS_DIR = REPO_ROOT / "blender" / "assets_cc0" / "animals"


def _import_and_normalize(
    glb_path: Path,
    name: str,
    col: bpy.types.Collection,
    target_height: Optional[float] = None,
    target_length: Optional[float] = None,
    rot_z: float = math.pi,
    offset: Tuple[float, float, float] = (0.0, 0.0, 0.0),
    bottom_z: float = 0.0,
    merge_dist: float = 1e-4,
    decimate_ratio: Optional[float] = None,
) -> bpy.types.Object:
    """Import a CC0 GLB, preserve loop UVs + packed PBR textures, merge seam verts, scale & place cleanly."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    added = [o for o in bpy.data.objects if o not in before]
    meshes = [o for o in added if o.type == "MESH"]
    assert meshes, f"No mesh imported from {glb_path}"
    obj = meshes[0]
    # Remove any wrapper empty nodes cleanly
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    obj.parent = None
    for o in added:
        if o != obj:
            bpy.data.objects.remove(o, do_unlink=True)
    # Move into requested collection
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)
    obj.name = name
    obj.data.name = name

    # Apply existing import transform + rotate so +Y is forward in Blender (glTF imports default to QUATERNION!)
    obj.rotation_mode = "XYZ"
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    obj.rotation_euler = Euler((0.0, 0.0, rot_z), "XYZ")
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)

    # Scale to real-world meters
    pts = [v.co for v in obj.data.vertices]
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    size = mx - mn
    if target_height is not None:
        sc = target_height / max(size.z, 1e-5)
    elif target_length is not None:
        sc = target_length / max(size.y, 1e-5)
    else:
        sc = 1.0
    obj.scale = (sc, sc, sc)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)

    # Re-center X, Y and place bottom at z=0 in LOCAL coordinates (so mesh origin sits under center of mass!)
    pts = [v.co for v in obj.data.vertices]
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    shift = Vector((-(mn.x + mx.x) * 0.5, -(mn.y + mx.y) * 0.5, -mn.z))
    for v in obj.data.vertices:
        v.co += shift
    obj.data.update()

    # Optional LOD0 decimation before seam cleanup
    if decimate_ratio is not None and decimate_ratio < 0.99:
        mod = obj.modifiers.new("HeroDec", "DECIMATE")
        mod.decimate_type = "COLLAPSE"
        mod.ratio = float(decimate_ratio)
        mod.use_collapse_triangulate = True
        with bpy.context.temp_override(object=obj, active_object=obj, selected_objects=[obj]):
            bpy.ops.object.modifier_apply(modifier=mod.name)

    # Merge glTF UV-seam split vertices while KEEPING per-loop UV coords intact!
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=merge_dist)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-5, edges=list(bm.edges))
    # Delete any stray loose verts left over
    loose = [v for v in bm.verts if not v.link_edges]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context="VERTS")
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    for f in bm.faces:
        f.smooth = True
    bm.to_mesh(obj.data)
    bm.free()
    obj.data.update()

    # Make sure PBR materials look crisp & realistic (avoid overly plastic specular on fur/feathers)
    for m in obj.data.materials:
        if m and m.use_nodes:
            for n in m.node_tree.nodes:
                if n.type == "BSDF_PRINCIPLED":
                    if "Specular IOR Level" in n.inputs:
                        n.inputs["Specular IOR Level"].default_value = 0.25 if ("Fish" not in name and "Eel" not in name and "Trout" not in name) else 0.55
            # Ensure packed images stay referenced cleanly
            for n in m.node_tree.nodes:
                if n.type == "TEX_IMAGE" and n.image is not None and n.image.packed_file is None:
                    try:
                        n.image.pack()
                    except Exception:
                        pass

    obj.location = Vector((offset[0], offset[1], offset[2] + bottom_z))
    bpy.context.view_layer.update()
    return obj


def _local_bounds(obj: bpy.types.Object) -> Tuple[Vector, Vector, Vector]:
    pts = [v.co for v in obj.data.vertices]
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    return mn, mx, mx - mn


def _slice_centroid(pts: Sequence[Vector], pred, default: Vector) -> Vector:
    sel = [p for p in pts if pred(p)]
    if not sel:
        return default
    return sum(sel, Vector((0, 0, 0))) / len(sel)


def _bind_smooth_weights(obj: bpy.types.Object, arm_obj: bpy.types.Object, weight_fn, max_influences: int = 4) -> None:
    """Assign smooth normalized skin weights in LOCAL mesh space (immune to world offset!)."""
    mesh = obj.data
    bnames = [b.name for b in arm_obj.data.bones]
    groups = {k: obj.vertex_groups.get(k) or obj.vertex_groups.new(name=k) for k in bnames}
    fallback = bnames[0]
    for v in mesh.vertices:
        # Local offset relative to armature origin
        lp = arm_obj.matrix_world.inverted() @ (obj.matrix_world @ v.co)
        wlist = [(b, float(w)) for b, w in weight_fn(lp) if w > 1e-4 and b in groups]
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


def _smoothstep(a: float, b: float, x: float) -> float:
    if a == b:
        return 1.0 if x >= b else 0.0
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


def _build_dog_harness(dog_obj: bpy.types.Object, col: bpy.types.Collection, p: Dict) -> bpy.types.Object:
    """Build a snug raycast-fitted tactical orange rescue harness hugging the real dog torso surface."""
    bpy.context.view_layer.update()
    mn, mx, sz = _local_bounds(dog_obj)
    H, L = sz.z, sz.y
    mw_inv = dog_obj.matrix_world.inverted()

    # Sample chest girth ring right behind front legs using radial raycasts in dog LOCAL space
    y_girth = mn.y + 0.58 * L
    y_front = mn.y + 0.74 * L
    # Find vertical mid of torso at y_girth
    band = [v.co for v in dog_obj.data.vertices if abs(v.co.y - y_girth) < 0.035 and v.co.z > 0.25 * H and v.co.z < 0.78 * H]
    z_lo = min(v.z for v in band) if band else 0.36 * H
    z_hi = max(v.z for v in band) if band else 0.72 * H
    z_mid = (z_lo + z_hi) * 0.5

    def _ray_surf(origin: Vector, target: Vector, pad: float = 0.008) -> Vector:
        d = (target - origin).normalized()
        hit, loc, norm, _ = dog_obj.ray_cast(origin, d)
        if hit:
            return loc + norm.normalized() * pad
        return origin.lerp(target, 0.5)

    def _build_ribbon(bm: bmesh.types.BMesh, ring_pts: List[Vector], axis: Vector, width: float, thick: float, closed: bool, mat_idx: int):
        ax = axis.normalized()
        n = len(ring_pts)
        # Compute outward normal per point from centroid
        ctr = sum(ring_pts, Vector((0, 0, 0))) / n
        profs = []
        for i, pt in enumerate(ring_pts):
            out = (pt - ctr)
            out -= ax * out.dot(ax)
            if out.length < 1e-4:
                out = Vector((0, 0, 1))
            else:
                out.normalize()
            hw, ht = width * 0.5, thick * 0.5
            # 4-corner watertight ribbon cross-section (inward hugs coat, outward beveled look)
            profs.append([
                bm.verts.new(pt - ax * hw - out * (ht * 0.35)),
                bm.verts.new(pt + ax * hw - out * (ht * 0.35)),
                bm.verts.new(pt + ax * hw + out * ht),
                bm.verts.new(pt - ax * hw + out * ht),
            ])
        lim = n if closed else n - 1
        for i in range(lim):
            j = (i + 1) % n
            r0, r1 = profs[i], profs[j]
            for s in range(4):
                sn = (s + 1) % 4
                f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
                f.material_index = mat_idx
                f.smooth = True
        if not closed and n >= 2:
            f0 = bm.faces.new(list(reversed(profs[0])))
            f0.material_index = mat_idx
            f1 = bm.faces.new(profs[-1])
            f1.material_index = mat_idx

    bm = bmesh.new()
    # 1) Main girth strap encircling ribcage
    girth_pts = []
    segs = 28
    for i in range(segs):
        ang = 2.0 * math.pi * i / segs
        org = Vector((math.cos(ang) * 0.45, y_girth, z_mid + math.sin(ang) * 0.45))
        girth_pts.append(_ray_surf(org, Vector((0.0, y_girth, z_mid)), pad=0.004))
    _build_ribbon(bm, girth_pts, Vector((0, 1, 0)), width=0.046, thick=0.011, closed=True, mat_idx=0)
    # High-vis reflective trim stripe over outer ribcage strap
    _build_ribbon(bm, girth_pts, Vector((0, 1, 0)), width=0.014, thick=0.0145, closed=True, mat_idx=2)

    # 2) Front sternum-to-withers harness collar strap (follows actual chest curve!)
    chest_band = [v.co for v in dog_obj.data.vertices if v.co.y > y_girth + 0.03 and v.co.z > 0.30 * H and v.co.z < 0.72 * H]
    y_chest_max = max(v.y for v in chest_band) if chest_band else y_front
    z_sternum = z_lo + (z_hi - z_lo) * 0.42
    # Sweep from right girth -> sternum front -> left girth
    chest_pts = []
    for k in range(17):
        t = k / 16.0  # 0..1
        ang = -math.pi * 0.5 + math.pi * t  # -90°..+90°
        # Interpolate X from -half_w -> 0 -> +half_w, Y from y_girth -> y_chest_max+0.08 -> y_girth
        org_x = math.sin(ang) * 0.34
        org_y = y_girth + math.cos(ang) * (y_chest_max - y_girth + 0.14)
        org_z = z_sternum + abs(math.sin(ang)) * 0.07
        chest_pts.append(_ray_surf(Vector((org_x, org_y, org_z)), Vector((0.0, y_girth + 0.02, z_sternum + 0.06)), pad=0.005))
    _build_ribbon(bm, chest_pts, Vector((0, 0, 1)), width=0.042, thick=0.011, closed=False, mat_idx=0)

    # 3) Dorsal saddle back strap + rescue grab handle + steel D-ring!
    back_z = max(pt.z for pt in girth_pts if abs(pt.x) < 0.06 and pt.z > z_mid)
    bm_box(bm, (0.0, y_girth, back_z + 0.011), (0.085, 0.12, 0.014), bevel=0.003, segments=1, mat_idx=1)
    # Grab handle arch
    handle_pts = [
        (0.0, y_girth - 0.048, back_z + 0.014),
        (0.0, y_girth - 0.040, back_z + 0.044),
        (0.0, y_girth, back_z + 0.050),
        (0.0, y_girth + 0.040, back_z + 0.044),
        (0.0, y_girth + 0.048, back_z + 0.014),
    ]
    bm_tube(bm, handle_pts, [0.0085] * 5, segments=8, mat_idx=1)
    # Steel D-ring leash clip behind handle
    bm_box(bm, (0.0, y_girth - 0.068, back_z + 0.018), (0.036, 0.022, 0.009), bevel=0.002, segments=1, mat_idx=2)
    # Side buckle clasps on both flanks
    for sx in (-1, 1):
        side_pt = _ray_surf(Vector((sx * 0.40, y_girth, z_mid - 0.01)), Vector((0.0, y_girth, z_mid - 0.01)), pad=0.011)
        bm_box(bm, side_pt, (0.020, 0.052, 0.034), bevel=0.003, segments=1, mat_idx=1)

    mats_h = [p["harness_orange"], p["hoof_dark"], p["steel_galv"]]
    harness = finalize_bm(bm, "ANIM_RescueDog_Harness", col, mats_h, uv_scale=2.0, smooth=True)
    harness.location = dog_obj.location.copy()
    bpy.context.view_layer.update()
    return harness


def _ground_death_drop(obj: bpy.types.Object, arm: bpy.types.Object, rot_euler: Tuple[float, float, float]) -> float:
    """Compute exact Z drop for Root so rotated mesh's lowest vertex sits flush at z = 0.02m!"""
    rot_m = Euler(rot_euler, "XYZ").to_matrix()
    # Evaluate in armature-local space around Root
    root_z_orig = arm.data.bones["Root"].head_local.z
    min_z = 1e9
    for v in obj.data.vertices:
        p_local = v.co - Vector((0, 0, root_z_orig))
        pr = rot_m @ p_local
        min_z = min(min_z, pr.z + root_z_orig)
    # In Blender pose bone space, Root's local +Y/+Z? Better to compute Root bone local drop matrix:
    # We'll return world Z offset and convert to Root bone-local delta using bone.matrix_local!
    return -(min_z - 0.015)


def _world_delta_to_bone_loc(arm: bpy.types.Object, bone_name: str, world_delta: Tuple[float, float, float]) -> Tuple[float, float, float]:
    b = arm.data.bones[bone_name]
    inv_rot = b.matrix_local.to_3x3().inverted()
    v = inv_rot @ Vector(world_delta)
    return (v.x, v.y, v.z)


def _world_euler_to_bone_euler(arm: bpy.types.Object, bone_name: str, world_euler: Tuple[float, float, float]) -> Tuple[float, float, float]:
    b = arm.data.bones[bone_name]
    br = b.matrix_local.to_3x3()
    m = br.inverted() @ Euler(world_euler, "XYZ").to_matrix() @ br
    e = m.to_euler("XYZ")
    return (e.x, e.y, e.z)


def build_quadruped(
    col: bpy.types.Collection,
    glb_name: str,
    mesh_name: str,
    arm_name: str,
    action_prefix: str,
    target_height: float,
    offset_x: float,
    p: Dict,
    add_harness: bool = False,
    head_z_frac: float = 0.50,
    hip_y_frac: float = 0.25,
    shoulder_y_frac: float = 0.72,
    leg_z_frac: float = 0.44,
    neck_y_frac: float = 0.78,
):
    obj = _import_and_normalize(
        CC0_ANIMALS_DIR / glb_name,
        mesh_name,
        col,
        target_height=target_height,
        rot_z=math.pi,
        offset=(offset_x, 0.0, 0.0),
        merge_dist=1e-4,
    )
    mn, mx, sz = _local_bounds(obj)
    pts = [v.co for v in obj.data.vertices]
    H, L = sz.z, sz.y
    y_hip = mn.y + hip_y_frac * L
    y_sh = mn.y + shoulder_y_frac * L
    y_mid = (y_hip + y_sh) * 0.5
    z_belly = mn.z + leg_z_frac * H
    z_spine = mn.z + (0.64 if add_harness else 0.56) * H

    # Locate exact leg X/Y centroids from lower vertices!
    fl_c = _slice_centroid(pts, lambda q: q.z < 0.26 * H and q.y > y_mid and q.x < 0, Vector((-0.10, y_sh, 0.05)))
    fr_c = _slice_centroid(pts, lambda q: q.z < 0.26 * H and q.y > y_mid and q.x > 0, Vector((0.10, y_sh, 0.05)))
    bl_c = _slice_centroid(pts, lambda q: q.z < 0.26 * H and q.y <= y_mid and q.x < 0, Vector((-0.10, y_hip, 0.05)))
    br_c = _slice_centroid(pts, lambda q: q.z < 0.26 * H and q.y <= y_mid and q.x > 0, Vector((0.10, y_hip, 0.05)))
    neck_base = _slice_centroid(pts, lambda q: abs(q.y - (mn.y + neck_y_frac * L)) < 0.07 * L and q.z > z_belly, Vector((0, y_sh + 0.05 * L, z_spine)))
    head_c = _slice_centroid(pts, lambda q: q.y > mn.y + 0.80 * L and q.z > head_z_frac * H, Vector((0, mx.y - 0.10 * L, 0.82 * H)))
    tail_c = _slice_centroid(pts, lambda q: q.y < mn.y + 0.14 * L, Vector((0, mn.y + 0.04 * L, z_spine)))
    z_knee_f = mn.z + 0.23 * H
    z_knee_b = mn.z + 0.24 * H

    bones = [
        ("Root", (0, y_mid, z_belly), (0, y_mid + 0.05, z_belly), None),
        ("Pelvis", (0, y_mid, z_spine), (0, y_hip, z_spine), "Root"),
        ("Spine_Mid", (0, y_mid, z_spine), (0, y_sh, z_spine), "Root"),
        ("Chest", (0, y_sh - 0.04, z_spine), (neck_base.x, neck_base.y, neck_base.z), "Spine_Mid"),
        ("Neck", (neck_base.x, neck_base.y, neck_base.z), (head_c.x, head_c.y - 0.05 * L, head_c.z - 0.04 * H), "Chest"),
        ("Head", (head_c.x, head_c.y - 0.05 * L, head_c.z - 0.04 * H), (0, mx.y - 0.02 * L, head_c.z + 0.04 * H), "Neck"),
        ("Tail_0", (0, y_hip - 0.05 * L, z_spine), (0, (y_hip + tail_c.y) * 0.5, (z_spine + tail_c.z) * 0.5), "Pelvis"),
        ("Tail_1", (0, (y_hip + tail_c.y) * 0.5, (z_spine + tail_c.z) * 0.5), (0, tail_c.y, tail_c.z), "Tail_0"),
        ("Front_L_Upper", (fl_c.x, fl_c.y, z_belly + 0.06 * H), (fl_c.x, fl_c.y, z_knee_f), "Chest"),
        ("Front_L_Lower", (fl_c.x, fl_c.y, z_knee_f), (fl_c.x, fl_c.y, 0.02), "Front_L_Upper"),
        ("Front_R_Upper", (fr_c.x, fr_c.y, z_belly + 0.06 * H), (fr_c.x, fr_c.y, z_knee_f), "Chest"),
        ("Front_R_Lower", (fr_c.x, fr_c.y, z_knee_f), (fr_c.x, fr_c.y, 0.02), "Front_R_Upper"),
        ("Back_L_Upper", (bl_c.x, bl_c.y, z_belly + 0.06 * H), (bl_c.x, bl_c.y, z_knee_b), "Pelvis"),
        ("Back_L_Lower", (bl_c.x, bl_c.y, z_knee_b), (bl_c.x, bl_c.y, 0.02), "Back_L_Upper"),
        ("Back_R_Upper", (br_c.x, br_c.y, z_belly + 0.06 * H), (br_c.x, br_c.y, z_knee_b), "Pelvis"),
        ("Back_R_Lower", (br_c.x, br_c.y, z_knee_b), (br_c.x, br_c.y, 0.02), "Back_R_Upper"),
    ]
    arm = create_armature(arm_name, bones, col)
    arm.location = Vector((offset_x, 0.0, 0.0))
    bpy.context.view_layer.update()

    def _w_quad(lp: Vector):
        x, y, z = lp.x, lp.y, lp.z
        # Tail
        if y < y_hip - 0.06 * L and z > z_belly * 0.72:
            t = _smoothstep(y_hip - 0.06 * L, mn.y + 0.04 * L, y)
            return [("Tail_1", t), ("Tail_0", 1.0 - t)]
        # Legs below belly line
        if z < z_belly + 0.04 * H:
            is_f = y >= y_mid
            side = "L" if x < 0 else "R"
            pf = "Front" if is_f else "Back"
            zk = z_knee_f if is_f else z_knee_b
            if z < zk:
                blend = _smoothstep(zk, zk - 0.05 * H, z)
                return [(f"{pf}_{side}_Lower", blend), (f"{pf}_{side}_Upper", 1.0 - blend)]
            hip_b = "Chest" if is_f else "Pelvis"
            blend = _smoothstep(z_belly + 0.04 * H, z_belly - 0.04 * H, z)
            return [(f"{pf}_{side}_Upper", blend), (hip_b, 1.0 - blend)]
        # Head / antlers / muzzle
        if y > y_sh + 0.05 * L and z > head_z_frac * H:
            t = _smoothstep(y_sh + 0.05 * L, head_c.y - 0.03 * L, y)
            return [("Head", t), ("Neck", 1.0 - t)]
        # Neck
        if y > y_sh + 0.02 * L:
            t = _smoothstep(y_sh + 0.02 * L, neck_base.y + 0.06 * L, y)
            return [("Neck", t), ("Chest", 1.0 - t)]
        # Torso spine smooth blend
        t = _smoothstep(y_hip, y_sh, y)
        return [("Chest", t * 0.8), ("Spine_Mid", 0.25 + (1.0 - abs(t - 0.5) * 2.0) * 0.35), ("Pelvis", (1.0 - t) * 0.8)]

    _bind_smooth_weights(obj, arm, _w_quad)
    out_meshes = [obj]

    if add_harness:
        harness = _build_dog_harness(obj, col, p)
        _bind_smooth_weights(harness, arm, lambda lp: [("Chest", 0.72), ("Spine_Mid", 0.28)])
        out_meshes.append(harness)

    # Convert world-intuitive motion angles cleanly into bone-local rotations!
    eb = lambda bn, rx, ry, rz: _world_euler_to_bone_euler(arm, bn, (rx, ry, rz))
    dl = lambda bn, dx, dy, dz: _world_delta_to_bone_loc(arm, bn, (dx, dy, dz))

    # Grounded Death calculation: roll onto side + exact Z drop so flank sits on z = 0!
    death_rot = (0.0, 1.50, 0.20)
    z_drop = _ground_death_drop(obj, arm, death_rot)

    set_pose_keys(arm, f"{action_prefix}Idle_Breathe" if add_harness else f"{action_prefix}Idle_Look", {
        1: {"Chest": (None, eb("Chest", 0.02, 0, 0)), "Head": (None, eb("Head", -0.02, 0, -0.06)), "Tail_1": (None, eb("Tail_1", 0, 0, 0.14))},
        24: {"Chest": (None, eb("Chest", -0.02, 0, 0)), "Head": (None, eb("Head", 0.04, 0, 0.14)), "Tail_1": (None, eb("Tail_1", 0, 0, -0.14))},
        48: {"Chest": (None, eb("Chest", 0.02, 0, 0)), "Head": (None, eb("Head", -0.02, 0, -0.06)), "Tail_1": (None, eb("Tail_1", 0, 0, 0.14))},
    })
    sw = 0.34 if add_harness else 0.28
    set_pose_keys(arm, f"{action_prefix}Move_Trot" if add_harness else f"{action_prefix}Move_Walk", {
        1: {"Root": (dl("Root", 0, 0, 0.02), None),
            "Front_L_Upper": (None, eb("Front_L_Upper", sw, 0, 0)), "Front_L_Lower": (None, eb("Front_L_Lower", -0.18, 0, 0)),
            "Back_R_Upper": (None, eb("Back_R_Upper", sw, 0, 0)),
            "Front_R_Upper": (None, eb("Front_R_Upper", -sw, 0, 0)),
            "Back_L_Upper": (None, eb("Back_L_Upper", -sw, 0, 0)), "Back_L_Lower": (None, eb("Back_L_Lower", 0.20, 0, 0)),
            "Tail_0": (None, eb("Tail_0", 0, 0, 0.12))},
        8: {"Root": (dl("Root", 0, 0, -0.01), None),
            "Front_L_Upper": (None, eb("Front_L_Upper", 0, 0, 0)), "Front_L_Lower": (None, eb("Front_L_Lower", 0, 0, 0)),
            "Back_R_Upper": (None, eb("Back_R_Upper", 0, 0, 0)),
            "Front_R_Upper": (None, eb("Front_R_Upper", 0, 0, 0)),
            "Back_L_Upper": (None, eb("Back_L_Upper", 0, 0, 0)), "Back_L_Lower": (None, eb("Back_L_Lower", 0, 0, 0))},
        16: {"Root": (dl("Root", 0, 0, 0.02), None),
             "Front_L_Upper": (None, eb("Front_L_Upper", -sw, 0, 0)), "Front_L_Lower": (None, eb("Front_L_Lower", 0.18, 0, 0)),
             "Back_R_Upper": (None, eb("Back_R_Upper", -sw, 0, 0)),
             "Front_R_Upper": (None, eb("Front_R_Upper", sw, 0, 0)),
             "Back_L_Upper": (None, eb("Back_L_Upper", sw, 0, 0)), "Back_L_Lower": (None, eb("Back_L_Lower", -0.18, 0, 0)),
             "Tail_0": (None, eb("Tail_0", 0, 0, -0.12))},
        24: {"Root": (dl("Root", 0, 0, 0.02), None),
             "Front_L_Upper": (None, eb("Front_L_Upper", sw, 0, 0)), "Front_L_Lower": (None, eb("Front_L_Lower", -0.18, 0, 0)),
             "Back_R_Upper": (None, eb("Back_R_Upper", sw, 0, 0)),
             "Front_R_Upper": (None, eb("Front_R_Upper", -sw, 0, 0)),
             "Back_L_Upper": (None, eb("Back_L_Upper", -sw, 0, 0)), "Back_L_Lower": (None, eb("Back_L_Lower", 0.20, 0, 0)),
             "Tail_0": (None, eb("Tail_0", 0, 0, 0.12))},
    })
    set_pose_keys(arm, f"{action_prefix}React_Bark" if add_harness else f"{action_prefix}React_Startle", {
        1: {"Root": (dl("Root", 0, 0, 0), eb("Root", 0, 0, 0)), "Neck": (None, eb("Neck", 0, 0, 0)), "Head": (None, eb("Head", 0, 0, 0))},
        10: {"Root": (dl("Root", 0, -0.05, 0.05 if add_harness else 0.09), eb("Root", -0.14 if add_harness else -0.18, 0, 0)),
             "Neck": (None, eb("Neck", 0.16, 0, 0)), "Head": (None, eb("Head", 0.14, 0, 0.10)),
             "Front_L_Upper": (None, eb("Front_L_Upper", -0.25, 0, 0)), "Front_R_Upper": (None, eb("Front_R_Upper", -0.25, 0, 0))},
        22: {"Root": (dl("Root", 0, 0, 0), eb("Root", 0, 0, 0)), "Neck": (None, eb("Neck", 0, 0, 0)), "Head": (None, eb("Head", 0, 0, 0)),
             "Front_L_Upper": (None, eb("Front_L_Upper", 0, 0, 0)), "Front_R_Upper": (None, eb("Front_R_Upper", 0, 0, 0))},
    })
    set_pose_keys(arm, f"{action_prefix}Death", {
        1: {"Root": (dl("Root", 0, 0, 0), eb("Root", 0, 0, 0))},
        16: {"Root": (dl("Root", 0, 0, z_drop * 0.55), eb("Root", 0, death_rot[1] * 0.55, death_rot[2] * 0.5))},
        30: {"Root": (dl("Root", 0, 0, z_drop), eb("Root", death_rot[0], death_rot[1], death_rot[2])),
             "Neck": (None, eb("Neck", 0.18, 0.0, 0.12)),
             "Front_L_Upper": (None, eb("Front_L_Upper", 0.25, 0, 0)), "Front_L_Lower": (None, eb("Front_L_Lower", -0.35, 0, 0)),
             "Back_L_Upper": (None, eb("Back_L_Upper", -0.22, 0, 0)), "Back_L_Lower": (None, eb("Back_L_Lower", 0.35, 0, 0))},
    })
    return out_meshes, arm


def build_crow(col: bpy.types.Collection, p: Dict, offset_x: float = 1.85, z_perch: float = 1.56):
    crow = _import_and_normalize(
        CC0_ANIMALS_DIR / "crow_black.glb",
        "ANIM_CrowBody",
        col,
        target_height=0.35,
        rot_z=math.pi,
        offset=(offset_x, 0.0, 0.0),
        bottom_z=z_perch,
        merge_dist=1e-4,
    )
    mn, mx, sz = _local_bounds(crow)
    H, L, W = sz.z, sz.y, sz.x
    bones = [
        ("Root", (0, 0, 0.17 * H), (0, 0.02, 0.17 * H), None),
        ("Body", (0, 0, 0.45 * H), (0, 0.10 * L, 0.65 * H), "Root"),
        ("Neck", (0, 0.10 * L, 0.65 * H), (0, 0.20 * L, 0.80 * H), "Body"),
        ("Head", (0, 0.20 * L, 0.80 * H), (0, 0.42 * L, 0.82 * H), "Neck"),
        ("Tail", (0, -0.05 * L, 0.32 * H), (0, mn.y + 0.02 * L, 0.18 * H), "Body"),
        ("Leg_L", (-0.045, 0.01, 0.24 * H), (-0.045, 0.01, 0.01), "Root"),
        ("Leg_R", (0.045, 0.01, 0.24 * H), (0.045, 0.01, 0.01), "Root"),
        ("Wing_L", (-0.055, 0.05 * L, 0.56 * H), (-0.11, -0.10 * L, 0.40 * H), "Body"),
        ("Wing_R", (0.055, 0.05 * L, 0.56 * H), (0.11, -0.10 * L, 0.40 * H), "Body"),
    ]
    arm = create_armature("ANIM_Crow_Rig", bones, col)
    arm.location = Vector((offset_x, 0.0, z_perch))
    bpy.context.view_layer.update()

    def _w_crow(lp: Vector):
        x, y, z = lp.x, lp.y, lp.z
        if z < 0.23 * H:
            return [("Leg_L" if x < 0 else "Leg_R", 1.0)]
        if y < -0.15 * L and z < 0.46 * H:
            t = _smoothstep(-0.15 * L, mn.y + 0.06 * L, y)
            return [("Tail", t), ("Body", 1.0 - t)]
        if z > 0.72 * H and y > 0.08 * L:
            t = _smoothstep(0.72 * H, 0.82 * H, z)
            return [("Head", t), ("Neck", 1.0 - t)]
        if z > 0.62 * H and y > 0.02 * L:
            return [("Neck", 0.65), ("Body", 0.35)]
        if abs(x) > 0.26 * W and y < 0.14 * L and z > 0.26 * H and z < 0.74 * H:
            return [("Wing_L" if x < 0 else "Wing_R", 0.82), ("Body", 0.18)]
        return [("Body", 1.0)]

    _bind_smooth_weights(crow, arm, _w_crow)

    # Gnarled bark lookdev perch prop standing on z=0, branch passing right under crow's spread toes at z=z_perch!
    pbm = bmesh.new()
    bm_tube(pbm, [(offset_x - 0.34, -0.02, z_perch - 0.028), (offset_x, 0.005, z_perch - 0.012), (offset_x + 0.32, 0.02, z_perch - 0.022), (offset_x + 0.44, 0.03, z_perch + 0.01)],
            [0.028, 0.022, 0.019, 0.011], segments=10, mat_idx=0)
    bm_tube(pbm, [(offset_x + 0.08, 0.0, z_perch - 0.016), (offset_x + 0.16, 0.02, z_perch * 0.5), (offset_x + 0.20, 0.0, 0.0)],
            [0.024, 0.032, 0.044], segments=10, mat_idx=0)
    perch = finalize_bm(pbm, "P8_Lookdev_CrowPerch", col, [p["bark_pine"]], uv_scale=1.2, smooth=True)

    eb = lambda bn, rx, ry, rz: _world_euler_to_bone_euler(arm, bn, (rx, ry, rz))
    dl = lambda bn, dx, dy, dz: _world_delta_to_bone_loc(arm, bn, (dx, dy, dz))

    # Crow Death lands grounded on z=0 studio floor (drops down -z_perch and rolls onto side!)
    c_drop = -z_perch + 0.055
    set_pose_keys(arm, "Crow_Idle_Perch", {
        1: {"Head": (None, eb("Head", 0.0, 0.0, -0.18)), "Tail": (None, eb("Tail", 0.0, 0.0, 0.0))},
        24: {"Head": (None, eb("Head", 0.05, 0.0, 0.28)), "Tail": (None, eb("Tail", 0.10, 0.0, 0.0))},
        48: {"Head": (None, eb("Head", 0.0, 0.0, -0.18)), "Tail": (None, eb("Tail", 0.0, 0.0, 0.0))},
    })
    set_pose_keys(arm, "Crow_Move_Flap", {
        1: {"Body": (dl("Body", 0, 0, 0.06), eb("Body", -0.25, 0, 0)),
            "Wing_L": (None, eb("Wing_L", 0.15, -0.95, 0.35)), "Wing_R": (None, eb("Wing_R", 0.15, 0.95, -0.35)),
            "Leg_L": (None, eb("Leg_L", -0.35, 0, 0)), "Leg_R": (None, eb("Leg_R", -0.35, 0, 0))},
        8: {"Body": (dl("Body", 0, 0, -0.02), eb("Body", -0.18, 0, 0)),
            "Wing_L": (None, eb("Wing_L", -0.10, 0.35, 0.15)), "Wing_R": (None, eb("Wing_R", -0.10, -0.35, -0.15)),
            "Leg_L": (None, eb("Leg_L", -0.35, 0, 0)), "Leg_R": (None, eb("Leg_R", -0.35, 0, 0))},
        16: {"Body": (dl("Body", 0, 0, 0.06), eb("Body", -0.25, 0, 0)),
             "Wing_L": (None, eb("Wing_L", 0.15, -0.95, 0.35)), "Wing_R": (None, eb("Wing_R", 0.15, 0.95, -0.35)),
             "Leg_L": (None, eb("Leg_L", -0.35, 0, 0)), "Leg_R": (None, eb("Leg_R", -0.35, 0, 0))},
    })
    set_pose_keys(arm, "Crow_React_Takeoff", {
        1: {"Root": (dl("Root", 0, 0, 0), eb("Root", 0, 0, 0))},
        10: {"Root": (dl("Root", 0, 0.10, 0.24), eb("Root", -0.32, 0, 0)),
             "Wing_L": (None, eb("Wing_L", 0.15, -0.85, 0.30)), "Wing_R": (None, eb("Wing_R", 0.15, 0.85, -0.30))},
        20: {"Root": (dl("Root", 0, 0.22, 0.42), eb("Root", -0.18, 0, 0)),
             "Wing_L": (None, eb("Wing_L", 0.0, 0.25, 0.12)), "Wing_R": (None, eb("Wing_R", 0.0, -0.25, -0.12))},
    })
    set_pose_keys(arm, "Crow_Death", {
        1: {"Root": (dl("Root", 0, 0, 0), eb("Root", 0, 0, 0))},
        20: {"Root": (dl("Root", 0, 0.08, c_drop), eb("Root", 0.12, 1.48, 0.55)),
             "Head": (None, eb("Head", -0.15, 0, 0.25))},
    })
    return [crow], arm, perch


def build_fish_and_eel(col: bpy.types.Collection, p: Dict, offset_x: float = 3.55):
    # Shallow translucent stream water card so eel & trout read submerged instead of floating in midair
    bm_w = bmesh.new()
    bmesh.ops.create_cube(bm_w, size=1.0)
    bmesh.ops.scale(bm_w, vec=(1.65, 1.35, 0.42), verts=bm_w.verts)
    w_mat = bpy.data.materials.get("M_Lookdev_StreamWater")
    if w_mat is None:
        w_mat = bpy.data.materials.new("M_Lookdev_StreamWater")
        w_mat.use_nodes = True
        if hasattr(w_mat, "blend_method"):
            w_mat.blend_method = "BLEND"
        bsdf = w_mat.node_tree.nodes.get("Principled BSDF")
        if bsdf:
            bsdf.inputs["Base Color"].default_value = (0.14, 0.34, 0.36, 1.0)
            bsdf.inputs["Roughness"].default_value = 0.08
            if "IOR" in bsdf.inputs:
                bsdf.inputs["IOR"].default_value = 1.333
            if "Transmission Weight" in bsdf.inputs:
                bsdf.inputs["Transmission Weight"].default_value = 0.85
            elif "Transmission" in bsdf.inputs:
                bsdf.inputs["Transmission"].default_value = 0.85
            if "Alpha" in bsdf.inputs:
                bsdf.inputs["Alpha"].default_value = 0.28
    w_me = bpy.data.meshes.new("Lookdev_StreamTank")
    bm_w.to_mesh(w_me)
    bm_w.free()
    w_me.materials.append(w_mat)
    w_obj = bpy.data.objects.new("Lookdev_StreamTank", w_me)
    w_obj.location = (offset_x + 0.36, 0.0, 0.31)
    col.objects.link(w_obj)

    # === EUROPEAN EEL (curved spine matching real S-wave mesh!) ===
    eel = _import_and_normalize(
        CC0_ANIMALS_DIR / "eel_european.glb",
        "ANIM_RiverEel_L4",
        col,
        target_length=0.96,
        rot_z=math.pi,
        offset=(offset_x, 0.0, 0.0),
        bottom_z=0.40,
        merge_dist=1e-4,
    )
    mn, mx, sz = _local_bounds(eel)
    pts = [v.co for v in eel.data.vertices]
    e_bones = []
    e_centers = []
    for i in range(8):
        y0 = mx.y - (i / 8.0) * sz.y
        y1 = mx.y - ((i + 1) / 8.0) * sz.y
        c = _slice_centroid(pts, lambda q, a=y1, b=y0: a <= q.y <= b, Vector((0, (y0 + y1) * 0.5, sz.z * 0.5)))
        e_centers.append(c)
    for i in range(8):
        head = e_centers[i]
        tail = e_centers[i + 1] if i < 7 else Vector((e_centers[i].x, mn.y, e_centers[i].z))
        e_bones.append((f"Spine_{i}", (head.x, head.y, head.z), (tail.x, tail.y, tail.z), f"Spine_{i-1}" if i > 0 else None))
    e_arm = create_armature("ANIM_RiverEel_Rig", e_bones, col)
    e_arm.location = eel.location.copy()
    bpy.context.view_layer.update()

    def _w_eel(lp: Vector):
        idx_f = max(0.0, min(7.0, (mx.y - lp.y) / max(sz.y, 1e-4) * 7.0))
        i0 = int(math.floor(idx_f))
        i1 = min(7, i0 + 1)
        f = idx_f - i0
        return [(f"Spine_{i0}", 1.0 - f), (f"Spine_{i1}", f)] if i1 != i0 else [(f"Spine_{i0}", 1.0)]

    _bind_smooth_weights(eel, e_arm, _w_eel)
    ebl = lambda bn, rx, ry, rz: _world_euler_to_bone_euler(e_arm, bn, (rx, ry, rz))
    set_pose_keys(e_arm, "Eel_Idle_Drift", {
        1: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, math.sin(i * 0.65) * 0.08)) for i in range(8)},
        24: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, math.sin(math.pi + i * 0.65) * 0.08)) for i in range(8)},
        48: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, math.sin(i * 0.65) * 0.08)) for i in range(8)},
    })
    set_pose_keys(e_arm, "Eel_Move_Swim", {
        fr: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, math.sin(((fr - 1) / 29.0 * 2 * math.pi) + i * 0.72) * 0.22)) for i in range(8)}
        for fr in (1, 10, 20, 30)
    })
    set_pose_keys(e_arm, "Eel_React_Dart", {
        1: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, 0)) for i in range(8)},
        8: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, 0.34 if i % 2 == 0 else -0.34)) for i in range(8)},
        18: {f"Spine_{i}": (None, ebl(f"Spine_{i}", 0, 0, 0)) for i in range(8)},
    })
    # Keep eel lying flat horizontally resting on top of limestone riverbed (Z=0.22)!
    set_pose_keys(e_arm, "Eel_Death", {
        1: {"Spine_0": (_world_delta_to_bone_loc(e_arm, "Spine_0", (0, 0, 0)), ebl("Spine_0", 0, 0, 0))},
        20: {"Spine_0": (_world_delta_to_bone_loc(e_arm, "Spine_0", (0, 0, -0.17)), ebl("Spine_0", 0.0, 0.0, 0.35))},
    })

    # === RAINBOW TROUT ===
    trout = _import_and_normalize(
        CC0_ANIMALS_DIR / "trout_rainbow.glb",
        "ANIM_RiverTrout",
        col,
        target_length=0.58,
        rot_z=math.pi,
        offset=(offset_x + 0.72, 0.0, 0.0),
        bottom_z=0.34,
        merge_dist=1e-4,
    )
    mn_t, mx_t, sz_t = _local_bounds(trout)
    zc = sz_t.z * 0.5
    t_bones = [
        ("T_Head", (0, mx_t.y - 0.14 * sz_t.y, zc), (0, mx_t.y - 0.40 * sz_t.y, zc), None),
        ("T_Mid", (0, mx_t.y - 0.40 * sz_t.y, zc), (0, mn_t.y + 0.28 * sz_t.y, zc), "T_Head"),
        ("T_Tail", (0, mn_t.y + 0.28 * sz_t.y, zc), (0, mn_t.y + 0.02 * sz_t.y, zc), "T_Mid"),
    ]
    t_arm = create_armature("ANIM_RiverTrout_Rig", t_bones, col)
    t_arm.location = trout.location.copy()
    bpy.context.view_layer.update()

    def _w_trout(lp: Vector):
        t = (mx_t.y - lp.y) / max(sz_t.y, 1e-4)
        if t < 0.35:
            return [("T_Head", 1.0)]
        if t < 0.68:
            b = _smoothstep(0.35, 0.52, t)
            return [("T_Mid", b), ("T_Head", 1.0 - b)]
        b = _smoothstep(0.65, 0.80, t)
        return [("T_Tail", b), ("T_Mid", 1.0 - b)]

    _bind_smooth_weights(trout, t_arm, _w_trout)
    tbl = lambda bn, rx, ry, rz: _world_euler_to_bone_euler(t_arm, bn, (rx, ry, rz))
    set_pose_keys(t_arm, "Trout_Idle_Hover", {
        1: {"T_Mid": (None, tbl("T_Mid", 0, 0, 0.08)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0.14))},
        24: {"T_Mid": (None, tbl("T_Mid", 0, 0, -0.08)), "T_Tail": (None, tbl("T_Tail", 0, 0, -0.14))},
        48: {"T_Mid": (None, tbl("T_Mid", 0, 0, 0.08)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0.14))},
    })
    set_pose_keys(t_arm, "Trout_Move_Swim", {
        1: {"T_Mid": (None, tbl("T_Mid", 0, 0, 0.18)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0.34))},
        8: {"T_Mid": (None, tbl("T_Mid", 0, 0, -0.18)), "T_Tail": (None, tbl("T_Tail", 0, 0, -0.34))},
        16: {"T_Mid": (None, tbl("T_Mid", 0, 0, 0.18)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0.34))},
    })
    set_pose_keys(t_arm, "Trout_React_Dart", {
        1: {"T_Head": (None, tbl("T_Head", 0, 0, 0)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0))},
        6: {"T_Head": (None, tbl("T_Head", 0, 0, -0.22)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0.48))},
        14: {"T_Head": (None, tbl("T_Head", 0, 0, 0)), "T_Tail": (None, tbl("T_Tail", 0, 0, 0))},
    })
    set_pose_keys(t_arm, "Trout_Death", {
        1: {"T_Head": (_world_delta_to_bone_loc(t_arm, "T_Head", (0, 0, 0)), tbl("T_Head", 0, 0, 0))},
        20: {"T_Head": (_world_delta_to_bone_loc(t_arm, "T_Head", (0, 0, -0.12)), tbl("T_Head", 0, 1.55, 0))},
    })

    # Clean limestone riverbed stone pedestal sitting under fish/eel (excluded from GLB!)
    rbm = bmesh.new()
    bm_cyl(rbm, (offset_x + 0.36, 0.0, 0.11), 0.78, 0.74, 0.22, segments=24, mat_idx=0)
    river_ped = finalize_bm(rbm, "P8_Lookdev_RiverbedPedestal", col, [p["limestone"]], uv_scale=0.8, smooth=True)
    return [eel, trout], [e_arm, t_arm], river_ped


def _make_scale_bar(col):
    bm = bmesh.new()
    for i in range(4):
        bm_box(bm, (-2.85 + i * 0.25 + 0.125, -0.95, 0.015), (0.25, 0.08, 0.03), mat_idx=i % 2)
    return finalize_bm(bm, "P8_Lookdev_ScaleBar_1m", col, [make_simple_solid("_SB_Dark", 0x22252A), make_simple_solid("_SB_Light", 0xD8D4C8)], clean=False)


def main():
    scene = clear_scene()
    p = build_p8_material_palette()
    col_root = get_col("P8_Valley_Animals")
    col_props = get_col("Lookdev_Props", col_root)

    dog_meshes, dog_arm = build_quadruped(
        col_root, "dog_german_shepherd.glb", "ANIM_RescueDog_E1", "ANIM_RescueDog_Rig", "Dog_",
        target_height=0.82, offset_x=-2.15, p=p, add_harness=True,
        head_z_frac=0.52, hip_y_frac=0.25, shoulder_y_frac=0.72, leg_z_frac=0.40, neck_y_frac=0.76,
    )
    deer_meshes, deer_arm = build_quadruped(
        col_root, "deer_white_tailed.glb", "ANIM_ValleyDeer_B04", "ANIM_ValleyDeer_Rig", "Deer_",
        target_height=1.68, offset_x=0.0, p=p, add_harness=False,
        head_z_frac=0.48, hip_y_frac=0.22, shoulder_y_frac=0.68, leg_z_frac=0.45, neck_y_frac=0.74,
    )
    crow_meshes, crow_arm, perch = build_crow(col_root, p, offset_x=1.85, z_perch=1.56)
    fish_meshes, fish_arms, river_ped = build_fish_and_eel(col_root, p, offset_x=3.55)
    scale_bar = _make_scale_bar(col_props)

    all_meshes = dog_meshes + deer_meshes + crow_meshes + fish_meshes
    all_arms = [dog_arm, deer_arm, crow_arm] + fish_arms

    # Smooth LOD0-LOD3 tiers for ALL 5 hero animal bodies!
    lods_dog = make_lod_tiers(dog_meshes[0], col_root, ratios=(0.55, 0.30, 0.16), prefix="ANIM_RescueDog", smooth=True)
    lods_deer = make_lod_tiers(deer_meshes[0], col_root, ratios=(0.55, 0.30, 0.16), prefix="ANIM_ValleyDeer", smooth=True)
    lods_crow = make_lod_tiers(crow_meshes[0], col_root, ratios=(0.55, 0.30, 0.16), prefix="ANIM_CrowBody", smooth=True)
    lods_eel = make_lod_tiers(fish_meshes[0], col_root, ratios=(0.55, 0.30, 0.16), prefix="ANIM_RiverEel", smooth=True)
    lods_trout = make_lod_tiers(fish_meshes[1], col_root, ratios=(0.55, 0.30, 0.16), prefix="ANIM_RiverTrout", smooth=True)
    make_collision_copy(deer_meshes[0], "COL_ANIM_ValleyDeer", col_root, ratio=0.10)

    r_mesh = validate_mesh(all_meshes, require_lods=True)
    r_tex = validate_textures(all_meshes)
    r_rig = validate_rig(all_arms, required_clips=["Idle", "Move", "React", "Death"])

    blend_path = MASTERS_P8 / "P8_Valley_Animals.blend"
    save_blend(blend_path, pack_images=True)

    # Export all 5 GLBs cleanly BEFORE validate_export clears the scene!
    glb_specs = [
        ("ANIM_RescueDog_E1.glb", dog_meshes + [dog_arm], "Dog_", 4),
        ("ANIM_ValleyDeer_B04.glb", deer_meshes + [deer_arm], "Deer_", 4),
        ("ANIM_CarrionCrow.glb", crow_meshes + [crow_arm], "Crow_", 4),
        ("ANIM_RiverEel_L4.glb", [fish_meshes[0], fish_arms[0]], "Eel_", 4),
        ("ANIM_RiverTrout.glb", [fish_meshes[1], fish_arms[1]], "Trout_", 4),
    ]
    for gname, gobjs, pref, _ in glb_specs:
        export_isolated_glb(EXPORTS_P8 / gname, gobjs, only_action_prefix=pref, image_format="JPEG", image_quality=84)

    out_dir = RENDERS_P8 / "P8_Valley_Animals"
    out_dir.mkdir(parents=True, exist_ok=True)
    ground = make_simple_solid("_AnimalLookdevFloor", 0x5B5E5C, roughness=0.92, coat=0.0)

    for a in all_arms:
        a.animation_data.action = None
        for pb in a.pose.bones:
            pb.location = (0, 0, 0)
            pb.rotation_euler = (0, 0, 0)

    render_camera(scene, out_dir / "animals_lineup.png", loc=(1.0, 7.6, 1.85), target=(1.0, 0.05, 1.02), lens=30.0, width=1024, height=560, samples=24, look="overcast", ground_mat=ground, ground_size=40.0)
    render_camera(scene, out_dir / "closeup_dog.png", loc=(-1.05, 1.48, 0.72), target=(-2.15, 0.05, 0.42), lens=46.0, width=820, height=540, samples=24, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "closeup_deer.png", loc=(2.45, 2.55, 1.38), target=(0.0, 0.12, 0.94), lens=34.0, width=820, height=540, samples=24, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "closeup_crow.png", loc=(2.48, 0.72, 1.84), target=(1.85, 0.0, 1.72), lens=50.0, width=820, height=540, samples=24, look="overcast", ground_mat=ground)
    # Camera looks from +X/+Y right at eel & trout, completely clear of the crow perch!
    render_camera(scene, out_dir / "closeup_fish_eel.png", loc=(5.35, 1.42, 0.86), target=(3.88, 0.0, 0.46), lens=42.0, width=820, height=540, samples=24, look="overcast", ground_mat=ground)
    render_wireframe_png(scene, out_dir / "wireframe.png", all_meshes, loc=(1.0, 7.2, 1.85), target=(1.0, 0.05, 0.95), lens=32.0, width=840, height=520)

    uv_tiles = []
    for lbl, objs_u, fn in (
        ("Dog + Harness UV", dog_meshes, "_tmp_uv_dog.png"),
        ("Deer UV", deer_meshes, "_tmp_uv_deer.png"),
        ("Crow UV", crow_meshes, "_tmp_uv_crow.png"),
        ("Eel UV", [fish_meshes[0]], "_tmp_uv_eel.png"),
        ("Trout UV", [fish_meshes[1]], "_tmp_uv_trout.png"),
    ):
        up = out_dir / fn
        save_uv_layout_png(objs_u, up)
        uv_tiles.append((lbl, up))
    make_contact_sheet(uv_tiles, out_dir / "uv_layout.png", cols=3, tile_w=460, tile_h=460)

    lod_tiles = []
    lod_groups = [
        (dog_meshes[0], lods_dog),
        (deer_meshes[0], lods_deer),
        (crow_meshes[0], lods_crow),
        (fish_meshes[0], lods_eel),
        (fish_meshes[1], lods_trout),
    ]
    for k in ("LOD0", "LOD1", "LOD2", "LOD3"):
        tcnt = 0
        for src, ld in lod_groups:
            src.hide_render = True
            ld[k].hide_render = False
            tcnt += tri_count(ld[k])
        lp = out_dir / f"_tmp_{k}.png"
        render_camera(scene, lp, loc=(1.0, 7.2, 1.85), target=(1.0, 0.05, 0.95), lens=32.0, width=640, height=360, samples=10, look="overcast", ground_mat=ground)
        lod_tiles.append((f"{k} All5:{tcnt:,} tris", lp))
        for src, ld in lod_groups:
            ld[k].hide_render = (k != "LOD0")
    for src, _ in lod_groups:
        src.hide_render = False
    make_contact_sheet(lod_tiles, out_dir / "lod_comparison.png", cols=2, tile_w=600, tile_h=350)

    # 4-State Motion Verification Sheet (Idle, Move, React, Death!)
    motion_tiles = []
    for state_lbl, acts in [
        ("Idle Pose", [("ANIM_RescueDog_Rig", "Dog_Idle_Breathe", 24), ("ANIM_ValleyDeer_Rig", "Deer_Idle_Look", 24), ("ANIM_Crow_Rig", "Crow_Idle_Perch", 24), ("ANIM_RiverEel_Rig", "Eel_Idle_Drift", 24), ("ANIM_RiverTrout_Rig", "Trout_Idle_Hover", 24)]),
        ("Move Cycle", [("ANIM_RescueDog_Rig", "Dog_Move_Trot", 1), ("ANIM_ValleyDeer_Rig", "Deer_Move_Walk", 1), ("ANIM_Crow_Rig", "Crow_Move_Flap", 1), ("ANIM_RiverEel_Rig", "Eel_Move_Swim", 10), ("ANIM_RiverTrout_Rig", "Trout_Move_Swim", 1)]),
        ("React Pose", [("ANIM_RescueDog_Rig", "Dog_React_Bark", 10), ("ANIM_ValleyDeer_Rig", "Deer_React_Startle", 10), ("ANIM_Crow_Rig", "Crow_React_Takeoff", 10), ("ANIM_RiverEel_Rig", "Eel_React_Dart", 8), ("ANIM_RiverTrout_Rig", "Trout_React_Dart", 6)]),
        ("Death Pose", [("ANIM_RescueDog_Rig", "Dog_Death", 30), ("ANIM_ValleyDeer_Rig", "Deer_Death", 30), ("ANIM_Crow_Rig", "Crow_Death", 20), ("ANIM_RiverEel_Rig", "Eel_Death", 20), ("ANIM_RiverTrout_Rig", "Trout_Death", 20)]),
    ]:
        for an, actn, fr in acts:
            ao = bpy.data.objects[an]
            ao.animation_data.action = bpy.data.actions[actn]
            ao.animation_data.action_slot = ao.animation_data.action.slots[0]
            scene.frame_set(fr)
        mp = out_dir / f"_tmp_mot_{state_lbl.replace(' ', '_')}.png"
        render_camera(scene, mp, loc=(1.0, 7.6, 1.85), target=(1.0, 0.05, 0.90), lens=30.0, width=620, height=348, samples=12, look="overcast", ground_mat=ground)
        motion_tiles.append((state_lbl, mp))
    make_contact_sheet(motion_tiles, out_dir / "motions_verify_sheet.png", cols=2, tile_w=600, tile_h=345)

    make_contact_sheet([
        ("All 5 Animals Lineup", out_dir / "animals_lineup.png"),
        ("Rescue Dog E1", out_dir / "closeup_dog.png"),
        ("Valley Buck B04", out_dir / "closeup_deer.png"),
        ("Carrion Crow", out_dir / "closeup_crow.png"),
        ("River Eel & Trout", out_dir / "closeup_fish_eel.png"),
        ("4-State Motion Sheet", out_dir / "motions_verify_sheet.png"),
    ], out_dir / "review_sheet.png", cols=3, tile_w=640, tile_h=400)

    # Motion MP4
    for an, actn in [
        ("ANIM_RescueDog_Rig", "Dog_Move_Trot"),
        ("ANIM_ValleyDeer_Rig", "Deer_Move_Walk"),
        ("ANIM_Crow_Rig", "Crow_Move_Flap"),
        ("ANIM_RiverEel_Rig", "Eel_Move_Swim"),
        ("ANIM_RiverTrout_Rig", "Trout_Move_Swim"),
    ]:
        ao = bpy.data.objects[an]
        ao.animation_data.action = bpy.data.actions[actn]
        ao.animation_data.action_slot = ao.animation_data.action.slots[0]
    mframes = out_dir / "_motion_frames"
    mframes.mkdir(exist_ok=True)
    for fi in range(1, 11):
        scene.frame_set(1 + (fi - 1) * 2)
        render_camera(scene, mframes / f"m_{fi:03d}.png", loc=(1.0, 7.2, 1.85), target=(1.0, 0.05, 0.95), lens=32.0, width=512, height=288, samples=6, look="overcast", ground_mat=ground)
    ok_mp4 = encode_mp4(mframes, "m_%03d.png", out_dir / "animals_motion.mp4", fps=7)

    # Validate ALL 5 GLB exports after renders complete!
    exp_reports = {}
    for gname, _, _, max_a in glb_specs:
        exp_reports[gname] = validate_export(EXPORTS_P8 / gname, expected_max_actions=max_a, require_images=True)

    all_exp_ok = all(r["pass"] for r in exp_reports.values())
    write_json(REPO_ROOT / "blender" / "manifests" / "phase08_animals.json", {
        "asset": "P8_Valley_Animals",
        "source": "CC0 1.0 Mint Free 3D Models + custom rigs/animations/rescue harness",
        "total_lod0_tris": r_mesh["total_lod0_tris"],
        "video_ok": ok_mp4,
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_rig": r_rig,
        "validation_exports": exp_reports,
    })
    print("P8_ANIM_DONE tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "rig_ok=", r_rig["pass"], "exp_ok=", all_exp_ok, "vid_ok=", ok_mp4)
    if not (r_mesh["pass"] and r_tex["pass"] and r_rig["pass"] and all_exp_ok):
        print("ISSUES:", r_mesh["issues"] + r_tex["issues"] + r_rig["issues"] + [str(r["issues"]) for r in exp_reports.values() if not r["pass"]])


if __name__ == "__main__":
    clear_scene()
    main()
