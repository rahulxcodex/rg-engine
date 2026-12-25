"""Image-backed PBR material library for Phase 7 & 8 (glTF 2.0 export safe!).

Every material wires real ShaderNodeTexImage maps (CC0 ambientCG scans + custom generated
botanical alpha-cutouts, signage, animal coats, feathers & scales) directly into
Principled BSDF v2 so ZERO surface detail is lost on GLB export!
"""

from __future__ import annotations

from pathlib import Path
from typing import Dict, Optional, Tuple

import bpy

from .p78_geom import CC0_DIR, TEX_DIR, ensure_node_tree


def _srgb_lin(hex_color: int) -> Tuple[float, float, float, float]:
    vals = [((hex_color >> s) & 0xFF) / 255.0 for s in (16, 8, 0)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in vals]
    return (lin[0], lin[1], lin[2], 1.0)


def _load_img(path: Path, colorspace: str = "sRGB") -> Optional[bpy.types.Image]:
    if not path.exists():
        return None
    for im in bpy.data.images:
        if im.filepath and Path(bpy.path.abspath(im.filepath)).resolve() == path.resolve():
            im.colorspace_settings.name = colorspace
            return im
    im = bpy.data.images.load(str(path), check_existing=True)
    im.colorspace_settings.name = colorspace
    return im


def _find_map(folder: Path, prefix: str) -> Optional[Path]:
    for ext in ("png", "jpg", "jpeg"):
        p = folder / f"{prefix}.{ext}"
        if p.exists():
            return p
    return None


def make_cc0_pbr(
    name: str,
    slot: str,
    tint_hex: Optional[int] = None,
    tint_mix: float = 0.0,
    uv_scale: Tuple[float, float] = (1.0, 1.0),
    rough_mult: float = 1.0,
    metallic_val: float = 0.0,
    normal_strength: float = 1.0,
    wet: float = 0.0,
    coat: float = 0.0,
    sheen: float = 0.0,
    subsurface: float = 0.0,
    use_box_proj: bool = False,
) -> bpy.types.Material:
    """Create a glTF-exportable PBR material driven by CC0 ambientCG image maps."""
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing

    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()

    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (700, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (320, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tc = nodes.new("ShaderNodeTexCoord")
    tc.location = (-900, 0)
    mapping = nodes.new("ShaderNodeMapping")
    mapping.location = (-700, 0)
    mapping.inputs["Scale"].default_value = (uv_scale[0], uv_scale[1], 1.0)
    links.new(tc.outputs["UV"], mapping.inputs["Vector"])

    folder = CC0_DIR / slot
    p_col = _find_map(folder, "color")
    p_nrm = _find_map(folder, "normal")
    p_rgh = _find_map(folder, "roughness")
    p_ao = _find_map(folder, "ao")
    p_met = _find_map(folder, "metallic")

    # Base color
    col_out = None
    if p_col:
        tex_c = nodes.new("ShaderNodeTexImage")
        tex_c.location = (-420, 260)
        tex_c.image = _load_img(p_col, "sRGB")
        links.new(mapping.outputs["Vector"], tex_c.inputs["Vector"])
        col_out = tex_c.outputs["Color"]
    else:
        bsdf.inputs["Base Color"].default_value = _srgb_lin(tint_hex or 0x777777)

    # Optional tint multiply/mix for architectural color variation while keeping real scan detail
    if col_out is not None and (tint_hex is not None and tint_mix > 0.01):
        mix_t = nodes.new("ShaderNodeMix")
        mix_t.data_type = "RGBA"
        mix_t.blend_type = "MULTIPLY"
        mix_t.inputs["Factor"].default_value = tint_mix
        mix_t.inputs["B"].default_value = _srgb_lin(tint_hex)
        mix_t.location = (-120, 280)
        links.new(col_out, mix_t.inputs["A"])
        col_out = mix_t.outputs["Result"]

    # Darken slightly when wet (physically realistic porous darkening!)
    if col_out is not None and wet > 0.02:
        mix_w = nodes.new("ShaderNodeMix")
        mix_w.data_type = "RGBA"
        mix_w.blend_type = "MULTIPLY"
        mix_w.inputs["Factor"].default_value = min(0.85, wet * 0.65)
        d = 0.56
        mix_w.inputs["B"].default_value = (d, d, d * 1.04, 1.0)
        mix_w.location = (40, 280)
        links.new(col_out, mix_w.inputs["A"])
        col_out = mix_w.outputs["Result"]

    # Multiply baked AO map into Base Color? For glTF, Blender's exporter recognizes AO only if wired cleanly
    # into a glTF Settings node or multiplied safely; keep Base Color clean & attach AO subtly for Cycles lookdev.
    if col_out is not None and p_ao:
        tex_ao = nodes.new("ShaderNodeTexImage")
        tex_ao.location = (-420, 480)
        tex_ao.image = _load_img(p_ao, "Non-Color")
        links.new(mapping.outputs["Vector"], tex_ao.inputs["Vector"])
        mix_ao = nodes.new("ShaderNodeMix")
        mix_ao.data_type = "RGBA"
        mix_ao.blend_type = "MULTIPLY"
        mix_ao.inputs["Factor"].default_value = 0.45
        mix_ao.location = (140, 320)
        links.new(col_out, mix_ao.inputs["A"])
        links.new(tex_ao.outputs["Color"], mix_ao.inputs["B"])
        col_out = mix_ao.outputs["Result"]

    if col_out is not None:
        links.new(col_out, bsdf.inputs["Base Color"])

    # Roughness
    eff_rgh_mult = max(0.18, rough_mult * (1.0 - 0.58 * wet))
    if p_rgh:
        tex_r = nodes.new("ShaderNodeTexImage")
        tex_r.location = (-420, -20)
        tex_r.image = _load_img(p_rgh, "Non-Color")
        links.new(mapping.outputs["Vector"], tex_r.inputs["Vector"])
        if abs(eff_rgh_mult - 1.0) > 0.02:
            m_r = nodes.new("ShaderNodeMath")
            m_r.operation = "MULTIPLY"
            m_r.use_clamp = True
            m_r.inputs[1].default_value = eff_rgh_mult
            m_r.location = (-100, -20)
            links.new(tex_r.outputs["Color"], m_r.inputs[0])
            links.new(m_r.outputs["Value"], bsdf.inputs["Roughness"])
        else:
            links.new(tex_r.outputs["Color"], bsdf.inputs["Roughness"])
    else:
        bsdf.inputs["Roughness"].default_value = max(0.05, 0.72 * eff_rgh_mult)

    # Metallic
    if p_met:
        tex_m = nodes.new("ShaderNodeTexImage")
        tex_m.location = (-420, -260)
        tex_m.image = _load_img(p_met, "Non-Color")
        links.new(mapping.outputs["Vector"], tex_m.inputs["Vector"])
        links.new(tex_m.outputs["Color"], bsdf.inputs["Metallic"])
    else:
        bsdf.inputs["Metallic"].default_value = metallic_val

    # Normal map
    if p_nrm:
        tex_n = nodes.new("ShaderNodeTexImage")
        tex_n.location = (-420, -520)
        tex_n.image = _load_img(p_nrm, "Non-Color")
        links.new(mapping.outputs["Vector"], tex_n.inputs["Vector"])
        nmap = nodes.new("ShaderNodeNormalMap")
        nmap.location = (-80, -480)
        nmap.inputs["Strength"].default_value = normal_strength * (1.0 - 0.25 * wet)
        links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
        links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Coat Weight"].default_value = max(coat, wet * 0.72)
    bsdf.inputs["Coat Roughness"].default_value = 0.06 if wet > 0.1 else 0.18
    bsdf.inputs["Sheen Weight"].default_value = sheen
    bsdf.inputs["Subsurface Weight"].default_value = subsurface
    return mat


def make_alpha_foliage_mat(
    name: str,
    color_path: Path,
    normal_path: Optional[Path] = None,
    roughness: float = 0.56,
    subsurface: float = 0.30,
    transmission: float = 0.08,
    alpha_clip: float = 0.40,
) -> bpy.types.Material:
    """Alpha-cutout botanical foliage card shader with translucent backlight response!"""
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    if hasattr(mat, "use_backface_culling"):
        mat.use_backface_culling = False
    nt = ensure_node_tree(mat)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()

    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (600, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (220, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tex = nodes.new("ShaderNodeTexImage")
    tex.location = (-360, 120)
    tex.image = _load_img(color_path, "sRGB")
    tex.extension = "CLIP"
    links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])

    # Clean alpha cutout for crisp glTF MASK mode and fast Cycles raytracing
    gt = nodes.new("ShaderNodeMath")
    gt.operation = "GREATER_THAN"
    gt.inputs[1].default_value = alpha_clip
    gt.location = (-60, -80)
    links.new(tex.outputs["Alpha"], gt.inputs[0])
    links.new(gt.outputs["Value"], bsdf.inputs["Alpha"])

    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Specular IOR Level"].default_value = 0.35
    bsdf.inputs["Subsurface Weight"].default_value = subsurface
    if "Transmission Weight" in bsdf.inputs:
        bsdf.inputs["Transmission Weight"].default_value = transmission
    if normal_path and normal_path.exists():
        tn = nodes.new("ShaderNodeTexImage")
        tn.location = (-360, -240)
        tn.image = _load_img(normal_path, "Non-Color")
        nm = nodes.new("ShaderNodeNormalMap")
        nm.location = (-60, -240)
        nm.inputs["Strength"].default_value = 0.85
        links.new(tn.outputs["Color"], nm.inputs["Color"])
        links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_image_card_mat(
    name: str,
    color_path: Path,
    roughness: float = 0.38,
    metallic: float = 0.0,
    emission_strength: float = 0.0,
    coat: float = 0.15,
    normal_path: Optional[Path] = None,
    normal_strength: float = 0.75,
) -> bpy.types.Material:
    """Image-backed signage / poster / painted animal coat / feather / gauge material."""
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (550, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (200, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tex = nodes.new("ShaderNodeTexImage")
    tex.location = (-320, 120)
    tex.image = _load_img(color_path, "sRGB")
    links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    if emission_strength > 0.0:
        links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Coat Weight"].default_value = coat
    if normal_path and normal_path.exists():
        tn = nodes.new("ShaderNodeTexImage")
        tn.location = (-320, -200)
        tn.image = _load_img(normal_path, "Non-Color")
        nm = nodes.new("ShaderNodeNormalMap")
        nm.location = (-60, -200)
        nm.inputs["Strength"].default_value = normal_strength
        links.new(tn.outputs["Color"], nm.inputs["Color"])
        links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_glass_mat(name: str, tinted_hex: int = 0x263238, roughness: float = 0.06, dirty: bool = True, warm_lit: bool = False) -> bpy.types.Material:
    """Realistic architectural window glass (translucent interior-dark or subtle warm curtain glow)."""
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (550, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (200, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    if warm_lit:
        # Subtle warm interior lit pane with realistic vertical curtain falloff (never neon yellow!)
        bsdf.inputs["Base Color"].default_value = _srgb_lin(0xC8A575)
        bsdf.inputs["Roughness"].default_value = 0.14
        bsdf.inputs["Emission Color"].default_value = _srgb_lin(0xE0A960)
        bsdf.inputs["Emission Strength"].default_value = 1.6
        bsdf.inputs["Coat Weight"].default_value = 1.0
        bsdf.inputs["Coat Roughness"].default_value = 0.05
    else:
        bsdf.inputs["Base Color"].default_value = _srgb_lin(tinted_hex)
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Transmission Weight"].default_value = 0.82
        bsdf.inputs["IOR"].default_value = 1.52
        bsdf.inputs["Alpha"].default_value = 0.35
        bsdf.inputs["Coat Weight"].default_value = 0.9
        bsdf.inputs["Coat Roughness"].default_value = 0.04
        if "Thin Wall" in bsdf.inputs:
            bsdf.inputs["Thin Wall"].default_value = True
    # Attach subtle dirt map if present in cc0/concrete for glTF texture compliance & realism
    if dirty:
        p_r = _find_map(CC0_DIR / "concrete", "roughness")
        if p_r and not warm_lit:
            tr = nodes.new("ShaderNodeTexImage")
            tr.location = (-360, -80)
            tr.image = _load_img(p_r, "Non-Color")
            mr = nodes.new("ShaderNodeMapRange")
            mr.location = (-80, -80)
            mr.inputs["To Min"].default_value = 0.015
            mr.inputs["To Max"].default_value = 0.065
            links.new(tr.outputs["Color"], mr.inputs["Value"])
            links.new(mr.outputs["Result"], bsdf.inputs["Roughness"])
    return mat


def make_water_puddle_mat(name: str = "P78_Water_Puddle") -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    bsdf.inputs["Base Color"].default_value = _srgb_lin(0x1C2528)
    bsdf.inputs["Roughness"].default_value = 0.025
    bsdf.inputs["IOR"].default_value = 1.333
    bsdf.inputs["Specular IOR Level"].default_value = 0.65
    bsdf.inputs["Coat Weight"].default_value = 1.0
    bsdf.inputs["Coat Roughness"].default_value = 0.015
    bsdf.inputs["Transmission Weight"].default_value = 0.45
    return mat


def make_simple_solid(
    name: str, hex_color: int, roughness: float = 0.45, metallic: float = 0.0,
    coat: float = 0.0, emission_strength: float = 0.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    bsdf = nt.nodes.get("Principled BSDF") or nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = _srgb_lin(hex_color)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Coat Weight"].default_value = coat
    if emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = _srgb_lin(hex_color)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def build_p7_material_palette() -> Dict[str, bpy.types.Material]:
    """Complete photorealistic CC0-backed architectural material library for Phase 7."""
    t7 = TEX_DIR / "phase07"
    return {
        "plaster_cream": make_cc0_pbr("P7_Plaster_Cream", "plaster", tint_hex=0xDDD5C4, tint_mix=0.40, uv_scale=(0.55, 0.55), rough_mult=1.12, wet=0.06),
        "plaster_damaged": make_cc0_pbr("P7_Plaster_Damaged", "plaster_damaged", tint_hex=0xC2B7A6, tint_mix=0.42, uv_scale=(0.6, 0.6), rough_mult=1.15, wet=0.08),
        "plaster_plum": make_cc0_pbr("P7_Plaster_Plum", "plaster_damaged", tint_hex=0x8A6670, tint_mix=0.72, uv_scale=(0.55, 0.55), rough_mult=1.12, wet=0.08),
        "plaster_peach": make_cc0_pbr("P7_Plaster_Peach", "plaster", tint_hex=0xCF9E80, tint_mix=0.68, uv_scale=(0.55, 0.55), rough_mult=1.12, wet=0.06),
        "plaster_interior": make_cc0_pbr("P7_Plaster_Interior", "plaster", tint_hex=0xE2DDD2, tint_mix=0.28, uv_scale=(0.65, 0.65), rough_mult=1.05),
        "brick_red": make_cc0_pbr("P7_Brick_Red", "red_brick", tint_hex=0xC49A88, tint_mix=0.24, uv_scale=(0.65, 0.65), normal_strength=1.25, rough_mult=1.12, wet=0.08),
        "concrete": make_cc0_pbr("P7_Concrete", "concrete", tint_hex=0x8D8C85, tint_mix=0.42, uv_scale=(0.5, 0.5), normal_strength=1.1, rough_mult=1.20, wet=0.06),
        "concrete_dark": make_cc0_pbr("P7_Concrete_Damaged", "concrete_damaged", tint_hex=0x787A76, tint_mix=0.45, uv_scale=(0.55, 0.55), normal_strength=1.25, rough_mult=1.20, wet=0.10),
        "limestone": make_cc0_pbr("P7_Limestone", "limestone", tint_hex=0xC8C0B0, tint_mix=0.28, uv_scale=(0.55, 0.55), normal_strength=1.3, rough_mult=1.16, wet=0.06),
        "slate_roof": make_cc0_pbr("P7_Slate_Roof", "slate_roof", tint_hex=0x565E66, tint_mix=0.42, uv_scale=(0.8, 0.8), normal_strength=1.35, rough_mult=1.30, coat=0.0, wet=0.04),
        "corrugated_galv": make_cc0_pbr("P7_Corrugated_Galv", "corrugated_metal", tint_hex=0x9AA2A4, tint_mix=0.28, uv_scale=(0.6, 0.6), metallic_val=0.80, normal_strength=1.2, wet=0.08),
        "corrugated_rust": make_cc0_pbr("P7_Corrugated_Rust", "rust_metal", tint_hex=0x965038, tint_mix=0.36, uv_scale=(0.6, 0.6), metallic_val=0.42, normal_strength=1.3, wet=0.08),
        "wood_timber": make_cc0_pbr("P7_Wood_Timber", "wood_planks", tint_hex=0xB89474, tint_mix=0.35, uv_scale=(0.8, 0.8), normal_strength=1.1, rough_mult=1.08, wet=0.06),
        "wood_post_vert": make_cc0_pbr("P7_Wood_Post_Stained", "painted_metal", tint_hex=0x6A4E38, tint_mix=0.86, uv_scale=(1.4, 1.4), metallic_val=0.0, rough_mult=1.22, coat=0.04, wet=0.0),
        "wood_weathered": make_cc0_pbr("P7_Wood_Weathered", "wood_planks", tint_hex=0x786A5A, tint_mix=0.48, uv_scale=(0.8, 0.8), normal_strength=1.25, rough_mult=1.18, wet=0.08),
        "wood_floor": make_cc0_pbr("P7_Wood_Floor", "wood_floor", tint_hex=0x9B7654, tint_mix=0.22, uv_scale=(1.45, 1.45), normal_strength=1.45, rough_mult=0.96, coat=0.08),
        "wood_dark": make_cc0_pbr("P7_Wood_Dark_Stair", "painted_metal", tint_hex=0x483526, tint_mix=0.86, uv_scale=(1.3, 1.3), metallic_val=0.0, rough_mult=1.05, coat=0.06, wet=0.0),
        "steel_dark": make_cc0_pbr("P7_Steel_Dark", "painted_metal", tint_hex=0x3A3F44, tint_mix=0.68, uv_scale=(1.2, 1.2), metallic_val=0.72, rough_mult=1.12, wet=0.04),
        "steel_galv": make_cc0_pbr("P7_Steel_Galv", "painted_metal", tint_hex=0x8A9092, tint_mix=0.42, uv_scale=(1.0, 1.0), metallic_val=0.78, rough_mult=0.98, wet=0.04),
        "rust_iron": make_cc0_pbr("P7_Rust_Iron", "rust_metal", uv_scale=(0.8, 0.8), metallic_val=0.28, normal_strength=1.40, wet=0.06),
        "oxide_red": make_cc0_pbr("P7_Oxide_Red", "rust_metal", tint_hex=0x94382C, tint_mix=0.65, uv_scale=(0.7, 0.7), metallic_val=0.30, wet=0.06),
        "enamel_green": make_cc0_pbr("P7_Enamel_Green", "painted_metal", tint_hex=0x2F5E4E, tint_mix=0.82, uv_scale=(1.4, 1.4), metallic_val=0.08, rough_mult=1.22, coat=0.16, wet=0.0),
        "enamel_red": make_cc0_pbr("P7_Enamel_Red", "painted_metal", tint_hex=0x8A3229, tint_mix=0.80, uv_scale=(1.2, 1.2), metallic_val=0.08, rough_mult=1.18, coat=0.18, wet=0.0),
        "enamel_blue": make_cc0_pbr("P7_Enamel_Blue", "painted_metal", tint_hex=0x315672, tint_mix=0.82, uv_scale=(1.2, 1.2), metallic_val=0.06, rough_mult=1.22, coat=0.12, wet=0.0),
        "safety_orange": make_cc0_pbr("P7_Safety_Orange", "plaster", tint_hex=0xE86420, tint_mix=0.92, uv_scale=(1.0, 1.0), metallic_val=0.0, rough_mult=0.78, coat=0.12),
        "ceramic_white": make_cc0_pbr("P7_Ceramic_White", "ceramic_floor", tint_hex=0xE0DDD5, tint_mix=0.35, uv_scale=(0.9, 0.9), rough_mult=0.62, coat=0.32),
        "ceramic_floor": make_cc0_pbr("P7_Ceramic_Floor", "ceramic_floor", tint_hex=0xC2BEB2, tint_mix=0.30, uv_scale=(0.8, 0.8), rough_mult=0.78, coat=0.14),
        "counter_laminate": make_cc0_pbr("P7_Counter_Laminate", "plaster_damaged", tint_hex=0x4E5C56, tint_mix=0.78, uv_scale=(0.9, 0.9), rough_mult=0.88, coat=0.10),
        "pool_tile": make_cc0_pbr("P7_Pool_Tile", "pool_tile", tint_hex=0x4FA6AC, tint_mix=0.55, uv_scale=(0.9, 0.9), rough_mult=0.45, coat=0.65, wet=0.35),
        "fabric_olive": make_cc0_pbr("P7_Fabric_Olive", "fabric_burlap", tint_hex=0x5A6146, tint_mix=0.78, uv_scale=(1.5, 1.5), sheen=0.45),
        "fabric_cream": make_cc0_pbr("P7_Fabric_Cream", "fabric_burlap", tint_hex=0xD8D0C0, tint_mix=0.42, uv_scale=(1.4, 1.4), sheen=0.45),
        "fabric_orange": make_cc0_pbr("P7_Fabric_Awning", "fabric_burlap", tint_hex=0xC86B35, tint_mix=0.80, uv_scale=(1.2, 1.2), sheen=0.38, wet=0.08),
        "mattress_linen": make_cc0_pbr("P7_Mattress_Linen", "fabric_burlap", tint_hex=0xDCD8CE, tint_mix=0.65, uv_scale=(2.2, 2.2), rough_mult=1.08, sheen=0.55),
        "curtain_teal": make_cc0_pbr("P7_Curtain_Teal", "fabric_burlap", tint_hex=0x5A847C, tint_mix=0.82, uv_scale=(1.8, 1.8), rough_mult=1.05, sheen=0.6),
        "copper": make_simple_solid("P7_Copper", 0xB86B40, roughness=0.32, metallic=0.92),
        "brass": make_simple_solid("P7_Brass", 0xC49C4C, roughness=0.28, metallic=0.92),
        "glass_clear": make_glass_mat("P7_Glass_Clear", 0x1A2830, roughness=0.03, dirty=True, warm_lit=False),
        "glass_warm": make_glass_mat("P7_Glass_Warm", 0x1A2830, roughness=0.03, dirty=True, warm_lit=False),
        "emissive_lamp": make_simple_solid("P7_Emissive_Lamp", 0xF5D7A0, roughness=0.24, emission_strength=3.6),
        "emissive_green_exit": make_simple_solid("P7_Exit_Green", 0x45A872, roughness=0.22, emission_strength=2.2),
        "sign_clinic": make_image_card_mat("P7_Sign_Clinic", t7 / "sign_clinic.png", roughness=0.38, coat=0.22) if (t7 / "sign_clinic.png").exists() else make_simple_solid("P7_Sign_Clinic", 0xDDDAD2),
        "sign_exit": make_image_card_mat("P7_Sign_Exit", t7 / "sign_exit.png", roughness=0.28, emission_strength=1.4) if (t7 / "sign_exit.png").exists() else make_simple_solid("P7_Sign_Exit", 0x35885A, emission_strength=1.2),
        "sign_cottage": make_image_card_mat("P7_Sign_Cottage", t7 / "sign_cottage.png", roughness=0.45, metallic=0.12) if (t7 / "sign_cottage.png").exists() else make_simple_solid("P7_Sign_Cottage", 0x44484B),
        "poster_clinic": make_image_card_mat("P7_Poster_Clinic", t7 / "poster_clinic.png", roughness=0.72, coat=0.0) if (t7 / "poster_clinic.png").exists() else make_simple_solid("P7_Poster_Clinic", 0xDCD5C6),
        "clock_face": make_image_card_mat("P7_Clock_Face", t7 / "clock_face.png", roughness=0.26, coat=0.5) if (t7 / "clock_face.png").exists() else make_simple_solid("P7_Clock_Face", 0xECE8DE),
        "helipad_pad": make_image_card_mat("P7_Helipad_Pad", t7 / "helipad_surface.png", roughness=0.78, coat=0.08) if (t7 / "helipad_surface.png").exists() else make_simple_solid("P7_Helipad_Pad", 0x3E4244),
        "asphalt_wet": make_cc0_pbr("P7_Asphalt_Ground", "asphalt", tint_hex=0x3B3E41, tint_mix=0.60, uv_scale=(0.24, 0.24), rough_mult=1.22, coat=0.0, wet=0.04),
        "ground_gravel": make_cc0_pbr("P7_Ground_Gravel", "gravel", tint_hex=0x6A6860, tint_mix=0.45, uv_scale=(0.45, 0.45), normal_strength=1.35, rough_mult=1.24, coat=0.0, wet=0.0),
    }


def build_p8_material_palette() -> Dict[str, bpy.types.Material]:
    """Complete photorealistic CC0 + botanical alpha-cutout material library for Phase 8."""
    t8 = TEX_DIR / "phase08"
    return {
        "asphalt_dry": make_cc0_pbr("P8_Asphalt_Dry", "asphalt", tint_hex=0x3E4246, tint_mix=0.45, uv_scale=(0.28, 0.28), normal_strength=1.20, rough_mult=1.18, coat=0.0, wet=0.06),
        "asphalt_wet": make_cc0_pbr("P8_Asphalt_Wet", "asphalt", tint_hex=0x34383C, tint_mix=0.52, uv_scale=(0.28, 0.28), normal_strength=0.95, rough_mult=1.08, coat=0.22, wet=0.30),
        "gravel": make_cc0_pbr("P8_Gravel_Ballast", "gravel", tint_hex=0x82817C, tint_mix=0.48, uv_scale=(0.65, 0.65), normal_strength=1.35, rough_mult=1.22, coat=0.0, wet=0.08),
        "mud_soil": make_cc0_pbr("P8_Mud_Soil", "mud_soil", tint_hex=0x6A5C4D, tint_mix=0.32, uv_scale=(0.35, 0.35), normal_strength=1.30, rough_mult=1.16, coat=0.04, wet=0.14),
        "forest_floor": make_cc0_pbr("P8_Forest_Floor", "forest_floor", tint_hex=0x5D5A44, tint_mix=0.32, uv_scale=(0.30, 0.30), normal_strength=1.25, rough_mult=1.20, coat=0.0, wet=0.08),
        "concrete": make_cc0_pbr("P8_Concrete", "concrete", tint_hex=0xAAA9A0, tint_mix=0.34, uv_scale=(0.6, 0.6), normal_strength=1.12, rough_mult=1.22, coat=0.0, wet=0.08),
        "limestone": make_cc0_pbr("P8_Limestone", "limestone", tint_hex=0x9DA09A, tint_mix=0.38, uv_scale=(0.45, 0.45), normal_strength=1.40, rough_mult=1.22, coat=0.0, wet=0.06),
        "rock_cliff": make_cc0_pbr("P8_Rock_Cliff", "limestone", tint_hex=0x7D827E, tint_mix=0.52, uv_scale=(0.32, 0.32), normal_strength=1.50, rough_mult=1.24, coat=0.0, wet=0.05),
        "bark_pine": make_cc0_pbr("P8_Bark_Pine", "bark_pine", tint_hex=0x5A3F32, tint_mix=0.58, uv_scale=(1.2, 1.0), normal_strength=1.50, rough_mult=1.22, wet=0.02),
        "bark_pine_upper": make_cc0_pbr("P8_Bark_Pine_Upper", "bark_pine", tint_hex=0x8A5236, tint_mix=0.62, uv_scale=(1.2, 1.0), normal_strength=1.40, rough_mult=1.18, wet=0.0),
        "bark_birch": make_image_card_mat("P8_Bark_Birch", t8 / "bark_birch_white.png", roughness=0.84, coat=0.0, normal_path=t8 / "bark_birch_normal.png") if (t8 / "bark_birch_white.png").exists() else make_cc0_pbr("P8_Bark_Birch", "limestone", tint_hex=0xD8D4CA, tint_mix=0.72, uv_scale=(1.2, 1.0), rough_mult=1.15),
        "deadwood": make_cc0_pbr("P8_Deadwood", "bark_pine", tint_hex=0x6A645B, tint_mix=0.74, uv_scale=(1.3, 1.0), normal_strength=1.55, rough_mult=1.35, coat=0.0, wet=0.0),
        "sleeper_wood": make_cc0_pbr("P8_Rail_Sleeper", "wood_planks", tint_hex=0x4A3C30, tint_mix=0.72, uv_scale=(1.0, 1.0), normal_strength=1.3, wet=0.10),
        "steel_rail": make_cc0_pbr("P8_Steel_Rail", "rust_metal", tint_hex=0x7B7570, tint_mix=0.35, uv_scale=(1.2, 1.2), metallic_val=0.84, rough_mult=0.68),
        "steel_galv": make_cc0_pbr("P8_Steel_Galv", "painted_metal", tint_hex=0x8A9092, tint_mix=0.35, uv_scale=(0.9, 0.9), metallic_val=0.82, rough_mult=0.82),
        "safety_orange": make_cc0_pbr("P8_Safety_Orange", "plaster", tint_hex=0xE46C22, tint_mix=0.90, uv_scale=(1.0, 1.0), rough_mult=0.82, coat=0.08),
        "jersey_chevron": make_image_card_mat("P8_Jersey_Chevron", t8 / "jersey_chevron.png", roughness=0.72, coat=0.02) if (t8 / "jersey_chevron.png").exists() else make_cc0_pbr("P8_Jersey_Chevron", "plaster", tint_hex=0xD87A20, tint_mix=0.90),
        "road_line_yellow": make_cc0_pbr("P8_Road_Line_Yellow", "plaster", tint_hex=0xC6A648, tint_mix=0.90, uv_scale=(1.5, 1.5), rough_mult=1.08, coat=0.0),
        "burlap": make_cc0_pbr("P8_Burlap_Sandbag", "fabric_burlap", tint_hex=0x8A7C62, tint_mix=0.58, uv_scale=(2.2, 2.2), rough_mult=1.22, sheen=0.55, wet=0.04),
        "lamp_sodium": make_simple_solid("P8_Emissive_Sodium", 0xFFAE52, roughness=0.15, emission_strength=9.5),
        "puddle_water": make_water_puddle_mat("P8_Water_Puddle"),
        "pine_needles": make_alpha_foliage_mat("P8_Pine_Needles", t8 / "pine_needle_spray.png", roughness=0.64, subsurface=0.32, transmission=0.08, alpha_clip=0.36),
        "birch_leaves": make_alpha_foliage_mat("P8_Birch_Leaves", t8 / "birch_leaf_spray.png", roughness=0.54, subsurface=0.38, transmission=0.12, alpha_clip=0.36),
        "shrub_leaves": make_alpha_foliage_mat("P8_Shrub_Leaves", t8 / "shrub_spray.png", roughness=0.56, subsurface=0.32, transmission=0.08, alpha_clip=0.36),
        "fern_frond": make_alpha_foliage_mat("P8_Fern_Frond", t8 / "fern_frond.png", roughness=0.50, subsurface=0.34, transmission=0.10, alpha_clip=0.36),
        "reed_blade": make_cc0_pbr("P8_Reed_Blade", "wood_planks", tint_hex=0x7F844E, tint_mix=0.82, uv_scale=(1.0, 1.0), rough_mult=0.76, subsurface=0.20),
        "cattail_head": make_cc0_pbr("P8_Cattail_Head", "fabric_burlap", tint_hex=0x442A1B, tint_mix=0.88, uv_scale=(3.0, 3.0), sheen=0.65),
        "grass_meadow": make_alpha_foliage_mat("P8_Grass_Meadow", t8 / "grass_clump_meadow.png", roughness=0.62, subsurface=0.34, transmission=0.08, alpha_clip=0.35),
        "grass_sedge": make_alpha_foliage_mat("P8_Grass_Sedge", t8 / "grass_clump_sedge.png", roughness=0.64, subsurface=0.30, transmission=0.06, alpha_clip=0.35),
        "grass_dry": make_alpha_foliage_mat("P8_Grass_Dry", t8 / "grass_clump_dry.png", roughness=0.74, subsurface=0.24, transmission=0.04, alpha_clip=0.35),
        "fur_dog": make_image_card_mat("P8_Fur_Dog", t8 / "coat_dog.png", roughness=0.88, coat=0.0, normal_path=t8 / "coat_dog_normal.png", normal_strength=0.32),
        "harness_orange": make_cc0_pbr("P8_Dog_Harness", "plaster", tint_hex=0xE84E10, tint_mix=0.94, uv_scale=(2.0, 2.0), rough_mult=0.92, coat=0.02, sheen=0.28),
        "fur_deer": make_image_card_mat("P8_Fur_Deer", t8 / "coat_deer.png", roughness=0.86, coat=0.0, normal_path=t8 / "coat_deer_normal.png", normal_strength=0.28),
        "antler_bone": make_cc0_pbr("P8_Antler_Bone", "plaster", tint_hex=0xD4C7AD, tint_mix=0.84, uv_scale=(1.5, 1.5), rough_mult=0.78),
        "feather_crow": make_image_card_mat("P8_Feather_Crow", t8 / "feather_crow.png", roughness=0.66, metallic=0.14, coat=0.05, normal_path=t8 / "feather_crow_normal.png", normal_strength=0.45),
        "crow_wing_card": make_alpha_foliage_mat("P8_Crow_Feather_Card", t8 / "crow_wing_feathers.png", roughness=0.58, subsurface=0.02, transmission=0.0, alpha_clip=0.35),
        "fish_eel": make_image_card_mat("P8_Skin_Eel", t8 / "skin_eel.png", roughness=0.20, metallic=0.20, coat=0.85, normal_path=t8 / "skin_eel_normal.png", normal_strength=0.35),
        "fish_trout": make_image_card_mat("P8_Skin_Trout", t8 / "skin_trout.png", roughness=0.22, metallic=0.40, coat=0.82, normal_path=t8 / "skin_trout_normal.png", normal_strength=0.36),
        "eye_dark": make_simple_solid("P8_Eye_Dark", 0x0B0B0D, roughness=0.03, coat=1.0),
        "nose_wet": make_simple_solid("P8_Nose_Wet", 0x161414, roughness=0.18, coat=0.8),
        "hoof_dark": make_simple_solid("P8_Hoof_Dark", 0x241F1C, roughness=0.58, coat=0.05),
        "brass": make_simple_solid("P8_Brass", 0xC49C4C, roughness=0.28, metallic=0.92),
    }
