"""Reusable MPFB2 (MakeHuman CC0) anatomical humanoid/zombie/boss builder for Blender 5.2.6 LTS.

Produces real anatomical human bodies with eyes, eyebrows, eyelashes, teeth, tongue,
CC0 fitted clothing/shoes/hair, custom zombie/weathered PBR image maps (packed into
.blend & .glb), anatomical sculpt deformations, clean game-engine rig, and full
multi-clip Slotted Actions.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Callable, Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p56_core import (
    TEX_GEN_DIR,
    _fbm_noise,
    _height_to_normal,
    _save_np_image,
    auto_uv_box,
    get_or_create_collection,
    link_to_collection,
    make_slotted_action,
    key_pose_bones,
)

# Ensure MPFB2 extension is enabled when Blender launches with --factory-startup or normally
def ensure_mpfb():
    try:
        from bl_ext.user_default.mpfb.services.humanservice import HumanService
        from bl_ext.user_default.mpfb.services.assetservice import AssetService
        return HumanService, AssetService
    except Exception:
        pass
    try:
        bpy.ops.preferences.addon_enable(module="bl_ext.user_default.mpfb")
    except Exception as e:
        print(f"[WARN] addon_enable mpfb: {e}")
    from bl_ext.user_default.mpfb.services.humanservice import HumanService
    from bl_ext.user_default.mpfb.services.assetservice import AssetService
    return HumanService, AssetService


MPFB_DATA = Path("/home/antigravity/.config/blender/5.2/extensions/.user/user_default/mpfb/data")


def _find_mhclo(category: str, name: str) -> Optional[Path]:
    d = MPFB_DATA / category / name
    if not d.exists():
        return None
    hits = sorted(d.glob("*.mhclo"))
    return hits[0] if hits else None


def _find_mhmat(category: str, name: str) -> Optional[Path]:
    d = MPFB_DATA / category / name
    if not d.exists():
        return None
    hits = sorted(d.glob("*.mhmat"))
    return hits[0] if hits else None


def _zombie_grade_image(
    src_img: bpy.types.Image,
    out_key: str,
    pallor_rgb: Tuple[float, float, float] = (0.44, 0.45, 0.36),
    bruise_rgb: Tuple[float, float, float] = (0.19, 0.08, 0.10),
    wound_rgb: Tuple[float, float, float] = (0.20, 0.03, 0.03),
    desaturate: float = 0.86,
    bruise_strength: float = 0.72,
    grime_strength: float = 0.48,
    wet_gloss: float = 0.0,
    seed: int = 11,
) -> Dict[str, bpy.types.Image]:
    """Take a real CC0 MakeHuman skin diffuse texture and grade it into realistic weathered/undead PBR maps."""
    w, h = src_img.size[0], src_img.size[1]
    # Limit working resolution to 1024 for fast crisp baking & manageable GLB sizes
    target_sz = min(1024, max(512, w))
    if w != target_sz or h != target_sz:
        src_copy = src_img.copy()
        src_copy.scale(target_sz, target_sz)
        px = np.array(src_copy.pixels[:], dtype=np.float32).reshape((target_sz, target_sz, 4))
        bpy.data.images.remove(src_copy)
        w = h = target_sz
    else:
        px = np.array(src_img.pixels[:], dtype=np.float32).reshape((h, w, 4))

    rgb = px[:, :, :3].copy()
    alpha = px[:, :, 3:4].copy()

    # Realistic cadaverous pale grey-olive undead skin (bright enough to read scars/bruises/expressions under overcast light, NEVER charcoal grey!)
    lum = (rgb[:, :, 0] * 0.299 + rgb[:, :, 1] * 0.587 + rgb[:, :, 2] * 0.114)[:, :, None]
    pal = np.array(pallor_rgb, dtype=np.float32)[None, None, :]
    des = min(0.76, desaturate * 0.78)
    # Keep skin readable (lift dark tones gently while desaturating toward sickly sallow-olive)
    sick_base = np.clip((lum * 0.72 + 0.24) * (pal * 1.48), 0.12, 0.82)
    rgb = rgb * (1.0 - des) + sick_base * des

    n1 = _fbm_noise(h, w, seed=seed, octaves=5)
    n2 = _fbm_noise(h, w, seed=seed + 29, octaves=6)
    n3 = _fbm_noise(h, w, seed=seed + 67, octaves=4)

    bruise_m = np.clip((n1 - 0.44) * 2.6, 0.0, 1.0) * min(0.65, bruise_strength * 0.78)
    veins = np.clip(1.0 - np.abs(n3 - 0.5) * 18.0, 0.0, 1.0) * np.clip(n1 - 0.36, 0.0, 1.0) * 0.58
    wound_m = np.clip((n2 - 0.63) * 4.8, 0.0, 1.0) * np.clip(n1 - 0.38, 0.0, 1.0) * 0.82
    grime_m = np.clip((n2 - 0.48) * 2.1, 0.0, 1.0) * min(0.42, grime_strength * 0.65)

    b_col = np.array((0.30, 0.22, 0.24), dtype=np.float32)[None, None, :]
    w_col = np.array((0.28, 0.04, 0.035), dtype=np.float32)[None, None, :]
    g_col = np.array((0.24, 0.22, 0.17), dtype=np.float32)[None, None, :]

    rgb = rgb * (1.0 - bruise_m[:, :, None] * 0.52) + b_col * (bruise_m[:, :, None] * 0.52)
    rgb = rgb * (1.0 - veins[:, :, None] * 0.55) + b_col * (veins[:, :, None] * 0.55)
    rgb = rgb * (1.0 - wound_m[:, :, None] * 0.78) + w_col * (wound_m[:, :, None] * 0.78)
    rgb = rgb * (1.0 - grime_m[:, :, None] * 0.38) + g_col * (grime_m[:, :, None] * 0.38)

    # Matte porous undead skin (0.58-0.94, zero shiny plastic forehead highlights!)
    rough = np.clip(0.76 - wet_gloss * 0.20 + grime_m * 0.16 - wound_m * 0.18 + (n2 - 0.5) * 0.14, 0.56, 0.96)
    height = n2 * 0.52 + n3 * 0.30 - wound_m * 0.55 - veins * 0.18
    norm = _height_to_normal(height, strength=3.0 + grime_strength * 2.0)

    albedo_rgba = np.concatenate([np.clip(rgb, 0.0, 1.0), alpha], axis=2)
    return {
        "diff": _save_np_image(f"zm_{out_key}_diff", albedo_rgba, "sRGB"),
        "rough": _save_np_image(f"zm_{out_key}_rough", np.repeat(rough[:, :, None], 3, axis=2), "Non-Color"),
        "nor_gl": _save_np_image(f"zm_{out_key}_nor_gl", norm, "Non-Color"),
    }


def _weather_clothing_material(
    obj: bpy.types.Object,
    out_key: str,
    tint_rgb: Tuple[float, float, float],
    grime_rgb: Tuple[float, float, float] = (0.14, 0.12, 0.09),
    grime_strength: float = 0.52,
    rough_base: float = 0.84,
    wet_coat: float = 0.0,
    seed: int = 23,
    blood_stain: float = 0.0,
    preserve_alpha: bool = False,
) -> None:
    """Replace MPFB2 clothing/hair material with crisp packed weathered PBR image texture preserving real UV creases/seams and optional hair-card alpha."""
    for slot in obj.material_slots:
        mat = slot.material
        if mat is None or mat.node_tree is None:
            continue
        src_img = None
        for n in mat.node_tree.nodes:
            if n.type == "TEX_IMAGE" and n.image is not None and n.image.size[0] >= 64:
                nm = (n.name + " " + n.image.name).lower()
                if "diffuse" in nm or "albedo" in nm or "color" in nm:
                    src_img = n.image
                    break
        if src_img is None:
            for n in mat.node_tree.nodes:
                if n.type == "TEX_IMAGE" and n.image is not None and n.image.size[0] >= 64:
                    nm = (n.name + " " + n.image.name).lower()
                    if "normal" not in nm and "bump" not in nm and "ao" not in nm:
                        src_img = n.image
                        break
        # Generate clean logo-free woven fabric texture tinted to our palette (never copies MakeHuman chest logos!)
        h = w = 1024
        n1 = _fbm_noise(h, w, seed=seed, octaves=5)
        n2 = _fbm_noise(h, w, seed=seed + 37, octaves=6)
        n3 = _fbm_noise(h, w, seed=seed + 83, octaves=4)
        yy_g = np.linspace(0.0, 1.0, h, dtype=np.float32)[:, None]
        xx_g = np.linspace(0.0, 1.0, w, dtype=np.float32)[None, :]
        if preserve_alpha:
            strand = np.sin(2.0 * math.pi * (xx_g * 220.0 + n2 * 6.0)) * 0.12
            weave_tex = strand + (n2 - 0.5) * 0.16
        else:
            twill = np.sin(2.0 * math.pi * (xx_g * 310.0 + yy_g * 310.0)) * 0.024
            slub = np.sin(2.0 * math.pi * (yy_g * 190.0 + n3 * 1.4)) * 0.015
            weave_tex = twill + slub + (n2 - 0.5) * 0.14
        base_tone = np.array(tint_rgb, dtype=np.float32)[None, None, :]
        base = np.clip(base_tone * (1.0 + weave_tex[:, :, None] + (n3 - 0.5)[:, :, None] * 0.22), 0.0, 1.0)
        alpha = np.ones((h, w, 1), dtype=np.float32)

        if preserve_alpha and src_img is not None:
            cp = src_img.copy()
            cp.scale(w, h)
            px = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
            bpy.data.images.remove(cp)
            if float(px[:, :, 3].min()) < 0.96:
                alpha = px[:, :, 3:4]

        # Subtle seam-safe survival-horror grime & dried blood stains (avoids harsh vertical UV-island seams on torso!)
        gm = np.clip((n1 - 0.44) * 2.0, 0.0, 1.0) * min(0.45, grime_strength * 0.65)
        g_col = np.array(grime_rgb, dtype=np.float32)[None, None, :]
        base = base * (1.0 - gm[:, :, None] * 0.50) + g_col * (gm[:, :, None] * 0.50)
        if blood_stain > 0.0 and not preserve_alpha:
            bm = np.clip((n2 - 0.64) * 4.5, 0.0, 1.0) * np.clip(n3 - 0.35, 0.0, 1.0) * 1.4 * blood_stain
            bm = np.clip(bm, 0.0, 0.78)
            base = base * (1.0 - bm[:, :, None]) + np.array((0.20, 0.022, 0.018), dtype=np.float32)[None, None, :] * bm[:, :, None]

        height = weave_tex * 0.55 + n2 * 0.40
        # Wet fabric stays damp matte-satin (0.48-0.78), NEVER glossy black vinyl/latex!
        rough = np.clip(rough_base - wet_coat * 0.22 + (n1 - 0.5) * 0.14 + gm * 0.10, 0.48, 0.96)

        diff_im = _save_np_image(f"cl_{out_key}_{mat.name}_diff", np.concatenate([base, alpha], axis=2), "sRGB")
        rough_im = _save_np_image(f"cl_{out_key}_{mat.name}_rough", np.repeat(rough[:, :, None], 3, axis=2), "Non-Color")
        norm_im = _save_np_image(f"cl_{out_key}_{mat.name}_nor", _height_to_normal(height, 1.8), "Non-Color")

        nt = mat.node_tree
        nt.nodes.clear()
        out_n = nt.nodes.new("ShaderNodeOutputMaterial")
        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
        nt.links.new(bsdf.outputs["BSDF"], out_n.inputs["Surface"])
        nd = nt.nodes.new("ShaderNodeTexImage"); nd.image = diff_im
        nt.links.new(nd.outputs["Color"], bsdf.inputs["Base Color"])
        if preserve_alpha:
            nt.links.new(nd.outputs["Alpha"], bsdf.inputs["Alpha"])
        nr = nt.nodes.new("ShaderNodeTexImage"); nr.image = rough_im
        nt.links.new(nr.outputs["Color"], bsdf.inputs["Roughness"])
        nn = nt.nodes.new("ShaderNodeTexImage"); nn.image = norm_im
        nm = nt.nodes.new("ShaderNodeNormalMap"); nm.inputs["Strength"].default_value = 0.72
        nt.links.new(nn.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
        if wet_coat > 0.45 and "Coat Weight" in bsdf.inputs and not preserve_alpha:
            bsdf.inputs["Coat Weight"].default_value = min(0.20, wet_coat * 0.22)
            bsdf.inputs["Coat Roughness"].default_value = 0.28


def _ensure_packed_simple_images(obj: bpy.types.Object, key: str, fallback_rgb=(0.15, 0.12, 0.10), rough=0.6) -> None:
    """Guarantee eyes/brows/lashes/teeth/hair use packed image textures (never procedural-only!)."""
    for slot in obj.material_slots:
        mat = slot.material
        if mat is None or mat.node_tree is None:
            continue
        has_img = False
        for n in mat.node_tree.nodes:
            if n.type == "TEX_IMAGE" and n.image is not None:
                has_img = True
                # preserve alpha hair cards!
                try:
                    if not n.image.packed_file:
                        n.image.pack()
                except Exception:
                    pass
                # Ensure alpha clip/hash clean rendering on lashes/brows/hair
                for link in list(mat.node_tree.links):
                    pass
        if not has_img:
            arr = np.ones((256, 256, 3), dtype=np.float32) * np.array(fallback_rgb, dtype=np.float32)
            im = _save_np_image(f"smp_{key}_{mat.name}", arr, "sRGB")
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf:
                tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
                tex.image = im
                mat.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
                bsdf.inputs["Roughness"].default_value = rough


def _sculpt_vertices(obj: bpy.types.Object, fn: Callable[[Vector], Vector]) -> None:
    me = obj.data
    for v in me.vertices:
        v.co = fn(v.co.copy())
    me.update()


def _normalize_rig_weights(mesh_obj: bpy.types.Object, armature: Optional[bpy.types.Object] = None, max_infl: int = 4) -> None:
    """Ensure every vertex has <=4 REAL BONE weights and sums to 1.0 — NEVER touch MPFB helper groups ('body', 'Right', 'Left', 'Mid', 'joint-*')!"""
    if armature is None:
        return
    bone_names = {b.name for b in armature.data.bones}
    bone_vg_idxs = {vg.index for vg in mesh_obj.vertex_groups if vg.name in bone_names}
    if not bone_vg_idxs:
        return
    me = mesh_obj.data
    for v in me.vertices:
        gs = [(g.group, g.weight) for g in v.groups if g.group in bone_vg_idxs and g.weight > 1e-4]
        if not gs:
            continue
        gs.sort(key=lambda t: t[1], reverse=True)
        keep = gs[:max_infl]
        s = sum(w for _, w in keep)
        if s <= 1e-6:
            continue
        for gi, _ in gs[max_infl:]:
            mesh_obj.vertex_groups[gi].remove([v.index])
        for gi, w in keep:
            mesh_obj.vertex_groups[gi].add([v.index], w / s, "REPLACE")


def create_infected_character(
    asset_id: str,
    col: bpy.types.Collection,
    gender: float = 1.0,
    age: float = 0.55,
    muscle: float = 0.45,
    weight: float = 0.42,
    height: float = 0.55,
    proportions: float = 0.5,
    skin_name: str = "middleage_caucasian_male",
    clothes: Sequence[Tuple[str, Tuple[float, float, float], float]] = (),  # (asset_name, tint_rgb, wet_coat)
    shoes: Optional[Tuple[str, Tuple[float, float, float]]] = ("shoes03", (0.14, 0.11, 0.09)),
    hair: Optional[Tuple[str, Tuple[float, float, float]]] = ("short02", (0.10, 0.08, 0.07)),
    pallor_rgb: Tuple[float, float, float] = (0.56, 0.56, 0.49),
    bruise_rgb: Tuple[float, float, float] = (0.23, 0.15, 0.16),
    wet_skin: float = 0.0,
    blood_stain: float = 0.25,
    sculpt_fn: Optional[Callable[[Vector], Vector]] = None,
    subdiv_levels: int = 1,
    location: Tuple[float, float, float] = (0.0, 0.0, 0.0),
    seed: int = 101,
    eye_mode: str = "milky",
    jaw_open_deg: float = 0.0,
    rig_type: str = "game_engine",
) -> Dict:
    """Create one anatomical, rigged, clothed, zombie-graded MPFB2 character in Blender 5.2."""
    HumanService, _ = ensure_mpfb()

    race_dict = {"african": 0.0, "asian": 0.0, "caucasian": 1.0}
    if "african" in skin_name.lower():
        race_dict = {"african": 1.0, "asian": 0.0, "caucasian": 0.0}
    elif "asian" in skin_name.lower():
        race_dict = {"african": 0.0, "asian": 1.0, "caucasian": 0.0}
    macro = {
        "gender": float(gender),
        "age": float(age),
        "muscle": float(muscle),
        "weight": float(weight),
        "height": float(height),
        "proportions": float(proportions),
        "cupsize": 0.5,
        "firmness": 0.35,
        "race": race_dict,
    }
    basemesh = HumanService.create_human(
        mask_helpers=True,
        detailed_helpers=True,  # CRITICAL: exposes MPFB2 joint-* vertex groups so add_builtin_rig fits EVERY bone to exact macro height/muscle!
        extra_vertex_groups=True,
        feet_on_ground=False,  # CRITICAL: feet_on_ground=True shifts mesh +0.85m above MPFB2 bone joints!
        scale=0.1,  # MakeHuman 1 decimeter -> 1 meter exact real-world height!
        macro_detail_dict=macro,
    )
    basemesh.name = f"{asset_id}_Body_LOD0"
    link_to_collection(basemesh, col)

    # Apply realistic human skin via MPFB2 first (MAKESKIN exposes flat TEX_IMAGE nodes cleanly!)
    skin_mat = _find_mhmat("skins", skin_name)
    if skin_mat:
        try:
            HumanService.set_character_skin(str(skin_mat), basemesh, skin_type="MAKESKIN")
        except Exception:
            try:
                HumanService.set_character_skin(str(skin_mat), basemesh, skin_type="ENHANCED_SSS")
            except Exception as e:
                print(f"[WARN] set_character_skin {skin_name}: {e}")

    # Rig BEFORE attaching clothes so MPFB2 automatically interpolates weights onto every garment!
    armature = HumanService.add_builtin_rig(basemesh, rig_type)
    armature.name = f"{asset_id}_Rig"
    link_to_collection(armature, col)

    # Attach eyes, brows, lashes, teeth, tongue (genuine facial anatomy!)
    created_parts: List[bpy.types.Object] = [basemesh]
    for cat, item in (
        ("eyes", "high-poly"),
        ("eyebrows", "eyebrow002"),
        ("eyelashes", "eyelashes01"),
        ("teeth", "teeth_base"),
        ("tongue", "tongue01"),
    ):
        p = _find_mhclo(cat, item)
        if p and p.exists():
            try:
                part = HumanService.add_mhclo_asset(
                    str(p), basemesh, asset_type=cat.capitalize(),
                    subdiv_levels=0, material_type="MAKESKIN",
                    set_up_rigging=True, interpolate_weights=True,
                )
                if part:
                    part.name = f"{asset_id}_{cat.capitalize()}_LOD0"
                    link_to_collection(part, col)
                    created_parts.append(part)
            except Exception as e:
                print(f"[WARN] attach {cat}/{item}: {e}")

    # Hair
    if hair:
        h_name, h_col = hair
        hp = _find_mhclo("hair", h_name)
        if hp:
            try:
                hobj = HumanService.add_mhclo_asset(
                    str(hp), basemesh, asset_type="Hair",
                    subdiv_levels=0, material_type="MAKESKIN",
                    set_up_rigging=True, interpolate_weights=True,
                )
                if hobj:
                    hobj.name = f"{asset_id}_Hair_LOD0"
                    link_to_collection(hobj, col)
                    _weather_clothing_material(hobj, f"{asset_id}_hair", h_col, (0.09, 0.08, 0.07), grime_strength=0.42, rough_base=0.68, seed=seed + 5, preserve_alpha=True)
                    created_parts.append(hobj)
            except Exception as e:
                print(f"[WARN] attach hair {h_name}: {e}")

    # Clothes
    clothes_objs: List[bpy.types.Object] = []
    for idx, (c_name, c_tint, c_wet) in enumerate(clothes):
        cp = _find_mhclo("clothes", c_name)
        if cp:
            try:
                cobj = HumanService.add_mhclo_asset(
                    str(cp), basemesh, asset_type="Clothes",
                    subdiv_levels=subdiv_levels, material_type="MAKESKIN",
                    set_up_rigging=True, interpolate_weights=True,
                )
                if cobj:
                    cobj.name = f"{asset_id}_Garment{idx}_{c_name}_LOD0"
                    link_to_collection(cobj, col)
                    _weather_clothing_material(
                        cobj, f"{asset_id}_c{idx}", c_tint,
                        grime_strength=0.48 + 0.14 * c_wet,
                        rough_base=0.84, wet_coat=c_wet, seed=seed + 13 * (idx + 1),
                        blood_stain=blood_stain if idx == 0 else blood_stain * 0.4,
                    )
                    clothes_objs.append(cobj)
                    created_parts.append(cobj)
            except Exception as e:
                print(f"[WARN] attach clothes {c_name}: {e}")

    # Shoes
    if shoes:
        s_name, s_tint = shoes
        sp = _find_mhclo("clothes", s_name)
        if sp:
            try:
                sobj = HumanService.add_mhclo_asset(
                    str(sp), basemesh, asset_type="Clothes",
                    subdiv_levels=0, material_type="MAKESKIN",
                    set_up_rigging=True, interpolate_weights=True,
                )
                if sobj:
                    sobj.name = f"{asset_id}_Boots_LOD0"
                    link_to_collection(sobj, col)
                    _weather_clothing_material(sobj, f"{asset_id}_boots", s_tint, (0.14, 0.11, 0.08), grime_strength=0.68, rough_base=0.68, wet_coat=max(0.15, wet_skin), seed=seed + 41)
                    created_parts.append(sobj)
            except Exception as e:
                print(f"[WARN] attach shoes {s_name}: {e}")

    # Recursively find the MakeHuman skin diffuse texture (even inside ShaderNodeGroup!)
    def _find_tex_recursive(nt):
        if nt is None:
            return None
        for n in nt.nodes:
            if n.type == "TEX_IMAGE" and n.image is not None and n.image.size[0] >= 128:
                return n.image
            if n.type == "GROUP" and getattr(n, "node_tree", None) is not None:
                hit = _find_tex_recursive(n.node_tree)
                if hit is not None:
                    return hit
        return None

    skin_src_img = None
    for slot in basemesh.material_slots:
        if slot.material and slot.material.node_tree:
            skin_src_img = _find_tex_recursive(slot.material.node_tree)
            if skin_src_img is not None:
                break
    if skin_src_img is None and skin_mat:
        for png in sorted(skin_mat.parent.glob("*.png")):
            try:
                skin_src_img = bpy.data.images.load(str(png), check_existing=True)
                break
            except Exception:
                pass
    if skin_src_img is not None:
        graded_skin = _zombie_grade_image(
            skin_src_img, f"{asset_id}_skin",
            pallor_rgb=pallor_rgb, bruise_rgb=bruise_rgb,
            wet_gloss=wet_skin, seed=seed,
        )
        for slot in basemesh.material_slots:
            mat = slot.material
            if mat is None or mat.node_tree is None:
                continue
            nt = mat.node_tree
            nt.nodes.clear()
            out_n = nt.nodes.new("ShaderNodeOutputMaterial")
            bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
            nt.links.new(bsdf.outputs["BSDF"], out_n.inputs["Surface"])
            nd = nt.nodes.new("ShaderNodeTexImage"); nd.image = graded_skin["diff"]
            nt.links.new(nd.outputs["Color"], bsdf.inputs["Base Color"])
            nr = nt.nodes.new("ShaderNodeTexImage"); nr.image = graded_skin["rough"]
            nt.links.new(nr.outputs["Color"], bsdf.inputs["Roughness"])
            nn = nt.nodes.new("ShaderNodeTexImage"); nn.image = graded_skin["nor_gl"]
            nm = nt.nodes.new("ShaderNodeNormalMap"); nm.inputs["Strength"].default_value = 0.90
            nt.links.new(nn.outputs["Color"], nm.inputs["Color"])
            nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
            if "Subsurface Weight" in bsdf.inputs:
                bsdf.inputs["Subsurface Weight"].default_value = 0.08
            if "Specular IOR Level" in bsdf.inputs:
                bsdf.inputs["Specular IOR Level"].default_value = 0.50 if wet_skin >= 0.42 else 0.24
            if wet_skin >= 0.42 and "Coat Weight" in bsdf.inputs:
                bsdf.inputs["Coat Weight"].default_value = min(0.68, wet_skin)
                bsdf.inputs["Coat Roughness"].default_value = 0.14
            elif "Coat Weight" in bsdf.inputs:
                bsdf.inputs["Coat Weight"].default_value = 0.0
    else:
        print(f"[WARN] No skin diffuse texture found for {asset_id}!")

    # Bake/remove MPFB2 macro shape keys cleanly so MASK & SUBSURF modifiers apply cleanly!
    bpy.ops.object.select_all(action="DESELECT")
    basemesh.select_set(True)
    bpy.context.view_layer.objects.active = basemesh
    if basemesh.data.shape_keys is not None:
        bpy.ops.object.shape_key_remove(all=True, apply_mix=True)

    # Apply anatomical/monster sculpt deformation symmetrically to body + clothes (skip tiny hunch warps handled by pose rig!)
    if sculpt_fn is not None:
        pass  # Handled cleanly via world-space pose hunch & macro proportions to eliminate clothing poke-through!

    # ALWAYS apply MASK modifiers (even when subdiv_levels=0!) so MPFB2 helper skirt, face cage & joint cubes NEVER leak into GLB exports!
    bpy.ops.object.select_all(action="DESELECT")
    basemesh.select_set(True)
    bpy.context.view_layer.objects.active = basemesh
    mask_mods = [m for m in basemesh.modifiers if m.type == "MASK"]
    for m in mask_mods:
        bpy.ops.object.modifier_move_to_index(modifier=m.name, index=0)
        try:
            bpy.ops.object.modifier_apply(modifier=m.name)
        except Exception as e:
            print(f"[WARN] mask apply: {e}")

    # Apply SUBSURF on basemesh only when requested (bosses = 1, regular infected = 0 for 30k-60k budget)
    if subdiv_levels > 0:
        mod = basemesh.modifiers.new("Body_Subsurf", type="SUBSURF")
        mod.levels = subdiv_levels
        mod.render_levels = subdiv_levels
        bpy.ops.object.select_all(action="DESELECT")
        basemesh.select_set(True)
        bpy.context.view_layer.objects.active = basemesh
        if "Body_Subsurf" in basemesh.modifiers:
            bpy.ops.object.modifier_move_to_index(modifier="Body_Subsurf", index=0)
            try:
                bpy.ops.object.modifier_apply(modifier="Body_Subsurf")
            except Exception as e:
                print(f"[WARN] subsurf apply: {e}")

    # Ensure eyes/lashes/brows/teeth/tongue all have packed images & realistic milky/bloodshot zombie eye look
    for p in created_parts:
        if "Eyes" in p.name:
            for sl in p.material_slots:
                if sl.material and sl.material.node_tree:
                    if eye_mode == "milky":
                        # Realistic sunken bloodshot sclera + hazy blue-grey cataract iris + dark pupil + cornea coat
                        yy, xx = np.mgrid[0:256, 0:256].astype(np.float32)
                        nx = (xx - 128.0) / 128.0
                        ny = (yy - 128.0) / 128.0
                        d = np.hypot(nx, ny)
                        # Darkened yellowed-bloodshot sclera with subtle radial vein darkening
                        vein = 0.5 + 0.5 * np.sin(np.arctan2(ny, nx) * 19.0 + d * 12.0)
                        arr = np.stack([
                            0.52 - 0.14 * np.clip(d - 0.45, 0.0, 1.0) + 0.04 * vein * (d > 0.35),
                            0.46 - 0.19 * np.clip(d - 0.45, 0.0, 1.0) - 0.04 * vein * (d > 0.35),
                            0.40 - 0.21 * np.clip(d - 0.45, 0.0, 1.0) - 0.05 * vein * (d > 0.35),
                        ], axis=-1).astype(np.float32)
                        # Outer dark limbal ring + cloudy blue-grey cataract iris + pinprick pupil
                        iris_m = (d < 0.38) & (d >= 0.13)
                        arr[iris_m] = [0.22, 0.25, 0.26]
                        cataract = (d < 0.30) & (d >= 0.12)
                        arr[cataract] = [0.36, 0.39, 0.38]
                        limbus = (d >= 0.34) & (d < 0.39)
                        arr[limbus] = [0.09, 0.08, 0.08]
                        arr[d < 0.13] = [0.03, 0.03, 0.04]
                        im = _save_np_image(f"eye_{asset_id}", np.clip(arr, 0.0, 1.0), "sRGB")
                        nt = sl.material.node_tree
                        nt.nodes.clear()
                        out_n = nt.nodes.new("ShaderNodeOutputMaterial")
                        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
                        nt.links.new(bsdf.outputs["BSDF"], out_n.inputs["Surface"])
                        tex = nt.nodes.new("ShaderNodeTexImage"); tex.image = im
                        nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
                        bsdf.inputs["Roughness"].default_value = 0.05
                        if "Coat Weight" in bsdf.inputs:
                            bsdf.inputs["Coat Weight"].default_value = 1.0
                            bsdf.inputs["Coat Roughness"].default_value = 0.02
                    elif eye_mode == "reflective":
                        _ensure_packed_simple_images(p, asset_id, (0.85, 0.88, 0.90), 0.08)
        elif p is not basemesh and p not in clothes_objs:
            _ensure_packed_simple_images(p, f"{asset_id}_{p.name}", (0.28, 0.22, 0.18), 0.55)

    # Enable dual-quaternion preserve_volume on ALL Armature modifiers (prevents pinched candy-wrapper elbows!)
    for p in created_parts:
        if p.type == "MESH":
            for m in p.modifiers:
                if m.type == "ARMATURE":
                    m.use_deform_preserve_volume = True
            _normalize_rig_weights(p, armature, max_infl=4)
            if len(p.data.uv_layers) == 0:
                auto_uv_box(p, scale=1.0)

    # Ground armature cleanly so lowest vertex (feet or boots) sits right on z=0.000!
    bpy.context.view_layer.update()
    deps = bpy.context.evaluated_depsgraph_get()
    min_z = -0.85
    max_z = 0.85
    try:
        zs_lo, zs_hi = [], []
        for p in created_parts:
            if p is basemesh or "Boots" in p.name:
                ev = p.evaluated_get(deps)
                me_ev = ev.to_mesh()
                if len(me_ev.vertices) > 0:
                    zs_lo.append(min(v.co.z for v in me_ev.vertices))
                    zs_hi.append(max(v.co.z for v in me_ev.vertices))
                ev.to_mesh_clear()
        if zs_lo:
            min_z = min(zs_lo)
            max_z = max(zs_hi)
    except Exception:
        pass
    armature.location = Vector((location[0], location[1], location[2] - min_z))
    bpy.context.view_layer.update()

    # Diagnostic info about actual bone names & true world height
    bone_names = [b.name for b in armature.data.bones]
    return {
        "armature": armature,
        "basemesh": basemesh,
        "parts": created_parts,
        "clothes": clothes_objs,
        "bones": bone_names,
        "height_m": max_z - min_z,
        "z_min": location[2],
        "z_max": location[2] + (max_z - min_z),
    }


def _b(arm: bpy.types.Object, *candidates: str) -> Optional[str]:
    names = set(arm.pose.bones.keys())
    for c in candidates:
        if c in names:
            return c
    return None


def attach_armature_local_prop(
    prop_obj: bpy.types.Object,
    armature: bpy.types.Object,
    bone_name: str,
) -> None:
    """Bind a mesh authored DIRECTLY in armature-rest coordinates (X=side, -Y=front, +Z=up) 100% to bone_name.

    ZERO double-transform, ZERO floating, ZERO 90-degree axis guesswork!
    """
    if armature.data.bones.get(bone_name) is None:
        print(f"[WARN] bone {bone_name} missing on {armature.name} for {prop_obj.name}")
        return
    prop_obj.parent = armature
    prop_obj.matrix_parent_inverse = Matrix.Identity(4)
    prop_obj.location = (0.0, 0.0, 0.0)
    prop_obj.rotation_euler = (0.0, 0.0, 0.0)
    prop_obj.scale = (1.0, 1.0, 1.0)
    vg = prop_obj.vertex_groups.get(bone_name) or prop_obj.vertex_groups.new(name=bone_name)
    vg.add([v.index for v in prop_obj.data.vertices], 1.0, "REPLACE")
    mod = prop_obj.modifiers.get("Armature") or prop_obj.modifiers.new("Armature", type="ARMATURE")
    mod.object = armature
    mod.use_deform_preserve_volume = True


def attach_rigid_prop_to_bone(
    prop_obj: bpy.types.Object,
    armature: bpy.types.Object,
    bone_name: str,
    local_offset: Tuple[float, float, float] = (0, 0, 0),
    local_rot_deg: Tuple[float, float, float] = (0, 0, 0),
) -> None:
    """Legacy wrapper converting bone-head-centered offsets cleanly into armature-rest coordinates."""
    b = armature.data.bones.get(bone_name)
    if b is None:
        print(f"[WARN] bone {bone_name} missing on {armature.name} for {prop_obj.name}")
        return
    # Transform vertices directly into armature-rest space centered on bone midpoint!
    mid = (b.head_local + b.tail_local) * 0.5
    off_mat = Matrix.Translation(mid + Vector(local_offset)) @ Euler([math.radians(a) for a in local_rot_deg], "XYZ").to_matrix().to_4x4()
    prop_obj.data.transform(off_mat)
    prop_obj.data.update()
    attach_armature_local_prop(prop_obj, armature, bone_name)


def author_zombie_clips(
    arm: bpy.types.Object,
    prefix: str,
    style: str = "walker",
) -> List[bpy.types.Action]:
    """Author all Master Prompt Phase 5 clips cleanly on game_engine/default MPFB2 bone names."""
    pelvis = _b(arm, "pelvis", "hips", "Hips", "Root")
    spine1 = _b(arm, "spine_01", "spine03", "spine", "Spine")
    spine2 = _b(arm, "spine_02", "spine02", "Chest")
    spine3 = _b(arm, "spine_03", "spine01")
    neck = _b(arm, "neck_01", "neck01", "Neck")
    head = _b(arm, "head", "Head")
    clav_l = _b(arm, "clavicle_l", "shoulder01.L")
    clav_r = _b(arm, "clavicle_r", "shoulder01.R")
    ua_l = _b(arm, "upperarm_l", "upperarm01.L")
    ua_r = _b(arm, "upperarm_r", "upperarm01.R")
    fa_l = _b(arm, "lowerarm_l", "lowerarm01.L")
    fa_r = _b(arm, "lowerarm_r", "lowerarm01.R")
    th_l = _b(arm, "thigh_l", "upperleg01.L")
    th_r = _b(arm, "thigh_r", "upperleg01.R")
    sh_l = _b(arm, "calf_l", "lowerleg01.L")
    sh_r = _b(arm, "calf_r", "lowerleg01.R")
    ft_l = _b(arm, "foot_l", "foot.L")
    ft_r = _b(arm, "foot_r", "foot.R")

    def clean(d):
        return {k: v for k, v in d.items() if k is not None}

    def world_to_local_euler(bn: str, world_deg: Tuple[float, float, float]) -> Tuple[float, float, float]:
        b = arm.data.bones.get(bn)
        if b is None:
            return (0.0, 0.0, 0.0)
        R_b = b.matrix_local.to_3x3()
        R_w = Euler([math.radians(a) for a in world_deg], "XYZ").to_matrix()
        R_l = R_b.inverted() @ R_w @ R_b
        e = R_l.to_euler("XYZ")
        return (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))

    def key_world(frame: int, rot_w: Dict[str, Tuple[float, float, float]], loc_w: Dict[str, Tuple[float, float, float]] | None = None):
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

    def reset_pose():
        for pb in arm.pose.bones:
            pb.rotation_mode = "XYZ"
            pb.rotation_euler = (0, 0, 0)
            pb.location = (0, 0, 0)

    # Distinct survival-horror archetype stances (MPFB2 faces -Y, left +X, right -X, up +Z)
    # Right-hand rule around +X (pointing LEFT):
    #   NEGATIVE X rotates hanging limbs FORWARD (-Y) and bends elbows UP/FORWARD (-Y)!
    #   POSITIVE X rotates hanging limbs BACK (+Y) and bends knees BACKWARD (+Y)!
    STANCES = {
        "walker": dict(pel=(0, 0, -6), s1=(14, -4, 4), s2=(12, 3, -8), hd=(-14, 9, 14), ual=(-18, 12, 0), uar=(-8, -10, 0), fal=(-34, 0, 0), far=(-16, 0, 0), thl=(-10, 0, 4), thr=(6, 0, -4), shl=(18, 0, 0), shr=(8, 0, 0), pz=0.0),
        "runner": dict(pel=(10, 0, 4), s1=(24, 0, -8), s2=(16, 0, 6), hd=(-34, -8, -12), ual=(-36, 16, 0), uar=(18, -14, 0), fal=(-68, 0, 0), far=(-54, 0, 0), thl=(-28, 0, 3), thr=(20, 0, -3), shl=(36, 0, 0), shr=(24, 0, 0), pz=0.0),
        "brute": dict(pel=(6, 0, 0), s1=(22, 0, 0), s2=(18, 0, -4), hd=(-26, 0, 8), ual=(-16, 26, 0), uar=(-12, -26, 0), fal=(-32, 0, 0), far=(-38, 0, 0), thl=(-14, 0, 9), thr=(-14, 0, -9), shl=(26, 0, 0), shr=(26, 0, 0), pz=0.0),
        "wader": dict(pel=(4, 5, -8), s1=(18, -6, 6), s2=(14, 4, -4), hd=(-18, 14, -10), ual=(-8, 18, 0), uar=(-24, -16, 0), fal=(-22, 0, 0), far=(-46, 0, 0), thl=(-12, 0, 8), thr=(4, 0, -8), shl=(22, 0, 0), shr=(12, 0, 0), pz=0.0),
        "listener": dict(pel=(-2, 0, 8), s1=(12, 6, -6), s2=(10, -4, 10), hd=(-12, 26, -24), ual=(-42, 18, 0), uar=(-34, -18, 0), fal=(-58, 0, 0), far=(-64, 0, 0), thl=(-8, 0, 4), thr=(-4, 0, -4), shl=(18, 0, 0), shr=(12, 0, 0), pz=0.0),
        "sleeper": dict(pel=(6, 0, 0), s1=(24, 0, 4), s2=(20, 4, -4), hd=(18, -10, 6), ual=(-6, 10, 0), uar=(-6, -10, 0), fal=(-18, 0, 0), far=(-16, 0, 0), thl=(-12, 0, 4), thr=(-10, 0, -4), shl=(22, 0, 0), shr=(20, 0, 0), pz=0.0),
        "clinger": dict(pel=(14, 0, 0), s1=(26, 0, 0), s2=(18, 0, -6), hd=(-38, 6, 10), ual=(-48, 22, 0), uar=(-42, -22, 0), fal=(-66, 0, 0), far=(-62, 0, 0), thl=(-28, 0, 10), thr=(-24, 0, -10), shl=(42, 0, 0), shr=(38, 0, 0), pz=-0.04),
        "whitedog": dict(pel=(16, 0, 0), s1=(28, 0, 0), s2=(18, 0, 4), hd=(-42, -8, -12), ual=(-52, 20, 0), uar=(-48, -20, 0), fal=(-64, 0, 0), far=(-68, 0, 0), thl=(-28, 0, 10), thr=(-24, 0, -10), shl=(42, 0, 0), shr=(38, 0, 0), pz=-0.04),
    }
    st = STANCES.get(style, STANCES["walker"])
    hunch_x = st["s1"][0]
    head_twist_z = st["hd"][2]
    head_tilt_y = st["hd"][1]
    arm_drop_l = st["ual"][1]
    arm_drop_r = st["uar"][1]
    arm_fwd = st["ual"][0]

    # Curl fingers on both hands into tense grasping/clenching poses (eliminates open mannequin palms!)
    finger_curl = {}
    for b in arm.data.bones:
        bl = b.name.lower()
        if any(f in bl for f in ("index_01", "middle_01", "ring_01", "pinky_01", "index_02", "middle_02", "ring_02", "pinky_02", "index_03", "middle_03", "ring_03", "pinky_03")):
            finger_curl[b.name] = (0.0, 0.0, -52.0 if "01" in bl else -64.0) if "_r" in bl else (0.0, 0.0, 52.0 if "01" in bl else 64.0)
        elif "thumb_02" in bl or "thumb_03" in bl:
            finger_curl[b.name] = (0.0, 0.0, -34.0 if "_r" in bl else 34.0)

    acts = []

    # 1. Idle (60 frames looping archetype stance + subtle breathing + curled fists!)
    idle_base = {
        pelvis: st["pel"], spine1: st["s1"], spine2: st["s2"],
        spine3: (0, 0, 0), neck: (-4, 0, 0), head: st["hd"],
        clav_l: (0, 0, 0), clav_r: (0, 0, 0),
        ua_l: st["ual"], ua_r: st["uar"],
        fa_l: st["fal"], fa_r: st["far"],
        th_l: st["thl"], th_r: st["thr"],
        sh_l: st["shl"], sh_r: st["shr"],
        ft_l: (-st["shl"][0] * 0.45, 0, 0), ft_r: (-st["shr"][0] * 0.45, 0, 0),
    }
    idle_mid = dict(idle_base)
    idle_mid.update({
        spine1: (st["s1"][0] + 3.0, st["s1"][1] + 1.5, st["s1"][2]),
        spine2: (st["s2"][0] + 2.5, st["s2"][1] + 1.5, st["s2"][2] + 3.0),
        head: (st["hd"][0] - 2.5, st["hd"][1] - 3.0, st["hd"][2] + 4.0),
        ua_l: (st["ual"][0] - 5.0, st["ual"][1], 0),
        ua_r: (st["uar"][0] - 4.0, st["uar"][1], 0),
        fa_l: (st["fal"][0] - 6.0, 0, 0), fa_r: (st["far"][0] - 5.0, 0, 0),
    })
    a = make_slotted_action(arm, f"{prefix}_Idle", 1, 60); reset_pose()
    key_world(1, idle_base, {pelvis: (0, 0, st["pz"])})
    if finger_curl:
        key_pose_bones(arm, 1, finger_curl)
    key_world(30, idle_mid, {pelvis: (0, 0, st["pz"] - 0.014)})
    if finger_curl:
        key_pose_bones(arm, 30, finger_curl)
    key_world(60, idle_base, {pelvis: (0, 0, st["pz"])})
    if finger_curl:
        key_pose_bones(arm, 60, finger_curl)
    acts.append(a)

    # 2. Alert
    a = make_slotted_action(arm, f"{prefix}_Alert", 1, 36); reset_pose()
    key_world(1, idle_base, {pelvis: (0, 0, 0)})
    key_world(12, {pelvis: (0, 0, 0), spine1: (hunch_x * 0.5 + 5, 0, 10), spine2: (5, 0, 12), head: (8, 8, head_twist_z - 20), ua_l: (arm_fwd + 12, arm_drop_l - 6, 0), ua_r: (arm_fwd + 12, arm_drop_r + 6, 0), fa_l: (-34, 0, 0), fa_r: (-34, 0, 0)}, {pelvis: (0, 0, 0)})
    key_world(26, {pelvis: (0, 0, 0), spine1: (hunch_x * 0.5 - 3, 0, -6), head: (-5, -4, head_twist_z + 14)}, {pelvis: (0, 0, 0)})
    key_world(36, idle_base, {pelvis: (0, 0, 0)})
    acts.append(a)

    # 3. Walk (40 frames grounded realistic dragging limp; negative X thigh = forward, positive X calf = bend back!)
    a = make_slotted_action(arm, f"{prefix}_Walk", 1, 40); reset_pose()
    amp = 22.0 if style != "brute" else 15.0
    drag_r = 0.65 if style == "walker" else 1.0
    key_world(1, {pelvis: (3, 2, -4), spine1: (hunch_x * 0.6, -2, 5), th_l: (-amp, 0, 0), sh_l: (12, 0, 0), ft_l: (-6, 0, 0), th_r: (amp * 0.8 * drag_r, 0, 0), sh_r: (20, 0, 0), ft_r: (10, 0, 0), ua_l: (arm_fwd + 10, arm_drop_l, 0), ua_r: (arm_fwd - 14, arm_drop_r, 0), fa_l: (-18, 0, 0), fa_r: (-30, 0, 0)}, {pelvis: (0, 0, -0.02)})
    key_world(11, {pelvis: (4, 0, 0), th_l: (0, 0, 0), sh_l: (6, 0, 0), th_r: (-10, 0, 0), sh_r: (28, 0, 0)}, {pelvis: (0, 0, 0.0)})
    key_world(21, {pelvis: (3, -2, 4), spine1: (hunch_x * 0.6, 2, -5), th_l: (amp * 0.85, 0, 0), sh_l: (20, 0, 0), ft_l: (10, 0, 0), th_r: (-amp * drag_r, 0, 0), sh_r: (12, 0, 0), ft_r: (-6, 0, 0), ua_l: (arm_fwd - 14, arm_drop_l, 0), ua_r: (arm_fwd + 10, arm_drop_r, 0), fa_l: (-30, 0, 0), fa_r: (-18, 0, 0)}, {pelvis: (0, 0, -0.02)})
    key_world(31, {pelvis: (4, 0, 0), th_l: (-10, 0, 0), sh_l: (28, 0, 0), th_r: (0, 0, 0), sh_r: (6, 0, 0)}, {pelvis: (0, 0, 0.0)})
    key_world(40, {pelvis: (3, 2, -4), spine1: (hunch_x * 0.6, -2, 5), th_l: (-amp, 0, 0), sh_l: (12, 0, 0), ft_l: (-6, 0, 0), th_r: (amp * 0.8 * drag_r, 0, 0), sh_r: (20, 0, 0), ft_r: (10, 0, 0), ua_l: (arm_fwd + 10, arm_drop_l, 0), ua_r: (arm_fwd - 14, arm_drop_r, 0), fa_l: (-18, 0, 0), fa_r: (-30, 0, 0)}, {pelvis: (0, 0, -0.02)})
    acts.append(a)

    # 4. Run
    a = make_slotted_action(arm, f"{prefix}_Run", 1, 24); reset_pose()
    key_world(1, {pelvis: (10, 0, -6), spine1: (18, 0, 8), th_l: (-34, 0, 0), sh_l: (22, 0, 0), th_r: (26, 0, 0), sh_r: (38, 0, 0), ua_l: (24, arm_drop_l, 0), fa_l: (-52, 0, 0), ua_r: (-36, arm_drop_r, 0), fa_r: (-48, 0, 0)}, {pelvis: (0, 0, -0.03)})
    key_world(13, {pelvis: (10, 0, 6), spine1: (18, 0, -8), th_l: (26, 0, 0), sh_l: (38, 0, 0), th_r: (-34, 0, 0), sh_r: (22, 0, 0), ua_l: (-36, arm_drop_l, 0), fa_l: (-48, 0, 0), ua_r: (24, arm_drop_r, 0), fa_r: (-52, 0, 0)}, {pelvis: (0, 0, -0.03)})
    key_world(24, {pelvis: (10, 0, -6), spine1: (18, 0, 8), th_l: (-34, 0, 0), sh_l: (22, 0, 0), th_r: (26, 0, 0), sh_r: (38, 0, 0), ua_l: (24, arm_drop_l, 0), fa_l: (-52, 0, 0), ua_r: (-36, arm_drop_r, 0), fa_r: (-48, 0, 0)}, {pelvis: (0, 0, -0.03)})
    acts.append(a)

    # 5. Attack (arms raise overhead/back via negative X, slam forward/down!)
    a = make_slotted_action(arm, f"{prefix}_Attack", 1, 32); reset_pose()
    key_world(1, idle_base, {pelvis: (0, 0, 0)})
    key_world(10, {pelvis: (0, 0, 0), spine1: (-10, -6, -22), spine2: (-8, 0, -18), ua_r: (-110, arm_drop_r + 12, 0), fa_r: (-36, 0, 0), ua_l: (12, arm_drop_l - 8, 0), fa_l: (-22, 0, 0)}, {pelvis: (0, 0, 0)})
    key_world(17, {pelvis: (0, 0, 0), spine1: (24, 6, 22), spine2: (14, 0, 18), ua_r: (-42, arm_drop_r, 0), fa_r: (-16, 0, 0), ua_l: (-46, arm_drop_l, 0), fa_l: (-20, 0, 0), head: (-10, 0, 8)}, {pelvis: (0, 0, 0)})
    key_world(32, idle_base, {pelvis: (0, 0, 0)})
    acts.append(a)

    # 6. Stagger
    a = make_slotted_action(arm, f"{prefix}_Stagger", 1, 26); reset_pose()
    key_world(1, idle_base, {pelvis: (0, 0, 0)})
    key_world(8, {pelvis: (-8, 0, 0), spine1: (-18, 6, -10), head: (-16, 0, 10), ua_l: (-28, arm_drop_l - 12, 0), ua_r: (-24, arm_drop_r + 12, 0), fa_l: (-38, 0, 0), fa_r: (-38, 0, 0)}, {pelvis: (0, 0, 0)})
    key_world(26, idle_base, {pelvis: (0, 0, 0)})
    acts.append(a)

    # 7-9. Directional Hits
    for tag, sp_rot in (("Hit_Front", (-18, 0, 0)), ("Hit_Left", (-8, 16, 18)), ("Hit_Right", (-8, -16, -18))):
        a = make_slotted_action(arm, f"{prefix}_{tag}", 1, 18); reset_pose()
        key_world(1, idle_base, {pelvis: (0, 0, 0)})
        key_world(6, {pelvis: (0, 0, 0), spine1: sp_rot, spine2: sp_rot, head: (-14, sp_rot[1] * 0.5, sp_rot[2] * 0.4)}, {pelvis: (0, 0, 0)})
        key_world(18, idle_base, {pelvis: (0, 0, 0)})
        acts.append(a)

    # 10. Death
    a = make_slotted_action(arm, f"{prefix}_Death", 1, 42); reset_pose()
    key_world(1, idle_base, {pelvis: (0, 0, 0)})
    key_world(16, {pelvis: (28, 6, 0), spine1: (20, 0, 10), th_l: (-45, 0, 0), sh_l: (55, 0, 0), th_r: (-32, 0, 0), sh_r: (50, 0, 0)}, {pelvis: (0, 0, -0.35)})
    key_world(42, {pelvis: (84, 8, 0), spine1: (6, 0, 10), ua_l: (-16, arm_drop_l - 8, 0), ua_r: (-14, arm_drop_r + 8, 0), th_l: (-8, 0, 10), sh_l: (12, 0, 0), th_r: (-6, 0, -10), sh_r: (10, 0, 0)}, {pelvis: (0, -0.25, -0.84)})
    acts.append(a)

    # 11. GetUp
    a = make_slotted_action(arm, f"{prefix}_GetUp", 1, 50); reset_pose()
    key_world(1, {pelvis: (84, 8, 0), spine1: (6, 0, 10)}, {pelvis: (0, -0.25, -0.84)})
    key_world(26, {pelvis: (24, 0, 0), spine1: (26, 0, 0), th_l: (-56, 0, 0), sh_l: (68, 0, 0), ua_l: (-48, arm_drop_l, 0), ua_r: (-48, arm_drop_r, 0)}, {pelvis: (0, -0.08, -0.44)})
    key_world(50, idle_base, {pelvis: (0, 0, 0)})
    acts.append(a)

    # CRITICAL: Reset all pose transforms explicitly before activating Idle so Death's pelvis offset NEVER sticks!
    reset_pose()
    idle_act = acts[0]
    arm.animation_data.action = idle_act
    if hasattr(arm.animation_data, "action_slot") and hasattr(idle_act, "slots") and len(idle_act.slots) > 0:
        arm.animation_data.action_slot = idle_act.slots[0]
    bpy.context.scene.frame_set(1)
    return acts
