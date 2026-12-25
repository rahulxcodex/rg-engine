"""Phase 1 (ART12) — Material Pairs (Wet/Dry) & 4-Look Lighting Studio.

Creates blender/masters/phase01_materials_studio.blend showcasing the 6 required
ART12 wet/dry material pairs (asphalt, plaster, rubber tread, cloth, glass,
sheltered concrete/metal transition) plus renders under all 4 Second Bell review
looks: overcast, cold_dawn, sodium_dusk, moonlit_rain.
"""

from __future__ import annotations

import sys
from pathlib import Path

import bmesh
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.materials_lib import get_material
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    clear_scene,
    collection_stats,
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def build_swatch(col: bpy.types.Collection, name: str, mat, x: float, y: float) -> None:
    bm = bmesh.new()
    # Sculpted shader-ball pedestal + chamfered base + torus lip + beveled cap
    bm_add_beveled_box(bm, (x, y, 0.04), (0.62, 0.62, 0.08), bevel=0.015, segments=3, mat_idx=0)
    bm_add_cylinder(bm, (x, y, 0.14), 0.24, 0.20, 0.14, segments=36, mat_idx=0, bevel_cap=0.012)
    bm_add_sphere(bm, (x, y, 0.36), (0.21, 0.21, 0.21), u_segments=48, v_segments=32, mat_idx=1)
    # Recessed detail belt
    bm_add_cylinder(bm, (x, y, 0.36), 0.222, 0.222, 0.032, segments=48, mat_idx=1, bevel_cap=0.008)
    base_mat = get_material("polymer_dark")
    finalize_bmesh(bm, name, col, materials=[base_mat, mat], smooth=True, auto_uv=True)


def main() -> None:
    scene = clear_scene()
    col = get_or_create_collection("ART12_Materials_Pairs")

    pairs = [
        ("asphalt", "Asphalt"),
        ("plaster", "Plaster"),
        ("tire_tread", "Tread"),
        ("canvas_olive", "Cloth"),
        ("glass_clear", "Glass"),
        ("concrete", "ShelterConcrete"),
    ]
    for i, (mkey, label) in enumerate(pairs):
        x = (i - 2.5) * 0.85
        build_swatch(col, f"ART12_{label}_Dry", get_material(mkey, wet=0.0), x, -0.45)
        build_swatch(col, f"ART12_{label}_Wet", get_material(mkey, wet=0.92), x, 0.45)

    # Sheltered concrete arch slab over right-side swatches to show rain/shelter break
    bm_arch = bmesh.new()
    bm_add_beveled_box(bm_arch, (0.0, 0.0, -0.025), (5.6, 2.2, 0.05), bevel=0.01, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_arch, (2.15, 0.0, 0.55), (1.3, 1.85, 0.08), bevel=0.012, segments=2, mat_idx=1)
    for sx in (1.58, 2.72):
        for sy in (-0.82, 0.82):
            bm_add_cylinder(bm_arch, (sx, sy, 0.275), 0.035, 0.035, 0.55, segments=16, mat_idx=2)
    finalize_bmesh(
        bm_arch,
        "ART12_Shelter_Test_Slab",
        col,
        materials=[get_material("asphalt", wet=0.65), get_material("concrete", wet=0.2), get_material("steel")],
        smooth=True,
        auto_uv=True,
    )

    stats = collection_stats(col)
    print("PHASE01_STATS:", stats)

    blend_path = MASTERS_DIR / "phase01_materials_studio.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art12_materials_pairs.glb", list(col.objects))

    out_dir = RENDERS_DIR / "phase01"
    for look in ("overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"):
        render_asset_view(
            scene,
            out_dir / f"art12_{look}.png",
            center=(0.0, 0.0, 0.30),
            size=(5.4, 2.0, 0.9),
            azimuth_deg=-24.0,
            elevation_deg=26.0,
            lens_mm=42.0,
            width=960,
            height=540,
            samples=16,
            look=look,
            distance_mult=1.28,
        )

    write_manifest(
        "phase01_materials_studio",
        {
            "phase": 1,
            "jobs": ["ART12"],
            "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)),
            "stats": stats,
            "looks_rendered": ["overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"],
        },
    )


if __name__ == "__main__":
    main()
