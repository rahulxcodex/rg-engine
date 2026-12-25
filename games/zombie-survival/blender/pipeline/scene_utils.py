"""Shared Blender 5.2 LTS / 4.5 LTS pipeline helpers for DEADZONE / Second Bell.

Follows TMHSDigital/Blender-Developer-Tools rules:
- No legacy action.fcurves (uses Slotted Actions channelbags / keyframe_insert).
- No mod["Socket_N"] without 5.2 version branch (uses mod.properties.inputs).
- No unbranched use_nodes = True or BLENDER_EEVEE_NEXT literals.
- Principled BSDF v2 socket names only.
- Always frees bmesh instances.
- glTF 2.0 export with export_yup=True and metric 1 unit = 1 meter scale.
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Dict, Iterable, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
BLENDER_ROOT = REPO_ROOT / "blender"
MASTERS_DIR = BLENDER_ROOT / "masters"
EXPORTS_DIR = BLENDER_ROOT / "exports"
RENDERS_DIR = BLENDER_ROOT / "renders"
MANIFESTS_DIR = BLENDER_ROOT / "manifests"
ICONS_DIR = RENDERS_DIR / "icons"

for _d in (MASTERS_DIR, EXPORTS_DIR, RENDERS_DIR, MANIFESTS_DIR, ICONS_DIR):
    _d.mkdir(parents=True, exist_ok=True)


def eevee_engine_id() -> str:
    return "BLENDER_EEVEE" if bpy.app.version >= (5, 0, 0) else "BLENDER_EEVEE_NEXT"


def ensure_node_tree(id_block):
    if bpy.app.version < (5, 0, 0):
        id_block.use_nodes = True
    return id_block.node_tree


def clear_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.render.fps = 60
    scene.frame_start = 1
    scene.frame_end = 120
    return scene


def get_or_create_collection(
    name: str, parent: Optional[bpy.types.Collection] = None
) -> bpy.types.Collection:
    col = bpy.data.collections.get(name)
    if col is None:
        col = bpy.data.collections.new(name)
        target = parent if parent is not None else bpy.context.scene.collection
        target.children.link(col)
    return col


def link_to_collection(obj: bpy.types.Object, col: bpy.types.Collection) -> bpy.types.Object:
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)
    return obj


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


def channelbag_for(obj: bpy.types.Object, action: Optional[bpy.types.Action] = None):
    if obj.animation_data is None:
        obj.animation_data_create()
    act = action or obj.animation_data.action or bpy.data.actions.new(f"{obj.name}_Action")
    obj.animation_data.action = act
    slot = None
    for s in act.slots:
        if s.name_display == obj.name or s.identifier.endswith(obj.name):
            slot = s
            break
    if slot is None:
        slot = act.slots.new(id_type="OBJECT", name=obj.name)
    obj.animation_data.action_slot = slot
    if bpy.app.version >= (5, 0, 0):
        from bpy_extras.anim_utils import action_ensure_channelbag_for_slot

        return action_ensure_channelbag_for_slot(act, slot)
    layer = act.layers[0] if act.layers else act.layers.new("Layer")
    strip = layer.strips[0] if layer.strips else layer.strips.new(type="KEYFRAME")
    return strip.channelbag(slot, ensure=True)


def create_action(name: str, target_obj: bpy.types.Object, fake_user: bool = True) -> bpy.types.Action:
    act = bpy.data.actions.get(name)
    if act is not None:
        bpy.data.actions.remove(act)
    act = bpy.data.actions.new(name=name)
    act.use_fake_user = fake_user
    if target_obj.animation_data is None:
        target_obj.animation_data_create()
    target_obj.animation_data.action = act
    slot = act.slots.new(id_type="OBJECT", name=target_obj.name)
    target_obj.animation_data.action_slot = slot
    if bpy.app.version >= (5, 0, 0):
        from bpy_extras.anim_utils import action_ensure_channelbag_for_slot

        action_ensure_channelbag_for_slot(act, slot)
    else:
        layer = act.layers[0] if act.layers else act.layers.new("Layer")
        strip = layer.strips[0] if layer.strips else layer.strips.new(type="KEYFRAME")
        strip.channelbag(slot, ensure=True)
    return act


def set_pose_action_keys(
    arm_obj: bpy.types.Object,
    action_name: str,
    keyframes: Dict[int, Dict[str, Tuple[Optional[Sequence[float]], Optional[Sequence[float]]]]],
    interpolation: str = "BEZIER",
    markers: Optional[Dict[int, str]] = None,
) -> bpy.types.Action:
    """Create a Slotted Action with pose bone location/rotation_euler keys.

    keyframes: {frame: {bone_name: (loc_xyz_or_None, rot_euler_xyz_or_None)}}
    """
    act = create_action(action_name, arm_obj)
    # Reset all pose bones to rest first
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.location = (0.0, 0.0, 0.0)
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)
    for frame in sorted(keyframes.keys()):
        bpy.context.scene.frame_set(frame)
        bone_map = keyframes[frame]
        for bname, (loc, rot) in bone_map.items():
            pb = arm_obj.pose.bones.get(bname)
            if pb is None:
                continue
            pb.rotation_mode = "XYZ"
            if loc is not None:
                pb.location = Vector(loc)
                pb.keyframe_insert(data_path="location", frame=frame)
            if rot is not None:
                pb.rotation_euler = Euler(rot, "XYZ")
                pb.keyframe_insert(data_path="rotation_euler", frame=frame)
    # Push onto NLA as muted strip so glTF exports all named actions cleanly,
    # then reset armature to clean rest pose so hero renders never freeze mid-action.
    if arm_obj.animation_data is None:
        arm_obj.animation_data_create()
    track = arm_obj.animation_data.nla_tracks.new()
    track.name = action_name
    strip = track.strips.new(action_name, int(min(keyframes.keys())), act)
    strip.action_slot = arm_obj.animation_data.action_slot
    track.mute = True
    if markers:
        for fr, label in markers.items():
            pm = act.pose_markers.new(label)
            pm.frame = fr
    arm_obj.animation_data.action = None
    for pb in arm_obj.pose.bones:
        pb.location = (0.0, 0.0, 0.0)
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()
    return act


def set_obj_action_keys(
    obj: bpy.types.Object,
    action_name: str,
    keyframes: Dict[int, Dict[str, Sequence[float]]],
) -> bpy.types.Action:
    """Create object-level transform action (location, rotation_euler, scale)."""
    act = create_action(action_name, obj)
    obj.rotation_mode = "XYZ"
    for frame in sorted(keyframes.keys()):
        data = keyframes[frame]
        for prop, val in data.items():
            setattr(obj, prop, val)
            obj.keyframe_insert(data_path=prop, frame=frame)
    track = obj.animation_data.nla_tracks.new()
    track.name = action_name
    strip = track.strips.new(action_name, int(min(keyframes.keys())), act)
    strip.action_slot = obj.animation_data.action_slot
    track.mute = True
    # Reset back to first keyframe pose
    first = keyframes[min(keyframes.keys())]
    for prop, val in first.items():
        setattr(obj, prop, val)
    obj.animation_data.action = None
    return act


def finalize_bmesh(
    bm: bmesh.types.BMesh,
    name: str,
    col: bpy.types.Collection,
    materials: Optional[Sequence[bpy.types.Material]] = None,
    smooth: bool = True,
    recalc_normals: bool = True,
    auto_uv: bool = False,
) -> bpy.types.Object:
    if recalc_normals and len(bm.faces) > 0:
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    mesh = bpy.data.meshes.new(name)
    if materials:
        for m in materials:
            mesh.materials.append(m)
    if smooth:
        for f in bm.faces:
            f.smooth = True
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    col.objects.link(obj)
    if auto_uv and len(mesh.polygons) > 0:
        box_project_uv(mesh)
    return obj


def box_project_uv(mesh: bpy.types.Mesh, scale: float = 1.0) -> None:
    """Fast deterministic tri-planar box UV projection without bpy.ops."""
    uv_layer = mesh.uv_layers.active or mesh.uv_layers.new(name="UVMap")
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


def bm_add_beveled_box(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    size: Sequence[float],
    rot_euler: Sequence[float] = (0.0, 0.0, 0.0),
    bevel: float = 0.004,
    segments: int = 3,
    mat_idx: int = 0,
    smooth: bool = True,
) -> List[bmesh.types.BMVert]:
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    res = bmesh.ops.create_cube(bm, size=1.0)
    verts = res["verts"]
    scale_m = Matrix.Diagonal((size[0], size[1], size[2], 1.0))
    bmesh.ops.transform(bm, matrix=scale_m, verts=verts)
    if bevel > 0.0 and segments > 0:
        max_b = min(size[0], size[1], size[2]) * 0.42
        bw = min(bevel, max_b)
        if bw > 1e-5:
            edges = list({e for v in verts for e in v.link_edges})
            bmesh.ops.bevel(
                bm,
                geom=edges,
                offset=bw,
                segments=segments,
                profile=0.5,
                affect="EDGES",
                clamp_overlap=True,
            )
    new_verts = [v for v in bm.verts if v not in before_v]
    new_faces = [f for f in bm.faces if f not in before_f]
    xform = Matrix.Translation(Vector(center)) @ Euler(rot_euler, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xform, verts=new_verts)
    for f in new_faces:
        f.material_index = mat_idx
        f.smooth = smooth
    return new_verts


def bm_add_cylinder(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    radius1: float,
    radius2: float,
    depth: float,
    segments: int = 24,
    rot_euler: Sequence[float] = (0.0, 0.0, 0.0),
    mat_idx: int = 0,
    smooth: bool = True,
    cap_ends: bool = True,
    bevel_cap: float = 0.0,
) -> List[bmesh.types.BMVert]:
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    bmesh.ops.create_cone(
        bm,
        cap_ends=cap_ends,
        cap_tris=False,
        segments=segments,
        radius1=radius1,
        radius2=radius2,
        depth=depth,
    )
    new_verts = [v for v in bm.verts if v not in before_v]
    if bevel_cap > 0.0 and cap_ends:
        cap_edges = [
            e
            for e in {e for v in new_verts for e in v.link_edges}
            if len(e.link_faces) == 2
            and abs(e.link_faces[0].normal.dot(e.link_faces[1].normal)) < 0.5
        ]
        if cap_edges:
            bmesh.ops.bevel(
                bm,
                geom=cap_edges,
                offset=min(bevel_cap, min(radius1, radius2) * 0.35, depth * 0.25),
                segments=2,
                affect="EDGES",
                clamp_overlap=True,
            )
            new_verts = [v for v in bm.verts if v not in before_v]
    new_faces = [f for f in bm.faces if f not in before_f]
    xform = Matrix.Translation(Vector(center)) @ Euler(rot_euler, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xform, verts=new_verts)
    for f in new_faces:
        f.material_index = mat_idx
        f.smooth = smooth
    return new_verts


def bm_add_sphere(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    scale: Sequence[float],
    u_segments: int = 24,
    v_segments: int = 16,
    rot_euler: Sequence[float] = (0.0, 0.0, 0.0),
    mat_idx: int = 0,
    smooth: bool = True,
) -> List[bmesh.types.BMVert]:
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    bmesh.ops.create_uvsphere(bm, u_segments=u_segments, v_segments=v_segments, radius=1.0)
    new_verts = [v for v in bm.verts if v not in before_v]
    new_faces = [f for f in bm.faces if f not in before_f]
    xform = (
        Matrix.Translation(Vector(center))
        @ Euler(rot_euler, "XYZ").to_matrix().to_4x4()
        @ Matrix.Diagonal((scale[0], scale[1], scale[2], 1.0))
    )
    bmesh.ops.transform(bm, matrix=xform, verts=new_verts)
    for f in new_faces:
        f.material_index = mat_idx
        f.smooth = smooth
    return new_verts


def bm_add_torus(
    bm: bmesh.types.BMesh,
    center: Sequence[float],
    major_radius: float,
    minor_radius: float,
    major_seg: int = 32,
    minor_seg: int = 12,
    rot_euler: Sequence[float] = (0.0, 0.0, 0.0),
    mat_idx: int = 0,
) -> List[bmesh.types.BMVert]:
    before_f = set(bm.faces)
    rings = []
    for i in range(major_seg):
        theta = 2.0 * math.pi * i / major_seg
        ct, st = math.cos(theta), math.sin(theta)
        ring = []
        for j in range(minor_seg):
            phi = 2.0 * math.pi * j / minor_seg
            cp, sp = math.cos(phi), math.sin(phi)
            r = major_radius + minor_radius * cp
            ring.append(bm.verts.new((r * ct, r * st, minor_radius * sp)))
        rings.append(ring)
    for i in range(major_seg):
        r0 = rings[i]
        r1 = rings[(i + 1) % major_seg]
        for j in range(minor_seg):
            jn = (j + 1) % minor_seg
            f = bm.faces.new((r0[j], r1[j], r1[jn], r0[jn]))
            f.material_index = mat_idx
            f.smooth = True
    verts = [v for r in rings for v in r]
    xform = Matrix.Translation(Vector(center)) @ Euler(rot_euler, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xform, verts=verts)
    return verts


def bm_add_tube_points(
    bm: bmesh.types.BMesh,
    points: Sequence[Sequence[float]],
    radii: Sequence[float],
    segments: int = 16,
    mat_idx: int = 0,
    cap_ends: bool = True,
    scale_xy: Tuple[float, float] = (1.0, 1.0),
) -> List[bmesh.types.BMVert]:
    """Loft a smooth tube along a 3D polyline with variable radius (for limbs, pipes, branches, cables)."""
    n_pts = len(points)
    if n_pts < 2:
        return []
    pts = [Vector(p) for p in points]
    rings = []
    prev_n = None
    for i, p in enumerate(pts):
        if i == 0:
            t = (pts[1] - pts[0]).normalized()
        elif i == n_pts - 1:
            t = (pts[-1] - pts[-2]).normalized()
        else:
            t = (pts[i + 1] - pts[i - 1]).normalized()
        if t.length < 1e-6:
            t = Vector((0, 0, 1))
        if prev_n is None:
            ref = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
            n = t.cross(ref).normalized()
        else:
            n = prev_n - t * prev_n.dot(t)
            if n.length < 1e-6:
                ref = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
                n = t.cross(ref).normalized()
            else:
                n.normalize()
        prev_n = n
        b = t.cross(n).normalized()
        r = radii[i] if i < len(radii) else radii[-1]
        ring = []
        for s in range(segments):
            ang = 2.0 * math.pi * s / segments
            offset = (
                n * (math.cos(ang) * r * scale_xy[0])
                + b * (math.sin(ang) * r * scale_xy[1])
            )
            ring.append(bm.verts.new(p + offset))
        rings.append(ring)
    for i in range(n_pts - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(segments):
            sn = (s + 1) % segments
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mat_idx
            f.smooth = True
    if cap_ends:
        f0 = bm.faces.new(list(reversed(rings[0])))
        f0.material_index = mat_idx
        f0.smooth = False
        f1 = bm.faces.new(rings[-1])
        f1.material_index = mat_idx
        f1.smooth = False
    return [v for r in rings for v in r]


def bm_add_loft_profiles(
    bm: bmesh.types.BMesh,
    profiles: Sequence[Sequence[Sequence[float]]],
    closed_ring: bool = True,
    cap_ends: bool = True,
    mat_idx: int = 0,
    smooth: bool = True,
) -> List[bmesh.types.BMVert]:
    """Loft across arbitrary ordered cross-section loops (for car bodies, boat hulls, guns, torsos)."""
    rings = [[bm.verts.new(Vector(pt)) for pt in prof] for prof in profiles]
    m = len(rings[0])
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        limit = m if closed_ring else m - 1
        for j in range(limit):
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


def bm_add_extruded_polygon(
    bm: bmesh.types.BMesh,
    poly_2d: Sequence[Tuple[float, float]],
    z0: float,
    z1: float,
    mat_idx: int = 0,
    bevel: float = 0.0,
    smooth: bool = False,
) -> List[bmesh.types.BMVert]:
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    bot = [bm.verts.new((x, y, z0)) for (x, y) in poly_2d]
    top = [bm.verts.new((x, y, z1)) for (x, y) in poly_2d]
    n = len(poly_2d)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((bot[i], bot[j], top[j], top[i]))
    bm.faces.new(list(reversed(bot)))
    bm.faces.new(top)
    if bevel > 0.0:
        edges = [e for e in bm.edges if e.verts[0] not in before_v and e.verts[1] not in before_v]
        bmesh.ops.bevel(
            bm,
            geom=edges,
            offset=bevel,
            segments=2,
            affect="EDGES",
            clamp_overlap=True,
        )
    new_verts = [v for v in bm.verts if v not in before_v]
    new_faces = [f for f in bm.faces if f not in before_f]
    for f in new_faces:
        f.material_index = mat_idx
        f.smooth = smooth
    return new_verts


def add_subsurf(obj: bpy.types.Object, levels: int = 1, render_levels: int = 2) -> None:
    mod = obj.modifiers.new("Subsurf", "SUBSURF")
    mod.levels = levels
    mod.render_levels = render_levels


def create_socket(
    name: str,
    location: Sequence[float],
    col: bpy.types.Collection,
    parent: Optional[bpy.types.Object] = None,
    rotation: Sequence[float] = (0.0, 0.0, 0.0),
    size: float = 0.05,
) -> bpy.types.Object:
    empty = bpy.data.objects.new(name, None)
    empty.empty_display_type = "ARROWS"
    empty.empty_display_size = size
    empty.location = Vector(location)
    empty.rotation_euler = Euler(rotation, "XYZ")
    col.objects.link(empty)
    if parent is not None:
        empty.parent = parent
    return empty


def create_armature(
    name: str,
    bone_defs: Sequence[Tuple[str, Sequence[float], Sequence[float], Optional[str]]],
    col: bpy.types.Collection,
) -> bpy.types.Object:
    """Create armature from list of (bone_name, head, tail, parent_name)."""
    arm_data = bpy.data.armatures.new(name)
    arm_obj = bpy.data.objects.new(name, arm_data)
    col.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    edit_bones = arm_data.edit_bones
    created = {}
    for bname, head, tail, parent_name in bone_defs:
        eb = edit_bones.new(bname)
        eb.head = Vector(head)
        tail_v = Vector(tail)
        if (tail_v - eb.head).length < 1e-4:
            tail_v = eb.head + Vector((0, 0, 0.05))
        eb.tail = tail_v
        if parent_name and parent_name in created:
            eb.parent = created[parent_name]
        created[bname] = eb
    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def bind_rigid_to_bone(
    obj: bpy.types.Object, arm_obj: bpy.types.Object, bone_name: str
) -> None:
    bpy.context.view_layer.update()
    world_m = obj.matrix_world.copy()
    obj.parent = arm_obj
    obj.parent_type = "BONE"
    obj.parent_bone = bone_name
    bone = arm_obj.data.bones[bone_name]
    bone_mat = arm_obj.matrix_world @ bone.matrix_local @ Matrix.Translation((0.0, bone.length, 0.0))
    obj.matrix_parent_inverse = bone_mat.inverted()
    obj.matrix_world = world_m


def bind_skinned_auto(
    obj: bpy.types.Object,
    arm_obj: bpy.types.Object,
    weight_fn,
) -> None:
    """Deterministically skin a mesh to an armature using a coordinate weight function."""
    mesh = obj.data
    bone_names = [b.name for b in arm_obj.data.bones]
    groups = {k: obj.vertex_groups.get(k) or obj.vertex_groups.new(name=k) for k in bone_names}
    mw = obj.matrix_world
    for v in mesh.vertices:
        wlist = weight_fn(mw @ v.co)
        total = sum(w for _, w in wlist if w > 0)
        if total <= 1e-6:
            continue
        for bname, w in wlist:
            if w > 0 and bname in groups:
                groups[bname].add([v.index], w / total, "REPLACE")
    mod = obj.modifiers.get("Armature") or obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm_obj
    obj.parent = arm_obj


def apply_modifiers_keep_armature(obj: bpy.types.Object) -> None:
    """Evaluate non-armature modifiers for clean export counts without stripping rigging."""
    if obj.type != "MESH":
        return
    mods = [m for m in obj.modifiers if m.type != "ARMATURE"]
    if not mods:
        return
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    for m in mods:
        try:
            with bpy.context.temp_override(object=obj, active_object=obj, selected_objects=[obj]):
                bpy.ops.object.modifier_apply(modifier=m.name)
        except RuntimeError:
            pass


def obj_tri_count(obj: bpy.types.Object, evaluated: bool = True) -> int:
    if obj.type != "MESH":
        return 0
    if evaluated:
        deps = bpy.context.evaluated_depsgraph_get()
        eval_obj = obj.evaluated_get(deps)
        mesh = eval_obj.to_mesh()
        mesh.calc_loop_triangles()
        cnt = len(mesh.loop_triangles)
        eval_obj.to_mesh_clear()
        return cnt
    obj.data.calc_loop_triangles()
    return len(obj.data.loop_triangles)


def collection_stats(col: bpy.types.Collection) -> Dict:
    meshes = [o for o in col.all_objects if o.type == "MESH"]
    armatures = [o for o in col.all_objects if o.type == "ARMATURE"]
    empties = [o for o in col.all_objects if o.type == "EMPTY"]
    total_tris = sum(obj_tri_count(o) for o in meshes)
    total_verts = sum(len(o.data.vertices) for o in meshes)
    mats = set()
    for o in meshes:
        for slot in o.material_slots:
            if slot.material:
                mats.add(slot.material.name)
    bones = sum(len(a.data.bones) for a in armatures)
    actions = [act.name for act in bpy.data.actions]
    # World bbox across meshes
    min_v = Vector((1e9, 1e9, 1e9))
    max_v = Vector((-1e9, -1e9, -1e9))
    for o in meshes:
        for corner in o.bound_box:
            wc = o.matrix_world @ Vector(corner)
            min_v.x = min(min_v.x, wc.x)
            min_v.y = min(min_v.y, wc.y)
            min_v.z = min(min_v.z, wc.z)
            max_v.x = max(max_v.x, wc.x)
            max_v.y = max(max_v.y, wc.y)
            max_v.z = max(max_v.z, wc.z)
    dims = (max_v - min_v) if meshes else Vector((0, 0, 0))
    return {
        "collection": col.name,
        "mesh_objects": len(meshes),
        "triangles": total_tris,
        "vertices": total_verts,
        "materials": len(mats),
        "armatures": len(armatures),
        "bones": bones,
        "sockets": len(empties),
        "actions": len(actions),
        "action_names": sorted(actions)[:40],
        "dimensions_m": [round(dims.x, 3), round(dims.y, 3), round(dims.z, 3)],
        "bbox_min": [round(min_v.x, 3), round(min_v.y, 3), round(min_v.z, 3)] if meshes else [0, 0, 0],
        "bbox_max": [round(max_v.x, 3), round(max_v.y, 3), round(max_v.z, 3)] if meshes else [0, 0, 0],
    }


def make_collision_box(
    name: str,
    target_col: bpy.types.Collection,
    col: bpy.types.Collection,
    pad: float = 0.01,
) -> bpy.types.Object:
    stats = collection_stats(target_col)
    mn = Vector(stats["bbox_min"]) - Vector((pad, pad, pad))
    mx = Vector(stats["bbox_max"]) + Vector((pad, pad, pad))
    center = (mn + mx) * 0.5
    size = mx - mn
    bm = bmesh.new()
    bm_add_beveled_box(bm, center, size, bevel=0.0, segments=0, smooth=False)
    obj = finalize_bmesh(bm, name, col, smooth=False)
    obj.display_type = "WIRE"
    obj.hide_render = True
    return obj


def export_glb(filepath: Path, objects: Optional[Iterable[bpy.types.Object]] = None) -> None:
    filepath.parent.mkdir(parents=True, exist_ok=True)
    use_sel = objects is not None
    if use_sel:
        bpy.ops.object.select_all(action="DESELECT")
        for o in objects:
            o.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(filepath),
        export_format="GLB",
        use_selection=use_sel,
        export_yup=True,
        export_apply=False,
        export_animations=True,
        export_nla_strips=True,
        export_materials="EXPORT",
        export_cameras=False,
        export_lights=False,
    )


def save_blend(filepath: Path) -> None:
    filepath.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(filepath), compress=True)


def write_manifest(name: str, data: Dict) -> Path:
    MANIFESTS_DIR.mkdir(parents=True, exist_ok=True)
    p = MANIFESTS_DIR / f"{name}.json"
    p.write_text(json.dumps(data, indent=2), encoding="utf-8")
    return p
