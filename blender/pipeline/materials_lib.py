"""Realistic procedural PBR material library for DEADZONE / Second Bell (Blender 5.2 LTS).

Uses Principled BSDF v2 socket names exclusively (no 3.x Emission/Specular/Clearcoat).
Supports ART12 wet/dry surface pairs via `wet` parameter (0.0 dry .. 1.0 soaked rain).
"""

from __future__ import annotations

from typing import Dict, Tuple

import bpy

from .scene_utils import ensure_node_tree


def _srgb_to_lin(hex_color: int) -> Tuple[float, float, float, float]:
    vals = [((hex_color >> s) & 0xFF) / 255.0 for s in (16, 8, 0)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in vals]
    return (lin[0], lin[1], lin[2], 1.0)


def _new_pbr(
    name: str,
    hex_color: int,
    color2_hex: int | None = None,
    metallic: float = 0.0,
    roughness: float = 0.55,
    noise_scale: float = 18.0,
    bump_strength: float = 0.12,
    coat: float = 0.0,
    coat_rough: float = 0.15,
    transmission: float = 0.0,
    ior: float = 1.45,
    sheen: float = 0.0,
    subsurface: float = 0.0,
    emission_hex: int | None = None,
    emission_strength: float = 0.0,
    alpha: float = 1.0,
    wet: float = 0.0,
    anisotropic: float = 0.0,
    voronoi_scale: float = 0.0,
    wave_scale: float = 0.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes = nt.nodes
    links = nt.links
    nodes.clear()

    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (600, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (220, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    # Object coordinates for deterministic seamless shading without relying on stretched UVs
    tex_coord = nodes.new("ShaderNodeTexCoord")
    tex_coord.location = (-860, 0)

    noise = nodes.new("ShaderNodeTexNoise")
    noise.location = (-580, 120)
    noise.inputs["Scale"].default_value = noise_scale
    noise.inputs["Detail"].default_value = 8.0
    noise.inputs["Roughness"].default_value = 0.62
    links.new(tex_coord.outputs["Object"], noise.inputs["Vector"])

    # Secondary micro detail
    micro = nodes.new("ShaderNodeTexNoise")
    micro.location = (-580, -140)
    micro.inputs["Scale"].default_value = noise_scale * 4.5
    micro.inputs["Detail"].default_value = 6.0
    micro.inputs["Roughness"].default_value = 0.7
    links.new(tex_coord.outputs["Object"], micro.inputs["Vector"])

    # Base color with AO crevice darkening and wet darkening
    c1 = _srgb_to_lin(hex_color)
    if color2_hex is not None:
        c2 = _srgb_to_lin(color2_hex)
    else:
        c2 = (c1[0] * 0.72, c1[1] * 0.72, c1[2] * 0.72, 1.0)
    if wet > 0.0:
        darken = 1.0 - 0.35 * wet
        c1 = (c1[0] * darken, c1[1] * darken, c1[2] * darken, 1.0)
        c2 = (c2[0] * darken, c2[1] * darken, c2[2] * darken, 1.0)

    mix_col = nodes.new("ShaderNodeMix")
    mix_col.data_type = "RGBA"
    mix_col.location = (-240, 260)
    mix_col.inputs["A"].default_value = c1
    mix_col.inputs["B"].default_value = c2
    links.new(noise.outputs["Fac"], mix_col.inputs["Factor"])

    ao = nodes.new("ShaderNodeAmbientOcclusion")
    ao.samples = 8
    ao.inputs["Distance"].default_value = 0.25
    ao.location = (-240, 440)
    links.new(mix_col.outputs["Result"], ao.inputs["Color"])

    ao_mix = nodes.new("ShaderNodeMix")
    ao_mix.data_type = "RGBA"
    ao_mix.blend_type = "MULTIPLY"
    ao_mix.inputs["Factor"].default_value = 0.35
    ao_mix.location = (-20, 260)
    links.new(mix_col.outputs["Result"], ao_mix.inputs["A"])
    links.new(ao.outputs["Color"], ao_mix.inputs["B"])
    links.new(ao_mix.outputs["Result"], bsdf.inputs["Base Color"])

    # Roughness variation + wet gloss
    eff_rough = max(0.03, roughness * (1.0 - 0.65 * wet))
    mr = nodes.new("ShaderNodeMapRange")
    mr.location = (-160, 20)
    mr.inputs["From Min"].default_value = 0.25
    mr.inputs["From Max"].default_value = 0.75
    mr.inputs["To Min"].default_value = max(0.02, eff_rough - 0.12)
    mr.inputs["To Max"].default_value = min(0.98, eff_rough + 0.14)
    links.new(noise.outputs["Fac"], mr.inputs["Value"])
    links.new(mr.outputs["Result"], bsdf.inputs["Roughness"])

    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["IOR"].default_value = ior
    bsdf.inputs["Specular IOR Level"].default_value = 0.5 + 0.3 * wet
    bsdf.inputs["Coat Weight"].default_value = max(coat, wet * 0.85)
    bsdf.inputs["Coat Roughness"].default_value = coat_rough if wet <= 0 else 0.05
    bsdf.inputs["Transmission Weight"].default_value = transmission
    bsdf.inputs["Sheen Weight"].default_value = sheen
    bsdf.inputs["Subsurface Weight"].default_value = subsurface
    bsdf.inputs["Anisotropic"].default_value = anisotropic
    bsdf.inputs["Alpha"].default_value = alpha
    if "Thin Wall" in bsdf.inputs and transmission > 0.5:
        bsdf.inputs["Thin Wall"].default_value = True

    if emission_hex is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = _srgb_to_lin(emission_hex)
        bsdf.inputs["Emission Strength"].default_value = emission_strength

    # Optional wave/voronoi structure for brick/wood/concrete/stone
    bump_src = micro.outputs["Fac"]
    if voronoi_scale > 0.0:
        vor = nodes.new("ShaderNodeTexVoronoi")
        vor.location = (-580, -360)
        vor.inputs["Scale"].default_value = voronoi_scale
        links.new(tex_coord.outputs["Object"], vor.inputs["Vector"])
        m_add = nodes.new("ShaderNodeMath")
        m_add.operation = "MULTIPLY_ADD"
        m_add.location = (-320, -280)
        links.new(vor.outputs["Distance"], m_add.inputs[0])
        m_add.inputs[1].default_value = 0.65
        links.new(noise.outputs["Fac"], m_add.inputs[2])
        bump_src = m_add.outputs["Value"]
    elif wave_scale > 0.0:
        wave = nodes.new("ShaderNodeTexWave")
        wave.location = (-580, -360)
        wave.wave_type = "BANDS"
        wave.inputs["Scale"].default_value = wave_scale
        wave.inputs["Distortion"].default_value = 4.2
        wave.inputs["Detail"].default_value = 6.0
        links.new(tex_coord.outputs["Object"], wave.inputs["Vector"])
        bump_src = wave.outputs["Fac"]

    if bump_strength > 0.0:
        bump = nodes.new("ShaderNodeBump")
        bump.location = (-40, -180)
        bump.inputs["Strength"].default_value = bump_strength * (1.0 - 0.35 * wet)
        bump.inputs["Distance"].default_value = 0.015
        links.new(bump_src, bump.inputs["Height"])
        links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])

    return mat


def get_material(key: str, wet: float = 0.0) -> bpy.types.Material:
    """Return a named PBR material from the Second Bell palette."""
    wtag = f"_wet{int(round(wet * 100))}" if wet > 0.01 else ""
    name = f"DZ_{key}{wtag}"
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing

    presets: Dict[str, dict] = {
        # Metals / Firearms
        "gunmetal": dict(hex_color=0x262A2D, color2_hex=0x191C1E, metallic=0.92, roughness=0.34, noise_scale=36, bump_strength=0.07, anisotropic=0.35),
        "blued_steel": dict(hex_color=0x212832, color2_hex=0x14181E, metallic=0.90, roughness=0.29, noise_scale=44, bump_strength=0.05, coat=0.15),
        "steel": dict(hex_color=0x7F8589, color2_hex=0x5A6064, metallic=0.94, roughness=0.30, noise_scale=28, bump_strength=0.08, anisotropic=0.4),
        "brushed_steel": dict(hex_color=0xA4AAA8, color2_hex=0x787E7D, metallic=0.95, roughness=0.24, noise_scale=50, bump_strength=0.05, wave_scale=30, anisotropic=0.6),
        "chrome": dict(hex_color=0xD8DCDD, color2_hex=0xB8BEBE, metallic=1.0, roughness=0.08, noise_scale=40, bump_strength=0.02),
        "brass": dict(hex_color=0xC29A48, color2_hex=0x8A6A2B, metallic=0.95, roughness=0.26, noise_scale=35, bump_strength=0.06),
        "copper": dict(hex_color=0xB9683D, color2_hex=0x7B3E22, metallic=0.94, roughness=0.30, noise_scale=32, bump_strength=0.08),
        "rust": dict(hex_color=0x6A331C, color2_hex=0x3D1F14, metallic=0.22, roughness=0.84, noise_scale=24, bump_strength=0.28, voronoi_scale=40),
        "oxide_red": dict(hex_color=0x7C2E24, color2_hex=0x4E1B16, metallic=0.35, roughness=0.58, noise_scale=14, bump_strength=0.14),
        # Polymers / Woods / Cloth / Leather
        "polymer_dark": dict(hex_color=0x1D2022, color2_hex=0x121415, metallic=0.04, roughness=0.52, noise_scale=65, bump_strength=0.08, voronoi_scale=120),
        "polymer_fde": dict(hex_color=0x6E5D46, color2_hex=0x4E4231, metallic=0.02, roughness=0.56, noise_scale=48, bump_strength=0.08),
        "rubber": dict(hex_color=0x151718, color2_hex=0x0E1011, metallic=0.0, roughness=0.78, noise_scale=40, bump_strength=0.12),
        "tire_tread": dict(hex_color=0x1A1B1A, color2_hex=0x2B241E, metallic=0.0, roughness=0.84, noise_scale=22, bump_strength=0.22, wave_scale=40),
        "walnut": dict(hex_color=0x4D2F1D, color2_hex=0x2E1A0F, metallic=0.0, roughness=0.42, noise_scale=14, bump_strength=0.11, wave_scale=18, coat=0.22),
        "timber": dict(hex_color=0x7A5A3E, color2_hex=0x4D3624, metallic=0.0, roughness=0.76, noise_scale=12, bump_strength=0.22, wave_scale=16),
        "weathered_wood": dict(hex_color=0x5F5243, color2_hex=0x39312A, metallic=0.0, roughness=0.86, noise_scale=10, bump_strength=0.28, wave_scale=14),
        "leather": dict(hex_color=0x412F22, color2_hex=0x271B13, metallic=0.0, roughness=0.56, noise_scale=38, bump_strength=0.12, voronoi_scale=90),
        "canvas_olive": dict(hex_color=0x4F553D, color2_hex=0x363A29, metallic=0.0, roughness=0.88, noise_scale=55, bump_strength=0.18, sheen=0.45),
        "cloth_red": dict(hex_color=0x8B2926, color2_hex=0x581918, metallic=0.0, roughness=0.86, noise_scale=50, bump_strength=0.15, sheen=0.55),
        "cloth_blue": dict(hex_color=0x2E4761, color2_hex=0x1D2F42, metallic=0.0, roughness=0.86, noise_scale=50, bump_strength=0.14, sheen=0.5),
        "cloth_cream": dict(hex_color=0xCBC2AF, color2_hex=0x9A9180, metallic=0.0, roughness=0.88, noise_scale=44, bump_strength=0.14, sheen=0.45),
        "cloth_dark": dict(hex_color=0x26292B, color2_hex=0x17191A, metallic=0.0, roughness=0.88, noise_scale=50, bump_strength=0.14, sheen=0.4),
        "cloth_lime": dict(hex_color=0x9DB832, color2_hex=0x6A7F1D, metallic=0.0, roughness=0.72, noise_scale=40, bump_strength=0.14, sheen=0.35),
        "rain_shell": dict(hex_color=0x364A42, color2_hex=0x23322D, metallic=0.05, roughness=0.36, noise_scale=32, bump_strength=0.08, coat=0.45, coat_rough=0.12),
        "safety_orange": dict(hex_color=0xE25B20, color2_hex=0xA93B10, metallic=0.02, roughness=0.45, noise_scale=28, bump_strength=0.09, coat=0.2),
        "safety_yellow": dict(hex_color=0xD8B430, color2_hex=0x9C7E1D, metallic=0.04, roughness=0.48, noise_scale=22, bump_strength=0.10),
        "cardboard": dict(hex_color=0x92704D, color2_hex=0x6B5035, metallic=0.0, roughness=0.88, noise_scale=40, bump_strength=0.14),
        "bandage": dict(hex_color=0xD7D1C2, color2_hex=0xABA290, metallic=0.0, roughness=0.92, noise_scale=60, bump_strength=0.18, sheen=0.5),
        "plaster_wrap": dict(hex_color=0xCFCAC0, color2_hex=0x9B9185, metallic=0.0, roughness=0.9, noise_scale=35, bump_strength=0.26),
        "ceramic_white": dict(hex_color=0xDFDDD6, color2_hex=0xBEBBAF, metallic=0.0, roughness=0.24, noise_scale=18, bump_strength=0.04, coat=0.65, coat_rough=0.08),
        "enamel_green": dict(hex_color=0x3E6E5D, color2_hex=0x26483C, metallic=0.12, roughness=0.36, noise_scale=16, bump_strength=0.07, coat=0.55, coat_rough=0.14),
        "enamel_red": dict(hex_color=0x822D25, color2_hex=0x521B16, metallic=0.12, roughness=0.36, noise_scale=16, bump_strength=0.07, coat=0.55),
        "enamel_blue": dict(hex_color=0x315A78, color2_hex=0x1D394E, metallic=0.12, roughness=0.36, noise_scale=16, bump_strength=0.07, coat=0.55),
        "car_paint_slate": dict(hex_color=0x465259, color2_hex=0x2F383D, metallic=0.58, roughness=0.26, noise_scale=24, bump_strength=0.03, coat=0.9, coat_rough=0.06),
        "car_paint_white": dict(hex_color=0xD4D4CE, color2_hex=0xAEACA2, metallic=0.25, roughness=0.30, noise_scale=20, bump_strength=0.04, coat=0.85, coat_rough=0.07),
        "car_paint_yellow": dict(hex_color=0xC89C24, color2_hex=0x906D14, metallic=0.35, roughness=0.28, noise_scale=20, bump_strength=0.04, coat=0.85, coat_rough=0.07),
        "car_paint_olive": dict(hex_color=0x4D5845, color2_hex=0x323A2D, metallic=0.30, roughness=0.40, noise_scale=18, bump_strength=0.05, coat=0.45),
        "car_paint_red": dict(hex_color=0x8F2B26, color2_hex=0x5B1815, metallic=0.45, roughness=0.28, noise_scale=22, bump_strength=0.04, coat=0.85),
        # Architecture / Terrain
        "asphalt": dict(hex_color=0x2D3032, color2_hex=0x1B1D1E, metallic=0.0, roughness=0.82, noise_scale=28, bump_strength=0.26, voronoi_scale=65),
        "concrete": dict(hex_color=0x7F807B, color2_hex=0x565854, metallic=0.0, roughness=0.84, noise_scale=10, bump_strength=0.22),
        "limestone": dict(hex_color=0xB8B1A1, color2_hex=0x847D70, metallic=0.0, roughness=0.88, noise_scale=9, bump_strength=0.30, voronoi_scale=18),
        "plaster": dict(hex_color=0xD2C7B4, color2_hex=0xA69986, metallic=0.0, roughness=0.84, noise_scale=12, bump_strength=0.18),
        "plaster_plum": dict(hex_color=0x7E6068, color2_hex=0x594248, metallic=0.0, roughness=0.85, noise_scale=12, bump_strength=0.18),
        "plaster_peach": dict(hex_color=0xC89F84, color2_hex=0x9A765F, metallic=0.0, roughness=0.84, noise_scale=12, bump_strength=0.18),
        "red_brick": dict(hex_color=0x7F3C2C, color2_hex=0x51261C, metallic=0.0, roughness=0.86, noise_scale=18, bump_strength=0.30, voronoi_scale=28),
        "slate_roof": dict(hex_color=0x393F44, color2_hex=0x23272B, metallic=0.08, roughness=0.68, noise_scale=20, bump_strength=0.22, wave_scale=26),
        "galvanized": dict(hex_color=0x8D9496, color2_hex=0x656C6E, metallic=0.82, roughness=0.46, noise_scale=22, bump_strength=0.10, voronoi_scale=42),
        "pool_tile": dict(hex_color=0x3C8A8E, color2_hex=0x265E63, metallic=0.0, roughness=0.22, noise_scale=16, bump_strength=0.08, voronoi_scale=24, coat=0.7),
        "mud": dict(hex_color=0x443528, color2_hex=0x2B2118, metallic=0.0, roughness=0.65, noise_scale=18, bump_strength=0.28),
        "chalk": dict(hex_color=0xDCDAD0, color2_hex=0xB8B4A7, metallic=0.0, roughness=0.94, noise_scale=16, bump_strength=0.24),
        # Organic / Characters / Infected / Flora / Fauna
        "skin_human": dict(hex_color=0xBC9279, color2_hex=0x976E56, metallic=0.0, roughness=0.48, noise_scale=30, bump_strength=0.05, subsurface=0.35),
        "skin_dark": dict(hex_color=0x7A543E, color2_hex=0x583B2A, metallic=0.0, roughness=0.46, noise_scale=30, bump_strength=0.05, subsurface=0.30),
        "skin_zombie": dict(hex_color=0x7F8472, color2_hex=0x53453E, metallic=0.0, roughness=0.62, noise_scale=26, bump_strength=0.16, subsurface=0.2),
        "skin_bruise": dict(hex_color=0x5B2E2E, color2_hex=0x36181A, metallic=0.0, roughness=0.42, noise_scale=32, bump_strength=0.14),
        "bone": dict(hex_color=0xCFC6AD, color2_hex=0x9E937B, metallic=0.0, roughness=0.58, noise_scale=35, bump_strength=0.12),
        "hair_dark": dict(hex_color=0x221C18, color2_hex=0x130F0C, metallic=0.0, roughness=0.56, noise_scale=70, bump_strength=0.18, wave_scale=40),
        "hair_brown": dict(hex_color=0x523925, color2_hex=0x2E1F14, metallic=0.0, roughness=0.54, noise_scale=70, bump_strength=0.18, wave_scale=40),
        "bark_pine": dict(hex_color=0x4E392A, color2_hex=0x2B1F17, metallic=0.0, roughness=0.92, noise_scale=16, bump_strength=0.38, wave_scale=20),
        "bark_birch": dict(hex_color=0xCBC5B8, color2_hex=0x3B3732, metallic=0.0, roughness=0.84, noise_scale=14, bump_strength=0.26, wave_scale=12),
        "pine_needle": dict(hex_color=0x253E24, color2_hex=0x182A18, metallic=0.0, roughness=0.66, noise_scale=42, bump_strength=0.14, subsurface=0.15),
        "leaf_green": dict(hex_color=0x3D6229, color2_hex=0x27401B, metallic=0.0, roughness=0.58, noise_scale=36, bump_strength=0.10, subsurface=0.25),
        "grass_blade": dict(hex_color=0x466628, color2_hex=0x2E441A, metallic=0.0, roughness=0.60, noise_scale=24, bump_strength=0.08, subsurface=0.22),
        "reed": dict(hex_color=0x8D885B, color2_hex=0x5B5838, metallic=0.0, roughness=0.78, noise_scale=30, bump_strength=0.12),
        "fur_dog": dict(hex_color=0x7B5939, color2_hex=0x49331F, metallic=0.0, roughness=0.82, noise_scale=55, bump_strength=0.22, sheen=0.7),
        "fur_deer": dict(hex_color=0x8C6643, color2_hex=0x5B4128, metallic=0.0, roughness=0.78, noise_scale=50, bump_strength=0.18, sheen=0.6),
        "feather_crow": dict(hex_color=0x16191F, color2_hex=0x0D1014, metallic=0.2, roughness=0.38, noise_scale=60, bump_strength=0.10, coat=0.3),
        "fish_scale": dict(hex_color=0x5C6F72, color2_hex=0x324042, metallic=0.45, roughness=0.24, noise_scale=55, bump_strength=0.15, voronoi_scale=110, coat=0.85),
        # Glass / Water / Emissives
        "glass_clear": dict(hex_color=0xDDE9EA, color2_hex=0xC8DCDE, metallic=0.0, roughness=0.05, transmission=0.92, ior=1.52, bump_strength=0.0, alpha=0.35),
        "glass_green": dict(hex_color=0x4F8054, color2_hex=0x355A39, metallic=0.0, roughness=0.06, transmission=0.88, ior=1.52, bump_strength=0.02, alpha=0.75),
        "glass_amber": dict(hex_color=0xB87332, color2_hex=0x8A521E, metallic=0.0, roughness=0.08, transmission=0.85, ior=1.52, bump_strength=0.02, alpha=0.8),
        "water": dict(hex_color=0x1B3B42, color2_hex=0x0E2429, metallic=0.0, roughness=0.04, transmission=0.94, ior=1.333, bump_strength=0.09, noise_scale=14, coat=1.0, coat_rough=0.02),
        "water_foam": dict(hex_color=0xE4ECEE, color2_hex=0xBFD0D4, metallic=0.0, roughness=0.42, noise_scale=35, bump_strength=0.20, subsurface=0.45),
        "smoke_vol": dict(hex_color=0xBFC6C4, color2_hex=0x848E8C, metallic=0.0, roughness=0.95, alpha=0.48, bump_strength=0.0),
        "optic_lens": dict(hex_color=0x60A8B8, color2_hex=0x2B6A7A, metallic=0.2, roughness=0.04, transmission=0.78, ior=1.55, coat=1.0, coat_rough=0.02, emission_hex=0x1E6068, emission_strength=0.4),
        "emissive_amber": dict(hex_color=0xFFA842, metallic=0.0, roughness=0.2, emission_hex=0xFF8C24, emission_strength=8.0, bump_strength=0.0),
        "emissive_red": dict(hex_color=0xFF3322, metallic=0.0, roughness=0.2, emission_hex=0xFF2214, emission_strength=10.0, bump_strength=0.0),
        "emissive_green": dict(hex_color=0x44FF88, metallic=0.0, roughness=0.2, emission_hex=0x22DD66, emission_strength=7.0, bump_strength=0.0),
        "emissive_white": dict(hex_color=0xFFF6E0, metallic=0.0, roughness=0.2, emission_hex=0xFFF0CC, emission_strength=10.0, bump_strength=0.0),
        "emissive_cyan": dict(hex_color=0x55E6FF, metallic=0.0, roughness=0.2, emission_hex=0x33D4FF, emission_strength=8.0, bump_strength=0.0),
        "emissive_eye": dict(hex_color=0xFF9C23, metallic=0.0, roughness=0.1, emission_hex=0xFF9C23, emission_strength=6.0, bump_strength=0.0),
        "paint_splash": dict(hex_color=0xE8329A, color2_hex=0xB31E74, metallic=0.0, roughness=0.18, coat=0.9, coat_rough=0.05, noise_scale=30, bump_strength=0.06),
        "paper": dict(hex_color=0xE6DFCC, color2_hex=0xC8BFA6, metallic=0.0, roughness=0.9, noise_scale=36, bump_strength=0.06),
        "rubber_duck": dict(hex_color=0xF0C419, color2_hex=0xD4A60C, metallic=0.0, roughness=0.28, coat=0.55, noise_scale=25, bump_strength=0.02),
    }

    cfg = presets.get(key, dict(hex_color=0x888888, roughness=0.55))
    return _new_pbr(name, wet=wet, **cfg)
