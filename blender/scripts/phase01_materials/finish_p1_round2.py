"""Render remaining Phase 1 Round 2 shots from saved P1_Materials_And_Lighting.blend and write manifest."""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))

from p12_core import setup_lookdev
from p12_render import render_under_looks, render_view
from p12_validators import validate_export, validate_mesh, validate_textures

BLEND_PATH = REPO_ROOT / "blender" / "masters" / "phase01_materials" / "P1_Materials_And_Lighting.blend"
GLB_PATH = REPO_ROOT / "blender" / "exports" / "phase01_materials" / "P1_Materials_Library.glb"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase01" / "P1_Materials_And_Lighting"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase01_materials.json"


def main() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(BLEND_PATH))
    scene = bpy.context.scene
    export_objs = [o for o in scene.objects if o.type == "MESH" and not o.name.startswith("STUDIO_")]
    r_mesh = validate_mesh(export_objs)
    r_tex = validate_textures(export_objs)

    # Render close-up hero pair 2: clear glass, rain glass, water, skin, leather, moss
    setup_lookdev(scene, "sodium_dusk")
    render_view(
        scene,
        RENDERS_DIR / "closeup_organic_glass_water.png",
        cam_loc=(1.95, 0.05, 1.05),
        target=(1.15, 2.15, 0.28),
        lens=38.0,
        width=1280,
        height=720,
        samples=36,
    )

    # Tiled seam check renders (pulled back so ALL 6 planes fit completely uncropped!)
    tiled_paths = render_under_looks(
        scene,
        RENDERS_DIR,
        "tiled_seams",
        cam_loc=(0.0, -5.85, 2.45),
        target=(0.0, -1.55, 0.02),
        looks=("overcast", "sodium_dusk"),
        lens=24.0,
        width=1280,
        height=720,
        samples=28,
    )

    mat_names = sorted({s.material.name for o in export_objs for s in o.material_slots if s.material and not s.material.name.startswith("M_Studio_")})

    # Validate GLB re-import into empty scene
    r_exp = validate_export(GLB_PATH, expected_actions=[], require_embedded_images=True)

    # Re-bind scene after validate_export called read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    setup_lookdev(scene, "overcast")
    render_view(
        scene,
        RENDERS_DIR / "glb_reimport_verify.png",
        cam_loc=(0.0, -3.55, 2.75),
        target=(0.0, 2.78, 0.28),
        lens=34.0,
        width=960,
        height=540,
        samples=22,
    )

    manifest = {
        "phase": "Phase 1 — Materials and Lighting",
        "blend": str(BLEND_PATH.relative_to(REPO_ROOT)),
        "glb": str(GLB_PATH.relative_to(REPO_ROOT)),
        "material_count": len(mat_names),
        "materials": mat_names,
        "looks": ["overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"],
        "validation": {
            "mesh": r_mesh,
            "textures": r_tex,
            "export": r_exp,
            "all_pass": bool(r_mesh["pass"] and r_tex["pass"] and r_exp["pass"]),
        },
        "renders": sorted(str(p.relative_to(REPO_ROOT)) for p in RENDERS_DIR.glob("*.png")),
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"PHASE 1 R2 FINISHED: {len(mat_names)} materials, all_pass={manifest['validation']['all_pass']}")
    if not manifest["validation"]["all_pass"]:
        print("MESH:", r_mesh["issues"])
        print("TEX :", r_tex["issues"])
        print("EXP :", r_exp["issues"])
        raise RuntimeError("Phase 1 validation failed!")


if __name__ == "__main__":
    main()
