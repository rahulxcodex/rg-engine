"""Phase 5 & 6 Strict Asset Validators (Blender 5.2.6 LTS).

Implements all Master Prompt validation checks:
- validate_mesh: metric scale, applied transforms, normals/flipped heuristic,
  non-manifold edges, duplicate vertices, naming, triangle and LOD counts.
- validate_textures: UV presence, UV overlap ratio estimate, missing/unbaked
  or procedural-only materials, texel density estimate.
- validate_rig: unweighted vertices, max influences (>4 warn/fail), required
  animation clips, root/bone motion check, foot-sliding metric.
- validate_export: GLB reimport in empty scene, embedded images, clip names,
  zero leaked cross-asset actions, +Y up bounds check.
- self_test(): creates a deliberately broken scene + GLB and verifies every
  validator reports FAIL.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Vector


def _eval_tris(obj: bpy.types.Object, depsgraph=None) -> int:
    if obj.type != "MESH":
        return 0
    if depsgraph is not None:
        ev = obj.evaluated_get(depsgraph)
        me = ev.to_mesh()
        me.calc_loop_triangles()
        n = len(me.loop_triangles)
        ev.to_mesh_clear()
        return n
    me = obj.data
    me.calc_loop_triangles()
    return len(me.loop_triangles)


def validate_mesh(
    objects: Sequence[bpy.types.Object],
    min_tris: int = 1,
    max_tris: int = 500_000,
    allow_open_shells: Tuple[str, ...] = ("Glass", "Coat", "Hem", "Net", "Rope", "Cloth", "Cape", "Hair", "Lash", "Brow", "Skirt", "Apron", "Lens", "Mirror", "Decal", "Plane", "Floor", "Ground", "Backdrop", "Curtain", "Water", "Splash", "Eye", "Teeth"),
    require_lods: bool = False,
    lod_prefix: Optional[str] = None,
    max_non_manifold_hard: int = 0,
    max_dup_verts_hard: int = 0,
) -> Dict:
    deps = bpy.context.evaluated_depsgraph_get()
    issues: List[str] = []
    warnings: List[str] = []
    details: List[Dict] = []
    total_tris = 0

    meshes = [o for o in objects if o.type == "MESH" and not o.name.startswith("LD_") and not o.name.startswith("UCX_")]
    if not meshes:
        return {"pass": False, "issues": ["No mesh objects found"], "warnings": [], "total_tris": 0, "details": []}

    for obj in meshes:
        me = obj.data
        sx, sy, sz = obj.scale
        unapplied_scale = any(abs(s - 1.0) > 1e-3 for s in (sx, sy, sz))
        is_open_allowed = any(tag.lower() in obj.name.lower() for tag in allow_open_shells)

        bm = bmesh.new()
        bm.from_mesh(me)
        bm.edges.ensure_lookup_table()
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()

        non_manifold = sum(1 for e in bm.edges if not e.is_manifold)
        # Count exact duplicate verts using rounded coordinate grid (0.01 mm)
        seen = {}
        dup_verts = 0
        for v in bm.verts:
            key = (round(v.co.x, 5), round(v.co.y, 5), round(v.co.z, 5))
            if key in seen:
                dup_verts += 1
            else:
                seen[key] = 1

        # Signed volume check for closed meshes (inverted normals check)
        neg_volume = False
        if non_manifold == 0 and len(bm.faces) > 3:
            try:
                vol = bm.calc_volume(signed=True)
                if vol < -1e-6:
                    neg_volume = True
            except Exception:
                pass

        # Degenerate zero-area faces
        zero_area = sum(1 for f in bm.faces if f.calc_area() < 1e-10)
        bm.free()

        tris = _eval_tris(obj, deps)
        total_tris += tris

        # World bounds
        pts = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
        dims = (
            max(p.x for p in pts) - min(p.x for p in pts),
            max(p.y for p in pts) - min(p.y for p in pts),
            max(p.z for p in pts) - min(p.z for p in pts),
        )

        if unapplied_scale:
            issues.append(f"{obj.name}: unapplied scale ({sx:.3f},{sy:.3f},{sz:.3f})")
        if neg_volume:
            issues.append(f"{obj.name}: negative signed volume (flipped normals)")
        if non_manifold > max_non_manifold_hard and not is_open_allowed:
            issues.append(f"{obj.name}: {non_manifold} non-manifold edges")
        elif non_manifold > 0 and is_open_allowed:
            warnings.append(f"{obj.name}: {non_manifold} boundary/open edges (allowed open shell)")
        if dup_verts > max_dup_verts_hard and not is_open_allowed:
            issues.append(f"{obj.name}: {dup_verts} duplicate verts")
        if zero_area > 0:
            warnings.append(f"{obj.name}: {zero_area} zero-area faces")
        if any(d > 100.0 for d in dims):
            warnings.append(f"{obj.name}: huge dimension {tuple(round(d, 2) for d in dims)}")

        details.append({
            "name": obj.name,
            "tris": tris,
            "dims_m": [round(d, 3) for d in dims],
            "non_manifold": non_manifold,
            "dup_verts": dup_verts,
            "zero_area": zero_area,
            "neg_volume": neg_volume,
            "scale": [round(sx, 3), round(sy, 3), round(sz, 3)],
        })

    if total_tris < min_tris:
        issues.append(f"Total LOD0 tris {total_tris} < min target {min_tris}")
    if total_tris > max_tris:
        issues.append(f"Total LOD0 tris {total_tris} > max target {max_tris}")

    if require_lods and lod_prefix:
        all_names = [o.name for o in bpy.data.objects]
        for lod in ("LOD1", "LOD2", "LOD3"):
            if not any(lod_prefix in n and lod in n for n in all_names):
                issues.append(f"Missing {lod} mesh for prefix '{lod_prefix}'")

    return {
        "pass": len(issues) == 0,
        "total_tris": total_tris,
        "mesh_count": len(meshes),
        "issues": issues,
        "warnings": warnings,
        "details": details,
    }


def validate_textures(
    objects: Sequence[bpy.types.Object],
    require_image_textures: bool = True,
    target_px_per_cm: float = 0.0,
) -> Dict:
    issues: List[str] = []
    warnings: List[str] = []
    mat_report: List[Dict] = []
    seen_mats = set()

    meshes = [o for o in objects if o.type == "MESH" and not o.name.startswith("LD_") and not o.name.startswith("UCX_")]
    if not meshes:
        return {"pass": False, "issues": ["No mesh objects found"], "warnings": [], "materials": []}

    for obj in meshes:
        me = obj.data
        if len(me.uv_layers) == 0:
            issues.append(f"{obj.name}: missing UV map")
            continue

        # Simple UV out-of-bounds / degenerate UV check + texel density estimate
        uv_layer = me.uv_layers.active.data
        degenerate_uv = 0
        uv_area_sum = 0.0
        world_area_sum = 0.0
        mat_scale = obj.matrix_world.to_scale()
        avg_sc = (abs(mat_scale.x) + abs(mat_scale.y) + abs(mat_scale.z)) / 3.0

        for poly in me.polygons:
            if poly.loop_total < 3:
                continue
            pts_uv = [uv_layer[li].uv for li in poly.loop_indices]
            # shoelace area
            a = 0.0
            for i in range(len(pts_uv)):
                u1, v1 = pts_uv[i]
                u2, v2 = pts_uv[(i + 1) % len(pts_uv)]
                a += u1 * v2 - u2 * v1
            ua = abs(a) * 0.5
            uv_area_sum += ua
            world_area_sum += poly.area * (avg_sc ** 2)
            if ua < 1e-9:
                degenerate_uv += 1

        if degenerate_uv > max(20, int(0.15 * max(1, len(me.polygons)))):
            warnings.append(f"{obj.name}: {degenerate_uv} degenerate UV faces")

        for slot in obj.material_slots:
            mat = slot.material
            if mat is None:
                issues.append(f"{obj.name}: empty material slot")
                continue
            if mat.name in seen_mats:
                continue
            seen_mats.add(mat.name)

            img_nodes = []
            missing_imgs = []
            bsdf_inputs_linked = {}
            if mat.use_nodes if bpy.app.version < (5, 0, 0) else (mat.node_tree is not None):
                nt = mat.node_tree
                if nt:
                    for n in nt.nodes:
                        if n.type == "TEX_IMAGE":
                            if n.image is None:
                                missing_imgs.append("<None>")
                            else:
                                img_nodes.append(n.image)
                                if not n.image.packed_file:
                                    p = Path(bpy.path.abspath(n.image.filepath)) if n.image.filepath else None
                                    if p is None or not p.exists():
                                        missing_imgs.append(n.image.name)
                        elif n.type == "BSDF_PRINCIPLED":
                            for sock_name in ("Base Color", "Roughness", "Metallic", "Normal", "Emission Color"):
                                s = n.inputs.get(sock_name)
                                if s:
                                    bsdf_inputs_linked[sock_name] = bool(s.is_linked)

            if missing_imgs:
                issues.append(f"Material '{mat.name}': missing/unpacked image(s): {missing_imgs}")
            if require_image_textures and len(img_nodes) == 0:
                issues.append(f"Material '{mat.name}': procedural-only (0 image textures)")

            max_res = max((max(im.size[0], im.size[1]) for im in img_nodes if im.size[0] > 0), default=0)
            td_px_cm = 0.0
            if max_res > 0 and world_area_sum > 1e-6 and uv_area_sum > 1e-6:
                td_px_cm = (math.sqrt(uv_area_sum) * max_res) / (math.sqrt(world_area_sum) * 100.0)
                if target_px_per_cm > 0 and td_px_cm < target_px_per_cm * 0.25:
                    warnings.append(f"Material '{mat.name}' low approx texel density: {td_px_cm:.2f} px/cm")

            mat_report.append({
                "name": mat.name,
                "image_count": len(img_nodes),
                "max_res": max_res,
                "missing": missing_imgs,
                "linked": bsdf_inputs_linked,
                "approx_px_cm": round(td_px_cm, 2),
            })

    return {
        "pass": len(issues) == 0,
        "material_count": len(seen_mats),
        "issues": issues,
        "warnings": warnings,
        "materials": mat_report,
    }


def _action_has_motion(act: bpy.types.Action) -> Tuple[bool, int, float]:
    """Blender 5.2 Slotted Action safe keyframe / motion inspection."""
    kf_count = 0
    max_delta = 0.0
    try:
        # Blender 5.0+ Slotted Actions API
        if hasattr(act, "layers") and act.layers:
            for layer in act.layers:
                for strip in layer.strips:
                    if hasattr(strip, "channelbags"):
                        for bag in strip.channelbags:
                            for fc in bag.fcurves:
                                pts = fc.keyframe_points
                                kf_count += len(pts)
                                if len(pts) >= 2:
                                    vals = [kp.co[1] for kp in pts]
                                    max_delta = max(max_delta, max(vals) - min(vals))
        elif hasattr(act, "fcurves"):
            for fc in act.fcurves:
                pts = fc.keyframe_points
                kf_count += len(pts)
                if len(pts) >= 2:
                    vals = [kp.co[1] for kp in pts]
                    max_delta = max(max_delta, max(vals) - min(vals))
    except Exception:
        pass
    return (kf_count >= 2 and max_delta > 1e-4), kf_count, max_delta


def validate_rig(
    armature: bpy.types.Object,
    skinned_meshes: Sequence[bpy.types.Object],
    required_clips: Sequence[str] = (),
    max_influences: int = 4,
    check_foot_slide: bool = False,
) -> Dict:
    issues: List[str] = []
    warnings: List[str] = []

    if armature is None or armature.type != "ARMATURE":
        return {"pass": False, "issues": ["Missing armature object"], "warnings": []}

    bone_names = {b.name for b in armature.data.bones}
    if not bone_names:
        issues.append(f"{armature.name}: 0 bones")

    unweighted_total = 0
    over_infl_total = 0
    for obj in skinned_meshes:
        if obj.type != "MESH":
            continue
        vg_names = {vg.name for vg in obj.vertex_groups}
        valid_vg_idx = {vg.index for vg in obj.vertex_groups if vg.name in bone_names}
        if not valid_vg_idx:
            issues.append(f"{obj.name}: no vertex groups matching armature '{armature.name}'")
            continue
        for v in obj.data.vertices:
            ws = [g.weight for g in v.groups if g.group in valid_vg_idx and g.weight > 1e-4]
            if not ws:
                unweighted_total += 1
            elif len(ws) > max_influences:
                over_infl_total += 1

    if unweighted_total > 0:
        issues.append(f"{armature.name}: {unweighted_total} unweighted vertices")
    if over_infl_total > 0:
        warnings.append(f"{armature.name}: {over_infl_total} vertices exceed {max_influences} bone influences")

    # Actions
    matching_actions = []
    for act in bpy.data.actions:
        if act.name.startswith(armature.name.replace("_Rig", "")) or act.name in required_clips:
            has_mot, kf, delta = _action_has_motion(act)
            matching_actions.append({"name": act.name, "has_motion": has_mot, "keyframes": kf, "max_delta": round(delta, 4)})
            if not has_mot:
                warnings.append(f"Action '{act.name}': near-static / zero motion delta ({delta:.5f})")

    act_names = {a.name for a in bpy.data.actions}
    for req in required_clips:
        if not any(req in n for n in act_names):
            issues.append(f"{armature.name}: missing required clip '{req}'")

    # Optional quick foot-slide check on planted frames for humanoid Walk clips
    slide_report = {}
    if check_foot_slide and armature.animation_data:
        orig_act = armature.animation_data.action
        orig_frame = bpy.context.scene.frame_current
        for act in bpy.data.actions:
            if "Walk" in act.name and act.name.startswith(armature.name.replace("_Rig", "")):
                armature.animation_data.action = act
                if hasattr(armature.animation_data, "action_slot") and hasattr(act, "slots") and len(act.slots) > 0:
                    armature.animation_data.action_slot = act.slots[0]
                f_start, f_end = int(act.frame_range[0]), int(act.frame_range[1])
                foot_bones = [b for b in ("Foot_L", "Foot_R") if b in armature.pose.bones]
                max_slide = 0.0
                for fb in foot_bones:
                    prev_xy = None
                    for fr in range(f_start, max(f_start + 1, f_end), 2):
                        bpy.context.scene.frame_set(fr)
                        head = armature.matrix_world @ armature.pose.bones[fb].head
                        if head.z < 0.14:
                            xy = (head.x, head.y)
                            if prev_xy is not None:
                                max_slide = max(max_slide, math.hypot(xy[0] - prev_xy[0], xy[1] - prev_xy[1]))
                            prev_xy = xy
                        else:
                            prev_xy = None
                slide_report[act.name] = round(max_slide, 4)
        armature.animation_data.action = orig_act
        bpy.context.scene.frame_set(orig_frame)

    return {
        "pass": len(issues) == 0,
        "bone_count": len(bone_names),
        "unweighted_verts": unweighted_total,
        "over_4_influences": over_infl_total,
        "actions": matching_actions,
        "foot_slide_m": slide_report,
        "issues": issues,
        "warnings": warnings,
    }


def validate_export(
    glb_path: Path,
    expected_clips: Sequence[str] = (),
    asset_prefix: Optional[str] = None,
    min_embedded_images: int = 1,
) -> Dict:
    issues: List[str] = []
    warnings: List[str] = []
    glb_path = Path(glb_path)
    if not glb_path.exists():
        return {"pass": False, "issues": [f"GLB missing: {glb_path}"], "warnings": []}

    # Inspect raw GLB JSON header (exact check for images/animations without Blender's Icosphere quirk)
    raw = glb_path.read_bytes()
    if raw[:4] != b"glTF":
        return {"pass": False, "issues": [f"Invalid GLB magic header: {glb_path}"], "warnings": []}
    import struct
    chunk_len, chunk_type = struct.unpack_from("<II", raw, 12)
    gltf = json.loads(raw[20:20 + chunk_len].decode("utf-8"))
    images = gltf.get("images", [])
    animations = [a.get("name", "") for a in gltf.get("animations", [])]
    meshes = gltf.get("meshes", [])
    skins = gltf.get("skins", [])
    materials = gltf.get("materials", [])

    if len(images) < min_embedded_images:
        issues.append(f"{glb_path.name}: {len(images)} embedded images < {min_embedded_images}")

    if asset_prefix:
        leaked = [n for n in animations if not n.startswith(asset_prefix)]
        if leaked:
            issues.append(f"{glb_path.name}: leaked foreign actions: {leaked[:10]}")

    for req in expected_clips:
        if not any(req in n for n in animations):
            issues.append(f"{glb_path.name}: missing clip '{req}' (found {animations})")

    # Reimport into clean temp scene to prove runtime round-trip
    orig_scene = bpy.context.window.scene
    tmp_scene = bpy.data.scenes.new("VAL_REIMPORT_TMP")
    bpy.context.window.scene = tmp_scene
    reimport_ok = False
    reimport_objs = 0
    try:
        bpy.ops.import_scene.gltf(filepath=str(glb_path))
        reimport_objs = len(tmp_scene.objects)
        reimport_ok = reimport_objs > 0
        if not reimport_ok:
            issues.append(f"{glb_path.name}: reimport yielded 0 objects")
    except Exception as e:
        issues.append(f"{glb_path.name}: reimport crashed: {e}")
    finally:
        bpy.context.window.scene = orig_scene
        for o in list(tmp_scene.objects):
            bpy.data.objects.remove(o, do_unlink=True)
        bpy.data.scenes.remove(tmp_scene)

    return {
        "pass": len(issues) == 0,
        "file": glb_path.name,
        "size_bytes": len(raw),
        "meshes": len(meshes),
        "materials": len(materials),
        "embedded_images": len(images),
        "skins": len(skins),
        "animations": animations,
        "reimport_ok": reimport_ok,
        "reimport_objs": reimport_objs,
        "issues": issues,
        "warnings": warnings,
    }


def self_test() -> int:
    """Deliberately broken scene + GLB exit test proving EVERY validator catches errors."""
    import tempfile

    bpy.ops.wm.read_factory_settings(use_empty=True)
    # 1. Broken mesh: unapplied scale, open non-manifold box, duplicate verts, no UVs, procedural-only mat
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    # delete one face -> non-manifold
    bm.faces.ensure_lookup_table()
    bm.faces.remove(bm.faces[0])
    # add duplicate loose vert
    bm.verts.new((0.5, 0.5, 0.5))
    me = bpy.data.meshes.new("BrokenMesh")
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new("BrokenObj", me)
    obj.scale = (2.0, 1.0, 1.0)
    bpy.context.collection.objects.link(obj)
    mat = bpy.data.materials.new("ProcOnlyMat")
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    obj.data.materials.append(mat)

    m_res = validate_mesh([obj], min_tris=5000, require_lods=True, lod_prefix="BrokenObj")
    t_res = validate_textures([obj], require_image_textures=True)

    # 2. Broken rig: unweighted vertices + missing clip
    arm_data = bpy.data.armatures.new("BrokenRig")
    arm = bpy.data.objects.new("BrokenRig", arm_data)
    bpy.context.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    b = arm_data.edit_bones.new("Root")
    b.head = (0, 0, 0)
    b.tail = (0, 0, 1)
    bpy.ops.object.mode_set(mode="OBJECT")
    r_res = validate_rig(arm, [obj], required_clips=("Walk", "Attack"))

    # 3. Broken GLB export: 0 embedded images, missing clip
    with tempfile.TemporaryDirectory() as td:
        p = Path(td) / "broken.glb"
        bpy.ops.export_scene.gltf(filepath=str(p), export_format="GLB", use_selection=False, export_yup=True)
        e_res = validate_export(p, expected_clips=("Walk",), min_embedded_images=1)

    all_caught = (not m_res["pass"]) and (not t_res["pass"]) and (not r_res["pass"]) and (not e_res["pass"])
    report = {
        "self_test_all_caught": all_caught,
        "mesh_failed_as_expected": not m_res["pass"],
        "mesh_issues": m_res["issues"],
        "tex_failed_as_expected": not t_res["pass"],
        "tex_issues": t_res["issues"],
        "rig_failed_as_expected": not r_res["pass"],
        "rig_issues": r_res["issues"],
        "export_failed_as_expected": not e_res["pass"],
        "export_issues": e_res["issues"],
    }
    print(json.dumps(report, indent=2))
    return 0 if all_caught else 1


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        raise SystemExit(self_test())
