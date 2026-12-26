#!/usr/bin/env python3
"""Generate a deliberately broken .blend and .glb test file and verify all validators catch failures."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import bmesh
import bpy

REPO_ROOT = Path(__file__).resolve().parents[2]
TEST_DIR = REPO_ROOT / "blender" / "pipeline" / "_test_artifacts"
TEST_DIR.mkdir(parents=True, exist_ok=True)
BROKEN_BLEND = TEST_DIR / "broken_test.blend"
BROKEN_GLB = TEST_DIR / "broken_test.glb"
GOOD_CUBE_BLEND = TEST_DIR / "good_cube.blend"
GOOD_CUBE_GLB = TEST_DIR / "good_cube.glb"


def build_broken_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    # 1. Unapplied scale + no UVs + duplicate verts + non-manifold edge
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    # Duplicate a vertex
    bm.verts.new((0.5, 0.5, 0.5))
    # Create an interior face causing non-manifold edges
    bm.verts.ensure_lookup_table()
    bm.faces.new((bm.verts[0], bm.verts[2], bm.verts[4], bm.verts[6]))
    mesh = bpy.data.meshes.new("Cube_Broken")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("Cube_Broken", mesh)
    obj.scale = (2.5, 1.0, 0.5)
    bpy.context.scene.collection.objects.link(obj)

    # 2. Procedural-only material
    mat = bpy.data.materials.new("ProceduralOnlyMat")
    obj.data.materials.append(mat)

    bpy.ops.wm.save_as_mainfile(filepath=str(BROKEN_BLEND))
    bpy.ops.export_scene.gltf(filepath=str(BROKEN_GLB), export_format="GLB", export_yup=True)


def run_check(label: str, cmd: list[str], expect_fail: bool) -> bool:
    res = subprocess.run(cmd, capture_output=True, text=True)
    failed = res.returncode != 0
    ok = failed == expect_fail
    print(f"  [{'PASS' if ok else 'FAIL'}] {label} (rc={res.returncode}, expected_fail={expect_fail})")
    if not ok:
        print(res.stdout[-500:])
        print(res.stderr[-500:])
    return ok


def main() -> None:
    import shutil

    build_broken_scene()
    blender = shutil.which("blender") or "/home/antigravity/blender-studio/blender/blender"
    print("=== Running Validator Negative Tests (must FAIL on broken file) ===")
    checks = [
        run_check(
            "validate_mesh catches broken topology/scale",
            [blender, "-b", str(BROKEN_BLEND), "--python-exit-code", "1", "-P", "blender/pipeline/validate_mesh.py"],
            expect_fail=True,
        ),
        run_check(
            "validate_textures catches missing UV & procedural-only mat",
            [blender, "-b", str(BROKEN_BLEND), "--python-exit-code", "1", "-P", "blender/pipeline/validate_textures.py"],
            expect_fail=True,
        ),
        run_check(
            "validate_rig catches missing armature",
            [blender, "-b", str(BROKEN_BLEND), "--python-exit-code", "1", "-P", "blender/pipeline/validate_rig.py"],
            expect_fail=True,
        ),
        run_check(
            "validate_export catches 0 embedded images in GLB",
            [blender, "-b", "--factory-startup", "--python-exit-code", "1", "-P", "blender/pipeline/validate_export.py", "--", str(BROKEN_GLB)],
            expect_fail=True,
        ),
    ]
    if not all(checks):
        sys.exit(1)
    print("=== All validator negative tests PASSED ===")


if __name__ == "__main__":
    main()
