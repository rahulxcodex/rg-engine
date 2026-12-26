"""Image-backed glTF-compatible PBR material library for DEADZONE / Second Bell.

Uses real CC0 Poly Haven scans plus generated micro-detail PNG/JPG maps (for plastic,
skin, glass rain beads, water ripples, wet-darkened albedo, and wet-gloss roughness)
so EVERY material uses direct ShaderNodeTexImage -> Principled BSDF v2 wiring and
survives glTF 2.0 (.glb) export with zero procedural shader loss.
"""

from __future__ import annotations

import math
from pathlib import Path
from typing import Dict, Optional, Tuple

import bpy

REPO_ROOT = Path(__file__).resolve().parents[2]
CC0_TEX_DIR = REPO_ROOT / "blender" / "assets_cc0" / "textures"
VAR_TEX_DIR = REPO_ROOT / "blender" / "assets_cc0" / "textures_variants"


def _ensure_dir() -> None:
    VAR_TEX_DIR.mkdir(parents=True, exist_ok=True)


def _load_image_packed(path: Path, colorspace: str = "sRGB") -> bpy.types.Image:
    name = path.name
    img = bpy.data.images.get(name)
    if img is None:
        img = bpy.data.images.load(str(path), check_existing=True)
    img.colorspace_settings.name = colorspace
    try:
        if not img.packed_file:
            img.pack()
    except Exception:
        pass
    return img


def _make_wet_variant_files(src_dir: Path, stem: str, wet: float = 0.85) -> tuple[Path, Path]:
    """Generate wet-darkened albedo and wet-glossy roughness JPGs via Blender image pixels (cached)."""
    _ensure_dir()
    wtag = int(round(wet * 100))
    out_diff = VAR_TEX_DIR / f"{stem}_wet{wtag}_diff.png"
    out_rough = VAR_TEX_DIR / f"{stem}_wet{wtag}_rough.png"
    src_diff = src_dir / f"{stem}_diff.jpg"
    src_rough = src_dir / f"{stem}_rough.jpg"

    if not out_diff.exists() and src_diff.exists():
        img = bpy.data.images.load(str(src_diff), check_existing=False)
        img.colorspace_settings.name = "Non-Color"
        px = list(img.pixels[:])
        darken = 1.0 - 0.36 * wet
        # Darken RGB, keep A
        for i in range(0, len(px), 4):
            px[i] = min(1.0, px[i] * darken)
            px[i + 1] = min(1.0, px[i + 1] * darken)
            px[i + 2] = min(1.0, px[i + 2] * darken)
        img.pixels[:] = px
        img.filepath_raw = str(out_diff)
        img.file_format = "PNG"
        img.save()
        bpy.data.images.remove(img)

    if not out_rough.exists() and src_rough.exists():
        img = bpy.data.images.load(str(src_rough), check_existing=False)
        img.colorspace_settings.name = "Non-Color"
        px = list(img.pixels[:])
        # Lower roughness strongly for wet sheen while preserving subtle variation
        scale_r = max(0.14, 1.0 - 0.72 * wet)
        for i in range(0, len(px), 4):
            v = px[i] * scale_r
            v = max(0.04, min(0.55, v))
            px[i] = v
            px[i + 1] = v
            px[i + 2] = v
        img.pixels[:] = px
        img.filepath_raw = str(out_rough)
        img.file_format = "PNG"
        img.save()
        bpy.data.images.remove(img)

    return out_diff, out_rough


def _generate_procedural_image_set(name: str, base_rgb: Tuple[float, float, float], rough_base: float, rough_var: float, bump_amp: float, freq: float, size: int = 512, mode: str = "grain") -> Dict[str, Path]:
    """Generate seamless tileable RGB + Roughness + OpenGL Normal PNG maps once (cached)."""
    _ensure_dir()
    p_diff = VAR_TEX_DIR / f"{name}_diff.png"
    p_rough = VAR_TEX_DIR / f"{name}_rough.png"
    p_nor = VAR_TEX_DIR / f"{name}_nor_gl.png"
    if p_diff.exists() and p_rough.exists() and p_nor.exists():
        return {"diff": p_diff, "rough": p_rough, "nor_gl": p_nor}

    import array
    import random

    rng = random.Random(hash(name) & 0xFFFFFFFF)
    # Build smooth periodic heightfield using sum of random-phase harmonics (guaranteed seamless tiling)
    waves = []
    n_harm = 18 if mode != "ripple" else 14
    for k in range(n_harm):
        kx = rng.randint(1, max(2, int(freq)))
        ky = rng.randint(1, max(2, int(freq)))
        if rng.random() < 0.5:
            kx = -kx
        ph = rng.random() * math.tau
        amp = 1.0 / (math.hypot(kx, ky) ** 0.65)
        waves.append((kx, ky, ph, amp))

    w_norm = sum(w[3] for w in waves) or 1.0
    heights = [0.0] * (size * size)
    two_pi_inv = math.tau / float(size)

    for y in range(size):
        vy = y * two_pi_inv
        row_off = y * size
        for x in range(size):
            vx = x * two_pi_inv
            h = 0.0
            for kx, ky, ph, amp in waves:
                h += math.sin(kx * vx + ky * vy + ph) * amp
            h = 0.5 + 0.5 * (h / (w_norm * 0.65))
            if mode == "pores":
                # Pure isotropic random micro-stipple (zero diagonal banding or grid!)
                h = 0.5 + (rng.random() - 0.5) * 0.48
            elif mode == "ripple":
                r = math.sin(vx * 6.0) * math.cos(vy * 6.0) * 0.35
                h = h * 0.65 + 0.35 * (0.5 + r)
            elif mode == "raindrops":
                # Scattered smooth beads
                h = 0.0
            heights[row_off + x] = max(0.0, min(1.0, h))

    if mode == "raindrops":
        drops = [(rng.random() * size, rng.random() * size, rng.uniform(4.0, 13.0)) for _ in range(180)]
        for dx, dy, dr in drops:
            r_int = int(math.ceil(dr)) + 1
            for oy in range(-r_int, r_int + 1):
                py = int(round(dy + oy)) % size
                for ox in range(-r_int, r_int + 1):
                    px = int(round(dx + ox)) % size
                    d = math.hypot(ox, oy)
                    if d < dr:
                        val = math.sqrt(max(0.0, 1.0 - (d / dr) ** 2))
                        idx = py * size + px
                        if val > heights[idx]:
                            heights[idx] = val

    diff_buf = [0.0] * (size * size * 4)
    rough_buf = [0.0] * (size * size * 4)
    nor_buf = [0.0] * (size * size * 4)

    for y in range(size):
        ym = (y - 1) % size
        yp = (y + 1) % size
        for x in range(size):
            xm = (x - 1) % size
            xp = (x + 1) % size
            i = y * size + x
            h = heights[i]
            j = i * 4

            # Diff
            tint = 0.88 + 0.24 * h
            diff_buf[j] = max(0.0, min(1.0, base_rgb[0] * tint))
            diff_buf[j + 1] = max(0.0, min(1.0, base_rgb[1] * tint))
            diff_buf[j + 2] = max(0.0, min(1.0, base_rgb[2] * tint))
            diff_buf[j + 3] = 1.0

            # Rough
            rv = rough_base + (h - 0.5) * rough_var * 2.0
            if mode == "raindrops" and h > 0.08:
                rv = 0.04
            rv = max(0.02, min(0.98, rv))
            rough_buf[j] = rv
            rough_buf[j + 1] = rv
            rough_buf[j + 2] = rv
            rough_buf[j + 3] = 1.0

            # OpenGL Normal (finite differences)
            dhx = (heights[y * size + xp] - heights[y * size + xm]) * bump_amp
            dhy = (heights[yp * size + x] - heights[ym * size + x]) * bump_amp
            nx, ny, nz = -dhx, -dhy, 1.0
            inv_l = 1.0 / math.sqrt(nx * nx + ny * ny + nz * nz)
            nor_buf[j] = 0.5 + 0.5 * (nx * inv_l)
            nor_buf[j + 1] = 0.5 + 0.5 * (ny * inv_l)
            nor_buf[j + 2] = 0.5 + 0.5 * (nz * inv_l)
            nor_buf[j + 3] = 1.0

    for path, buf, cs in ((p_diff, diff_buf, "sRGB"), (p_rough, rough_buf, "Non-Color"), (p_nor, nor_buf, "Non-Color")):
        img = bpy.data.images.new(name=path.name, width=size, height=size, alpha=False)
        img.colorspace_settings.name = cs
        img.pixels[:] = buf
        img.filepath_raw = str(path)
        img.file_format = "PNG"
        img.save()
        bpy.data.images.remove(img)

    return {"diff": p_diff, "rough": p_rough, "nor_gl": p_nor}


def _build_gltf_pbr_mat(
    mat_name: str,
    diff_path: Optional[Path] = None,
    rough_path: Optional[Path] = None,
    nor_path: Optional[Path] = None,
    metal_path: Optional[Path] = None,
    uv_scale: Tuple[float, float] = (1.0, 1.0),
    base_color: Tuple[float, float, float, float] = (0.5, 0.5, 0.5, 1.0),
    metallic: float = 0.0,
    roughness: float = 0.5,
    normal_strength: float = 1.0,
    coat_weight: float = 0.0,
    coat_roughness: float = 0.06,
    transmission: float = 0.0,
    ior: float = 1.45,
    subsurface: float = 0.0,
    alpha: float = 1.0,
    emission_color: Optional[Tuple[float, float, float, float]] = None,
    emission_strength: float = 0.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(mat_name)
    if existing is not None:
        return existing

    mat = bpy.data.materials.new(name=mat_name)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    nt = mat.node_tree
    nodes = nt.nodes
    links = nt.links
    nodes.clear()

    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (640, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (240, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tex_coord = nodes.new("ShaderNodeTexCoord")
    tex_coord.location = (-780, 0)
    mapping = nodes.new("ShaderNodeMapping")
    mapping.location = (-560, 0)
    mapping.inputs["Scale"].default_value = (uv_scale[0], uv_scale[1], 1.0)
    links.new(tex_coord.outputs["UV"], mapping.inputs["Vector"])

    bsdf.inputs["Base Color"].default_value = base_color
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["IOR"].default_value = ior
    bsdf.inputs["Coat Weight"].default_value = coat_weight
    bsdf.inputs["Coat Roughness"].default_value = coat_roughness
    bsdf.inputs["Transmission Weight"].default_value = transmission
    bsdf.inputs["Subsurface Weight"].default_value = subsurface
    bsdf.inputs["Alpha"].default_value = alpha
    if emission_color is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = emission_color
        bsdf.inputs["Emission Strength"].default_value = emission_strength

    if diff_path and diff_path.exists():
        td = nodes.new("ShaderNodeTexImage")
        td.location = (-240, 300)
        td.image = _load_image_packed(diff_path, "sRGB")
        links.new(mapping.outputs["Vector"], td.inputs["Vector"])
        links.new(td.outputs["Color"], bsdf.inputs["Base Color"])

    if metal_path and metal_path.exists():
        tm = nodes.new("ShaderNodeTexImage")
        tm.location = (-240, 60)
        tm.image = _load_image_packed(metal_path, "Non-Color")
        links.new(mapping.outputs["Vector"], tm.inputs["Vector"])
        links.new(tm.outputs["Color"], bsdf.inputs["Metallic"])

    if rough_path and rough_path.exists():
        tr = nodes.new("ShaderNodeTexImage")
        tr.location = (-240, -180)
        tr.image = _load_image_packed(rough_path, "Non-Color")
        links.new(mapping.outputs["Vector"], tr.inputs["Vector"])
        links.new(tr.outputs["Color"], bsdf.inputs["Roughness"])

    if nor_path and nor_path.exists():
        tn = nodes.new("ShaderNodeTexImage")
        tn.location = (-240, -420)
        tn.image = _load_image_packed(nor_path, "Non-Color")
        nm = nodes.new("ShaderNodeNormalMap")
        nm.location = (30, -420)
        nm.inputs["Strength"].default_value = normal_strength
        links.new(mapping.outputs["Vector"], tn.inputs["Vector"])
        links.new(tn.outputs["Color"], nm.inputs["Color"])
        links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    return mat


def get_cc0_material(key: str, wet: float = 0.0, uv_scale: Tuple[float, float] = (1.0, 1.0)) -> bpy.types.Material:
    """Return a glTF-export-safe, image-backed PBR material from the CC0 library."""
    if key == "polymer_dark":
        key = "plastic_polymer"
    wtag = f"_wet{int(round(wet * 100))}" if wet > 0.05 else ""
    stag = "" if uv_scale == (1.0, 1.0) else f"_uv{int(uv_scale[0]*10)}x{int(uv_scale[1]*10)}"
    mat_name = f"DZ_CC0_{key}{wtag}{stag}"
    existing = bpy.data.materials.get(mat_name)
    if existing is not None:
        return existing

    # Special generated-map materials (glass, plastic, skin, water, weapon finishes)
    if key == "glass":
        if wet > 0.1:
            maps = _generate_procedural_image_set("glass_rain", (0.86, 0.92, 0.95), 0.05, 0.03, 5.5, 10.0, size=512, mode="raindrops")
            return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.0, normal_strength=1.2, transmission=0.92, ior=1.52, coat_weight=0.9, coat_roughness=0.03)
        maps = _generate_procedural_image_set("glass_clean", (0.88, 0.93, 0.96), 0.04, 0.02, 0.3, 6.0, size=256, mode="grain")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.0, normal_strength=0.15, transmission=0.95, ior=1.52, coat_weight=0.5, coat_roughness=0.02)

    if key == "water":
        maps = _generate_procedural_image_set("water_ripple", (0.14, 0.24, 0.27), 0.04, 0.02, 4.2, 8.0, size=512, mode="ripple")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.0, normal_strength=0.85, transmission=0.88, ior=1.333, coat_weight=1.0, coat_roughness=0.02)

    if key == "plastic_polymer":
        maps = _generate_procedural_image_set("polymer_stipple_v2", (0.12, 0.13, 0.14), 0.56, 0.08, 1.35, 36.0, size=512, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.02, normal_strength=0.38, coat_weight=wet * 0.7, coat_roughness=0.08)

    if key == "polymer_fde":
        maps = _generate_procedural_image_set("polymer_fde_stipple_v2", (0.40, 0.34, 0.25), 0.62, 0.08, 1.25, 34.0, size=512, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.01, normal_strength=0.34, coat_weight=wet * 0.65, coat_roughness=0.08)

    if key == "skin":
        maps = _generate_procedural_image_set("skin_human_pores_v2", (0.62, 0.45, 0.36), 0.54, 0.08, 0.85, 32.0, size=512, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.0, normal_strength=0.22, subsurface=0.28, coat_weight=wet * 0.55, coat_roughness=0.14)

    if key == "gunmetal":
        maps = _generate_procedural_image_set("parkerized_gunmetal_v2", (0.14, 0.155, 0.17), 0.44, 0.10, 1.15, 30.0, size=512, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.86, normal_strength=0.24, coat_weight=wet * 0.65, coat_roughness=0.10)

    if key == "blued_steel":
        maps = _generate_procedural_image_set("blued_steel_v2", (0.16, 0.18, 0.21), 0.36, 0.08, 1.0, 28.0, size=512, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.90, normal_strength=0.20, coat_weight=wet * 0.65, coat_roughness=0.08)

    if key == "brushed_steel":
        maps = _generate_procedural_image_set("brushed_steel_micro", (0.64, 0.67, 0.69), 0.28, 0.08, 1.2, 30.0, size=512, mode="grain")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.94, normal_strength=0.22)

    if key == "brass":
        maps = _generate_procedural_image_set("brass_micro", (0.76, 0.58, 0.26), 0.26, 0.08, 1.1, 20.0, size=512, mode="grain")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.95, normal_strength=0.20)

    if key == "copper":
        maps = _generate_procedural_image_set("copper_micro", (0.72, 0.39, 0.22), 0.30, 0.09, 1.2, 22.0, size=512, mode="grain")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.94, normal_strength=0.24)

    if key == "safety_orange":
        maps = _generate_procedural_image_set("safety_orange_coat", (0.80, 0.28, 0.08), 0.44, 0.08, 1.0, 16.0, size=256, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.02, normal_strength=0.18, coat_weight=wet * 0.55)

    if key == "emissive_red":
        return _build_gltf_pbr_mat(mat_name, base_color=(1.0, 0.12, 0.06, 1.0), metallic=0.0, roughness=0.2, emission_color=(1.0, 0.14, 0.04, 1.0), emission_strength=9.0)

    if key == "optic_lens":
        return _build_gltf_pbr_mat(mat_name, base_color=(0.12, 0.32, 0.38, 1.0), metallic=0.05, roughness=0.04, transmission=0.95, ior=1.01, coat_weight=0.45, coat_roughness=0.02)

    if key == "pedestal_dark":
        maps = _generate_procedural_image_set("pedestal_matte", (0.09, 0.095, 0.10), 0.68, 0.08, 1.1, 18.0, size=256, mode="pores")
        return _build_gltf_pbr_mat(mat_name, diff_path=maps["diff"], rough_path=maps["rough"], nor_path=maps["nor_gl"], uv_scale=uv_scale, metallic=0.10, normal_strength=0.22)

    # CC0 Poly Haven scanned texture sets
    cc0_specs = {
        "metal_plate": ("metal_plate", 0.85, 0.95, 0.0),
        "rusty_metal": ("rusty_metal", 0.30, 1.10, 0.0),
        "painted_metal": ("painted_metal", 0.35, 0.95, 0.08),
        "wood_walnut": ("wood_walnut", 0.0, 0.72, 0.04),
        "wood_weathered": ("wood_weathered", 0.0, 1.0, 0.0),
        "concrete": ("concrete", 0.0, 1.05, 0.0),
        "concrete_damaged": ("concrete_damaged", 0.0, 1.2, 0.0),
        "asphalt": ("asphalt", 0.0, 1.1, 0.0),
        "plaster": ("plaster", 0.0, 0.95, 0.0),
        "plaster_damaged": ("plaster_damaged", 0.0, 1.15, 0.0),
        "brick": ("brick", 0.0, 1.2, 0.0),
        "rubber": ("rubber", 0.0, 0.95, 0.0),
        "fabric_olive": ("fabric_olive", 0.0, 0.95, 0.0),
        "leather": ("leather", 0.0, 0.95, 0.04),
        "mud": ("mud", 0.0, 1.15, 0.0),
        "soil": ("soil", 0.0, 1.15, 0.0),
        "foliage": ("foliage", 0.0, 1.05, 0.0),
    }

    if key not in cc0_specs:
        raise KeyError(f"Unknown CC0 material key: {key}")

    folder, metallic_default, nor_str, base_coat = cc0_specs[key]
    tdir = CC0_TEX_DIR / folder
    diff_p = tdir / f"{folder}_diff.jpg"
    rough_p = tdir / f"{folder}_rough.jpg"
    nor_p = tdir / f"{folder}_nor_gl.jpg"
    metal_p = tdir / f"{folder}_metal.jpg"
    if not metal_p.exists():
        metal_p = None

    if wet > 0.05:
        diff_p, rough_p = _make_wet_variant_files(tdir, folder, wet=wet)
    elif key == "wood_walnut" and rough_p.exists():
        # Satin oiled walnut — eliminate razor-sharp bowling-ball softbox reflections
        _ensure_dir()
        out_r = VAR_TEX_DIR / "wood_walnut_satin_rough.png"
        if not out_r.exists():
            img = bpy.data.images.load(str(rough_p), check_existing=False)
            img.colorspace_settings.name = "Non-Color"
            px = list(img.pixels[:])
            for i in range(0, len(px), 4):
                v = max(0.46, min(0.82, px[i] * 0.55 + 0.38))
                px[i] = px[i + 1] = px[i + 2] = v
            img.pixels[:] = px
            img.filepath_raw = str(out_r)
            img.file_format = "PNG"
            img.save()
            bpy.data.images.remove(img)
        rough_p = out_r
    elif key == "brick" and rough_p.exists():
        # Matte unglazed clay brick
        _ensure_dir()
        out_r = VAR_TEX_DIR / "brick_matte_rough.png"
        if not out_r.exists():
            img = bpy.data.images.load(str(rough_p), check_existing=False)
            img.colorspace_settings.name = "Non-Color"
            px = list(img.pixels[:])
            for i in range(0, len(px), 4):
                v = max(0.76, min(0.96, px[i] * 0.35 + 0.65))
                px[i] = px[i + 1] = px[i + 2] = v
            img.pixels[:] = px
            img.filepath_raw = str(out_r)
            img.file_format = "PNG"
            img.save()
            bpy.data.images.remove(img)
        rough_p = out_r
    elif key == "foliage" and diff_p.exists():
        # Mute overly bright orange leaf specks for cohesive Second Bell palette
        _ensure_dir()
        out_d = VAR_TEX_DIR / "foliage_muted_diff.png"
        if not out_d.exists():
            img = bpy.data.images.load(str(diff_p), check_existing=False)
            img.colorspace_settings.name = "Non-Color"
            px = list(img.pixels[:])
            for i in range(0, len(px), 4):
                lum = 0.299 * px[i] + 0.587 * px[i + 1] + 0.114 * px[i + 2]
                px[i] = min(1.0, (px[i] * 0.45 + lum * 0.55) * 0.85)
                px[i + 1] = min(1.0, (px[i + 1] * 0.55 + lum * 0.45) * 0.85)
                px[i + 2] = min(1.0, (px[i + 2] * 0.45 + lum * 0.55) * 0.78)
            img.pixels[:] = px
            img.filepath_raw = str(out_d)
            img.file_format = "PNG"
            img.save()
            bpy.data.images.remove(img)
        diff_p = out_d

    return _build_gltf_pbr_mat(
        mat_name=mat_name,
        diff_path=diff_p if diff_p.exists() else None,
        rough_path=rough_p if rough_p.exists() else None,
        nor_path=nor_p if nor_p.exists() else None,
        metal_path=metal_p,
        uv_scale=uv_scale,
        metallic=metallic_default,
        normal_strength=nor_str * (1.0 - 0.25 * wet),
        coat_weight=max(base_coat, wet * 0.90),
        coat_roughness=0.04 if wet > 0.1 else 0.16,
    )
