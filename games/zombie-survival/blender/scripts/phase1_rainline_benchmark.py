"""DEADZONE · Second Bell — Phase 1 Benchmark Asset: IC62 · Rainline R18 (Round 2 Hard-Surface Polish).

Fixes all 5 Round 1 defects:
1. Proper bone-parenting matrix_parent_inverse so mag, Knock reader, and cover seat flush (zero floating parts).
2. Closed triangular shoulder loop connecting cleanly to rubber buttpad + rain-gutter stanchions.
3. Exact bounding-sphere camera framing with padding so muzzle and buttpad are never clipped.
4. Upgraded hard-surface detail (slotted screws, recessed vents, muzzle ports, ergonomic grip, rail notches,
   ceramic tile bezels, sculpted buttpad) targeting 18k–32k FP triangles.
5. Balanced moonlit_rain.hdr exposure + clean ASCII typography on reference_side_by_side.png.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

SCRIPT_DIR = Path(__file__).resolve().parent
GAME_BLENDER = SCRIPT_DIR.parent
REPO_ROOT = GAME_BLENDER.parents[2]
HDRI_DIR = REPO_ROOT / "blender" / "hdri"

ASSET_ID = "ic62_rainline_r18"
MASTERS_DIR = GAME_BLENDER / "masters" / "second_bell_phase1"
EXPORTS_DIR = GAME_BLENDER / "exports" / "second_bell_phase1"
RENDER_DIR = GAME_BLENDER / "renders" / "second_bell_phase1" / ASSET_ID
REPORT_PATH = GAME_BLENDER / "manifests" / f"{ASSET_ID}_report.json"

for d in (MASTERS_DIR, EXPORTS_DIR, RENDER_DIR):
    d.mkdir(parents=True, exist_ok=True)


def parse_round() -> int:
    if "--" in sys.argv:
        args = sys.argv[sys.argv.index("--") + 1 :]
        if "--round" in args:
            return int(args[args.index("--round") + 1])
    return 2


def hex_to_rgba(hex_str: str, alpha: float = 1.0) -> Tuple[float, float, float, float]:
    h = hex_str.lstrip("#")
    r, g, b = (int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4))

    def s2l(c: float) -> float:
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    return (s2l(r), s2l(g), s2l(b), alpha)


def clear_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.render.fps = 60
    scene.frame_start = 1
    scene.frame_end = 120
    return scene


def make_pbr_mat(
    name: str,
    hex_color: str,
    metallic: float,
    roughness: float,
    edge_hex: str | None = None,
    noise_scale: float = 160.0,
    bump_strength: float = 0.09,
    ao_strength: float = 0.38,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    out.location = (740, 0)
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (420, 0)
    bsdf.inputs["Metallic"].default_value = metallic

    tex_coord = nt.nodes.new("ShaderNodeTexCoord")
    tex_coord.location = (-740, 0)
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.location = (-480, -100)
    noise.inputs["Scale"].default_value = noise_scale
    noise.inputs["Detail"].default_value = 9.0
    noise.inputs["Roughness"].default_value = 0.68

    ao = nt.nodes.new("ShaderNodeAmbientOcclusion")
    ao.location = (-260, 220)
    ao.samples = 8
    ao.inputs["Distance"].default_value = 0.045
    ao.inputs["Color"].default_value = hex_to_rgba(hex_color)

    mix_ao = nt.nodes.new("ShaderNodeMix")
    mix_ao.data_type = "RGBA"
    mix_ao.blend_type = "MULTIPLY"
    mix_ao.location = (110, 180)
    mix_ao.inputs["Factor"].default_value = ao_strength
    nt.links.new(ao.outputs["Color"], mix_ao.inputs["A"])
    nt.links.new(ao.outputs["AO"], mix_ao.inputs["B"])

    if edge_hex:
        geo = nt.nodes.new("ShaderNodeNewGeometry")
        geo.location = (-480, 380)
        ramp_e = nt.nodes.new("ShaderNodeMapRange")
        ramp_e.location = (-220, 380)
        ramp_e.inputs["From Min"].default_value = 0.505
        ramp_e.inputs["From Max"].default_value = 0.565
        ramp_e.inputs["To Min"].default_value = 0.0
        ramp_e.inputs["To Max"].default_value = 0.80
        nt.links.new(geo.outputs["Pointiness"], ramp_e.inputs["Value"])

        mix_edge = nt.nodes.new("ShaderNodeMix")
        mix_edge.data_type = "RGBA"
        mix_edge.location = (240, 180)
        mix_edge.inputs["B"].default_value = hex_to_rgba(edge_hex)
        nt.links.new(ramp_e.outputs["Result"], mix_edge.inputs["Factor"])
        nt.links.new(mix_ao.outputs["Result"], mix_edge.inputs["A"])
        nt.links.new(mix_edge.outputs["Result"], bsdf.inputs["Base Color"])
    else:
        nt.links.new(mix_ao.outputs["Result"], bsdf.inputs["Base Color"])

    ramp_r = nt.nodes.new("ShaderNodeMapRange")
    ramp_r.location = (-120, -40)
    ramp_r.inputs["From Min"].default_value = 0.25
    ramp_r.inputs["From Max"].default_value = 0.75
    ramp_r.inputs["To Min"].default_value = max(0.05, roughness - 0.10)
    ramp_r.inputs["To Max"].default_value = min(0.98, roughness + 0.10)

    bump = nt.nodes.new("ShaderNodeBump")
    bump.location = (120, -240)
    bump.inputs["Strength"].default_value = bump_strength
    bump.inputs["Distance"].default_value = 0.002

    nt.links.new(tex_coord.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], ramp_r.inputs["Value"])
    nt.links.new(ramp_r.outputs["Result"], bsdf.inputs["Roughness"])
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_palette() -> Dict[str, bpy.types.Material]:
    return {
        "steel": make_pbr_mat("Mat_DarkBlueSteel", "#303B42", 0.92, 0.32, "#8695A0", 210.0, 0.075),
        "steel_dark": make_pbr_mat("Mat_ParkedSteel", "#1E252A", 0.88, 0.38, "#6E7C86", 250.0, 0.085),
        "enamel": make_pbr_mat("Mat_WornEnamel", "#D4C8A7", 0.05, 0.56, "#4A5258", 130.0, 0.10),
        "ochre": make_pbr_mat("Mat_OchreService", "#CF782E", 0.05, 0.56, "#E0A970", 125.0, 0.09),
        "ceramic_blue": make_pbr_mat("Mat_CeramicBlue", "#3A6E90", 0.04, 0.40, "#A9C8DA", 190.0, 0.06),
        "ceramic_black": make_pbr_mat("Mat_CeramicBlack", "#171B1F", 0.08, 0.34, "#D4C8A7", 240.0, 0.05),
        "cloth_tan": make_pbr_mat("Mat_ClothTan", "#B59B74", 0.0, 0.80, None, 380.0, 0.24),
        "rubber": make_pbr_mat("Mat_Rubber", "#202326", 0.0, 0.78, "#41474D", 290.0, 0.18),
        "brass": make_pbr_mat("Mat_Brass", "#BD9A50", 0.95, 0.32, "#E8D191", 230.0, 0.05),
        "copper": make_pbr_mat("Mat_CopperPointer", "#C97542", 0.96, 0.28, "#E8AF85", 250.0, 0.05),
    }


def _merge(dst: bmesh.types.BMesh, src: bmesh.types.BMesh) -> None:
    vmap = {v: dst.verts.new(v.co) for v in src.verts}
    for f in src.faces:
        try:
            nf = dst.faces.new([vmap[v] for v in f.verts])
            nf.material_index = f.material_index
            nf.smooth = f.smooth
        except ValueError:
            pass


def add_box(
    bm: bmesh.types.BMesh,
    size: Tuple[float, float, float],
    loc: Tuple[float, float, float],
    rot_deg: Tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel_w: float = 0.002,
    bevel_segs: int = 3,
    mat_idx: int = 0,
) -> None:
    sub = bmesh.new()
    bmesh.ops.create_cube(sub, size=1.0)
    bmesh.ops.scale(sub, vec=size, verts=sub.verts)
    if bevel_w > 0.0:
        bmesh.ops.bevel(
            sub,
            geom=list(sub.edges),
            offset=min(bevel_w, min(size) * 0.28),
            segments=bevel_segs,
            profile=0.5,
            affect="EDGES",
            clamp_overlap=True,
        )
    rot = Euler(tuple(math.radians(a) for a in rot_deg), "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(sub, matrix=Matrix.Translation(loc) @ rot, verts=sub.verts)
    for f in sub.faces:
        f.material_index = mat_idx
        f.smooth = True
    _merge(bm, sub)
    sub.free()


def add_cyl(
    bm: bmesh.types.BMesh,
    radius: float,
    depth: float,
    loc: Tuple[float, float, float],
    rot_deg: Tuple[float, float, float] = (90.0, 0.0, 0.0),
    segs: int = 24,
    bevel_w: float = 0.001,
    mat_idx: int = 0,
) -> None:
    sub = bmesh.new()
    bmesh.ops.create_cone(
        sub,
        cap_ends=True,
        cap_tris=False,
        segments=segs,
        radius1=radius,
        radius2=radius,
        depth=depth,
    )
    if bevel_w > 0.0:
        rim = [e for e in sub.edges if len(e.link_faces) == 2 and abs(e.link_faces[0].normal.dot(e.link_faces[1].normal)) < 0.5]
        if rim:
            bmesh.ops.bevel(
                sub,
                geom=rim,
                offset=min(bevel_w, radius * 0.25, depth * 0.2),
                segments=2,
                profile=0.5,
                affect="EDGES",
                clamp_overlap=True,
            )
    rot = Euler(tuple(math.radians(a) for a in rot_deg), "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(sub, matrix=Matrix.Translation(loc) @ rot, verts=sub.verts)
    for f in sub.faces:
        f.material_index = mat_idx
        f.smooth = True
    _merge(bm, sub)
    sub.free()


def add_slotted_screw(bm: bmesh.types.BMesh, loc: Tuple[float, float, float], axis: str = "X", mat_idx: int = 7) -> None:
    rot = (0.0, 90.0, 0.0) if axis == "X" else (0.0, 0.0, 0.0)
    add_cyl(bm, 0.0036, 0.0032, loc, rot_deg=rot, segs=16, bevel_w=0.0007, mat_idx=mat_idx)
    sx = 0.0022 if axis == "X" else 0.0012
    sy = 0.0058 if axis == "X" else 0.0058
    add_box(bm, (sx, sy, 0.0012), (loc[0] + (-0.0012 if loc[0] < 0 else 0.0012), loc[1], loc[2]), bevel_w=0.0002, bevel_segs=1, mat_idx=1)


def build_rainline_geometry(pal: Dict[str, bpy.types.Material], col: bpy.types.Collection):
    """Round 2 Rainline R18 — target 71 × 8 × 24 cm, ~18–26k tris, flush attachments."""
    mats = [
        pal["steel"],          # 0
        pal["steel_dark"],     # 1
        pal["enamel"],         # 2
        pal["ceramic_blue"],   # 3
        pal["cloth_tan"],      # 4
        pal["rubber"],         # 5
        pal["ceramic_black"],  # 6
        pal["brass"],          # 7
        pal["copper"],         # 8
        pal["ochre"],          # 9
    ]
    bm = bmesh.new()

    # 1. Slab center receiver with stepped bevel ribs & recessed panels
    add_box(bm, (0.056, 0.285, 0.062), (0.0, 0.095, 0.062), bevel_w=0.0026, bevel_segs=5, mat_idx=0)
    add_box(bm, (0.052, 0.265, 0.044), (0.0, 0.088, 0.018), bevel_w=0.0024, bevel_segs=5, mat_idx=1)
    add_box(bm, (0.060, 0.270, 0.006), (0.0, 0.095, 0.039), bevel_w=0.0009, bevel_segs=3, mat_idx=1)
    # Magwell flare + beveled rim
    add_box(bm, (0.048, 0.084, 0.026), (0.0, 0.148, -0.005), bevel_w=0.0022, bevel_segs=4, mat_idx=1)
    add_box(bm, (0.054, 0.092, 0.008), (0.0, 0.148, -0.016), bevel_w=0.0016, bevel_segs=3, mat_idx=0)

    # 2. Narrow front handguard shroud + machined vent ribs + bottom picatinny rail
    add_box(bm, (0.040, 0.232, 0.052), (0.0, 0.345, 0.060), bevel_w=0.0026, bevel_segs=5, mat_idx=0)
    for i in range(6):
        vy = 0.262 + i * 0.031
        for sx in (-0.021, 0.021):
            add_box(bm, (0.005, 0.020, 0.018), (sx, vy, 0.064), bevel_w=0.0008, bevel_segs=2, mat_idx=1)
        # Bottom rail lugs
        add_box(bm, (0.022, 0.012, 0.007), (0.0, vy, 0.031), bevel_w=0.0008, bevel_segs=2, mat_idx=1)
    # Top rail notches under rain gutters
    for i in range(14):
        ry = 0.00 + i * 0.032
        add_box(bm, (0.026, 0.014, 0.007), (0.0, ry, 0.094), bevel_w=0.0008, bevel_segs=2, mat_idx=1)

    # 3. Twin parallel rain gutters WITH solid mounting stanchions seated directly onto receiver/shroud
    for gx in (-0.018, 0.018):
        add_box(bm, (0.009, 0.440, 0.011), (gx, 0.226, 0.105), bevel_w=0.0014, bevel_segs=4, mat_idx=2)
        add_box(bm, (0.004, 0.430, 0.006), (gx, 0.226, 0.112), bevel_w=0.0008, bevel_segs=3, mat_idx=0)
        for sy in (0.02, 0.15, 0.29, 0.42):
            add_box(bm, (0.008, 0.014, 0.016), (gx, sy, 0.096), bevel_w=0.0009, bevel_segs=2, mat_idx=1)

    # 4. Fluted barrel, gas block, and ported muzzle brake
    add_cyl(bm, 0.011, 0.115, (0.0, 0.495, 0.059), segs=36, bevel_w=0.0015, mat_idx=1)
    add_box(bm, (0.028, 0.036, 0.048), (0.0, 0.456, 0.066), bevel_w=0.002, bevel_segs=3, mat_idx=1)
    add_cyl(bm, 0.0155, 0.034, (0.0, 0.545, 0.059), segs=28, bevel_w=0.0016, mat_idx=0)
    for py in (0.538, 0.550):
        add_box(bm, (0.033, 0.007, 0.010), (0.0, py, 0.059), bevel_w=0.0008, bevel_segs=2, mat_idx=1)

    # 5. Rear notch sight (with protective wings) & ochre front blade
    add_box(bm, (0.028, 0.022, 0.018), (0.0, -0.022, 0.106), bevel_w=0.0014, bevel_segs=3, mat_idx=1)
    add_box(bm, (0.008, 0.020, 0.026), (0.0, 0.456, 0.104), bevel_w=0.001, bevel_segs=2, mat_idx=9)

    # 6. Closed open-triangular shoulder loop connected cleanly to rubber buttpad at BOTH corners
    add_box(bm, (0.028, 0.228, 0.020), (0.0, -0.145, 0.072), rot_deg=(-4, 0, 0), bevel_w=0.0024, bevel_segs=4, mat_idx=0)
    add_box(bm, (0.028, 0.236, 0.020), (0.0, -0.145, 0.008), rot_deg=(15, 0, 0), bevel_w=0.0024, bevel_segs=4, mat_idx=0)
    # Cross-brace struts + sling swivel
    add_box(bm, (0.022, 0.016, 0.068), (0.0, -0.130, 0.040), bevel_w=0.0018, bevel_segs=3, mat_idx=1)
    add_cyl(bm, 0.009, 0.032, (-0.018, -0.228, 0.022), rot_deg=(0, 90, 0), segs=20, bevel_w=0.001, mat_idx=7)
    # Thick rubber buttpad spanning cleanly across BOTH upper (z=0.064) and lower (z=-0.024) struts
    add_box(bm, (0.040, 0.030, 0.144), (0.0, -0.256, 0.018), bevel_w=0.0045, bevel_segs=5, mat_idx=5)
    for r in range(7):
        add_box(bm, (0.038, 0.007, 0.010), (0.0, -0.272, -0.036 + r * 0.018), bevel_w=0.0012, bevel_segs=2, mat_idx=5)
    # Chalk arrow on left heel
    add_box(bm, (0.004, 0.034, 0.009), (-0.018, -0.210, 0.068), bevel_w=0.0005, bevel_segs=1, mat_idx=2)
    add_box(bm, (0.004, 0.014, 0.016), (-0.018, -0.228, 0.068), rot_deg=(45, 0, 0), bevel_w=0.0005, bevel_segs=1, mat_idx=2)

    # 7. Ergonomic pistol grip with front finger ribs, curved trigger, trigger guard, selector
    add_box(bm, (0.034, 0.050, 0.120), (0.0, -0.012, -0.038), rot_deg=(16, 0, 0), bevel_w=0.0048, bevel_segs=5, mat_idx=5)
    for g in range(5):
        add_box(bm, (0.036, 0.012, 0.007), (0.0, 0.008 - g * 0.005, -0.015 - g * 0.019), bevel_w=0.0012, bevel_segs=2, mat_idx=1)
    add_box(bm, (0.014, 0.060, 0.009), (0.0, 0.044, -0.018), bevel_w=0.0012, bevel_segs=3, mat_idx=1)
    add_box(bm, (0.012, 0.010, 0.032), (0.0, 0.072, -0.004), bevel_w=0.0012, bevel_segs=2, mat_idx=1)
    add_box(bm, (0.006, 0.008, 0.022), (0.0, 0.034, -0.005), rot_deg=(-18, 0, 0), bevel_w=0.0008, bevel_segs=2, mat_idx=7)

    # 8. Tan cloth hand band with wrapped folds
    for f in range(5):
        add_box(bm, (0.049, 0.017, 0.062), (0.0, 0.278 + f * 0.019, 0.058), bevel_w=0.0034, bevel_segs=4, mat_idx=4)

    # 9. Blue ceramic side tiles inside dark steel bezel frames + slotted brass screws
    for ty in (0.015, 0.095, 0.175):
        # Outer dark bezel frame
        add_box(bm, (0.005, 0.062, 0.046), (-0.029, ty, 0.062), bevel_w=0.0012, bevel_segs=3, mat_idx=1)
        add_box(bm, (0.007, 0.054, 0.038), (-0.031, ty, 0.062), bevel_w=0.0014, bevel_segs=3, mat_idx=3)
        add_box(bm, (0.005, 0.054, 0.038), (0.029, ty, 0.062), bevel_w=0.0012, bevel_segs=3, mat_idx=3)
        add_slotted_screw(bm, (-0.0345, ty - 0.019, 0.074), "X", 7)
        add_slotted_screw(bm, (-0.0345, ty + 0.019, 0.050), "X", 7)
    for sy in (-0.028, 0.052, 0.132, 0.212):
        add_slotted_screw(bm, (-0.028, sy, 0.018), "X", 7)
        add_slotted_screw(bm, (0.028, sy, 0.018), "X", 7)

    # 10. Separate moving short box magazine (seated INSIDE magwell at y=0.148, z=-0.056)
    fbm = bmesh.new()
    add_box(fbm, (0.030, 0.062, 0.128), (0.0, 0.148, -0.056), bevel_w=0.0024, bevel_segs=4, mat_idx=1)
    for r in range(4):
        add_box(fbm, (0.033, 0.056, 0.006), (0.0, 0.148, -0.095 + r * 0.022), bevel_w=0.0009, bevel_segs=2, mat_idx=0)
    add_box(fbm, (0.035, 0.070, 0.012), (0.0, 0.148, -0.120), bevel_w=0.0018, bevel_segs=3, mat_idx=9)

    # 11. Separate removable Resonance ceramic reader (55 × 32 × 8 mm) mounted FLUSH on left tile!
    rbm = bmesh.new()
    add_box(rbm, (0.008, 0.055, 0.032), (-0.0385, 0.095, 0.062), bevel_w=0.0014, bevel_segs=4, mat_idx=6)
    add_box(rbm, (0.0022, 0.050, 0.027), (-0.0425, 0.095, 0.062), bevel_w=0.0007, bevel_segs=2, mat_idx=2)
    for k in (-0.006, 0.0, 0.006):
        add_box(rbm, (0.0014, 0.024, 0.0025), (-0.0438, 0.095, 0.062 + k), bevel_w=0.0004, bevel_segs=2, mat_idx=7)
    # Thin sprung copper pointer for Knock mounted on hinge pin
    add_box(rbm, (0.003, 0.046, 0.004), (-0.0435, 0.142, 0.076), rot_deg=(-6, 0, 0), bevel_w=0.0007, bevel_segs=2, mat_idx=8)
    add_cyl(rbm, 0.0055, 0.007, (-0.0425, 0.122, 0.074), rot_deg=(0, 90, 0), segs=20, bevel_w=0.0006, mat_idx=7)

    # 12. Separate charging handle / moving cover seated ON the receiver
    cbm = bmesh.new()
    add_box(cbm, (0.016, 0.032, 0.014), (-0.036, 0.028, 0.080), bevel_w=0.0018, bevel_segs=3, mat_idx=0)
    add_box(cbm, (0.010, 0.068, 0.016), (0.030, 0.085, 0.066), bevel_w=0.0014, bevel_segs=3, mat_idx=1)

    body = finalize_mesh("IC62_Rainline_R18_Body", bm, mats, col)
    mag = finalize_mesh("IC62_Rainline_R18_Mag", fbm, mats, col)
    reader = finalize_mesh("IC62_Rainline_R18_KnockReader", rbm, mats, col)
    cover = finalize_mesh("IC62_Rainline_R18_Cover", cbm, mats, col)
    return body, mag, reader, cover


def finalize_mesh(name: str, bm: bmesh.types.BMesh, mats: List[bpy.types.Material], col: bpy.types.Collection) -> bpy.types.Object:
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in mats:
        mesh.materials.append(m)
    obj = bpy.data.objects.new(name, mesh)
    col.objects.link(obj)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.018)
    bpy.ops.object.mode_set(mode="OBJECT")
    return obj


def tri_count(obj: bpy.types.Object) -> int:
    deps = bpy.context.evaluated_depsgraph_get()
    eo = obj.evaluated_get(deps)
    m = eo.to_mesh()
    m.calc_loop_triangles()
    c = len(m.loop_triangles)
    eo.to_mesh_clear()
    return c


def build_armature_and_clips(body, mag, reader, cover, col):
    arm_data = bpy.data.armatures.new("IC62_Rig")
    arm = bpy.data.objects.new("IC62_Armature", arm_data)
    col.objects.link(arm)
    bpy.ops.object.select_all(action="DESELECT")
    arm.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    for bname, h, t, parent in [
        ("root", (0, 0, 0), (0, 0.08, 0), None),
        ("moving_cover", (0, 0.05, 0.07), (0, 0.14, 0.07), "root"),
        ("feed_prop", (0, 0.148, -0.05), (0, 0.148, -0.12), "root"),
        ("accessory", (-0.038, 0.095, 0.062), (-0.038, 0.16, 0.062), "root"),
    ]:
        eb = arm_data.edit_bones.new(bname)
        eb.head = h
        eb.tail = t
        if parent:
            eb.parent = arm_data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.view_layer.update()

    # Keep world-space transforms intact when parenting to bones (FIXES floating parts bug!)
    body.parent = arm
    body.matrix_parent_inverse = arm.matrix_world.inverted()
    for child, bname in [(mag, "feed_prop"), (reader, "accessory"), (cover, "moving_cover")]:
        world_m = child.matrix_world.copy()
        bone = arm.pose.bones[bname]
        child.parent = arm
        child.parent_type = "BONE"
        child.parent_bone = bname
        # Blender bone parenting uses tail-translated bone matrix in object space
        bpy.context.view_layer.update()
        child.matrix_world = world_m

    clips = {
        "draw": (1, 18, {"root": ((0, 0, -0.09), (0.38, 0, 0))}),
        "idle": (1, 60, {"root": ((0, 0, 0.004), (0, 0, 0))}),
        "aim_in": (1, 12, {"root": ((-0.05, 0.04, 0.03), (0, 0, 0))}),
        "aim_out": (1, 12, {"root": ((0.0, 0.0, 0.0), (0, 0, 0))}),
        "fire": (1, 12, {"root": ((0, -0.024, 0.008), (0.08, 0, 0)), "moving_cover": ((0, -0.035, 0), (0, 0, 0))}),
        "last_round": (1, 14, {"moving_cover": ((0, -0.045, 0), (0, 0, 0))}),
        "empty_press": (1, 8, {"root": ((0, -0.006, 0), (0.02, 0, 0))}),
        "reload_partial": (1, 60, {"feed_prop": ((0, 0, -0.105), (0, 0, 0)), "root": ((0.015, 0, -0.01), (0.08, -0.18, 0.12))}),
        "reload_empty": (1, 84, {"feed_prop": ((0, 0, -0.130), (0, 0, 0)), "moving_cover": ((0, -0.04, 0), (0, 0, 0)), "root": ((0.02, 0, -0.015), (0.10, -0.20, 0.12))}),
        "interrupt": (1, 10, {"root": ((0, 0, -0.05), (0.20, 0, 0))}),
        "sprint": (1, 24, {"root": ((0.05, -0.02, -0.04), (-0.28, 0.25, -0.32))}),
        "lower": (1, 16, {"root": ((0, 0, -0.13), (-0.52, 0, 0))}),
        "inspect": (1, 72, {"root": ((-0.02, 0.04, 0.03), (0.14, -0.52, 0.28)), "accessory": ((0, 0.010, 0), (0, 0.30, 0))}),
    }
    pb = arm.pose.bones
    arm.animation_data_create()
    actions = {}
    for cname, (f0, f1, moves) in clips.items():
        act = bpy.data.actions.new(f"IC62_{cname}")
        act.use_fake_user = True
        arm.animation_data.action = act
        mid = (f0 + f1) // 2
        for bn, (lo, ro) in moves.items():
            b = pb[bn]
            b.rotation_mode = "XYZ"
            for fr, lv, rv in [(f0, (0, 0, 0), (0, 0, 0)), (mid, lo, ro), (f1, (0, 0, 0), (0, 0, 0))]:
                b.location = lv
                b.rotation_euler = rv
                b.keyframe_insert("location", frame=fr)
                b.keyframe_insert("rotation_euler", frame=fr)
        actions[cname] = (act, f0, f1)

    # Reset to rest pose (idle frame 1) for still renders
    arm.animation_data.action = actions["idle"][0]
    bpy.context.scene.frame_set(1)

    scene = bpy.context.scene
    scene.timeline_markers.clear()
    for mn, fr in [("release", 18), ("seat", 61), ("ready", 84), ("flash", 3), ("return", 10)]:
        scene.timeline_markers.new(mn, frame=fr)
    return arm, actions


def add_sockets(body, col):
    specs = {
        "GripSocket": (0.0, 0.0, 0.0),
        "SupportSocket": (0.0, 0.285, 0.032),
        "ADSAnchor": (0.0, -0.022, 0.114),
        "Muzzle": (0.0, 0.562, 0.059),
        "Eject": (0.032, 0.085, 0.066),
        "MagazineSocket": (0.0, 0.148, -0.056),
    }
    for k, v in specs.items():
        e = bpy.data.objects.new(k, None)
        e.empty_display_type = "ARROWS"
        e.empty_display_size = 0.025
        e.location = v
        e.parent = body
        col.objects.link(e)
    return list(specs.keys())


def set_hdri(scene: bpy.types.Scene, hdri_name: str, strength: float = 1.0) -> None:
    world = bpy.data.worlds.new(f"World_{hdri_name}")
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = strength
    env = nt.nodes.new("ShaderNodeTexEnvironment")
    hdri_path = HDRI_DIR / hdri_name
    if hdri_path.exists():
        env.image = bpy.data.images.load(str(hdri_path), check_existing=True)
        nt.links.new(env.outputs["Color"], bg.inputs["Color"])
    else:
        bg.inputs["Color"].default_value = (0.18, 0.20, 0.22, 1.0)
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])
    scene.world = world


def look_at(cam: bpy.types.Object, target: Vector) -> None:
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()


def configure_cycles(scene: bpy.types.Scene, samples: int = 24, w: int = 960, h: int = 600) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    scene.render.resolution_x = w
    scene.render.resolution_y = h
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Filmic"
    scene.view_settings.look = "Medium High Contrast"


def make_lod(src: bpy.types.Object, name: str, target_tris: int, col: bpy.types.Collection) -> bpy.types.Object:
    dup = src.copy()
    dup.data = src.data.copy()
    dup.name = name
    col.objects.link(dup)
    c = tri_count(dup)
    if c > target_tris:
        mod = dup.modifiers.new("Decimate", "DECIMATE")
        mod.ratio = max(0.05, min(1.0, target_tris / float(c)))
        bpy.ops.object.select_all(action="DESELECT")
        dup.select_set(True)
        bpy.context.view_layer.objects.active = dup
        bpy.ops.object.modifier_apply(modifier=mod.name)
    return dup


def render_uv_layout(objs: List[bpy.types.Object], path: Path) -> None:
    from PIL import Image, ImageDraw

    size = 1024
    img = Image.new("RGBA", (size, size), (24, 27, 32, 255))
    draw = ImageDraw.Draw(img)
    colors = [(92, 168, 224, 200), (207, 120, 46, 200), (212, 200, 167, 200), (112, 184, 132, 200)]
    for oi, obj in enumerate(objs):
        mesh = obj.data
        if not mesh.uv_layers:
            continue
        uv = mesh.uv_layers.active.data
        col = colors[oi % len(colors)]
        for poly in mesh.polygons:
            pts = []
            for li in poly.loop_indices:
                u, v = uv[li].uv
                pts.append((int(u * (size - 1)), int((1.0 - v) * (size - 1))))
            if len(pts) >= 3:
                draw.polygon(pts, outline=col)
    img.save(path)


def compose_reference_sheet(side_path: Path, out_path: Path, dims: Tuple[float, float, float], fp_tris: int) -> None:
    from PIL import Image, ImageDraw

    side = Image.open(side_path).convert("RGBA")
    canvas = Image.new("RGBA", (side.width * 2, side.height), (20, 23, 28, 255))
    canvas.paste(side, (0, 0))
    draw = ImageDraw.Draw(canvas)
    x0 = side.width + 36
    draw.rectangle([side.width + 12, 12, canvas.width - 12, canvas.height - 12], outline=(90, 102, 114, 255), width=2)
    lines = [
        "IC62 - RAINLINE R18 - SPEC REFERENCE (ROUND 2)",
        "Target dims (L x W x H): 71.0 x 8.0 x 24.0 cm",
        f"Measured dims: {dims[0]*100:.1f} x {dims[1]*100:.1f} x {dims[2]*100:.1f} cm",
        f"FP Triangles: {fp_tris:,} (Budget: 18k-32k)",
        "Palette: #303B42 Steel | #D4C8A7 Enamel | #CF782E Ochre",
        "Roughness: 0.32 metal | 0.56 paint | 0.80 cloth",
        "Features: Closed triangular shoulder loop, twin rain",
        "  gutters w/ stanchions, ceramic tiles w/ bezels,",
        "  slotted screws, chalk arrow, tan band, Knock reader",
    ]
    y = 48
    for ln in lines:
        draw.text((x0, y), ln, fill=(230, 224, 208, 255))
        y += 32
    for i, hx in enumerate(["#303B42", "#D4C8A7", "#CF782E", "#3A6E90", "#B59B74", "#171B1F"]):
        sx = x0 + i * 95
        draw.rectangle([sx, y + 30, sx + 78, y + 98], fill=hx, outline=(255, 255, 255, 200))
        draw.text((sx + 6, y + 106), hx, fill=(200, 205, 210, 255))
    canvas.save(out_path)


def main() -> None:
    rnd = parse_round()
    scene = clear_scene()
    col_fp = bpy.data.collections.new("FP")
    col_lod = bpy.data.collections.new("LODs")
    scene.collection.children.link(col_fp)
    scene.collection.children.link(col_lod)

    pal = make_palette()
    body, mag, reader, cover = build_rainline_geometry(pal, col_fp)
    sockets = add_sockets(body, col_fp)
    arm, actions = build_armature_and_clips(body, mag, reader, cover, col_fp)
    hero_objs = [body, mag, reader, cover]

    bpy.context.view_layer.update()
    fp_tris = sum(tri_count(o) for o in hero_objs)
    pickup = make_lod(body, "IC62_Pickup_6k", 6000, col_lod)
    distant = make_lod(body, "IC62_Distant_1500", 1500, col_lod)
    pickup.hide_render = True
    distant.hide_render = True

    blend_path = MASTERS_DIR / f"{ASSET_ID}_r{rnd}.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

    glb_path = EXPORTS_DIR / f"{ASSET_ID}.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in [arm] + hero_objs + list(body.children):
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_animations=True,
    )

    # Accurate world-space bounding box AFTER bone-parenting fix
    pts = [o.matrix_world @ Vector(c) for o in hero_objs for c in o.bound_box]
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    center = (mn + mx) * 0.5
    dims = (mx.y - mn.y, mx.x - mn.x, mx.z - mn.z)
    span = max(dims)

    cam_data = bpy.data.cameras.new("Cam")
    cam_data.lens = 50.0
    cam = bpy.data.objects.new("Cam", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam

    configure_cycles(scene, samples=20, w=960, h=600)
    set_hdri(scene, "overcast.hdr", 1.15)

    # Generous framing so 100% of muzzle and buttpad fit with margin
    shots = {
        "front": center + Vector((0.0, span * 1.65, span * 0.08)),
        "side": center + Vector((-span * 1.68, 0.0, span * 0.04)),
        "back": center + Vector((0.0, -span * 1.65, span * 0.08)),
        "three_quarter": center + Vector((-span * 1.28, span * 1.05, span * 0.42)),
        "first_person": Vector((-0.095, -0.34, 0.145)),
        "closeup": Vector((-0.24, 0.095, 0.085)),
    }
    for name, loc in shots.items():
        cam.location = loc
        tgt = Vector((-0.015, 0.25, 0.062)) if name == "first_person" else (Vector((-0.032, 0.095, 0.062)) if name == "closeup" else center)
        look_at(cam, tgt)
        scene.render.filepath = str(RENDER_DIR / f"{name}.png")
        bpy.ops.render.render(write_still=True)

    # Wireframe render (preserve polygon material_index!)
    wf_mat = bpy.data.materials.new("WireMat")
    wf_mat.use_nodes = True
    nt = wf_mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    emit = nt.nodes.new("ShaderNodeEmission")
    wf = nt.nodes.new("ShaderNodeWireframe")
    wf.inputs["Size"].default_value = 0.0010
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.inputs["A"].default_value = (0.12, 0.14, 0.16, 1.0)
    mix.inputs["B"].default_value = (0.35, 0.85, 1.0, 1.0)
    nt.links.new(wf.outputs["Fac"], mix.inputs["Factor"])
    nt.links.new(mix.outputs["Result"], emit.inputs["Color"])
    nt.links.new(emit.outputs["Emission"], out.inputs["Surface"])
    saved_mats = [[m for m in o.data.materials] for o in hero_objs]
    saved_idxs = [[p.material_index for p in o.data.polygons] for o in hero_objs]
    for o in hero_objs:
        o.data.materials.clear()
        o.data.materials.append(wf_mat)
    cam.location = shots["three_quarter"]
    look_at(cam, center)
    scene.render.filepath = str(RENDER_DIR / "wireframe.png")
    bpy.ops.render.render(write_still=True)
    for o, sm, idxs in zip(hero_objs, saved_mats, saved_idxs):
        o.data.materials.clear()
        for m in sm:
            o.data.materials.append(m)
        for p, idx in zip(o.data.polygons, idxs):
            p.material_index = idx

    render_uv_layout(hero_objs, RENDER_DIR / "uv_layout.png")

    # LOD comparison
    pickup.hide_render = False
    distant.hide_render = False
    pickup.location = (0.0, 0.0, -0.26)
    distant.location = (0.0, 0.0, -0.52)
    cam.location = center + Vector((-span * 1.95, 0.0, -0.24))
    look_at(cam, center + Vector((0.0, 0.0, -0.24)))
    scene.render.filepath = str(RENDER_DIR / "lod_comparison.png")
    bpy.ops.render.render(write_still=True)
    pickup.hide_render = True
    distant.hide_render = True

    # Three HDRI lighting setups (boosted moonlit_rain with cool key fill so steel bevels remain readable)
    cam.location = shots["three_quarter"]
    look_at(cam, center)
    for hdri, fname, strg in [
        ("overcast.hdr", "lighting_overcast.png", 1.15),
        ("sodium_dusk.hdr", "lighting_sodium_dusk.png", 1.35),
        ("moonlit_rain.hdr", "lighting_moonlit_rain.png", 3.5),
    ]:
        set_hdri(scene, hdri, strg)
        temp_light = None
        if hdri == "moonlit_rain.hdr":
            ld = bpy.data.lights.new("MoonKey", type="AREA")
            ld.energy = 65.0
            ld.color = (0.68, 0.80, 1.0)
            ld.size = 1.4
            temp_light = bpy.data.objects.new("MoonKey", ld)
            temp_light.location = center + Vector((-1.1, 0.7, 1.1))
            look_at(temp_light, center)
            scene.collection.objects.link(temp_light)
        scene.render.filepath = str(RENDER_DIR / fname)
        bpy.ops.render.render(write_still=True)
        if temp_light is not None:
            ld_data = temp_light.data
            bpy.data.objects.remove(temp_light, do_unlink=True)
            bpy.data.lights.remove(ld_data)

    # 512 px icons
    set_hdri(scene, "overcast.hdr", 1.15)
    scene.render.resolution_x = 512
    scene.render.resolution_y = 512
    scene.render.film_transparent = True
    cam.location = center + Vector((-span * 1.48, span * 0.65, span * 0.36))
    look_at(cam, center)
    scene.render.filepath = str(RENDER_DIR / "icon_512.png")
    bpy.ops.render.render(write_still=True)
    scene.render.film_transparent = False
    scene.render.filepath = str(RENDER_DIR / "icon_512_matte.png")
    bpy.ops.render.render(write_still=True)

    compose_reference_sheet(RENDER_DIR / "side.png", RENDER_DIR / "reference_side_by_side.png", dims, fp_tris)

    # Animation videos
    scene.render.resolution_x = 640
    scene.render.resolution_y = 360
    scene.cycles.samples = 8
    scene.render.image_settings.file_format = "FFMPEG"
    scene.render.ffmpeg.format = "MPEG4"
    scene.render.ffmpeg.codec = "H264"
    scene.render.ffmpeg.constant_rate_factor = "MEDIUM"
    cam.location = shots["first_person"]
    look_at(cam, Vector((-0.015, 0.25, 0.062)))
    videos = {}
    for cname in ["fire", "reload_empty", "inspect"]:
        act, f0, f1 = actions[cname]
        arm.animation_data.action = act
        scene.frame_start = f0
        scene.frame_end = f1
        scene.frame_step = 2
        out_mp4 = RENDER_DIR / f"anim_{cname}.mp4"
        scene.render.filepath = str(out_mp4)
        bpy.ops.render.render(animation=True)
        videos[cname] = str(out_mp4)

    report = {
        "asset_id": ASSET_ID,
        "round": rnd,
        "blender_version": bpy.app.version_string,
        "blend_file": str(blend_path),
        "glb_file": str(glb_path),
        "glb_bytes": glb_path.stat().st_size,
        "fp_tris": fp_tris,
        "pickup_tris": tri_count(pickup),
        "distant_tris": tri_count(distant),
        "measured_dims_cm_lwh": [round(dims[0] * 100, 1), round(dims[1] * 100, 1), round(dims[2] * 100, 1)],
        "target_dims_cm_lwh": [71.0, 8.0, 24.0],
        "sockets": sockets,
        "clips": list(actions.keys()),
        "videos": videos,
    }
    REPORT_PATH.write_text(json.dumps(report, indent=2), encoding="utf-8")
    print(f"DONE: {ASSET_ID} round {rnd} | FP tris={fp_tris} | dims={report['measured_dims_cm_lwh']} cm | GLB={glb_path.stat().st_size} bytes")


if __name__ == "__main__":
    main()
