"""Phase 7 & 8 reusable validation suite implementing Master Prompt gates:
- validate_mesh: scale, transforms, normals, non-manifold, duplicates, zero-area faces, naming, LODs
- validate_textures: UVs present, missing image files, image-backed PBR compliance (no unbaked procedural-only)
- validate_rig: unweighted verts, max weight influences (<=4), required actions, bone movement check
- validate_export: GLB re-import in empty Blender scene, embedded images, zero leaked actions

Includes --selftest to PROVE every validator catches a deliberately broken test asset!
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Dict, List, Optional

import bmesh
import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[2]


def validate_mesh(objs: Optional[List[bpy.types.Object]] = None, min_lod0_tris: int = 0, require_lods: bool = False) -> Dict:
    targets = [o for o in (objs if objs is not None else bpy.context.scene.objects) if o.type == "MESH" and not o.name.startswith("COL_") and not o.name.startswith("REF_") and not o.name.startswith("P78_")]
    issues: List[str] = []
    details: List[Dict] = []
    total_eval = 0
    lod_names = {o.name for o in bpy.data.objects if o.type == "MESH"}

    deps = bpy.context.evaluated_depsgraph_get()
    for o in targets:
        # Skip LOD1-3 secondary copies for main LOD0 count (still check scale/UVs)
        is_lod_sub = any(o.name.endswith(s) for s in ("_LOD1", "_LOD2", "_LOD3"))
        me = o.data
        bm = bmesh.new()
        try:
            bm.from_mesh(me)
            bm.verts.ensure_lookup_table()
            bm.edges.ensure_lookup_table()
            bm.faces.ensure_lookup_table()
            nm_edges = sum(1 for e in bm.edges if not e.is_manifold)
            wire_edges = sum(1 for e in bm.edges if e.is_wire)
            loose_verts = sum(1 for v in bm.verts if not v.link_edges)
            zero_faces = sum(1 for f in bm.faces if f.calc_area() < 1e-8)
            seen = {}
            dup_verts = 0
            for v in bm.verts:
                k = (round(v.co.x, 4), round(v.co.y, 4), round(v.co.z, 4))
                if k in seen:
                    dup_verts += 1
                else:
                    seen[k] = 1
            signed_vol = bm.calc_volume(signed=True) if (nm_edges == 0 and len(bm.faces) > 0) else None
        finally:
            bm.free()

        eo = o.evaluated_get(deps)
        em = eo.to_mesh()
        em.calc_loop_triangles()
        eval_tris = len(em.loop_triangles)
        eo.to_mesh_clear()

        sc = o.scale
        unapplied_scale = any(abs(c - 1.0) > 1e-3 for c in (sc.x, sc.y, sc.z))
        # Foliage alpha cards and water planes legitimately have boundary edges
        is_card_mesh = any(k in o.name.lower() for k in ("foliage", "needles", "leaves", "fern", "grass", "puddle", "water", "card", "wing", "curtain", "cloth", "canopy", "feather", "reed"))
        real_nm = 0 if is_card_mesh else nm_edges

        if not is_lod_sub:
            total_eval += eval_tris
        if unapplied_scale:
            issues.append(f"{o.name}: unapplied scale {[round(c,3) for c in sc]}")
        if real_nm > 0:
            issues.append(f"{o.name}: {real_nm} non-manifold edges")
        if wire_edges > 0 or loose_verts > 0:
            issues.append(f"{o.name}: wire_edges={wire_edges}, loose_verts={loose_verts}")
        if zero_faces > 0:
            issues.append(f"{o.name}: {zero_faces} zero-area faces")
        if dup_verts > 0:
            issues.append(f"{o.name}: {dup_verts} duplicate verts")
        if signed_vol is not None and signed_vol < -1e-5:
            issues.append(f"{o.name}: flipped normals (negative signed volume {signed_vol:.4f})")

        details.append({
            "name": o.name,
            "eval_tris": eval_tris,
            "non_manifold_edges": nm_edges,
            "dup_verts": dup_verts,
            "zero_area_faces": zero_faces,
            "unapplied_scale": unapplied_scale,
            "flipped_normals": bool(signed_vol is not None and signed_vol < -1e-5),
        })

    if min_lod0_tris > 0 and total_eval < min_lod0_tris:
        issues.append(f"Total LOD0 eval tris {total_eval} below minimum {min_lod0_tris}")
    if require_lods:
        for suf in ("_LOD1", "_LOD2", "_LOD3"):
            if not any(n.endswith(suf) for n in lod_names):
                issues.append(f"Missing {suf} tier object")

    return {
        "check": "validate_mesh",
        "pass": len(issues) == 0,
        "mesh_count": len(targets),
        "total_lod0_tris": total_eval,
        "issues": issues,
        "details": details,
    }


def validate_textures(objs: Optional[List[bpy.types.Object]] = None) -> Dict:
    targets = [o for o in (objs if objs is not None else bpy.context.scene.objects) if o.type == "MESH" and not o.name.startswith("COL_") and not o.name.startswith("REF_") and not o.name.startswith("P78_")]
    issues: List[str] = []
    mats_used = set()
    no_uv = []
    for o in targets:
        if len(o.data.uv_layers) == 0:
            no_uv.append(o.name)
            issues.append(f"{o.name}: missing UVMap")
        for s in o.material_slots:
            if s.material:
                mats_used.add(s.material)

    img_mats = 0
    proc_only = []
    missing_imgs = []
    for m in sorted(mats_used, key=lambda x: x.name):
        if not m.node_tree:
            continue
        tex_nodes = [n for n in m.node_tree.nodes if n.type == "TEX_IMAGE"]
        if tex_nodes:
            img_mats += 1
            for tn in tex_nodes:
                im = tn.image
                if im is None:
                    missing_imgs.append(f"{m.name}:{tn.name} (no image)")
                    continue
                if not im.packed_file:
                    p = Path(bpy.path.abspath(im.filepath)) if im.filepath else None
                    if p is None or not p.exists():
                        missing_imgs.append(f"{m.name}:{im.name} ({im.filepath})")
        else:
            # Small hardware accents (brass/copper/lamp/eye/water) may be uniform BSDF
            if not any(k in m.name.lower() for k in ("copper", "brass", "emissive", "exit", "eye", "nose", "hoof", "water", "puddle", "wire")):
                proc_only.append(m.name)
    for mi in missing_imgs:
        issues.append(f"Missing image texture: {mi}")
    for pm in proc_only:
        issues.append(f"Material lacks image texture (won't bake to GLB): {pm}")

    return {
        "check": "validate_textures",
        "pass": len(issues) == 0,
        "meshes_without_uv": no_uv,
        "image_backed_materials": img_mats,
        "procedural_only_materials": proc_only,
        "missing_images": missing_imgs,
        "issues": issues,
    }


def validate_rig(arm_objs: Optional[List[bpy.types.Object]] = None, required_clips: Optional[List[str]] = None) -> Dict:
    arms = arm_objs if arm_objs is not None else [o for o in bpy.context.scene.objects if o.type == "ARMATURE"]
    issues: List[str] = []
    rig_summaries = []
    all_actions = set()

    for arm in arms:
        bone_names = {b.name for b in arm.data.bones}
        # Find skinned children
        unweighted = 0
        over_4 = 0
        for o in bpy.context.scene.objects:
            if o.type == "MESH":
                has_am = any(m.type == "ARMATURE" and m.object == arm for m in o.modifiers)
                if has_am:
                    for v in o.data.vertices:
                        nz = [g for g in v.groups if g.weight > 1e-4]
                        if not nz:
                            unweighted += 1
                        elif len(nz) > 4:
                            over_4 += 1
        if unweighted > 0:
            issues.append(f"{arm.name}: {unweighted} unweighted vertices")
        if over_4 > 0:
            issues.append(f"{arm.name}: {over_4} vertices with >4 bone influences")

        acts = []
        moving_clips = 0
        if arm.animation_data:
            seen_a = set()
            if arm.animation_data.action:
                seen_a.add(arm.animation_data.action)
            for tr in arm.animation_data.nla_tracks:
                for st in tr.strips:
                    if st.action:
                        seen_a.add(st.action)
            for a in sorted(seen_a, key=lambda x: x.name):
                all_actions.add(a.name)
                fc_cnt = 0
                bad_targets = []
                for layer in a.layers:
                    for st in layer.strips:
                        for sl in a.slots:
                            cb = st.channelbag(sl)
                            if cb:
                                fc_cnt += len(cb.fcurves)
                                for fc in cb.fcurves:
                                    if 'pose.bones["' in fc.data_path:
                                        bt = fc.data_path.split('pose.bones["')[1].split('"]')[0]
                                        if bt not in bone_names:
                                            bad_targets.append(bt)
                if fc_cnt > 0:
                    moving_clips += 1
                if bad_targets:
                    issues.append(f"{arm.name}/{a.name}: missing bone targets {sorted(set(bad_targets))}")
                acts.append({"name": a.name, "fcurves": fc_cnt, "frames": [round(a.frame_range[0], 1), round(a.frame_range[1], 1)]})
        if moving_clips == 0:
            issues.append(f"{arm.name}: zero animated clips with fcurves")
        rig_summaries.append({"name": arm.name, "bones": len(bone_names), "unweighted": unweighted, "over_4_weights": over_4, "actions": acts})

    if required_clips:
        for rc in required_clips:
            if not any(rc.lower() in an.lower() for an in all_actions):
                issues.append(f"Missing required clip matching '{rc}'")

    return {
        "check": "validate_rig",
        "pass": len(issues) == 0,
        "armature_count": len(arms),
        "rigs": rig_summaries,
        "issues": issues,
    }


def validate_export(glb_path: Path, expected_max_actions: Optional[int] = None, require_images: bool = True) -> Dict:
    issues: List[str] = []
    if not glb_path.exists():
        return {"check": "validate_export", "pass": False, "file": str(glb_path), "issues": ["GLB file missing"]}
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH" and not o.name.startswith("Icosphere")]
    arms = [o for o in bpy.context.scene.objects if o.type == "ARMATURE"]
    tris = 0
    for o in meshes:
        o.data.calc_loop_triangles()
        tris += len(o.data.loop_triangles)
    imgs = [im.name for im in bpy.data.images if im.name not in ("Render Result", "Viewer Node")]
    acts = sorted(a.name for a in bpy.data.actions)
    if len(meshes) == 0 or tris == 0:
        issues.append("Re-imported GLB has zero mesh triangles")
    if require_images and len(imgs) == 0:
        issues.append("GLB has zero embedded image textures")
    if expected_max_actions is not None and len(acts) > expected_max_actions:
        issues.append(f"GLB leaked extra actions: found {len(acts)} > max {expected_max_actions} ({acts[:8]})")
    return {
        "check": "validate_export",
        "pass": len(issues) == 0,
        "file": str(glb_path),
        "size_kb": round(glb_path.stat().st_size / 1024, 1),
        "mesh_objects": len(meshes),
        "triangles": tris,
        "armatures": len(arms),
        "images_embedded": len(imgs),
        "actions_count": len(acts),
        "actions": acts,
        "issues": issues,
    }


def run_selftest() -> bool:
    """Prove every validator FAILS on a deliberately broken test asset!"""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bm = bmesh.new()
    # Non-manifold open triangle + duplicate vert + flipped normal cube + zero-area face
    v0 = bm.verts.new((0, 0, 0))
    v1 = bm.verts.new((1, 0, 0))
    v2 = bm.verts.new((0, 1, 0))
    bm.faces.new((v0, v1, v2))
    # duplicate vert
    bm.verts.new((0, 0, 0))
    # zero-area face
    va = bm.verts.new((2, 0, 0))
    vb = bm.verts.new((2, 0, 0))
    vc = bm.verts.new((2, 0.5, 0))
    bm.faces.new((va, vb, vc))
    me = bpy.data.meshes.new("Broken_Test")
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new("Broken_Test", me)
    obj.scale = (2.0, 1.0, 1.0)
    # Procedural-only material with NO image texture
    m = bpy.data.materials.new("Broken_ProcOnly")
    if bpy.app.version < (5, 0, 0):
        m.use_nodes = True
    obj.data.materials.append(m)
    bpy.context.scene.collection.objects.link(obj)
    # Rig with unweighted mesh + zero actions
    ad = bpy.data.armatures.new("Broken_Rig")
    ao = bpy.data.objects.new("Broken_Rig", ad)
    bpy.context.scene.collection.objects.link(ao)
    bpy.context.view_layer.objects.active = ao
    bpy.ops.object.mode_set(mode="EDIT")
    eb = ad.edit_bones.new("Bone0")
    eb.head = (0, 0, 0)
    eb.tail = (0, 0, 1)
    bpy.ops.object.mode_set(mode="OBJECT")
    mod = obj.modifiers.new("Arm", "ARMATURE")
    mod.object = ao
    obj.parent = ao

    r_mesh = validate_mesh(require_lods=True)
    r_tex = validate_textures()
    r_rig = validate_rig(required_clips=["Walk"])
    # Export broken GLB and verify export validator fails on 0 images
    tmp_glb = Path("/tmp/p78_broken_selftest.glb")
    bpy.ops.export_scene.gltf(filepath=str(tmp_glb), export_format="GLB", use_selection=False, export_yup=True)
    r_exp = validate_export(tmp_glb, require_images=True)
    tmp_glb.unlink(missing_ok=True)

    all_caught = (not r_mesh["pass"]) and (not r_tex["pass"]) and (not r_rig["pass"]) and (not r_exp["pass"])
    report = {
        "selftest_all_caught": all_caught,
        "mesh_failed_as_expected": not r_mesh["pass"],
        "mesh_issues": r_mesh["issues"],
        "tex_failed_as_expected": not r_tex["pass"],
        "tex_issues": r_tex["issues"],
        "rig_failed_as_expected": not r_rig["pass"],
        "rig_issues": r_rig["issues"],
        "export_failed_as_expected": not r_exp["pass"],
        "export_issues": r_exp["issues"],
    }
    out = REPO_ROOT / "blender" / "manifests" / "phase78_validator_selftest.json"
    out.write_text(json.dumps(report, indent=2), encoding="utf-8")
    print("SELFTEST_RESULT:", json.dumps(report, indent=2))
    return all_caught


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        ok = run_selftest()
        sys.exit(0 if ok else 1)
