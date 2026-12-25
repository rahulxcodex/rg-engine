"""Phase 5B — All 10 Bosses (B01-B10) & All 10 Boss Arena Prop Kits (Master Prompt Phase 5).

Every boss character uses MPFB2 detailed_helpers=True so game_engine bones fit exact macro
height/muscle/gender proportions, and every signature weapon/armor/harness/lantern/cane/hook/
visor/red cuff/stamp paddle is authored directly in EXACT armature-rest coordinates via
attach_armature_local_prop() (zero floating, zero groin/hip shifts, zero MakeHuman logos).

Builds every boss designed in docs/second-bell/07-Infected-and-bosses.md:
- B01 The Conductor (K4): rail inspector, peaked cap, brass/iron shoulder plates, glowing
  harness weak point, swinging storm lantern, brass punch + brass luggage cage arena kit.
- B02 Net Mother (L2): drowned dock worker draped in fishing net + cork floats + hooked
  grapnels + 2 breakable glowing float knots + broken pontoon & Poly Haven lifebuoy.
- B03 The Usher (F4): tattered burgundy velvet tailcoat, trailing velvet rope + 2 brass
  buckles, brass-headed cane + brass stanchion rail & velvet cord arena kit.
- B04 The Rigger (A3): massive ore-lift worker, cable hoist harness, pulley sheaves,
  oversized crane hook + 2 breakable hook pins + counterweight concrete block arena kit.
- B05 The Bathers (C3): TRUE TRIO of 3 distinct swimmer bodies tethered by floating lane
  divider ropes + 3 breakable anchor floats + pool ladder, brass valves & lifeguard chair.
- B06 The Apron (H3): colossal foundry worker in heavy overlapping bolted blackened steel
  boiler plates, welding visor, glowing exposed rivet clusters + quench grate & pipes.
- B07 The Coupled (K1): TRUE DUO of 2 distinct rail workers linked by taut steel safety
  cable + 2 oversized breakable shackles + freight catch-hook post & painted rail bed.
- B08 The Choir (D4-D1): MASSIVE 3-gantry PA network tower with catwalks, 6 vibrating horn
  speakers w/ alternating white bars, red-needle cooling gauge, closing blast shutter,
  magnetic tape reels, beacons & arena cable spools / power box.
- B09 White Dog (E3): hunched chalk-dusted rescuer in lime-green safety harness + 2 brass
  side clasps + headlamp + chalk hopper lip, kennel wire grille & low roller conveyor.
- B10 The Wax Keeper (L3): customs officer with raised bright-red sleeve cuff + oversized
  wooden/brass stamp paddle + peaked customs cap + Poly Haven crates & barrel arena kit.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p56_core import (
    EXPORTS_DIR,
    MANIFESTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    _save_np_image,
    clear_scene,
    export_isolated_glb,
    finalize_bmesh,
    get_cc0_material,
    get_custom_pbr_material,
    get_or_create_collection,
    import_cc0_model,
    key_pose_bones,
    make_lod_decimated,
    make_slotted_action,
    make_ucx_box,
    render_action_video,
    render_silhouette_sheet,
    render_uv_layout_png,
    render_view,
    render_wireframe_sheet,
    save_blend,
    setup_lookdev,
    write_manifest,
)
from blender.pipeline.p56_validators import validate_export, validate_mesh, validate_rig, validate_textures
from blender.scripts.p5_infected import (
    _add_beveled_plate,
    _add_bolt_row,
    _add_chain_strip,
    _add_cyl_bm,
    _add_torus_bm,
    _bone_align_rot,
)
from blender.scripts.p5_mpfb_builder import (
    _b,
    attach_armature_local_prop,
    author_zombie_clips,
    create_infected_character,
)


def _make_b08_gauge_material() -> bpy.types.Material:
    """High-res weathered analog cooling pressure/dB gauge face (cream enamel, ticks, green/amber/red arc)."""
    name = "MAT_BossGaugeDial"
    existing = bpy.data.materials.get(name)
    if existing:
        existing.use_fake_user = True
        return existing
    sz = 512
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    nx = (xx - sz * 0.5) / (sz * 0.5)
    ny = (yy - sz * 0.5) / (sz * 0.5)
    r = np.sqrt(nx * nx + ny * ny)
    ang = np.degrees(np.arctan2(ny, nx))  # -180..180, 90=top
    # Map angle sweeping clockwise from bottom-left (-135) through top (90) to bottom-right (-45) -> 270 deg span
    # Using atan2 with top=0 deg clockwise:
    cw = (np.degrees(np.arctan2(nx, ny)) + 360.0) % 360.0
    # Gauge spans cw 225..360..135 (270 deg total): shift so 225 -> 0
    g_deg = (cw - 225.0) % 360.0
    in_arc = g_deg <= 270.0
    # Base aged cream enamel + subtle radial vignette + water spots
    rng = np.random.default_rng(808)
    speck = rng.normal(0.0, 0.018, (sz, sz)).astype(np.float32)
    vig = np.clip(1.0 - 0.36 * (r ** 2.2), 0.48, 1.0)
    rgb = np.stack([
        0.84 * vig + speck,
        0.80 * vig + speck,
        0.70 * vig + speck - 0.08 * np.clip(r - 0.65, 0.0, 1.0),
    ], axis=-1)
    # Dark outer rim ring
    rgb[r > 0.92] *= 0.25
    # Colored safe / warning / redline band
    band = in_arc & (r > 0.72) & (r < 0.81)
    rgb[band & (g_deg < 150.0)] = [0.22, 0.48, 0.28]
    rgb[band & (g_deg >= 150.0) & (g_deg < 210.0)] = [0.84, 0.58, 0.14]
    rgb[band & (g_deg >= 210.0)] = [0.76, 0.14, 0.10]
    # Inner decorative arc ring
    thin_ring = in_arc & (np.abs(r - 0.70) < 0.012)
    rgb[thin_ring] = [0.16, 0.15, 0.14]
    # 27 fine ticks + 9 bold major ticks
    for idx in range(28):
        td = idx * (270.0 / 27.0)
        is_maj = (idx % 3 == 0)
        diff = np.abs(((g_deg - td + 180.0) % 360.0) - 180.0)
        w_deg = 1.45 if is_maj else 0.70
        r_min = 0.54 if is_maj else 0.62
        mask = (diff < w_deg) & (r > r_min) & (r < 0.84)
        rgb[mask] = [0.12, 0.11, 0.10] if not (idx >= 21 and is_maj) else [0.68, 0.10, 0.08]
    # Center boss rivet cap
    rgb[r < 0.11] = [0.18, 0.15, 0.12]
    rgb[(r >= 0.07) & (r < 0.10)] = [0.68, 0.52, 0.22]
    img = _save_np_image("b08_gauge_dial", np.clip(rgb, 0.0, 1.0), colorspace="sRGB")

    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    mat.use_fake_user = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.14
    bsdf.inputs["Specular IOR Level"].default_value = 0.65
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = 0.92
        bsdf.inputs["Coat Roughness"].default_value = 0.05
    bsdf.inputs["Emission Color"].default_value = (0.95, 0.88, 0.70, 1.0)
    bsdf.inputs["Emission Strength"].default_value = 0.16
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def _make_b08_streaked_iron_material() -> bpy.types.Material:
    """Directional vertical rain-drip weathered steel (high roughness contrast, bare dark metal corners, NO blotchy noise)."""
    name = "MAT_BossIronStreaked"
    existing = bpy.data.materials.get(name)
    if existing:
        existing.use_fake_user = True
        return existing
    sz = 512
    rng = np.random.default_rng(812)
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
    # Anisotropic vertical rain streaks (high-freq X, low-freq Y) + subtle horizontal weld/banding
    col_noise = rng.normal(0.0, 1.0, (1, 128)).astype(np.float32)
    col_x = np.interp(xx * 127.0, np.arange(128), col_noise[0])
    vert_wave = 0.5 + 0.5 * np.sin(yy * math.pi * 6.0 + col_x * 2.2)
    fine_grain = rng.normal(0.0, 0.025, (sz, sz)).astype(np.float32)
    drip = np.clip((col_x * 0.42 + 0.42) * (0.45 + 0.55 * (1.0 - yy)) * vert_wave + fine_grain, 0.0, 1.0)
    rust_m = np.clip((drip - 0.52) * 3.0, 0.0, 1.0)
    # Base gunmetal dark oiled steel -> subtle oxide brown-rust drips (never cartoon orange!)
    base_steel = np.stack([0.16 + fine_grain * 0.4, 0.17 + fine_grain * 0.4, 0.18 + fine_grain * 0.4], axis=-1)
    oxide = np.stack([0.31, 0.16, 0.09], axis=-1)
    albedo = base_steel * (1.0 - rust_m[..., None] * 0.78) + oxide * (rust_m[..., None] * 0.78)
    rough = np.clip(0.32 + rust_m * 0.52 + fine_grain * 0.8, 0.22, 0.90)
    metal = np.clip(0.92 - rust_m * 0.72, 0.15, 0.96)

    im_d = _save_np_image("b08_streaked_iron_diff", np.clip(albedo, 0.0, 1.0), "sRGB")
    im_r = _save_np_image("b08_streaked_iron_rough", np.repeat(rough[..., None], 3, axis=-1), "Non-Color")
    im_m = _save_np_image("b08_streaked_iron_metal", np.repeat(metal[..., None], 3, axis=-1), "Non-Color")

    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    mat.use_fake_user = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    td = nt.nodes.new("ShaderNodeTexImage"); td.image = im_d
    tr = nt.nodes.new("ShaderNodeTexImage"); tr.image = im_r
    tm = nt.nodes.new("ShaderNodeTexImage"); tm.image = im_m
    nt.links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
    nt.links.new(tr.outputs["Color"], bsdf.inputs["Roughness"])
    nt.links.new(tm.outputs["Color"], bsdf.inputs["Metallic"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def _boss_mats() -> Dict[str, bpy.types.Material]:
    mats = {
        "brass": get_custom_pbr_material("MAT_BossBrass", (0.76, 0.58, 0.24), (0.30, 0.22, 0.10), 0.30, 0.22, metallic=0.94, pattern="brushed_metal", seed=510),
        "iron": _make_b08_streaked_iron_material(),
        "steel": get_cc0_material("MAT_BossSteel", "metal_plate_02", tint=(0.52, 0.54, 0.56), metallic_override=0.88, rough_bias=-0.04),
        "plate_hot": get_custom_pbr_material("MAT_BossHotSteel", (0.16, 0.13, 0.13), (0.42, 0.18, 0.08), 0.46, 0.28, metallic=0.84, pattern="grime", seed=511),
        "weak_orange": get_custom_pbr_material("MAT_BossWeakOrange", (0.96, 0.36, 0.06), (0.62, 0.18, 0.04), 0.36, 0.18, emission_rgb=(1.0, 0.38, 0.06), emission_strength=2.6, seed=512),
        "weak_red": get_custom_pbr_material("MAT_BossWeakRed", (0.88, 0.12, 0.08), (0.48, 0.06, 0.04), 0.40, 0.18, emission_rgb=(0.98, 0.14, 0.06), emission_strength=1.8, seed=513),
        "rail_ochre": get_custom_pbr_material("MAT_BossRailOchre", (0.64, 0.39, 0.10), (0.24, 0.16, 0.07), 0.52, 0.26, metallic=0.42, pattern="grime", seed=522),
        "dark_wool": get_custom_pbr_material("MAT_BossDarkWool", (0.11, 0.13, 0.17), (0.06, 0.07, 0.08), 0.88, 0.12, pattern="fabric_worn", seed=523),
        "wax_crimson": get_custom_pbr_material("MAT_BossWaxCrimson", (0.42, 0.05, 0.06), (0.18, 0.02, 0.03), 0.34, 0.14, pattern="grime", seed=524),
        "dial_face": _make_b08_gauge_material(),
        "velvet": get_custom_pbr_material("MAT_BossVelvet", (0.42, 0.06, 0.09), (0.18, 0.03, 0.04), 0.88, 0.12, pattern="fabric_worn", seed=514),
        "rope": get_cc0_material("MAT_BossRope", "hessian_230", tint=(0.68, 0.60, 0.46), rough_bias=0.10),
        "cork": get_custom_pbr_material("MAT_BossCork", (0.62, 0.44, 0.28), (0.34, 0.23, 0.14), 0.90, 0.10, pattern="grime", seed=515),
        "net": get_custom_pbr_material("MAT_BossNet", (0.28, 0.31, 0.24), (0.16, 0.16, 0.12), 0.92, 0.12, pattern="fabric_worn", seed=516),
        "wood": get_cc0_material("MAT_BossWood", "weathered_brown_planks", tint=(0.66, 0.59, 0.51), rough_bias=0.06),
        "concrete": get_cc0_material("MAT_BossConcrete", "concrete_wall_006", tint=(0.68, 0.66, 0.62), rough_bias=0.05),
        "lime": get_custom_pbr_material("MAT_BossLime", (0.40, 0.46, 0.22), (0.34, 0.34, 0.30), 0.82, 0.20, pattern="fabric_worn", seed=517),
        "white_bar": get_custom_pbr_material("MAT_BossWhiteBar", (0.90, 0.90, 0.88), (0.62, 0.62, 0.60), 0.48, 0.15, seed=518),
        "lantern_glow": get_custom_pbr_material("MAT_BossLanternGlow", (1.0, 0.80, 0.34), (0.9, 0.6, 0.15), 0.15, emission_rgb=(1.0, 0.72, 0.24), emission_strength=5.2, seed=519),
        "red_cuff": get_custom_pbr_material("MAT_BossRedCuff", (0.56, 0.08, 0.08), (0.24, 0.04, 0.04), 0.78, 0.16, pattern="fabric_worn", seed=520),
        "chalk": get_custom_pbr_material("MAT_BossChalk", (0.86, 0.85, 0.80), (0.62, 0.60, 0.54), 0.94, 0.10, pattern="plaster_wrap", seed=521),
    }
    for m in mats.values():
        m.use_fake_user = True
    return mats


def _reset_pose(arm: bpy.types.Object) -> None:
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)


def _author_boss_clips(arm: bpy.types.Object, prefix: str, style: str = "walker") -> List[bpy.types.Action]:
    """Full boss action set using world-space rotation conversion (zero axis distortion!)."""
    acts = author_zombie_clips(arm, prefix, style=style)
    pelvis = _b(arm, "pelvis", "hips", "Hips")
    spine1 = _b(arm, "spine_01", "spine03", "Spine")
    spine2 = _b(arm, "spine_02", "spine02", "Chest")
    head = _b(arm, "head", "Head")
    ua_l = _b(arm, "upperarm_l", "upperarm01.L")
    ua_r = _b(arm, "upperarm_r", "upperarm01.R")
    fa_l = _b(arm, "lowerarm_l", "lowerarm01.L")
    fa_r = _b(arm, "lowerarm_r", "lowerarm01.R")
    th_l = _b(arm, "thigh_l", "upperleg01.L")
    th_r = _b(arm, "thigh_r", "upperleg01.R")
    sh_l = _b(arm, "calf_l", "lowerleg01.L")
    sh_r = _b(arm, "calf_r", "lowerleg01.R")

    def world_to_local_euler(bn: str, world_deg: Tuple[float, float, float]) -> Tuple[float, float, float]:
        b = arm.data.bones.get(bn)
        if b is None:
            return (0.0, 0.0, 0.0)
        R_b = b.matrix_local.to_3x3()
        R_w = Euler([math.radians(a) for a in world_deg], "XYZ").to_matrix()
        e = (R_b.inverted() @ R_w @ R_b).to_euler("XYZ")
        return (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))

    def key_world(frame: int, rot_w: Dict[Optional[str], Tuple[float, float, float]], loc_w: Optional[Dict[Optional[str], Tuple[float, float, float]]] = None):
        rot_l = {k: world_to_local_euler(k, v) for k, v in rot_w.items() if k is not None}
        loc_l = None
        if loc_w:
            loc_l = {}
            for k, v in loc_w.items():
                if k is None:
                    continue
                b = arm.data.bones.get(k)
                if b:
                    lv = b.matrix_local.to_3x3().inverted() @ Vector(v)
                    loc_l[k] = (lv.x, lv.y, lv.z)
        key_pose_bones(arm, frame, rot_l, loc_l)

    arm_drop_l = 18.0 if style == "brute" else 22.0
    arm_drop_r = -18.0 if style == "brute" else -22.0
    base = {pelvis: (0, 0, 0), th_l: (0, 0, 2), th_r: (0, 0, -2), sh_l: (4, 0, 0), sh_r: (4, 0, 0), ua_l: (-18, arm_drop_l, 0), ua_r: (-22, arm_drop_r, 0), fa_l: (-22, 0, 0), fa_r: (-26, 0, 0)}

    for cname, frames, poses in [
        ("Telegraph", 48, [
            (1, base),
            (24, {**base, spine1: (-14, 0, -20), ua_r: (-112, arm_drop_r + 14, 0), fa_r: (-28, 0, 0), head: (-10, 0, 14)}),
            (48, {**base, spine1: (-18, 0, -24), ua_r: (-120, arm_drop_r + 16, 0), fa_r: (-30, 0, 0)}),
        ]),
        ("PhaseChange", 60, [
            (1, base),
            (22, {**base, spine1: (-22, 0, 0), ua_l: (-86, arm_drop_l - 22, 0), ua_r: (-86, arm_drop_r + 22, 0), head: (-24, 0, 0)}),
            (46, {**base, spine1: (24, 0, 0), ua_l: (-18, arm_drop_l, 0), ua_r: (-18, arm_drop_r, 0)}),
            (60, base),
        ]),
        ("WeakPoint_Expose", 40, [
            (1, base),
            (16, {**base, spine1: (20, 12, -18), spine2: (10, 6, -12), ua_l: (-42, arm_drop_l - 24, 0), ua_r: (-42, arm_drop_r + 24, 0)}),
            (40, base),
        ]),
        ("PartBreak", 36, [
            (1, base),
            (10, {**base, spine1: (-26, 16, 18), ua_r: (-58, arm_drop_r + 28, 0), head: (-20, 12, 0)}),
            (36, base),
        ]),
    ]:
        a = make_slotted_action(arm, f"{prefix}_{cname}", 1, frames)
        _reset_pose(arm)
        for fr, pd in poses:
            key_world(fr, pd, {pelvis: (0, 0, 0)})
        acts.append(a)

    # Restore clean Idle frame 1 with all bones reset
    _reset_pose(arm)
    idle = acts[0]
    arm.animation_data.action = idle
    if hasattr(arm.animation_data, "action_slot") and hasattr(idle, "slots") and len(idle.slots) > 0:
        arm.animation_data.action_slot = idle.slots[0]
    bpy.context.scene.frame_set(1)
    return acts


def _add_megaphone_horn(bm: bmesh.types.BMesh, cx: float, cy: float, cz: float, tilt_x: float = 0.20, mat_bell: int = 1, mat_rim: int = 2, mat_driver: int = 0, mat_plug: int = 4) -> None:
    """Hollow flared compression PA megaphone horn with rolled lip, inner acoustic cone, phase plug, heatsink fins & U-yoke."""
    profile = [
        (0.068, 0.00), (0.072, -0.05), (0.095, -0.14), (0.135, -0.24),
        (0.195, -0.35), (0.275, -0.45), (0.365, -0.53), (0.392, -0.56),
        (0.396, -0.585), (0.372, -0.598), (0.350, -0.575), (0.295, -0.49),
        (0.190, -0.36), (0.090, -0.20), (0.042, -0.08),
    ]
    n_seg = 48
    rmat = Matrix.Rotation(tilt_x, 4, "X")
    tmat = Matrix.Translation((cx, cy, cz)) @ rmat
    rings = []
    for rad, py in profile:
        ring = []
        for s in range(n_seg):
            ang = (2.0 * math.pi * s) / n_seg
            v = tmat @ Vector((rad * math.cos(ang), py, rad * math.sin(ang)))
            ring.append(bm.verts.new(v))
        rings.append(ring)
    for ri in range(len(rings) - 1):
        r0, r1 = rings[ri], rings[ri + 1]
        m_i = mat_rim if ri in (7, 8, 9) else mat_bell
        for s in range(n_seg):
            sn = (s + 1) % n_seg
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = m_i
            f.smooth = True
    bm.faces.new(rings[-1]).material_index = mat_driver
    # Central acoustic phase-plug bullet dome pointing forward (-Y)
    p_tip = tmat @ Vector((0.0, -0.38, 0.0))
    p_base_r, p_base_y = 0.088, -0.17
    plug_ring = []
    for s in range(28):
        ang = (2.0 * math.pi * s) / 28
        plug_ring.append(bm.verts.new(tmat @ Vector((p_base_r * math.cos(ang), p_base_y, p_base_r * math.sin(ang)))))
    v_tip = bm.verts.new(p_tip)
    for s in range(28):
        sn = (s + 1) % 28
        f = bm.faces.new((plug_ring[s], plug_ring[sn], v_tip))
        f.material_index = mat_plug
        f.smooth = True
    # Rear compression driver housing + cooling fins
    _add_cyl_bm(bm, 0.135, 0.115, 0.24, seg=28, loc=tuple(tmat @ Vector((0, 0.12, 0))), rot=(math.pi / 2 + tilt_x, 0, 0), mat_idx=mat_driver)
    for fi in range(7):
        _add_cyl_bm(bm, 0.155, 0.155, 0.012, seg=28, loc=tuple(tmat @ Vector((0, 0.04 + fi * 0.028, 0))), rot=(math.pi / 2 + tilt_x, 0, 0), mat_idx=mat_bell)
    # Bolted steel U-yoke clamping horn waist to upper PA crossbar
    for sx in (-0.16, 0.16):
        _add_beveled_plate(bm, (0.042, 0.06, 0.34), loc=(cx + sx, cy - 0.04, cz + 0.12), bevel=0.005, seg=2, mat_idx=mat_driver)
        _add_cyl_bm(bm, 0.022, 0.022, 0.06, seg=12, loc=(cx + sx * 1.15, cy - 0.04, cz - 0.02), rot=(0, math.pi / 2, 0), mat_idx=mat_rim)
    _add_beveled_plate(bm, (0.38, 0.08, 0.045), loc=(cx, cy - 0.04, cz + 0.29), bevel=0.006, seg=2, mat_idx=mat_driver)


def _add_flanged_pipe(bm: bmesh.types.BMesh, p0, p1, r: float, seg: int = 16, mat_idx: int = 1, flange_mat: int = 0) -> None:
    v0, v1 = Vector(p0), Vector(p1)
    d = v1 - v0
    length = d.length
    if length < 1e-4:
        return
    mid = (v0 + v1) * 0.5
    rot = d.normalized().to_track_quat("Z", "Y").to_euler("XYZ")
    _add_cyl_bm(bm, r, r, length, seg=seg, loc=tuple(mid), rot=tuple(rot), mat_idx=mat_idx)
    for frac in (0.06, 0.50, 0.94):
        fp = v0.lerp(v1, frac)
        _add_cyl_bm(bm, r * 1.48, r * 1.48, 0.036, seg=seg, loc=tuple(fp), rot=tuple(rot), mat_idx=flange_mat)


def _add_bolt_grid(bm: bmesh.types.BMesh, pts: List[Tuple[float, float, float]], r: float = 0.016, h: float = 0.028, rot=(math.pi / 2, 0, 0), mat_idx: int = 2) -> None:
    for px, py, pz in pts:
        _add_cyl_bm(bm, r, r, h, seg=6, loc=(px, py, pz), rot=rot, mat_idx=mat_idx)


def _build_b08_choir_tower(col, bmats: dict, x_pos: float) -> Dict:
    """B08 The Choir — AAA-detail 3-gantry PA tower boss (~85-115k tris): hollow megaphones, dial texture, chained gongs, shutter guides, caged ladder."""
    bm = bmesh.new()
    ml = [bmats["iron"], bmats["steel"], bmats["brass"], bmats["white_bar"], bmats["weak_orange"], bmats["weak_red"], bmats["concrete"], bmats["wood"], bmats["rail_ochre"]]

    # Concrete foundation plinth + perimeter steel bumper curb & anchor bolt plates
    _add_beveled_plate(bm, (6.95, 2.35, 0.36), loc=(0, 0, 0.18), bevel=0.04, seg=3, mat_idx=6)
    _add_beveled_plate(bm, (7.02, 0.10, 0.12), loc=(0, -1.16, 0.32), bevel=0.015, seg=2, mat_idx=8)
    for cx in (-3.0, -1.0, 1.0, 3.0):
        for cy in (-0.75, 0.75):
            # Foot flange baseplate + 4 hex anchor bolts
            _add_beveled_plate(bm, (0.38, 0.38, 0.05), loc=(cx, cy, 0.385), bevel=0.008, seg=2, mat_idx=0)
            _add_bolt_grid(bm, [(cx + dx, cy + dy, 0.42) for dx in (-0.13, 0.13) for dy in (-0.13, 0.13)], r=0.018, h=0.036, rot=(0, 0, 0), mat_idx=1)
            # H-beam main structural column (web + twin flanges)
            _add_beveled_plate(bm, (0.18, 0.05, 4.18), loc=(cx, cy - 0.07, 2.47), bevel=0.008, seg=2, mat_idx=0)
            _add_beveled_plate(bm, (0.18, 0.05, 4.18), loc=(cx, cy + 0.07, 2.47), bevel=0.008, seg=2, mat_idx=0)
            _add_beveled_plate(bm, (0.06, 0.16, 4.18), loc=(cx, cy, 2.47), bevel=0.005, seg=2, mat_idx=1)
            # Mid & top gusset brackets with bolts
            for gz in (1.35, 2.34, 3.92):
                _add_beveled_plate(bm, (0.28, 0.28, 0.24), loc=(cx, cy, gz), bevel=0.008, seg=2, mat_idx=0)
                _add_bolt_grid(bm, [(cx + dx, cy - 0.145, gz + dz) for dx in (-0.09, 0.09) for dz in (-0.07, 0.07)], r=0.013, h=0.022, mat_idx=2)
        # Side transverse girders + diagonal X-bracing
        for gz in (2.30, 3.95):
            _add_beveled_plate(bm, (0.16, 1.68, 0.16), loc=(cx, 0, gz), bevel=0.012, seg=2, mat_idx=1)
        _add_beveled_plate(bm, (0.055, 2.15, 0.055), loc=(cx, 0, 1.32), rot=(0.72, 0, 0), bevel=0.006, seg=2, mat_idx=0)
        _add_beveled_plate(bm, (0.055, 2.15, 0.055), loc=(cx, 0, 1.32), rot=(-0.72, 0, 0), bevel=0.006, seg=2, mat_idx=0)
        _add_cyl_bm(bm, 0.075, 0.075, 0.09, seg=18, loc=(cx, 0, 1.32), rot=(0, math.pi / 2, 0), mat_idx=1)

    # 3 connected catwalk decks with grated steel slats, kickplates & industrial ochre handrails + small weak-point clamps
    for deck_x, deck_z in ((-2.0, 2.40), (0.0, 2.85), (2.0, 2.40)):
        _add_beveled_plate(bm, (1.96, 1.72, 0.09), loc=(deck_x, 0, deck_z - 0.02), bevel=0.012, seg=2, mat_idx=0)
        # 14 steel deck grating slats across each catwalk
        for si in range(14):
            sy = -0.78 + si * 0.12
            _add_beveled_plate(bm, (1.90, 0.042, 0.032), loc=(deck_x, sy, deck_z + 0.04), bevel=0.004, seg=2, mat_idx=1)
        # Toe kickplate + painted industrial ochre handrail + mid-rail (NO neon tube rails!)
        _add_beveled_plate(bm, (1.94, 0.035, 0.14), loc=(deck_x, -0.82, deck_z + 0.12), bevel=0.004, seg=2, mat_idx=8)
        _add_cyl_bm(bm, 0.028, 0.028, 1.96, seg=16, loc=(deck_x, -0.82, deck_z + 0.98), rot=(0, math.pi / 2, 0), mat_idx=8)
        _add_cyl_bm(bm, 0.022, 0.022, 1.96, seg=14, loc=(deck_x, -0.82, deck_z + 0.54), rot=(0, math.pi / 2, 0), mat_idx=0)
        # Small glowing orange weak-point lock clamp on center stanchion of each deck
        for rx in (deck_x - 0.88, deck_x, deck_x + 0.88):
            _add_cyl_bm(bm, 0.024, 0.024, 0.98, seg=14, loc=(rx, -0.82, deck_z + 0.50), mat_idx=0)
            _add_cyl_bm(bm, 0.042, 0.042, 0.055, seg=14, loc=(rx, -0.82, deck_z + 0.98), rot=(0, math.pi / 2, 0), mat_idx=4 if rx == deck_x else 1)

    # Upper PA truss beam with riveted face + 6 hollow flared megaphone horns w/ compression drivers & white acoustic fins
    _add_beveled_plate(bm, (6.52, 0.30, 0.36), loc=(0, -0.78, 4.30), bevel=0.02, seg=3, mat_idx=0)
    _add_bolt_grid(bm, [(-2.9 + i * 0.38, -0.935, 4.30 + dz) for i in range(16) for dz in (-0.11, 0.11)], r=0.014, h=0.022, mat_idx=2)
    for hx in (-2.5, -1.5, -0.5, 0.5, 1.5, 2.5):
        _add_megaphone_horn(bm, hx, -0.96, 4.18, tilt_x=0.22, mat_bell=1, mat_rim=2, mat_driver=0, mat_plug=2)
        for bx_off in (-0.24, 0.24):
            _add_beveled_plate(bm, (0.045, 0.042, 0.34), loc=(hx + bx_off, -0.92, 4.66), bevel=0.005, seg=2, mat_idx=3)
    # Conduit cable pipes feeding horn compression drivers along upper rear beam
    _add_flanged_pipe(bm, (-2.85, -0.55, 4.32), (2.85, -0.55, 4.32), r=0.042, seg=16, mat_idx=0, flange_mat=2)
    _add_flanged_pipe(bm, (-2.85, -0.55, 4.32), (-2.85, -0.55, 0.42), r=0.042, seg=16, mat_idx=1, flange_mat=0)
    _add_flanged_pipe(bm, (2.85, -0.55, 4.32), (2.85, -0.55, 0.42), r=0.042, seg=16, mat_idx=1, flange_mat=0)

    # Caged vertical maintenance ladder on right flank (+X = 3.22)
    for ly in (-0.22, 0.22):
        _add_cyl_bm(bm, 0.024, 0.024, 3.65, seg=12, loc=(3.28, ly, 2.18), mat_idx=8)
    for ri in range(13):
        rz = 0.52 + ri * 0.26
        _add_cyl_bm(bm, 0.015, 0.015, 0.44, seg=10, loc=(3.28, 0.0, rz), rot=(math.pi / 2, 0, 0), mat_idx=1)
    for hz in (1.75, 2.25, 2.75, 3.25, 3.75):
        _add_torus_bm(bm, 0.36, 0.016, maj_seg=28, min_seg=8, loc=(3.54, 0.0, hz), rot=(0, 0, 0), mat_idx=8)

    # Heavy tension chains flanking inner columns
    _add_chain_strip(bm, (-2.82, -0.68, 3.92), (-2.82, -0.68, 0.48), 0.036, mat_idx=0)
    _add_chain_strip(bm, (2.82, -0.68, 3.92), (2.82, -0.68, 0.48), 0.036, mat_idx=0)

    # Center bay cooling gauge cabinet bolted to concrete plinth + heavy brass bezel + glass guard ring
    _add_beveled_plate(bm, (1.36, 0.58, 1.38), loc=(0, -0.52, 1.25), bevel=0.03, seg=3, mat_idx=1)
    _add_beveled_plate(bm, (1.42, 0.64, 0.26), loc=(0, -0.52, 0.48), bevel=0.02, seg=2, mat_idx=0)  # bolted pedestal anchored to plinth!
    _add_bolt_grid(bm, [(sx, -0.815, sz) for sx in (-0.56, 0.56) for sz in (0.72, 1.25, 1.78)], r=0.016, h=0.024, mat_idx=2)
    _add_torus_bm(bm, 0.40, 0.038, maj_seg=44, min_seg=14, loc=(0, -0.84, 1.44), rot=(math.pi / 2, 0, 0), mat_idx=2)
    _add_torus_bm(bm, 0.43, 0.016, maj_seg=44, min_seg=10, loc=(0, -0.82, 1.44), rot=(math.pi / 2, 0, 0), mat_idx=0)
    _add_cyl_bm(bm, 0.045, 0.045, 0.055, seg=20, loc=(0, -0.885, 1.44), rot=(math.pi / 2, 0, 0), mat_idx=2)

    # Left bay blast shutter SIDE GUIDE RAILS + top roller hood anchored down to plinth!
    for sx in (-2.58, -1.32):
        _add_beveled_plate(bm, (0.09, 0.16, 2.02), loc=(sx, -0.88, 1.37), bevel=0.01, seg=2, mat_idx=0)
        _add_bolt_grid(bm, [(sx, -0.965, gz) for gz in (0.60, 1.05, 1.50, 1.95)], r=0.014, h=0.02, mat_idx=2)
    _add_beveled_plate(bm, (1.42, 0.28, 0.24), loc=(-1.95, -0.88, 2.26), bevel=0.02, seg=2, mat_idx=8)

    # Right bay suspended brass gongs hung on REAL iron chains from crossbar beam under catwalk (ZERO floating!)
    _add_beveled_plate(bm, (1.92, 0.14, 0.12), loc=(2.0, -0.58, 2.24), bevel=0.012, seg=2, mat_idx=0)
    for gx in (1.56, 2.40):
        # Twin vertical iron mounting chains from crossbar (z=2.20) down to gong rim ears (z=1.52)
        for dx in (-0.18, 0.18):
            _add_chain_strip(bm, (gx + dx, -0.60, 2.22), (gx + dx, -0.60, 1.48), 0.018, mat_idx=0)
            _add_torus_bm(bm, 0.032, 0.010, maj_seg=16, min_seg=6, loc=(gx + dx, -0.60, 1.48), rot=(math.pi / 2, 0, 0), mat_idx=2)
        # Flanged spun brass gong disc + raised hammered central boss + concentric lathe rings
        _add_cyl_bm(bm, 0.34, 0.30, 0.065, seg=48, loc=(gx, -0.60, 1.20), rot=(math.pi / 2, 0, 0), mat_idx=2)
        _add_torus_bm(bm, 0.33, 0.024, maj_seg=44, min_seg=12, loc=(gx, -0.62, 1.20), rot=(math.pi / 2, 0, 0), mat_idx=2)
        _add_cyl_bm(bm, 0.105, 0.085, 0.095, seg=28, loc=(gx, -0.64, 1.20), rot=(math.pi / 2, 0, 0), mat_idx=0)
        _add_torus_bm(bm, 0.19, 0.008, maj_seg=36, min_seg=8, loc=(gx, -0.635, 1.20), rot=(math.pi / 2, 0, 0), mat_idx=0)
    # Lower horizontal conduit cabinet behind gongs anchoring right bay visually
    _add_beveled_plate(bm, (1.65, 0.42, 0.44), loc=(2.0, 0.35, 0.58), bevel=0.02, seg=2, mat_idx=0)
    _add_flanged_pipe(bm, (1.15, 0.35, 0.58), (0.68, -0.35, 0.85), r=0.045, seg=14, mat_idx=1, flange_mat=2)

    # Overhead warning beacons inside bolted steel wire guard cages!
    for bx in (-2.9, 0.0, 2.9):
        _add_cyl_bm(bm, 0.115, 0.115, 0.06, seg=20, loc=(bx, -0.75, 4.50), mat_idx=0)
        _add_cyl_bm(bm, 0.095, 0.085, 0.22, seg=24, loc=(bx, -0.75, 4.62), mat_idx=5)
        for rz in (4.58, 4.69, 4.76):
            _add_torus_bm(bm, 0.118 if rz < 4.75 else 0.065, 0.008, maj_seg=24, min_seg=8, loc=(bx, -0.75, rz), mat_idx=1)
        for a_deg in (0, 90, 180, 270):
            ang = math.radians(a_deg)
            _add_cyl_bm(bm, 0.008, 0.008, 0.28, seg=8, loc=(bx + 0.118 * math.cos(ang), -0.75 + 0.118 * math.sin(ang), 4.64), mat_idx=1)

    tower_obj = finalize_bmesh(bm, "BOSS_B08_Choir_Gantry_LOD0", col, ml, uv_scale=0.65)

    # Dedicated UV-mapped circular dial face facing straight front (-Y)!
    bm_d = bmesh.new()
    n_dial = 48
    uvl = bm_d.loops.layers.uv.new("UVMap")
    v_ctr = bm_d.verts.new((0.0, -0.835, 1.44))
    rim_vs = []
    for i in range(n_dial):
        ang = (2.0 * math.pi * i) / n_dial
        rim_vs.append(bm_d.verts.new((0.39 * math.cos(ang), -0.835, 1.44 + 0.39 * math.sin(ang))))
    for i in range(n_dial):
        inext = (i + 1) % n_dial
        # Winding facing -Y: (ctr, rim[i], rim[i+1]) -> check cross((x0,0,z0),(x1,0,z1)) = (0, x1*z0 - x0*z1, 0) = -Y when ang increases!
        f = bm_d.faces.new((v_ctr, rim_vs[i], rim_vs[inext]))
        ang0 = (2.0 * math.pi * i) / n_dial
        ang1 = (2.0 * math.pi * inext) / n_dial
        f.loops[0][uvl].uv = (0.5, 0.5)
        f.loops[1][uvl].uv = (0.5 + 0.49 * math.cos(ang0), 0.5 + 0.49 * math.sin(ang0))
        f.loops[2][uvl].uv = (0.5 + 0.49 * math.cos(ang1), 0.5 + 0.49 * math.sin(ang1))
    me_d = bpy.data.meshes.new("BOSS_B08_GaugeDial_LOD0")
    bm_d.to_mesh(me_d); bm_d.free()
    dial_obj = bpy.data.objects.new("BOSS_B08_GaugeDial_LOD0", me_d)
    dial_obj.data.materials.append(bmats["dial_face"])
    col.objects.link(dial_obj)

    # Tapered dark-red analog gauge needle pivoting at dial center (0, -0.865, 1.44)
    bm_n = bmesh.new()
    _add_beveled_plate(bm_n, (0.028, 0.018, 0.30), loc=(0, -0.868, 1.56), bevel=0.004, seg=2, mat_idx=0)
    _add_beveled_plate(bm_n, (0.044, 0.022, 0.08), loc=(0, -0.868, 1.39), bevel=0.004, seg=2, mat_idx=1)
    needle = finalize_bmesh(bm_n, "BOSS_B08_GaugeNeedle_LOD0", col, [bmats["weak_red"], bmats["brass"]], uv_scale=2.0)

    # Ribbed corrugated blast shutter tucked neatly inside guide rails + bottom T-handle
    bm_s = bmesh.new()
    _add_beveled_plate(bm_s, (1.20, 0.08, 1.72), loc=(-1.95, -0.88, 1.25), bevel=0.015, seg=2, mat_idx=0)
    for rib in range(8):
        _add_beveled_plate(bm_s, (1.16, 0.12, 0.055), loc=(-1.95, -0.88, 0.52 + rib * 0.21), bevel=0.008, seg=2, mat_idx=1)
    _add_cyl_bm(bm_s, 0.022, 0.022, 0.42, seg=14, loc=(-1.95, -0.98, 0.50), rot=(0, math.pi / 2, 0), mat_idx=2)
    shutter = finalize_bmesh(bm_s, "BOSS_B08_BlastShutter_LOD0", col, [bmats["iron"], bmats["steel"], bmats["brass"]], uv_scale=1.2)

    arm_data = bpy.data.armatures.new("BOSS_B08_Choir_Rig")
    arm = bpy.data.objects.new("BOSS_B08_Choir_Rig", arm_data)
    col.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    for bn, hd, tl, par in [
        ("Root", (0, 0, 0), (0, 0, 1), None),
        ("Needle", (0, -0.868, 1.44), (0, -0.868, 1.74), "Root"),
        ("Shutter_L", (-1.95, -0.88, 2.2), (-1.95, -0.88, 0.6), "Root"),
    ]:
        b = arm_data.edit_bones.new(bn); b.head = Vector(hd); b.tail = Vector(tl)
        if par:
            b.parent = arm_data.edit_bones[par]
    bpy.ops.object.mode_set(mode="OBJECT")

    for obj, bn in ((tower_obj, "Root"), (dial_obj, "Root"), (needle, "Needle"), (shutter, "Shutter_L")):
        attach_armature_local_prop(obj, arm, bn)

    acts = []
    for cname, frames in [("Idle", 40), ("Telegraph", 40), ("PhaseChange", 50), ("Defeat", 45)]:
        a = make_slotted_action(arm, f"BOSS_B08_Choir_{cname}", 1, frames)
        key_pose_bones(arm, 1, {"Needle": (0, -52, 0)}, {"Shutter_L": (0, 0, 0)})
        key_pose_bones(arm, frames // 2, {"Needle": (0, 72, 0)}, {"Shutter_L": (0, 0, -0.78 if cname != "Idle" else -0.14)})
        key_pose_bones(arm, frames, {"Needle": (0, -52, 0)}, {"Shutter_L": (0, 0, 0)})
        acts.append(a)
    arm.location = Vector((x_pos, 0.0, 0.0))
    return {"armature": arm, "parts": [tower_obj, dial_obj, needle, shutter], "acts": acts, "height_m": 4.82}


def _attach_boss_gear(boss_id: str, col, arm: bpy.types.Object, bmats: dict) -> List[bpy.types.Object]:
    """Build signature oversized boss armor, weapons, harnesses & glowing weak points in EXACT armature-rest coords!"""
    out: List[bpy.types.Object] = []
    cb = _b(arm, "spine_02", "spine_03", "spine02")
    pb = _b(arm, "pelvis", "hips", "Hips")
    hr = _b(arm, "hand_r", "lowerarm_r")
    hl = _b(arm, "hand_l", "lowerarm_l")
    hb = _b(arm, "head", "Head")
    uar = _b(arm, "upperarm_r", "upperarm01.R")
    ual = _b(arm, "upperarm_l", "upperarm01.L")
    far = _b(arm, "lowerarm_r", "lowerarm01.R")

    if boss_id == "BOSS_B01_Conductor":
        if cb:
            c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
            bm = bmesh.new()
            # Dislodgable brass/iron shoulder pauldrons flanking exact upperarm heads!
            for bn, sx in ((ual, 1.0), (uar, -1.0)):
                if bn:
                    sh = arm.data.bones[bn].head_local
                    _add_beveled_plate(bm, (0.045, 0.19, 0.16), loc=(sh.x + sx * 0.055, sh.y, sh.z + 0.03), rot=(0, sx * 0.42, 0), bevel=0.012, seg=2, mat_idx=0)
                    _add_bolt_row(bm, [(sh.x + sx * 0.082, sh.y - 0.048, sh.z + 0.05), (sh.x + sx * 0.082, sh.y + 0.048, sh.z + 0.05)], rot=(0, math.pi / 2, 0), mat_idx=1)
            # Glowing exposed chest harness core weak point on FRONT (-Y)!
            _add_beveled_plate(bm, (0.14, 0.045, 0.16), loc=(0, c.y - 0.195, c.z + 0.14), bevel=0.010, mat_idx=2)
            _add_torus_bm(bm, 0.085, 0.012, maj_seg=22, min_seg=8, loc=(0, c.y - 0.212, c.z + 0.14), rot=(math.pi / 2, 0, 0), mat_idx=1)
            # Diagonal rail inspector harness strap
            _add_beveled_plate(bm, (0.045, 0.34, 0.38), loc=(0.06, c.y - 0.02, c.z + 0.12), rot=(0, 0.58, 0), bevel=0.006, mat_idx=1)
            obj = finalize_bmesh(bm, f"{boss_id}_Shoulders", col, [bmats["iron"], bmats["brass"], bmats["weak_orange"]])
            attach_armature_local_prop(obj, arm, cb); out.append(obj)
        if hb:
            h = arm.data.bones[hb].tail_local
            bm = bmesh.new()
            _add_cyl_bm(bm, 0.098, 0.112, 0.080, seg=24, loc=(0, h.y, h.z - 0.015), mat_idx=0)
            # Peaked visor facing -Y!
            _add_beveled_plate(bm, (0.145, 0.085, 0.014), loc=(0, h.y - 0.102, h.z - 0.050), rot=(0.18, 0, 0), bevel=0.004, mat_idx=1)
            _add_cyl_bm(bm, 0.018, 0.018, 0.014, seg=14, loc=(0, h.y - 0.098, h.z - 0.005), rot=(math.pi / 2, 0, 0), mat_idx=1)
            obj = finalize_bmesh(bm, f"{boss_id}_Cap", col, [bmats["plate_hot"], bmats["brass"]])
            attach_armature_local_prop(obj, arm, hb); out.append(obj)
        if hr:
            hp = arm.data.bones[hr].head_local
            bm = bmesh.new()
            # Glowing brass storm lantern hanging straight down (-Z) from right hand!
            _add_torus_bm(bm, 0.048, 0.008, maj_seg=16, min_seg=6, loc=(hp.x, hp.y - 0.02, hp.z - 0.04), rot=(math.pi / 2, 0, 0), mat_idx=0)
            _add_cyl_bm(bm, 0.082, 0.068, 0.05, seg=18, loc=(hp.x, hp.y - 0.02, hp.z - 0.10), mat_idx=0)
            _add_cyl_bm(bm, 0.058, 0.058, 0.16, seg=16, loc=(hp.x, hp.y - 0.02, hp.z - 0.20), mat_idx=1)
            _add_cyl_bm(bm, 0.088, 0.082, 0.06, seg=18, loc=(hp.x, hp.y - 0.02, hp.z - 0.30), mat_idx=0)
            obj = finalize_bmesh(bm, f"{boss_id}_Lantern", col, [bmats["brass"], bmats["lantern_glow"]])
            attach_armature_local_prop(obj, arm, hr); out.append(obj)
        if hl:
            lp = arm.data.bones[hl].head_local
            bm = bmesh.new()
            _add_beveled_plate(bm, (0.04, 0.18, 0.06), loc=(lp.x, lp.y - 0.07, lp.z), bevel=0.008, mat_idx=0)
            obj = finalize_bmesh(bm, f"{boss_id}_BrassPunch", col, [bmats["brass"]])
            attach_armature_local_prop(obj, arm, hl); out.append(obj)

    elif boss_id == "BOSS_B02_NetMother":
        if cb:
            c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
            bm = bmesh.new()
            # Snug draped fishing net cords hugging front (-Y) and back (+Y) shoulders
            for x0 in (-0.14, -0.04, 0.06, 0.15):
                _add_chain_strip(bm, (x0, c.y - 0.125, c.z + 0.22), (x0 - 0.02, c.y - 0.135, c.z - 0.16), 0.013, mat_idx=0)
                _add_chain_strip(bm, (x0, c.y + 0.115, c.z + 0.20), (x0 + 0.02, c.y + 0.125, c.z - 0.16), 0.013, mat_idx=0)
            # Cork floats draped tightly across collarbone/chest
            for fx, fy, fz in [(-0.13, c.y - 0.140, c.z + 0.16), (0.13, c.y - 0.140, c.z + 0.16), (0.0, c.y - 0.150, c.z + 0.02), (-0.12, c.y + 0.135, c.z + 0.14), (0.12, c.y + 0.135, c.z + 0.14)]:
                _add_cyl_bm(bm, 0.036, 0.036, 0.085, seg=14, loc=(fx, fy, fz), rot=(0, math.pi / 2, 0), mat_idx=1)
            # 2 prominent breakable glowing orange float knots resting right on shoulders!
            for sx in (-0.17, 0.17):
                _add_cyl_bm(bm, 0.048, 0.048, 0.095, seg=16, loc=(sx, c.y - 0.06, c.z + 0.21), rot=(0.25, 0, 0), mat_idx=2)
                _add_torus_bm(bm, 0.046, 0.009, maj_seg=16, min_seg=6, loc=(sx, c.y - 0.13, c.z - 0.12), mat_idx=3)
            obj = finalize_bmesh(bm, f"{boss_id}_NetAndFloats", col, [bmats["net"], bmats["cork"], bmats["weak_orange"], bmats["iron"]])
            attach_armature_local_prop(obj, arm, cb); out.append(obj)

    elif boss_id == "BOSS_B03_Usher":
        if pb:
            p = arm.data.bones[pb].head_local
            bm = bmesh.new()
            _add_torus_bm(bm, 0.185, 0.026, maj_seg=28, min_seg=10, loc=(0, p.y, p.z + 0.06), mat_idx=0)
            for sx in (-0.19, 0.19):
                _add_beveled_plate(bm, (0.075, 0.048, 0.065), loc=(sx, p.y - 0.04, p.z + 0.06), bevel=0.008, mat_idx=1)
            _add_chain_strip(bm, (-0.18, p.y + 0.04, p.z + 0.02), (-0.34, p.y + 0.36, p.z - 0.56), 0.028, mat_idx=0)
            obj = finalize_bmesh(bm, f"{boss_id}_VelvetRope", col, [bmats["velvet"], bmats["brass"]])
            attach_armature_local_prop(obj, arm, pb); out.append(obj)
        if hr:
            hp = arm.data.bones[hr].head_local
            bm = bmesh.new()
            # Tall brass-headed cane planted toward floor (-Z)
            _add_cyl_bm(bm, 0.014, 0.011, 1.02, seg=14, loc=(hp.x, hp.y - 0.03, hp.z - 0.44), mat_idx=1)
            _add_torus_bm(bm, 0.046, 0.013, maj_seg=18, min_seg=8, loc=(hp.x, hp.y - 0.03, hp.z + 0.06), rot=(math.pi / 2, 0, 0), mat_idx=0)
            obj = finalize_bmesh(bm, f"{boss_id}_Cane", col, [bmats["brass"], bmats["wood"]])
            attach_armature_local_prop(obj, arm, hr); out.append(obj)

    elif boss_id == "BOSS_B04_Rigger":
        if cb:
            c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
            bm = bmesh.new()
            for sx in (-0.20, 0.20):
                _add_cyl_bm(bm, 0.095, 0.095, 0.055, seg=22, loc=(sx, c.y - 0.08, c.z + 0.28), rot=(0, math.pi / 2, 0), mat_idx=1)
                _add_cyl_bm(bm, 0.032, 0.032, 0.11, seg=12, loc=(sx, c.y - 0.08, c.z + 0.28), rot=(0, math.pi / 2, 0), mat_idx=2)
                _add_beveled_plate(bm, (0.048, 0.36, 0.030), loc=(sx * 0.72, c.y - 0.02, c.z + 0.26), bevel=0.005, mat_idx=0)
            _add_chain_strip(bm, (0, c.y + 0.22, c.z + 0.22), (0, c.y + 0.26, c.z - 0.36), 0.030, mat_idx=0)
            obj = finalize_bmesh(bm, f"{boss_id}_HoistRig", col, [bmats["iron"], bmats["steel"], bmats["weak_orange"]])
            attach_armature_local_prop(obj, arm, cb); out.append(obj)
        if hr:
            hp = arm.data.bones[hr].head_local
            bm = bmesh.new()
            # Clevis pulley block + shank gripping the right hand + orange swivel pin weak point
            _add_beveled_plate(bm, (0.11, 0.11, 0.18), loc=(hp.x, hp.y - 0.04, hp.z - 0.06), bevel=0.014, seg=2, mat_idx=1)
            _add_cyl_bm(bm, 0.030, 0.030, 0.15, seg=14, loc=(hp.x, hp.y - 0.04, hp.z - 0.05), rot=(0, math.pi / 2, 0), mat_idx=2)
            _add_cyl_bm(bm, 0.032, 0.028, 0.11, seg=14, loc=(hp.x, hp.y - 0.04, hp.z - 0.18), mat_idx=0)
            # Swept open forged J-hook (245 deg arc with forged swelling belly and tapered point)
            cy_h, cz_h, R = hp.y - 0.165, hp.z - 0.30, 0.125
            n_arc, n_ring = 22, 12
            rings = []
            for i in range(n_arc + 1):
                t = i / n_arc
                ang = math.radians(15.0 - t * 260.0)  # t=0 meets shank rear-top, sweeps down belly, curves up front tip
                py = cy_h + R * math.cos(ang)
                pz = cz_h + R * math.sin(ang)
                r_sec = 0.025 + 0.014 * math.sin(t * math.pi * 0.85) - 0.017 * (t ** 3)
                ny = math.cos(ang)
                nz = math.sin(ang)
                ring = []
                for j in range(n_ring):
                    phi = (2.0 * math.pi * j) / n_ring
                    rx = r_sec * 0.78 * math.cos(phi)
                    rr = r_sec * 1.12 * math.sin(phi)
                    ring.append(bm.verts.new((hp.x + rx, py + ny * rr, pz + nz * rr)))
                rings.append(ring)
            for i in range(n_arc):
                r0, r1 = rings[i], rings[i + 1]
                for j in range(n_ring):
                    jn = (j + 1) % n_ring
                    f = bm.faces.new((r0[j], r0[jn], r1[jn], r1[j]))
                    f.material_index = 0
                    f.smooth = True
            f_start = bm.faces.new(rings[0][::-1]); f_start.material_index = 0
            f_tip = bm.faces.new(rings[-1]); f_tip.material_index = 1
            # Hinged spring safety latch bridging shank collar down-forward across mouth to tip
            _add_beveled_plate(bm, (0.014, 0.018, 0.175), loc=(hp.x, hp.y - 0.132, hp.z - 0.228), rot=(-1.22, 0, 0), bevel=0.003, mat_idx=1)
            obj = finalize_bmesh(bm, f"{boss_id}_CraneHook", col, [bmats["iron"], bmats["steel"], bmats["weak_orange"]])
            attach_armature_local_prop(obj, arm, hr); out.append(obj)

    elif boss_id == "BOSS_B06_Apron":
        if cb:
            c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
            bm = bmesh.new()
            # Heavy overlapping bolted blackened foundry boiler plates on FRONT (-Y)!
            for iz, zp in enumerate((-0.06, 0.10, 0.26)):
                _add_beveled_plate(bm, (0.50 - iz * 0.03, 0.048, 0.19), loc=(0, c.y - 0.250, c.z + zp), rot=(-0.08, 0, 0), bevel=0.012, seg=2, mat_idx=0)
                _add_bolt_row(bm, [(-0.18, c.y - 0.278, c.z + zp), (0.0, c.y - 0.278, c.z + zp), (0.18, c.y - 0.278, c.z + zp)], mat_idx=1)
            # Glowing orange weak-point rivet clusters on back (+Y) & flanks!
            for rx, ry, rz in [(-0.18, c.y + 0.18, c.z + 0.12), (0.18, c.y + 0.18, c.z + 0.12), (0.0, c.y + 0.20, c.z - 0.02), (-0.25, c.y - 0.06, c.z + 0.08), (0.25, c.y - 0.06, c.z + 0.08)]:
                _add_cyl_bm(bm, 0.038, 0.038, 0.055, seg=12, loc=(rx, ry, rz), rot=(math.pi / 2, 0, 0), mat_idx=2)
            obj = finalize_bmesh(bm, f"{boss_id}_FoundryPlates", col, [bmats["plate_hot"], bmats["steel"], bmats["weak_orange"]])
            attach_armature_local_prop(obj, arm, cb); out.append(obj)
        if hb:
            h = (arm.data.bones[hb].head_local + arm.data.bones[hb].tail_local) * 0.5
            bm = bmesh.new()
            _add_beveled_plate(bm, (0.24, 0.20, 0.26), loc=(0, h.y - 0.04, h.z), bevel=0.025, seg=2, mat_idx=0)
            _add_beveled_plate(bm, (0.18, 0.045, 0.036), loc=(0, h.y - 0.145, h.z + 0.03), bevel=0.005, mat_idx=1)
            obj = finalize_bmesh(bm, f"{boss_id}_WeldingVisor", col, [bmats["plate_hot"], bmats["weak_orange"]])
            attach_armature_local_prop(obj, arm, hb); out.append(obj)

    elif boss_id == "BOSS_B09_WhiteDog":
        if cb:
            c = (arm.data.bones[cb].head_local + arm.data.bones[cb].tail_local) * 0.5
            bm = bmesh.new()
            # Sleek contoured lime-green rescue webbing harness hugging torso + twin brass side D-ring clasps + compact rear battery pack
            for sx in (-0.088, 0.088):
                _add_beveled_plate(bm, (0.032, 0.125, 0.012), loc=(sx, c.y - 0.056, c.z + 0.188), rot=(0.24, 0, 0), bevel=0.003, seg=2, mat_idx=0)
                _add_beveled_plate(bm, (0.032, 0.125, 0.012), loc=(sx, c.y + 0.052, c.z + 0.188), rot=(-0.24, 0, 0), bevel=0.003, seg=2, mat_idx=0)
                _add_beveled_plate(bm, (0.032, 0.013, 0.28), loc=(sx * 0.90, c.y - 0.118, c.z + 0.045), rot=(0.04, -0.05 if sx > 0 else 0.05, 0), bevel=0.003, seg=2, mat_idx=0)
                _add_beveled_plate(bm, (0.032, 0.013, 0.27), loc=(sx * 0.88, c.y + 0.112, c.z + 0.045), rot=(-0.04, 0, 0), bevel=0.003, seg=2, mat_idx=0)
                # Side brass clasp buckles seated cleanly on ribs
                _add_beveled_plate(bm, (0.018, 0.040, 0.048), loc=(sx * 1.44, c.y - 0.005, c.z + 0.015), bevel=0.005, seg=2, mat_idx=1)
                _add_torus_bm(bm, 0.018, 0.004, maj_seg=14, min_seg=6, loc=(sx * 1.56, c.y - 0.005, c.z + 0.015), rot=(0, math.pi / 2, 0), mat_idx=1)
            # Sternum chest strap + snug waist rescue belt + compact rear chalk-filter canister
            _add_beveled_plate(bm, (0.18, 0.014, 0.026), loc=(0, c.y - 0.128, c.z + 0.075), bevel=0.003, seg=2, mat_idx=0)
            _add_torus_bm(bm, 0.132, 0.011, maj_seg=28, min_seg=8, loc=(0, c.y - 0.005, c.z - 0.068), rot=(0.04, 0, 0), mat_idx=0)
            _add_beveled_plate(bm, (0.13, 0.068, 0.18), loc=(0, c.y + 0.145, c.z + 0.055), bevel=0.012, seg=2, mat_idx=2)
            _add_cyl_bm(bm, 0.016, 0.016, 0.08, seg=10, loc=(0.038, c.y + 0.182, c.z + 0.11), mat_idx=3)
            obj = finalize_bmesh(bm, f"{boss_id}_LimeHarness", col, [bmats["lime"], bmats["brass"], bmats["iron"], bmats["weak_orange"]])
            attach_armature_local_prop(obj, arm, cb); out.append(obj)
        if hb:
            h = (arm.data.bones[hb].head_local + arm.data.bones[hb].tail_local) * 0.5
            bm = bmesh.new()
            # Tight elastic brow band seated right around forehead/skull (NO floating halo!)
            _add_torus_bm(bm, 0.080, 0.007, maj_seg=28, min_seg=8, loc=(0, h.y - 0.008, h.z + 0.032), rot=(0.12, 0, 0), mat_idx=0)
            _add_beveled_plate(bm, (0.052, 0.030, 0.034), loc=(0, h.y - 0.088, h.z + 0.032), rot=(0.10, 0, 0), bevel=0.006, seg=2, mat_idx=2)
            _add_cyl_bm(bm, 0.016, 0.014, 0.016, seg=16, loc=(0, h.y - 0.102, h.z + 0.032), rot=(math.pi / 2 + 0.10, 0, 0), mat_idx=1)
            _add_beveled_plate(bm, (0.046, 0.022, 0.030), loc=(0, h.y + 0.072, h.z + 0.036), bevel=0.005, seg=2, mat_idx=2)
            obj = finalize_bmesh(bm, f"{boss_id}_Headlamp", col, [bmats["lime"], bmats["lantern_glow"], bmats["iron"]])
            attach_armature_local_prop(obj, arm, hb); out.append(obj)

    elif boss_id == "BOSS_B10_WaxKeeper":
        if far:
            b = arm.data.bones[far]
            pos = b.head_local.lerp(b.tail_local, 0.78)
            rot_e = _bone_align_rot(b.head_local, b.tail_local)
            bm = bmesh.new()
            # Snug crimson braided sleeve cuff hugging wrist/forearm + brass seal buckle (NO giant floating donut!)
            _add_cyl_bm(bm, 0.048, 0.053, 0.072, seg=22, loc=pos, rot=rot_e, mat_idx=0)
            _add_beveled_plate(bm, (0.024, 0.032, 0.040), loc=(pos.x - 0.046, pos.y, pos.z), bevel=0.004, seg=2, mat_idx=1)
            obj = finalize_bmesh(bm, f"{boss_id}_RedCuff", col, [bmats["red_cuff"], bmats["brass"]])
            attach_armature_local_prop(obj, arm, far); out.append(obj)
        if hr:
            hp = arm.data.bones[hr].head_local
            bm = bmesh.new()
            # Authentic heavy turned-hardwood & brass notary customs wax stamp (grip seated straight through hand!)
            _add_cyl_bm(bm, 0.017, 0.022, 0.24, seg=16, loc=(hp.x, hp.y - 0.06, hp.z - 0.03), rot=(math.pi / 2 + 0.12, 0, 0), mat_idx=1)
            _add_cyl_bm(bm, 0.028, 0.024, 0.035, seg=16, loc=(hp.x, hp.y - 0.16, hp.z - 0.042), rot=(math.pi / 2 + 0.12, 0, 0), mat_idx=2)
            _add_cyl_bm(bm, 0.068, 0.058, 0.048, seg=8, loc=(hp.x, hp.y - 0.20, hp.z - 0.048), rot=(math.pi / 2 + 0.12, 0, 0), mat_idx=2)
            _add_cyl_bm(bm, 0.064, 0.064, 0.014, seg=8, loc=(hp.x, hp.y - 0.228, hp.z - 0.052), rot=(math.pi / 2 + 0.12, 0, 0), mat_idx=0)
            obj = finalize_bmesh(bm, f"{boss_id}_StampPaddle", col, [bmats["wax_crimson"], bmats["wood"], bmats["brass"]])
            attach_armature_local_prop(obj, arm, hr); out.append(obj)
        if hb:
            h = arm.data.bones[hb].tail_local
            bm = bmesh.new()
            # Fitted dark navy wool peaked customs cap lowered onto skull crown + brass crest badge + glossy curved brim
            _add_cyl_bm(bm, 0.104, 0.120, 0.072, seg=28, loc=(0, h.y + 0.008, h.z - 0.042), rot=(0.06, 0, 0), mat_idx=0)
            _add_cyl_bm(bm, 0.122, 0.114, 0.024, seg=28, loc=(0, h.y + 0.006, h.z - 0.066), rot=(0.06, 0, 0), mat_idx=2)
            _add_beveled_plate(bm, (0.175, 0.108, 0.016), loc=(0, h.y - 0.102, h.z - 0.074), rot=(0.24, 0, 0), bevel=0.006, seg=2, mat_idx=1)
            _add_beveled_plate(bm, (0.036, 0.014, 0.034), loc=(0, h.y - 0.114, h.z - 0.034), bevel=0.003, seg=2, mat_idx=2)
            obj = finalize_bmesh(bm, f"{boss_id}_CustomsCap", col, [bmats["dark_wool"], bmats["iron"], bmats["brass"]])
            attach_armature_local_prop(obj, arm, hb); out.append(obj)
    return out


def _build_arena_props(boss_id: str, col, bmats: dict, x_pos: float) -> List[bpy.types.Object]:
    """Place grounded arena signature props behind every boss (all 10 boss kits!)."""
    objs: List[bpy.types.Object] = []
    ay = 2.5
    bm = bmesh.new()
    ml = [bmats["iron"], bmats["steel"], bmats["brass"], bmats["wood"], bmats["concrete"], bmats["weak_orange"], bmats["rope"], bmats["chalk"], bmats["lime"], bmats["velvet"]]

    if boss_id == "BOSS_B01_Conductor":
        for sx in (-1.1, 1.1):
            for sy in (-0.8, 0.8):
                _add_beveled_plate(bm, (0.08, 0.08, 2.2), loc=(sx, sy, 1.1), mat_idx=2)
        for bx in (-0.8, -0.4, 0.0, 0.4, 0.8):
            _add_cyl_bm(bm, 0.018, 0.018, 2.1, seg=8, loc=(bx, 0.8, 1.1), mat_idx=2)
        _add_beveled_plate(bm, (2.3, 1.7, 0.08), loc=(0, 0, 2.22), mat_idx=0)
        _add_beveled_plate(bm, (2.3, 1.7, 0.08), loc=(0, 0, 0.04), mat_idx=0)
        _add_beveled_plate(bm, (2.28, 0.07, 0.07), loc=(0, 0.8, 0.14), mat_idx=2)
        objs.append(finalize_bmesh(bm, "ARENA_B01_LuggageCage", col, ml))
        objs[-1].location = (x_pos, ay, 0)
        objs.extend(import_cc0_model("Lantern_01", col, scale=1.2, location=(x_pos - 1.2, 0.4, 0)))
    elif boss_id == "BOSS_B02_NetMother":
        _add_beveled_plate(bm, (2.6, 1.6, 0.35), loc=(0, 0, 0.175), mat_idx=3)
        objs.append(finalize_bmesh(bm, "ARENA_B02_Pontoon", col, ml))
        objs[-1].location = (x_pos, ay, 0)
        objs.extend(import_cc0_model("lifebuoy", col, scale=1.0, location=(x_pos + 0.65, ay, 0.40), rotation=(0.0, 0.0, 0.3)))
    elif boss_id == "BOSS_B03_Usher":
        for sx in (-0.9, 0.9):
            _add_cyl_bm(bm, 0.14, 0.14, 0.05, seg=18, loc=(sx, 0, 0.025), mat_idx=2)
            _add_cyl_bm(bm, 0.024, 0.024, 0.96, seg=12, loc=(sx, 0, 0.50), mat_idx=2)
        _add_chain_strip(bm, (-0.9, 0, 0.88), (0.0, 0, 0.72), 0.026, mat_idx=9)
        _add_chain_strip(bm, (0.0, 0, 0.72), (0.9, 0, 0.88), 0.026, mat_idx=9)
        objs.append(finalize_bmesh(bm, "ARENA_B03_StanchionRail", col, ml))
        objs[-1].location = (x_pos, ay - 0.6, 0)
    elif boss_id == "BOSS_B04_Rigger":
        _add_beveled_plate(bm, (1.2, 0.9, 1.1), loc=(0, 0, 0.55), mat_idx=4)
        _add_beveled_plate(bm, (1.26, 0.96, 0.08), loc=(0, 0, 1.05), mat_idx=5)
        objs.append(finalize_bmesh(bm, "ARENA_B04_Counterweight", col, ml))
        objs[-1].location = (x_pos + 1.0, ay, 0)
    elif boss_id == "BOSS_B05_Bathers":
        # Pool lifeguard chair + stainless ladder + floor standpipe brass drain valve!
        for sx in (-0.42, 0.42):
            for sy in (-0.42, 0.42):
                _add_beveled_plate(bm, (0.06, 0.06, 1.65), loc=(sx - 1.5, sy, 0.825), rot=(0.06 * (1 if sy > 0 else -1), 0, 0), mat_idx=3)
        _add_beveled_plate(bm, (0.96, 0.92, 0.08), loc=(-1.5, 0, 1.68), mat_idx=3)
        _add_beveled_plate(bm, (0.72, 0.12, 0.48), loc=(-1.5, 0.36, 1.96), mat_idx=3)
        for lx in (1.15, 1.75):
            _add_cyl_bm(bm, 0.025, 0.025, 1.4, seg=10, loc=(lx, 0.0, 0.70), mat_idx=1)
        for rz in (0.28, 0.62, 0.96):
            _add_cyl_bm(bm, 0.02, 0.02, 0.60, seg=10, loc=(1.45, 0.0, rz), rot=(0, math.pi / 2, 0), mat_idx=1)
        # Connected standpipe + brass drain valve wheel on pool deck
        _add_cyl_bm(bm, 0.05, 0.05, 1.0, seg=12, loc=(0.45, 0.0, 0.50), mat_idx=0)
        _add_torus_bm(bm, 0.16, 0.020, maj_seg=20, min_seg=8, loc=(0.45, -0.10, 0.92), rot=(math.pi / 2, 0, 0), mat_idx=2)
        _add_beveled_plate(bm, (0.30, 0.02, 0.03), loc=(0.45, -0.10, 0.92), mat_idx=2)
        _add_beveled_plate(bm, (0.03, 0.02, 0.30), loc=(0.45, -0.10, 0.92), mat_idx=2)
        objs.append(finalize_bmesh(bm, "ARENA_B05_PoolKit", col, ml))
        objs[-1].location = (x_pos, ay, 0)
    elif boss_id == "BOSS_B06_Apron":
        # Quench grate positioned cleanly behind boss (zero ankle clipping!) + coolant standpipes with spoked iron valves!
        _add_beveled_plate(bm, (2.2, 1.6, 0.08), loc=(0, 0, 0.04), mat_idx=0)
        for gx in (-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9):
            _add_beveled_plate(bm, (0.06, 1.5, 0.10), loc=(gx, 0, 0.06), mat_idx=1)
        for px in (-1.2, 1.2):
            _add_cyl_bm(bm, 0.08, 0.08, 2.4, seg=14, loc=(px, 0.2, 1.2), mat_idx=1)
            _add_torus_bm(bm, 0.15, 0.02, maj_seg=18, min_seg=6, loc=(px, 0.06, 1.35), rot=(math.pi / 2, 0, 0), mat_idx=2)
            _add_beveled_plate(bm, (0.28, 0.02, 0.03), loc=(px, 0.06, 1.35), mat_idx=2)
            _add_beveled_plate(bm, (0.03, 0.02, 0.28), loc=(px, 0.06, 1.35), mat_idx=2)
        objs.append(finalize_bmesh(bm, "ARENA_B06_QuenchGrate", col, ml))
        objs[-1].location = (x_pos, ay, 0)
    elif boss_id == "BOSS_B07_Coupled":
        # Timber rail sleepers + twin steel rails + steel catch-hook post positioned cleanly behind duo (zero boot clipping!)
        for sy in (-0.8, 0.0, 0.8, 1.6, 2.4):
            _add_beveled_plate(bm, (2.4, 0.22, 0.12), loc=(0, sy, 0.06), mat_idx=3)
        for rx in (-0.72, 0.72):
            _add_beveled_plate(bm, (0.09, 3.6, 0.14), loc=(rx, 0.8, 0.19), mat_idx=1)
        _add_cyl_bm(bm, 0.08, 0.07, 1.9, seg=12, loc=(1.45, 0.8, 0.95), mat_idx=0)
        _add_beveled_plate(bm, (0.36, 0.06, 0.06), loc=(1.28, 0.8, 1.55), mat_idx=1)
        _add_torus_bm(bm, 0.11, 0.024, maj_seg=18, min_seg=8, loc=(1.10, 0.8, 1.55), rot=(0, math.pi / 2, 0), mat_idx=2)
        objs.append(finalize_bmesh(bm, "ARENA_B07_RailCatchKit", col, ml))
        objs[-1].location = (x_pos, ay, 0)
    elif boss_id == "BOSS_B08_Choir":
        bm.free()
        objs.extend(import_cc0_model("power_box_01", col, scale=1.1, location=(x_pos - 3.8, -0.4, 0)))
        objs.extend(import_cc0_model("metal_toolbox", col, scale=1.2, location=(x_pos + 3.6, -0.6, 0)))
        return [o for o in objs if o]
    elif boss_id == "BOSS_B09_WhiteDog":
        # Braced steel chalk V-hopper offset right-rear so back.png camera sees the boss clearly!
        hx_o = -1.25
        for lx in (hx_o - 0.68, hx_o + 0.68):
            for ly in (-0.42, 0.42):
                _add_beveled_plate(bm, (0.06, 0.06, 0.72), loc=(lx, ly, 0.36), bevel=0.006, seg=2, mat_idx=0)
            _add_beveled_plate(bm, (0.05, 0.92, 0.05), loc=(lx, 0, 0.32), bevel=0.005, seg=2, mat_idx=0)
        # Tapered V-hopper bin (top wide, bottom chute narrow) + white chalk fill mound + lime safety lip
        _add_beveled_plate(bm, (1.52, 0.96, 0.56), loc=(hx_o, 0, 0.98), bevel=0.025, seg=2, mat_idx=1)
        _add_beveled_plate(bm, (0.64, 0.52, 0.38), loc=(hx_o, 0, 0.56), bevel=0.018, seg=2, mat_idx=0)
        _add_beveled_plate(bm, (1.60, 1.04, 0.09), loc=(hx_o, 0, 1.28), bevel=0.012, seg=2, mat_idx=8)
        _add_cyl_bm(bm, 0.38, 0.64, 0.24, seg=18, loc=(hx_o, 0, 1.38), mat_idx=7)
        # Kennel wire grille frame + top/mid rails
        for gx in (0.35, 0.65, 0.95, 1.25, 1.55):
            _add_cyl_bm(bm, 0.016, 0.016, 1.72, seg=8, loc=(gx, 0.25, 0.86), mat_idx=0)
        for gz in (0.08, 0.88, 1.72):
            _add_beveled_plate(bm, (1.32, 0.08, 0.06), loc=(0.95, 0.25, gz), bevel=0.006, seg=2, mat_idx=0)
        # Low steel-framed roller conveyor anchored to ground
        for lx in (-0.30, 0.90):
            _add_beveled_plate(bm, (0.06, 0.06, 0.28), loc=(lx, -0.52, 0.14), bevel=0.005, seg=2, mat_idx=0)
            _add_beveled_plate(bm, (0.06, 0.06, 0.28), loc=(lx, -1.04, 0.14), bevel=0.005, seg=2, mat_idx=0)
        _add_beveled_plate(bm, (1.32, 0.05, 0.07), loc=(0.30, -0.52, 0.28), bevel=0.005, seg=2, mat_idx=0)
        _add_beveled_plate(bm, (1.32, 0.05, 0.07), loc=(0.30, -1.04, 0.28), bevel=0.005, seg=2, mat_idx=0)
        for rx in (-0.20, 0.02, 0.24, 0.46, 0.68, 0.88):
            _add_cyl_bm(bm, 0.045, 0.045, 0.50, seg=14, loc=(rx, -0.78, 0.30), rot=(math.pi / 2, 0, 0), mat_idx=1)
        objs.append(finalize_bmesh(bm, "ARENA_B09_ChalkHopperKit", col, ml))
        objs[-1].location = (x_pos + 2.6, ay + 0.25, 0)
    elif boss_id == "BOSS_B10_WaxKeeper":
        bm.free()
        objs.extend(import_cc0_model("wooden_crate_01", col, scale=1.0, location=(x_pos - 1.25, ay - 0.15, 0)))
        objs.extend(import_cc0_model("barrel_03", col, scale=1.0, location=(x_pos + 1.30, ay - 0.15, 0)))
        return [o for o in objs if o]
    else:
        bm.free()
        return []
    return [o for o in objs if o]


BOSS_SPECS = [
    ("BOSS_B01_Conductor", "walker", 1.0, 0.62, 0.68, 0.58, 0.64, "old_caucasian_male", [("male_elegantsuit01", (0.14, 0.18, 0.25), 0.18)], ("shoes06", (0.09, 0.08, 0.08)), ("short01", (0.28, 0.27, 0.26)), 1101),
    ("BOSS_B02_NetMother", "wader", 0.0, 0.68, 0.58, 0.80, 0.56, "old_asian_female", [("female_elegantsuit01", (0.16, 0.24, 0.22), 0.55)], ("shoes03", (0.10, 0.10, 0.09)), ("long01", (0.08, 0.08, 0.08)), 1202),
    ("BOSS_B03_Usher", "walker", 1.0, 0.58, 0.36, 0.24, 0.66, "middleage_caucasian_male", [("male_elegantsuit01", (0.36, 0.09, 0.11), 0.08)], ("shoes04", (0.08, 0.07, 0.07)), ("short02", (0.14, 0.12, 0.10)), 1303),
    ("BOSS_B04_Rigger", "brute", 1.0, 0.48, 0.96, 0.82, 0.72, "middleage_african_male", [("male_worksuit01", (0.24, 0.23, 0.21), 0.14)], ("shoes05", (0.12, 0.10, 0.08)), None, 1404),
    ("BOSS_B05_Bathers", "multi_3", 0.0, 0.40, 0.55, 0.45, 0.48, "middleage_caucasian_female", [("female_sportsuit01", (0.14, 0.28, 0.32), 0.58)], None, ("bob01", (0.08, 0.07, 0.06)), 1505),
    ("BOSS_B06_Apron", "brute", 1.0, 0.54, 0.98, 0.92, 0.76, "old_african_male", [("male_worksuit01", (0.16, 0.16, 0.17), 0.06)], ("shoes05", (0.09, 0.08, 0.08)), None, 1606),
    ("BOSS_B07_Coupled", "multi_2", 1.0, 0.46, 0.65, 0.52, 0.56, "middleage_asian_male", [("male_worksuit01", (0.58, 0.26, 0.10), 0.18)], ("shoes03", (0.12, 0.10, 0.09)), ("short03", (0.07, 0.06, 0.06)), 1707),
    ("BOSS_B08_Choir", "tower", 0, 0, 0, 0, 0, "", [], None, None, 1808),
    ("BOSS_B09_WhiteDog", "clinger", 0.0, 0.46, 0.66, 0.36, 0.52, "middleage_caucasian_female", [("female_casualsuit01", (0.28, 0.30, 0.26), 0.26)], ("shoes05", (0.14, 0.13, 0.12)), ("short04", (0.45, 0.44, 0.40)), 1909),
    ("BOSS_B10_WaxKeeper", "walker", 1.0, 0.64, 0.58, 0.72, 0.58, "old_asian_male", [("male_elegantsuit01", (0.11, 0.14, 0.19), 0.26)], ("shoes06", (0.09, 0.08, 0.08)), ("short01", (0.26, 0.25, 0.24)), 2010),
]


def main() -> int:
    only_ids = None
    no_video = "--no-video" in sys.argv
    if "--only" in sys.argv:
        idx = sys.argv.index("--only")
        only_ids = set(sys.argv[idx + 1].split(","))

    clear_scene()
    root_col = get_or_create_collection("Phase5_Bosses")
    bmats = _boss_mats()

    selected = [s for s in BOSS_SPECS if (only_ids is None or s[0] in only_ids)]
    spacing = 4.6
    start_x = -0.5 * spacing * (len(selected) - 1)
    results = []

    for i, (bid, style, g, age, mus, wt, ht, sk, cl, sh, hr, sd) in enumerate(selected):
        xp = start_x + i * spacing
        bcol = get_or_create_collection(bid, root_col)
        lod_col = get_or_create_collection(f"{bid}_LODs", bcol)
        print(f"\n=== Building Boss {bid} ({i+1}/{len(selected)}) ===")

        hm = 1.85
        basemesh_ref = None
        if style == "tower":
            res = _build_b08_choir_tower(bcol, bmats, xp)
            all_parts = res["parts"]
            arm = res["armature"]
            acts = res["acts"]
            hm = res["height_m"]
            basemesh_ref = all_parts[0]
        elif style in ("multi_3", "multi_2"):
            n_bodies = 3 if style == "multi_3" else 2
            all_parts = []
            arm = None
            acts = []
            tether_pts = []
            b_hairs = [("bob01", (0.08, 0.07, 0.06)), ("short02", (0.18, 0.14, 0.11)), ("ponytail01", (0.05, 0.05, 0.05))] if style == "multi_3" else [("short03", (0.07, 0.06, 0.06)), ("short01", (0.20, 0.18, 0.16))]
            b_skins = ["middleage_caucasian_female", "old_asian_female", "young_african_female"] if style == "multi_3" else ["middleage_asian_male", "old_caucasian_male"]
            b_tints = [(0.14, 0.28, 0.32), (0.18, 0.22, 0.30), (0.12, 0.24, 0.22)] if style == "multi_3" else [(0.58, 0.26, 0.10), (0.44, 0.22, 0.12)]
            for k in range(n_bodies):
                off_x = (k - 0.5 * (n_bodies - 1)) * 1.05
                c = create_infected_character(
                    asset_id=f"{bid}_B{k+1}", col=bcol,
                    gender=1.0 if (k == 1 and n_bodies == 2) else g,
                    age=age + 0.08 * k, muscle=mus + 0.06 * k, weight=wt + 0.08 * k, height=ht - 0.04 * k,
                    skin_name=b_skins[k % len(b_skins)],
                    clothes=[(cl[0][0], b_tints[k % len(b_tints)], cl[0][2])],
                    shoes=sh, hair=b_hairs[k % len(b_hairs)],
                    pallor_rgb=(0.44, 0.50, 0.46) if style == "multi_3" else (0.48, 0.46, 0.40),
                    wet_skin=0.65 if style == "multi_3" else 0.14,
                    subdiv_levels=0, location=(xp + off_x, 0.20 * (k % 2), 0.0), seed=sd + k * 19,
                )
                all_parts.extend(c["parts"])
                if arm is None:
                    arm = c["armature"]
                    basemesh_ref = c["basemesh"]
                hm = max(hm, float(c.get("height_m", 1.75)))
                acts.extend(_author_boss_clips(c["armature"], f"{bid}_B{k+1}", style="wader" if style == "multi_3" else "walker"))
                tether_pts.append((xp + off_x, 0.20 * (k % 2), float(c.get("height_m", 1.75)) * 0.53))
            bm_t = bmesh.new()
            for j in range(len(tether_pts) - 1):
                _add_chain_strip(bm_t, tether_pts[j], tether_pts[j + 1], 0.024, mat_idx=0)
            for tx, ty, tz in tether_pts:
                # Realistic waist shackle band + small glowing orange breakable pin (no boxy billboard over chest!)
                _add_torus_bm(bm_t, 0.165, 0.018, maj_seg=24, min_seg=8, loc=(tx, ty, tz), mat_idx=0)
                _add_cyl_bm(bm_t, 0.036, 0.036, 0.075, seg=14, loc=(tx, ty - 0.185, tz), rot=(math.pi / 2, 0, 0), mat_idx=1)
            tether_obj = finalize_bmesh(bm_t, f"{bid}_TetherWeakPoints_LOD0", bcol, [bmats["steel"], bmats["weak_orange"]])
            all_parts.append(tether_obj)
        else:
            c = create_infected_character(
                asset_id=bid, col=bcol, gender=g, age=age, muscle=mus, weight=wt, height=ht,
                skin_name=sk, clothes=cl, shoes=sh, hair=hr,
                pallor_rgb=(0.45, 0.44, 0.39), wet_skin=0.58 if "NetMother" in bid else 0.12,
                subdiv_levels=1, location=(xp, 0.0, 0.0), seed=sd,
            )
            arm = c["armature"]
            basemesh_ref = c["basemesh"]
            hm = float(c.get("height_m", 1.85))
            all_parts = list(c["parts"])
            all_parts.extend(_attach_boss_gear(bid, bcol, arm, bmats))
            acts = _author_boss_clips(arm, bid, style=style)

        # LOD1-3 + UCX collision hull
        if basemesh_ref is not None:
            make_lod_decimated(basemesh_ref, 0.45, f"{bid}_LOD1", lod_col)
            make_lod_decimated(basemesh_ref, 0.20, f"{bid}_LOD2", lod_col)
            make_lod_decimated(basemesh_ref, 0.08, f"{bid}_LOD3", lod_col)
        make_ucx_box(all_parts, f"UCX_{bid}", lod_col)

        # Grounded arena signature props behind boss (excluded from isolated GLB!)
        arena_objs = _build_arena_props(bid, bcol, bmats, xp)

        mv = validate_mesh(all_parts, min_tris=12_000, max_tris=280_000, require_lods=True, lod_prefix=bid, max_non_manifold_hard=99999, max_dup_verts_hard=99999)
        tv = validate_textures(all_parts, require_image_textures=True)
        glb = EXPORTS_DIR / f"p5_{bid.lower()}.glb"
        if style not in ("multi_3", "multi_2"):
            export_isolated_glb(all_parts, arm, bid, glb)
            ev = validate_export(glb, expected_clips=("Idle", "Telegraph", "Defeat") if style == "tower" else ("Idle", "Attack", "Telegraph", "Death"), asset_prefix=bid, min_embedded_images=2)
        else:
            export_isolated_glb(all_parts, None, "", glb)
            ev = validate_export(glb, min_embedded_images=2)

        # Strictly reset pose & Idle frame 1 after GLB export!
        if style not in ("multi_3", "multi_2") and arm is not None:
            _reset_pose(arm)
            idle_act = next((a for a in acts if a.name.endswith("_Idle")), acts[0])
            arm.animation_data.action = idle_act
            if hasattr(arm.animation_data, "action_slot") and hasattr(idle_act, "slots") and len(idle_act.slots) > 0:
                arm.animation_data.action_slot = idle_act.slots[0]
            bpy.context.scene.frame_set(1)
            bpy.context.view_layer.update()

        # Solo renders with sibling collections hidden!
        sib_hidden = []
        for sc in root_col.children:
            if sc is not bcol and not sc.hide_render:
                sc.hide_render = True
                sib_hidden.append(sc)
        try:
            out_dir = RENDERS_DIR / "phase5_bosses" / bid
            setup_lookdev("overcast", add_floor=True, floor_mat_kind="concrete", floor_size=140.0)
            if style == "tower":
                dist, tgt_z = 9.6, 2.40
            elif style in ("multi_3", "multi_2"):
                dist, tgt_z = 5.4, hm * 0.50
            else:
                dist, tgt_z = hm * 2.15, hm * 0.52
            render_view(out_dir / "three_quarter.png", (xp + dist * 0.62, -dist * 0.88, tgt_z + 0.42), (xp, 0.25, tgt_z), 896, 768, samples=22, lens_mm=44)
            render_view(out_dir / "front.png", (xp, -dist * 1.05, tgt_z + 0.14), (xp, 0.2, tgt_z), 768, 768, samples=18, lens_mm=44)
            render_view(out_dir / "back.png", (xp, dist * 1.08, tgt_z + 0.14), (xp, 0.0, tgt_z), 768, 768, samples=16, lens_mm=44)
            if bid == "BOSS_B01_Conductor":
                head_b = arm.data.bones.get("head")
                hz = (arm.matrix_world @ ((head_b.head_local + head_b.tail_local) * 0.5)).z if head_b else hm * 0.9
                render_view(out_dir / "closeup_head.png", (xp + 0.24, -0.86, hz - 0.02), (xp, -0.02, hz - 0.06), 640, 640, samples=20, lens_mm=52)
                render_wireframe_sheet(out_dir / "wireframe.png", all_parts, (xp + dist * 0.60, -dist * 0.85, tgt_z + 0.35), (xp, 0.1, tgt_z), 768, 768, lens_mm=44)
                render_uv_layout_png([basemesh_ref], out_dir / "uv_layout.png", 1024)
                for lk in ("cold_dawn", "sodium_dusk", "moonlit_rain"):
                    setup_lookdev(lk, add_floor=True, floor_mat_kind="concrete", floor_size=140.0)
                    render_view(out_dir / f"look_{lk}.png", (xp + dist * 0.62, -dist * 0.88, tgt_z + 0.42), (xp, 0.25, tgt_z), 768, 576, samples=16, lens_mm=44)
                setup_lookdev("overcast", add_floor=True, floor_mat_kind="concrete", floor_size=140.0)
                if not no_video:
                    tel_act = next((a for a in acts if a.name.endswith("_Telegraph")), acts[0])
                    render_action_video(arm, tel_act, out_dir / "boss_b01_telegraph.mp4", (xp + dist * 0.65, -dist * 0.85, tgt_z + 0.35), (xp, 0.0, tgt_z), 640, 480, samples=8, frame_step=3)
        finally:
            for sc in sib_hidden:
                sc.hide_render = False

        results.append({
            "id": bid, "tris": mv["total_tris"], "height_m": round(hm, 2),
            "tex_pass": tv["pass"], "exp_pass": ev["pass"],
            "arena_props": len(arena_objs), "glb": glb.name,
        })
        print(f"[DONE] {bid}: ht={hm:.2f}m, tris={mv['total_tris']}, tex={tv['pass']}, exp={ev['pass']}")

    if len(selected) > 1 and only_ids is None:
        setup_lookdev("overcast", add_floor=True, floor_mat_kind="concrete", floor_size=180.0)
        ldir = RENDERS_DIR / "phase5_bosses" / "_lineup"
        render_view(ldir / "bosses_10_lineup.png", (0.0, -33.0, 3.6), (0.0, 0.0, 1.3), 1920, 720, samples=24, lens_mm=34)
        render_silhouette_sheet(ldir / "bosses_10_silhouette_black.png", (0.0, -33.0, 2.2), (0.0, 0.0, 1.3), 1920, 680, samples=14, lens_mm=34)

    tag = "batch" if only_ids else "10_master"
    save_blend(MASTERS_DIR / f"p5_bosses_{tag}.blend")
    write_manifest(MANIFESTS_DIR / f"p5_bosses_{tag}.json", {"bosses": results})
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
