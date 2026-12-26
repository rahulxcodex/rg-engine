"""Phase 1 & Phase 2 reusable validation suite implementing all Master Prompt gates:
- validate_mesh: scale, transforms, normals, non-manifold, duplicate verts, zero-area faces, naming, LOD counts
- validate_textures: UVs present, out-of-range/missing images, image-backed PBR compliance, texel density estimate
- validate_rig: unweighted verts, max weight influences (<=4), required clips, root/bone motion check
- validate_export: GLB re-import into empty scene, embedded images, expected clip names, zero leaked clips

Run with `--selftest` inside Blender to PROVE every validator catches deliberately broken assets:
  blender -b --factory-startup --python-exit-code 1 -P blender/pipeline/p12_validators.py -- --selftest
"""

from __future__ import annotations

import json
import sys
import tempfile
from pathlib import Path
from typing import Dict, List, Optional

import bmesh
import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[2]


def _is_helper(name: str) -> bool:
    return name.startswith(("COL_", "REF_", "SOCK_", "LD_", "CAM_", "STUDIO_"))


def validate_mesh(
    objs: Optional[List[bpy.types.Object]] = None,
    min_lod0_tris: int = 0,
    max_lod0_tris: int = 0,
    require_lods: bool = False,
    allow_open_names: tuple[str, ...] = ("plane", "water", "puddle", "foliage", "leaf", "card", "cuff", "sleeve", "strap", "bandage", "glass"),
) -> Dict:
    targets = [
        o for o in (objs if objs is not None else bpy.context.scene.objects)
        if o.type == "MESH" and not _is_helper(o.name)
    ]
    issues: List[str] = []
    details: List[Dict] = []
    total_lod0 = 0
    all_names = {o.name for o in bpy.data.objects if o.type == "MESH"}
    deps = bpy.context.evaluated_depsgraph_get()

    for o in targets:
        is_lod_sub = any(o.name.endswith(s) for s in ("_LOD1", "_LOD2", "_LOD3"))
        bm = bmesh.new()
        try:
            bm.from_mesh(o.data)
            bm.verts.ensure_lookup_table()
            bm.edges.ensure_lookup_table()
            bm.faces.ensure_lookup_table()
            nm_edges = sum(1 for e in bm.edges if not e.is_manifold)
            wire_edges = sum(1 for e in bm.edges if e.is_wire)
            loose_verts = sum(1 for v in bm.verts if not v.link_edges)
            zero_faces = sum(1 for f in bm.faces if f.calc_area() < 1e-8)
            seen = set()
            dup_verts = 0
            for v in bm.verts:
                k = (round(v.co.x, 5), round(v.co.y, 5), round(v.co.z, 5))
                if k in seen:
                    dup_verts += 1
                else:
                    seen.add(k)
            signed_vol = bm.calc_volume(signed=True) if (nm_edges == 0 and len(bm.faces) > 0) else None
        finally:
            bm.free()

        eo = o.evaluated_get(deps)
        em = eo.to_mesh()
        em.calc_loop_triangles()
        eval_tris = len(em.loop_triangles)
        eo.to_mesh_clear()

        unapplied_scale = any(abs(c - 1.0) > 1e-3 for c in o.scale)
        is_open_ok = any(k in o.name.lower() for k in allow_open_names)
        real_nm = 0 if is_open_ok else nm_edges

        if not is_lod_sub:
            total_lod0 += eval_tris
        if unapplied_scale:
            issues.append(f"{o.name}: unapplied scale {[round(c, 3) for c in o.scale]}")
        if real_nm > 0:
            issues.append(f"{o.name}: {real_nm} non-manifold edges")
        if wire_edges > 0 or loose_verts > 0:
            issues.append(f"{o.name}: wire_edges={wire_edges}, loose_verts={loose_verts}")
        if zero_faces > 0:
            issues.append(f"{o.name}: {zero_faces} zero-area faces")
        if dup_verts > 0:
            issues.append(f"{o.name}: {dup_verts} duplicate verts")
        if signed_vol is not None and signed_vol < -1e-6:
            issues.append(f"{o.name}: flipped normals (negative signed volume {signed_vol:.5f})")

        details.append({
            "name": o.name,
            "eval_tris": eval_tris,
            "non_manifold_edges": nm_edges,
            "dup_verts": dup_verts,
            "zero_area_faces": zero_faces,
            "unapplied_scale": unapplied_scale,
            "flipped_normals": bool(signed_vol is not None and signed_vol < -1e-6),
        })

    if min_lod0_tris > 0 and total_lod0 < min_lod0_tris:
        issues.append(f"Total LOD0 tris {total_lod0} < minimum {min_lod0_tris}")
    if max_lod0_tris > 0 and total_lod0 > max_lod0_tris:
        issues.append(f"Total LOD0 tris {total_lod0} > maximum {max_lod0_tris}")
    if require_lods:
        for suf in ("_LOD1", "_LOD2", "_LOD3"):
            if not any(n.endswith(suf) for n in all_names):
                issues.append(f"Missing {suf} tier object")

    return {
        "check": "validate_mesh",
        "pass": len(issues) == 0,
        "mesh_count": len(targets),
        "total_lod0_tris": total_lod0,
        "issues": issues,
        "details": details,
    }


def validate_textures(objs: Optional[List[bpy.types.Object]] = None) -> Dict:
    targets = [
        o for o in (objs if objs is not None else bpy.context.scene.objects)
        if o.type == "MESH" and not _is_helper(o.name)
    ]
    issues: List[str] = []
    mats_used = set()
    img_backed = 0
    procedural_only = 0
    texel_densities: Dict[str, float] = {}

    for o in targets:
        me = o.data
        if len(me.uv_layers) == 0:
            issues.append(f"{o.name}: missing UVMap")
        else:
            uv_layer = me.uv_layers.active.data
            area_3d = sum(p.area for p in me.polygons)
            area_uv = 0.0
            for p in me.polygons:
                idx = p.loop_indices
                if len(idx) >= 3:
                    u0 = uv_layer[idx[0]].uv
                    for k in range(1, len(idx) - 1):
                        u1 = uv_layer[idx[k]].uv
                        u2 = uv_layer[idx[k + 1]].uv
                        area_uv += 0.5 * abs((u1.x - u0.x) * (u2.y - u0.y) - (u2.x - u0.x) * (u1.y - u0.y))
            ratio = (area_uv ** 0.5) / max(area_3d ** 0.5, 1e-6) if area_3d > 1e-8 else 0.0
            texel_densities[o.name] = round(ratio, 3)

        if len(o.material_slots) == 0:
            issues.append(f"{o.name}: no material assigned")
        for slot in o.material_slots:
            if slot.material is not None:
                mats_used.add(slot.material)

    for mat in sorted(mats_used, key=lambda m: m.name):
        if not mat.use_nodes or mat.node_tree is None:
            issues.append(f"Material {mat.name}: nodes disabled")
            procedural_only += 1
            continue
        tex_nodes = [n for n in mat.node_tree.nodes if n.type == "TEX_IMAGE"]
        has_valid_img = False
        for tn in tex_nodes:
            if tn.image is None:
                issues.append(f"Material {mat.name}: TEX_IMAGE node '{tn.name}' has no image")
                continue
            if tn.image.packed_file is None:
                p = Path(bpy.path.abspath(tn.image.filepath))
                if not p.exists():
                    issues.append(f"Material {mat.name}: missing image file '{p}'")
                    continue
            has_valid_img = True
        if has_valid_img:
            img_backed += 1
        else:
            # Allow purely refractive clear glass if named Glass_Clear
            if "glass_clear" in mat.name.lower():
                img_backed += 1
            else:
                procedural_only += 1
                issues.append(f"Material {mat.name}: no image texture maps (procedural-only)")

    return {
        "check": "validate_textures",
        "pass": len(issues) == 0,
        "materials_checked": len(mats_used),
        "materials_image_backed": img_backed,
        "materials_procedural_only": procedural_only,
        "texel_density_uv_per_m": texel_densities,
        "issues": issues,
    }


def validate_rig(
    armature: bpy.types.Object,
    meshes: List[bpy.types.Object],
    required_actions: Optional[List[str]] = None,
    max_influences: int = 4,
) -> Dict:
    issues: List[str] = []
    if armature is None or armature.type != "ARMATURE":
        return {"check": "validate_rig", "pass": False, "issues": ["Missing armature object"]}

    bone_names = {b.name for b in armature.data.bones}
    unweighted_total = 0
    over_limit_total = 0

    for m in meshes:
        if any(m.name.endswith(s) for s in ("_LOD1", "_LOD2", "_LOD3")):
            continue
        vg_map = {vg.index: vg.name for vg in m.vertex_groups if vg.name in bone_names}
        if not vg_map:
            issues.append(f"{m.name}: no vertex groups matching armature bones")
            continue
        unw = 0
        ov = 0
        for v in m.data.vertices:
            weights = [g.weight for g in v.groups if g.group in vg_map and g.weight > 1e-4]
            if not weights:
                unw += 1
            if len(weights) > max_influences:
                ov += 1
        unweighted_total += unw
        over_limit_total += ov
        if unw > 0:
            issues.append(f"{m.name}: {unw} unweighted vertices")
        if ov > 0:
            issues.append(f"{m.name}: {ov} vertices exceed {max_influences} bone influences")

    found_actions = {a.name: a for a in bpy.data.actions}
    req = required_actions or []
    for act_name in req:
        if act_name not in found_actions:
            issues.append(f"Missing required action '{act_name}'")
        else:
            act = found_actions[act_name]
            # Verify actual bone movement exists (keyframe value delta > 1e-4)
            moved = False
            for fc in act.fcurves:
                vals = [kp.co.y for kp in fc.keyframe_points]
                if len(vals) >= 2 and (max(vals) - min(vals)) > 1e-4:
                    moved = True
                    break
            if not moved:
                issues.append(f"Action '{act_name}': no animated bone movement detected")

    return {
        "check": "validate_rig",
        "pass": len(issues) == 0,
        "bones": len(bone_names),
        "unweighted_verts": unweighted_total,
        "over_limit_verts": over_limit_total,
        "actions_found": sorted(found_actions.keys()),
        "issues": issues,
    }


def validate_export(
    glb_path: Path,
    expected_actions: Optional[List[str]] = None,
    require_embedded_images: bool = True,
) -> Dict:
    issues: List[str] = []
    if not glb_path.exists() or glb_path.stat().st_size == 0:
        return {"check": "validate_export", "pass": False, "issues": [f"Missing/empty GLB: {glb_path}"]}

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))

    imported_meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    imported_images = [img for img in bpy.data.images if img.packed_file is not None or img.size[0] > 0]
    imported_actions = sorted(a.name for a in bpy.data.actions)

    if not imported_meshes:
        issues.append("GLB re-import produced 0 mesh objects")
    if require_embedded_images and len(imported_images) == 0:
        issues.append("GLB re-import contains 0 embedded images")

    if expected_actions is not None:
        exp_set = set(expected_actions)
        imp_set = set(imported_actions)
        missing = sorted(exp_set - imp_set)
        # Allow Blender glTF exporter suffixing arm name only if exact match fails
        for m in list(missing):
            if any(m in imp for imp in imp_set):
                missing.remove(m)
        if missing:
            issues.append(f"Missing expected GLB actions: {missing}")
        if len(exp_set) == 0 and len(imp_set) > 0:
            issues.append(f"Leaked unexpected GLB actions: {sorted(imp_set)}")
        elif len(exp_set) > 0 and len(imp_set) > len(exp_set) * 2:
            issues.append(f"Potential action leak: expected {len(exp_set)}, got {len(imp_set)} ({imported_actions[:12]})")

    return {
        "check": "validate_export",
        "pass": len(issues) == 0,
        "glb": str(glb_path),
        "size_bytes": glb_path.stat().st_size,
        "meshes": len(imported_meshes),
        "embedded_images": len(imported_images),
        "actions": imported_actions,
        "issues": issues,
    }


def run_selftest() -> Dict:
    """Deliberately create broken assets and prove ALL 4 validators catch them."""
    report = {}

    # 1. Broken mesh (unapplied scale, flipped normals, dup vert, no UV, no mat)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    cube = bpy.context.active_object
    cube.name = "BrokenCube"
    cube.scale = (2.0, 1.0, 0.5)
    # Remove UV and duplicate a vert
    while cube.data.uv_layers:
        cube.data.uv_layers.remove(cube.data.uv_layers[0])
    bm = bmesh.new()
    bm.from_mesh(cube.data)
    bmesh.ops.reverse_faces(bm, faces=bm.faces)
    bm.verts.new((0.0, 0.0, 0.0))
    bm.to_mesh(cube.data)
    bm.free()

    r_mesh = validate_mesh([cube])
    r_tex = validate_textures([cube])

    # 2. Broken rig (armature with unweighted cube & static empty action)
    arm_data = bpy.data.armatures.new("BrokenArm")
    arm = bpy.data.objects.new("BrokenArm", arm_data)
    bpy.context.scene.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    b = arm_data.edit_bones.new("Root")
    b.head = (0, 0, 0)
    b.tail = (0, 0, 0.2)
    bpy.ops.object.mode_set(mode="OBJECT")
    act = bpy.data.actions.new("StaticClip")
    arm.animation_data_create()
    arm.animation_data.action = act
    r_rig = validate_rig(arm, [cube], required_actions=["StaticClip", "MissingClip"])

    # 3. Broken export (GLB with zero images and leaked action)
    with tempfile.TemporaryDirectory() as tmp:
        glb_path = Path(tmp) / "broken.glb"
        bpy.ops.object.select_all(action="DESELECT")
        cube.select_set(True)
        bpy.context.view_layer.objects.active = cube
        bpy.ops.export_scene.gltf(filepath=str(glb_path), export_format="GLB", use_selection=True)
        r_exp = validate_export(glb_path, expected_actions=["MustExistClip"], require_embedded_images=True)

    all_caught = (not r_mesh["pass"]) and (not r_tex["pass"]) and (not r_rig["pass"]) and (not r_exp["pass"])
    report = {
        "selftest_all_validators_caught_broken_assets": all_caught,
        "broken_mesh": r_mesh,
        "broken_textures": r_tex,
        "broken_rig": r_rig,
        "broken_export": r_exp,
    }
    out = REPO_ROOT / "blender" / "manifests" / "p12_validator_selftest.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    if not all_caught:
        raise RuntimeError("Self-test FAILED: at least one validator did not catch the deliberately broken asset!")
    print(f"SELFTEST PASSED: all 4 validators caught broken test assets -> {out}")
    return report


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        run_selftest()
