"""Deep forensic audit of every .blend master and .glb export in blender/.

Checks:
- Exact object counts (scene.objects vs bpy.data.objects vs mesh/armature/empty/light/camera)
- Per-object evaluated triangles, base triangles, UV layers, material count, image textures
- Non-manifold edges, loose verts/edges, zero-area faces, overlapping/duplicate verts
- Unapplied non-unit scales, world dimensions
- Armatures, bones, unweighted vertices (on skinned meshes), broken pose_bone targets in Actions
- Lists EVERY weapon's actions individually with frame ranges and pose markers
- Checks GLB re-import into an empty Blender scene (meshes, mats, images, skins, animations)
- Checks Mantaflow cache existence on disk
- Checks external missing file links (bpy.ops.file.report_missing_files / bpy.data.libraries / images)
Writes blender/manifests/forensic_audit.json.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
MASTERS_DIR = REPO_ROOT / "blender" / "masters"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports"
OUT_JSON = REPO_ROOT / "blender" / "manifests" / "forensic_audit.json"


def _mesh_topology_audit(obj: bpy.types.Object) -> dict:
    mesh = obj.data
    bm = bmesh.new()
    try:
        bm.from_mesh(mesh)
        bm.edges.ensure_lookup_table()
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        non_manifold_edges = sum(1 for e in bm.edges if not e.is_manifold)
        boundary_edges = sum(1 for e in bm.edges if e.is_boundary)
        wire_edges = sum(1 for e in bm.edges if e.is_wire)
        loose_verts = sum(1 for v in bm.verts if not v.link_edges)
        zero_area_faces = sum(1 for f in bm.faces if f.calc_area() < 1e-8)
        # Check exact duplicate vertex positions
        seen = {}
        dup_verts = 0
        for v in bm.verts:
            key = (round(v.co.x, 5), round(v.co.y, 5), round(v.co.z, 5))
            if key in seen:
                dup_verts += 1
            else:
                seen[key] = 1
        # Check closed vs open normal sign (negative signed volume on closed manifold meshes)
        signed_vol = bm.calc_volume(signed=True) if (non_manifold_edges == 0 and len(bm.faces) > 0) else None
    finally:
        bm.free()

    mesh.calc_loop_triangles()
    deps = bpy.context.evaluated_depsgraph_get()
    eo = obj.evaluated_get(deps)
    em = eo.to_mesh()
    em.calc_loop_triangles()
    eval_tris = len(em.loop_triangles)
    eo.to_mesh_clear()

    # Check UV layers
    uv_layers = [u.name for u in mesh.uv_layers]
    has_uvs = len(uv_layers) > 0

    # Check skinning if Armature modifier present
    has_arm_mod = any(m.type == "ARMATURE" for m in obj.modifiers)
    unweighted_verts = 0
    if has_arm_mod:
        for v in mesh.vertices:
            if len(v.groups) == 0 or sum(g.weight for g in v.groups) < 1e-4:
                unweighted_verts += 1

    # Check scale applied
    sc = obj.scale
    unapplied_scale = any(abs(c - 1.0) > 1e-3 for c in (sc.x, sc.y, sc.z))

    # World bbox
    corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    mn = Vector((min(c.x for c in corners), min(c.y for c in corners), min(c.z for c in corners)))
    mx = Vector((max(c.x for c in corners), max(c.y for c in corners), max(c.z for c in corners)))
    dims = mx - mn

    return {
        "name": obj.name,
        "base_tris": len(mesh.loop_triangles),
        "eval_tris": eval_tris,
        "verts": len(mesh.vertices),
        "uv_layers": uv_layers,
        "has_uvs": has_uvs,
        "materials": [s.material.name for s in obj.material_slots if s.material],
        "non_manifold_edges": non_manifold_edges,
        "boundary_edges": boundary_edges,
        "wire_edges": wire_edges,
        "loose_verts": loose_verts,
        "zero_area_faces": zero_area_faces,
        "exact_dup_verts": dup_verts,
        "closed_negative_vol": (signed_vol is not None and signed_vol < -1e-6),
        "unapplied_scale": unapplied_scale,
        "scale": [round(sc.x, 4), round(sc.y, 4), round(sc.z, 4)],
        "dims_m": [round(dims.x, 3), round(dims.y, 3), round(dims.z, 3)],
        "parent": obj.parent.name if obj.parent else None,
        "parent_type": obj.parent_type if obj.parent else None,
        "parent_bone": obj.parent_bone if obj.parent_type == "BONE" else None,
        "has_armature_mod": has_arm_mod,
        "unweighted_verts": unweighted_verts,
        "modifiers": [f"{m.name}:{m.type}" for m in obj.modifiers],
    }


def _check_actions_and_slots() -> list[dict]:
    out = []
    for act in sorted(bpy.data.actions, key=lambda a: a.name):
        f_start, f_end = act.frame_range
        markers = [(m.frame, m.name) for m in act.pose_markers]
        slot_names = [s.name_display for s in act.slots]
        # Count fcurves across 5.x channelbags
        fcurve_count = 0
        bone_targets = set()
        for layer in act.layers:
            for strip in layer.strips:
                for slot in act.slots:
                    cb = strip.channelbag(slot)
                    if cb:
                        fcurve_count += len(cb.fcurves)
                        for fc in cb.fcurves:
                            if 'pose.bones["' in fc.data_path:
                                bone_targets.add(fc.data_path.split('pose.bones["')[1].split('"]')[0])
        out.append({
            "name": act.name,
            "frames": [round(f_start, 1), round(f_end, 1)],
            "fcurves": fcurve_count,
            "slots": slot_names,
            "bone_targets": sorted(bone_targets),
            "markers": markers,
        })
    return out


def _check_material_image_textures() -> dict:
    imgs = []
    missing_imgs = []
    for im in bpy.data.images:
        if im.name in ("Render Result", "Viewer Node"):
            continue
        p = Path(bpy.path.abspath(im.filepath)) if im.filepath else None
        exists = bool(im.packed_file) or (p is not None and p.exists())
        imgs.append({"name": im.name, "filepath": im.filepath, "packed": bool(im.packed_file), "exists": exists})
        if not exists:
            missing_imgs.append(im.name)
    mats_with_img_tex = 0
    mats_procedural_only = 0
    for m in bpy.data.materials:
        if not m.node_tree:
            continue
        has_img = any(n.type == "TEX_IMAGE" for n in m.node_tree.nodes)
        if has_img:
            mats_with_img_tex += 1
        else:
            mats_procedural_only += 1
    return {
        "total_materials": len(bpy.data.materials),
        "mats_with_image_textures": mats_with_img_tex,
        "mats_procedural_only": mats_procedural_only,
        "external_images": imgs,
        "missing_images": missing_imgs,
        "linked_libraries": [lib.filepath for lib in bpy.data.libraries],
    }


def _check_fluid_caches() -> list[dict]:
    caches = []
    for o in bpy.context.scene.objects:
        for m in o.modifiers:
            if m.type == "FLUID" and m.fluid_type == "DOMAIN":
                ds = m.domain_settings
                cdir = Path(bpy.path.abspath(ds.cache_directory))
                exists = cdir.exists() and any(cdir.rglob("*")) if cdir else False
                caches.append({
                    "object": o.name,
                    "cache_directory": ds.cache_directory,
                    "resolved": str(cdir),
                    "cache_has_files": exists,
                    "resolution_max": ds.resolution_max,
                    "frame_range": [ds.cache_frame_start, ds.cache_frame_end],
                    "use_mesh": ds.use_mesh,
                })
    return caches


def audit_blend(bp: Path) -> dict:
    bpy.ops.wm.open_mainfile(filepath=str(bp))
    scene = bpy.context.scene
    scene_meshes = [o for o in scene.objects if o.type == "MESH"]
    data_meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    armatures = [o for o in scene.objects if o.type == "ARMATURE"]

    mesh_reports = [_mesh_topology_audit(o) for o in sorted(scene_meshes, key=lambda x: x.name)]
    rig_reports = []
    for a in sorted(armatures, key=lambda x: x.name):
        nla_strips = []
        if a.animation_data:
            for tr in a.animation_data.nla_tracks:
                for st in tr.strips:
                    nla_strips.append({"track": tr.name, "action": st.action.name if st.action else None, "muted": tr.mute})
        # Check which bone targets in attached NLA actions actually exist on THIS armature
        bone_names = set(b.name for b in a.data.bones)
        missing_bone_targets = []
        for s in nla_strips:
            aname = s["action"]
            if not aname or aname not in bpy.data.actions:
                continue
            act = bpy.data.actions[aname]
            for layer in act.layers:
                for st in layer.strips:
                    for sl in act.slots:
                        cb = st.channelbag(sl)
                        if cb:
                            for fc in cb.fcurves:
                                if 'pose.bones["' in fc.data_path:
                                    bt = fc.data_path.split('pose.bones["')[1].split('"]')[0]
                                    if bt not in bone_names:
                                        missing_bone_targets.append((aname, bt))
        rig_reports.append({
            "name": a.name,
            "bones": len(a.data.bones),
            "bone_names": sorted(bone_names),
            "nla_strips": nla_strips,
            "missing_bone_targets": sorted(set(missing_bone_targets)),
            "unapplied_scale": any(abs(c - 1.0) > 1e-3 for c in a.scale),
        })

    actions = _check_actions_and_slots()
    tex = _check_material_image_textures()
    fluids = _check_fluid_caches()

    # Summarize flagged issues
    return {
        "file": str(bp.relative_to(REPO_ROOT)),
        "size_kb": round(bp.stat().st_size / 1024, 1),
        "scene_objects_total": len(scene.objects),
        "bpy_data_objects_total": len(bpy.data.objects),
        "scene_mesh_count": len(scene_meshes),
        "bpy_data_mesh_objs_count": len(data_meshes),
        "total_base_tris": sum(m["base_tris"] for m in mesh_reports),
        "total_eval_tris": sum(m["eval_tris"] for m in mesh_reports),
        "total_verts": sum(m["verts"] for m in mesh_reports),
        "meshes_with_uvs": sum(1 for m in mesh_reports if m["has_uvs"]),
        "meshes_without_uvs": [m["name"] for m in mesh_reports if not m["has_uvs"]],
        "meshes_with_non_manifold": sum(1 for m in mesh_reports if m["non_manifold_edges"] > 0),
        "meshes_with_dup_verts": sum(1 for m in mesh_reports if m["exact_dup_verts"] > 0),
        "meshes_with_zero_area_faces": sum(1 for m in mesh_reports if m["zero_area_faces"] > 0),
        "meshes_with_closed_neg_vol": [m["name"] for m in mesh_reports if m["closed_negative_vol"]],
        "meshes_with_unapplied_scale": [m["name"] for m in mesh_reports if m["unapplied_scale"]],
        "armature_count": len(armatures),
        "total_bones": sum(r["bones"] for r in rig_reports),
        "actions_count": len(actions),
        "textures": tex,
        "fluid_caches": fluids,
        "rigs": rig_reports,
        "actions": actions,
        "meshes": mesh_reports,
    }


def audit_glb(gp: Path) -> dict:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(gp))
    scene = bpy.context.scene
    meshes = [o for o in scene.objects if o.type == "MESH"]
    armatures = [o for o in scene.objects if o.type == "ARMATURE"]
    tris = 0
    has_uv_cnt = 0
    for o in meshes:
        o.data.calc_loop_triangles()
        tris += len(o.data.loop_triangles)
        if len(o.data.uv_layers) > 0:
            has_uv_cnt += 1
    imgs = [im.name for im in bpy.data.images if im.name not in ("Render Result", "Viewer Node")]
    return {
        "file": str(gp.relative_to(REPO_ROOT)),
        "size_kb": round(gp.stat().st_size / 1024, 1),
        "mesh_objects": len(meshes),
        "triangles": tris,
        "meshes_with_uvs": has_uv_cnt,
        "armatures": len(armatures),
        "bones": sum(len(a.data.bones) for a in armatures),
        "materials": len(bpy.data.materials),
        "images_embedded": len(imgs),
        "actions_imported": sorted([a.name for a in bpy.data.actions]),
        "actions_count": len(bpy.data.actions),
    }


def main() -> None:
    blends = sorted(MASTERS_DIR.glob("*.blend"))
    glbs = sorted(EXPORTS_DIR.glob("*.glb"))
    report = {
        "blender_version": list(bpy.app.version),
        "masters": [audit_blend(b) for b in blends],
        "glbs": [audit_glb(g) for g in glbs],
    }
    report["summary"] = {
        "blend_count": len(report["masters"]),
        "sum_scene_meshes": sum(m["scene_mesh_count"] for m in report["masters"]),
        "sum_bpy_data_mesh_objs": sum(m["bpy_data_mesh_objs_count"] for m in report["masters"]),
        "sum_base_tris": sum(m["total_base_tris"] for m in report["masters"]),
        "sum_eval_tris": sum(m["total_eval_tris"] for m in report["masters"]),
        "sum_verts": sum(m["total_verts"] for m in report["masters"]),
        "sum_armatures": sum(m["armature_count"] for m in report["masters"]),
        "sum_bones": sum(m["total_bones"] for m in report["masters"]),
        "sum_actions": sum(m["actions_count"] for m in report["masters"]),
        "sum_mats_with_img_tex": sum(m["textures"]["mats_with_image_textures"] for m in report["masters"]),
        "sum_mats_procedural_only": sum(m["textures"]["mats_procedural_only"] for m in report["masters"]),
        "glb_count": len(report["glbs"]),
        "glbs_with_embedded_images": sum(1 for g in report["glbs"] if g["images_embedded"] > 0),
    }
    OUT_JSON.write_text(json.dumps(report, indent=2), encoding="utf-8")
    print("FORENSIC_SUMMARY:", json.dumps(report["summary"], indent=2))
    for m in report["masters"]:
        print(f"BLEND {Path(m['file']).name}: scene_meshes={m['scene_mesh_count']} eval_tris={m['total_eval_tris']} rigs={m['armature_count']} bones={m['total_bones']} acts={m['actions_count']} proc_mats={m['textures']['mats_procedural_only']} img_mats={m['textures']['mats_with_image_textures']} non_man={m['meshes_with_non_manifold']} dup_v={m['meshes_with_dup_verts']} unapp_sc={len(m['meshes_with_unapplied_scale'])} no_uv={len(m['meshes_without_uvs'])}")
    for g in report["glbs"]:
        print(f"GLB {Path(g['file']).name}: tris={g['triangles']} meshes={g['mesh_objects']} mats={g['materials']} imgs={g['images_embedded']} rigs={g['armatures']} acts={g['actions_count']}")


if __name__ == "__main__":
    main()
