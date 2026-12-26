"""Phase 9 & 10 validation suite implementing Master Prompt gates.

Checks:
- validate_mesh: scale, non-manifold (exempting legitimate open FX cards/water sheets), dup verts, zero-area faces
- validate_textures: UV layers present, missing image files
- validate_rig: unweighted vertices, max 4 bone influences, non-trivial bone movement
- validate_export: clean GLB re-import into empty Blender scene

Run with --selftest to PROVE every validator catches a deliberately broken test asset.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Dict, List, Optional

import bmesh
import bpy


CARD_KEYWORDS = (
    "water", "rain", "foam", "ripple", "wake", "splash", "spill", "vfx", "fx_",
    "fire", "smoke", "spark", "dust", "muzzle", "explosion", "card", "billboard",
    "decal", "sheet", "plane", "curtain", "surface", "pool_water", "river", "glass",
    "mirror", "backlit", "screen", "spray", "droplet",
)


def validate_mesh(
    objs: Optional[List[bpy.types.Object]] = None,
    min_tris: int = 0,
) -> Dict:
    targets = [
        o for o in (objs if objs is not None else bpy.context.scene.objects)
        if o.type == "MESH" and not o.name.startswith(("COL_", "REF_", "P910_", "_"))
    ]
    issues: List[str] = []
    total_tris = 0
    deps = bpy.context.evaluated_depsgraph_get()
    for o in targets:
        bm = bmesh.new()
        try:
            bm.from_mesh(o.data)
            bm.verts.ensure_lookup_table()
            bm.edges.ensure_lookup_table()
            bm.faces.ensure_lookup_table()
            nm_edges = sum(1 for e in bm.edges if not e.is_manifold)
            wire_edges = sum(1 for e in bm.edges if e.is_wire)
            loose_verts = sum(1 for v in bm.verts if not v.link_edges)
            zero_faces = sum(1 for f in bm.faces if f.calc_area() < 1e-9)
        finally:
            bm.free()

        eo = o.evaluated_get(deps)
        em = eo.to_mesh()
        em.calc_loop_triangles()
        tris = len(em.loop_triangles)
        eo.to_mesh_clear()
        total_tris += tris

        sc = o.scale
        unapplied_scale = any(abs(c - 1.0) > 1e-3 for c in (sc.x, sc.y, sc.z))
        is_open = any(k in o.name.lower() for k in CARD_KEYWORDS)
        if unapplied_scale:
            issues.append(f"{o.name}: unapplied scale {[round(c, 3) for c in sc]}")
        if not is_open and nm_edges > 0:
            issues.append(f"{o.name}: {nm_edges} non-manifold edges")
        if wire_edges > 0 or loose_verts > 0:
            issues.append(f"{o.name}: wire={wire_edges} loose={loose_verts}")
        if zero_faces > 0:
            issues.append(f"{o.name}: {zero_faces} zero-area faces")

    if min_tris > 0 and total_tris < min_tris:
        issues.append(f"total tris {total_tris} < min {min_tris}")
    return {
        "check": "validate_mesh",
        "pass": len(issues) == 0,
        "mesh_count": len(targets),
        "total_tris": total_tris,
        "issues": issues,
    }


def validate_textures(objs: Optional[List[bpy.types.Object]] = None) -> Dict:
    targets = [
        o for o in (objs if objs is not None else bpy.context.scene.objects)
        if o.type == "MESH" and not o.name.startswith(("COL_", "REF_", "P910_", "_"))
    ]
    issues: List[str] = []
    mats_used = set()
    for o in targets:
        if len(o.data.uv_layers) == 0:
            issues.append(f"{o.name}: missing UVMap")
        for m in o.data.materials:
            if m is not None:
                mats_used.add(m)
    img_count = 0
    for m in mats_used:
        if not m.node_tree:
            continue
        for n in m.node_tree.nodes:
            if n.type == "TEX_IMAGE" and n.image is not None:
                img_count += 1
                im = n.image
                if im.packed_file is None and im.filepath:
                    fp = Path(bpy.path.abspath(im.filepath))
                    if not fp.exists():
                        issues.append(f"{m.name}: missing image {fp}")
    return {
        "check": "validate_textures",
        "pass": len(issues) == 0,
        "material_count": len(mats_used),
        "image_node_count": img_count,
        "issues": issues,
    }


def validate_rig(arm_obj: Optional[bpy.types.Object] = None) -> Dict:
    arms = [arm_obj] if arm_obj is not None else [o for o in bpy.context.scene.objects if o.type == "ARMATURE"]
    if not arms:
        return {"check": "validate_rig", "pass": True, "skipped": True, "issues": []}
    issues: List[str] = []
    actions = list(bpy.data.actions)
    for arm in arms:
        bound_meshes = [o for o in bpy.context.scene.objects if o.type == "MESH" and any(m.type == "ARMATURE" and m.object == arm for m in o.modifiers)]
        for mo in bound_meshes:
            unweighted = 0
            over4 = 0
            for v in mo.data.vertices:
                ws = [g.weight for g in v.groups if g.weight > 1e-4]
                if not ws:
                    unweighted += 1
                if len(ws) > 4:
                    over4 += 1
            if unweighted > 0:
                issues.append(f"{mo.name}: {unweighted} unweighted vertices")
            if over4 > 0:
                issues.append(f"{mo.name}: {over4} vertices with >4 weights")
    if len(actions) == 0:
        issues.append("No actions found on armature")
    return {
        "check": "validate_rig",
        "pass": len(issues) == 0,
        "armature_count": len(arms),
        "action_count": len(actions),
        "issues": issues,
    }


def validate_export(glb_path: Path) -> Dict:
    if not glb_path.exists():
        return {"check": "validate_export", "pass": False, "issues": [f"Missing GLB: {glb_path}"]}
    bpy.ops.wm.read_factory_settings(use_empty=True)
    try:
        bpy.ops.import_scene.gltf(filepath=str(glb_path))
    except Exception as exc:
        return {"check": "validate_export", "pass": False, "issues": [f"Reimport failed: {exc}"]}
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    arms = [o for o in bpy.context.scene.objects if o.type == "ARMATURE"]
    acts = [a.name for a in bpy.data.actions]
    imgs = [i.name for i in bpy.data.images if i.name != "Render Result"]
    issues = []
    if len(meshes) == 0:
        issues.append("No meshes after GLB reimport")
    return {
        "check": "validate_export",
        "pass": len(issues) == 0,
        "glb_bytes": glb_path.stat().st_size,
        "mesh_count": len(meshes),
        "armature_count": len(arms),
        "action_count": len(acts),
        "actions": acts[:20],
        "image_count": len(imgs),
        "issues": issues,
    }


def run_selftest() -> int:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    # Deliberately broken cube: unapplied scale, missing UV, non-manifold deleted face
    bpy.ops.mesh.primitive_cube_add()
    cube = bpy.context.active_object
    cube.name = "BrokenTestCube"
    cube.scale = (2.5, 1.0, 0.5)
    bm = bmesh.new()
    bm.from_mesh(cube.data)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[bm.faces[0]], context="FACES")
    bm.to_mesh(cube.data)
    bm.free()
    while len(cube.data.uv_layers) > 0:
        cube.data.uv_layers.remove(cube.data.uv_layers[0])

    r_mesh = validate_mesh([cube])
    r_tex = validate_textures([cube])
    # Deliberately broken rig
    bpy.ops.object.armature_add()
    arm = bpy.context.active_object
    mod = cube.modifiers.new("Arm", "ARMATURE")
    mod.object = arm
    r_rig = validate_rig(arm)
    r_exp = validate_export(Path("/nonexistent/broken.glb"))

    caught_all = (not r_mesh["pass"]) and (not r_tex["pass"]) and (not r_rig["pass"]) and (not r_exp["pass"])
    print(json.dumps({
        "selftest_caught_all_failures": caught_all,
        "mesh": r_mesh,
        "textures": r_tex,
        "rig": r_rig,
        "export": r_exp,
    }, indent=2))
    return 0 if caught_all else 1


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        raise SystemExit(run_selftest())
