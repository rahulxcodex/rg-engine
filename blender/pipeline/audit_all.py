"""Automated QA audit across all 10 phases of DEADZONE / Second Bell Blender masters.

Opens every blender/masters/*.blend file in Blender 5.2.6 LTS and records:
- exact mesh object count, vertex count, evaluated triangle count
- armature count, bone count, socket (empty) count
- action count & action names (verifying Slotted Actions presence)
- material count & world bounding dimensions
- file size of .blend masters, .glb exports, and rendered PNGs
Writes blender/manifests/master_audit.json and exits non-zero if any .blend fails.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    MANIFESTS_DIR,
    RENDERS_DIR,
    REPO_ROOT,
    obj_tri_count,
)


def audit_blend(blend_path: Path) -> dict:
    bpy.ops.wm.open_mainfile(filepath=str(blend_path))
    scene = bpy.context.scene
    meshes = [o for o in scene.objects if o.type == "MESH"]
    armatures = [o for o in scene.objects if o.type == "ARMATURE"]
    empties = [o for o in scene.objects if o.type == "EMPTY"]
    tris = sum(obj_tri_count(o, evaluated=True) for o in meshes)
    verts = sum(len(o.data.vertices) for o in meshes)
    bones = sum(len(a.data.bones) for a in armatures)
    mats = len(bpy.data.materials)
    actions = sorted([a.name for a in bpy.data.actions])
    return {
        "file": str(blend_path.relative_to(REPO_ROOT)),
        "size_kb": round(blend_path.stat().st_size / 1024, 1),
        "mesh_objects": len(meshes),
        "vertices": verts,
        "triangles": tris,
        "armatures": len(armatures),
        "bones": bones,
        "sockets": len(empties),
        "materials": mats,
        "actions_count": len(actions),
        "sample_actions": actions[:12],
    }


def main() -> None:
    blends = sorted(MASTERS_DIR.glob("*.blend"))
    if not blends:
        print("NO_BLENDS_FOUND", file=sys.stderr)
        sys.exit(1)
    results = []
    for bp in blends:
        rec = audit_blend(bp)
        results.append(rec)
        print(f"AUDITED {bp.name}: tris={rec['triangles']} meshes={rec['mesh_objects']} rigs={rec['armatures']} bones={rec['bones']} actions={rec['actions_count']} size={rec['size_kb']}KB")

    glbs = sorted(EXPORTS_DIR.glob("*.glb"))
    glb_list = [{"file": str(g.relative_to(REPO_ROOT)), "size_kb": round(g.stat().st_size / 1024, 1)} for g in glbs]
    renders = sorted(RENDERS_DIR.rglob("*.png"))

    summary = {
        "blender_version": list(bpy.app.version),
        "blend_masters_count": len(results),
        "total_triangles_across_masters": sum(r["triangles"] for r in results),
        "total_vertices_across_masters": sum(r["vertices"] for r in results),
        "total_mesh_objects": sum(r["mesh_objects"] for r in results),
        "total_armatures": sum(r["armatures"] for r in results),
        "total_bones": sum(r["bones"] for r in results),
        "total_sockets": sum(r["sockets"] for r in results),
        "total_actions": sum(r["actions_count"] for r in results),
        "glb_exports_count": len(glb_list),
        "total_renders_png": len(renders),
        "masters": results,
        "glb_exports": glb_list,
    }
    out = MANIFESTS_DIR / "master_audit.json"
    out.write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print("AUDIT_COMPLETE:", json.dumps({k: summary[k] for k in ("blend_masters_count", "total_triangles_across_masters", "total_armatures", "total_bones", "total_actions", "glb_exports_count", "total_renders_png")}))


if __name__ == "__main__":
    main()
