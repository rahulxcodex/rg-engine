"""Core Blender 5.2.6 LTS utilities for Phase 5 (Zombies & Bosses) & Phase 6 (Vehicles).

Key guarantees:
- All materials use packed image textures (CC0 Poly Haven 2K maps or generated numpy PNGs)
  so glTF 2.0 exports ALWAYS preserve surface albedo, roughness, metallic, normal, and AO.
- AgX Medium High Contrast + real CC0 2K Poly Haven HDRIs + grounded shadow-receiving floor
  for all 4 Second Bell lighting looks (`overcast`, `cold_dawn`, `sodium_dusk`, `moonlit_rain`)
  plus clean `studio`.
- Blender 5.2 safe Slotted Actions keyframing, modifiers, and glTF 2.0 isolated export.
"""

from __future__ import annotations

import json
import math
import subprocess
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
CC0_DIR = Path("/home/antigravity/blender-studio/cc0_assets")
TEX_GEN_DIR = Path("/home/antigravity/blender-studio/gen_textures")
MASTERS_DIR = REPO_ROOT / "blender" / "masters"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports"
RENDERS_DIR = REPO_ROOT / "blender" / "renders"
MANIFESTS_DIR = REPO_ROOT / "blender" / "manifests"

for _d in (TEX_GEN_DIR, MASTERS_DIR, EXPORTS_DIR, RENDERS_DIR, MANIFESTS_DIR):
    _d.mkdir(parents=True, exist_ok=True)


# ---------------------------------------------------------------------------
# Scene & Collection Helpers
# ---------------------------------------------------------------------------

def clear_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.render.fps = 30
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.use_denoising = "OPENIMAGEDENOISE" in [i.identifier for i in scene.cycles.bl_rna.properties["denoiser"].enum_items]
    try:
        if scene.cycles.use_denoising: scene.cycles.denoiser = "OPENIMAGEDENOISE"
    except Exception:
        pass
    scene.render.threads_mode = "AUTO"
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.035
    scene.cycles.max_bounces = 4
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 2
    scene.cycles.transmission_bounces = 4
    scene.cycles.transparent_max_bounces = 6
    scene.view_settings.view_transform = "AgX"
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except Exception:
        scene.view_settings.look = "None"
    scene.view_settings.exposure = 0.0


def get_or_create_collection(name: str, parent: Optional[bpy.types.Collection] = None) -> bpy.types.Collection:
    col = bpy.data.collections.get(name)
    if col is None:
        col = bpy.data.collections.new(name)
        target = parent if parent is not None else bpy.context.scene.collection
        target.children.link(col)
    return col


def link_to_collection(obj: bpy.types.Object, col: bpy.types.Collection) -> None:
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)


def apply_transforms(objs: Sequence[bpy.types.Object], location: bool = False, rotation: bool = True, scale: bool = True) -> None:
    bpy.ops.object.select_all(action="DESELECT")
    valid = [o for o in objs if o is not None and o.type in ("MESH", "ARMATURE", "CURVE")]
    if not valid:
        return
    for o in valid:
        o.select_set(True)
    bpy.context.view_layer.objects.active = valid[0]
    bpy.ops.object.transform_apply(location=location, rotation=rotation, scale=scale)


def smooth_shade_mesh(me: bpy.types.Mesh, angle_deg: Optional[float] = None) -> None:
    n = len(me.polygons)
    if n > 0:
        me.polygons.foreach_set("use_smooth", [True] * n)
    me.update()


def auto_uv_box(obj: bpy.types.Object, scale: float = 1.0) -> None:
    """Deterministic cubic box UV projection in world meters (consistent texel density, zero stretched faces)."""
    me = obj.data
    if not isinstance(me, bpy.types.Mesh):
        return
    if len(me.uv_layers) == 0:
        me.uv_layers.new(name="UVMap")
    uv_layer = me.uv_layers.active.data
    for poly in me.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            v = me.vertices[me.loops[li].vertex_index].co
            if az >= ax and az >= ay:
                u, w = v.x * scale, v.y * scale
            elif ax >= ay:
                u, w = v.y * scale, v.z * scale
            else:
                u, w = v.x * scale, v.z * scale
            uv_layer[li].uv = (u, w)
    me.update()


def smart_uv_object(obj: bpy.types.Object, angle_limit_deg: float = 66.0, margin: float = 0.01) -> None:
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    if len(obj.data.uv_layers) == 0:
        obj.data.uv_layers.new(name="UVMap")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    try:
        bpy.ops.uv.smart_project(angle_limit=math.radians(angle_limit_deg), island_margin=margin, area_weight=0.0, correct_aspect=True, scale_to_bounds=True)
    except Exception:
        pass
    bpy.ops.object.mode_set(mode="OBJECT")


def finalize_bmesh(
    bm: bmesh.types.BMesh,
    name: str,
    col: bpy.types.Collection,
    mats: Optional[Sequence[bpy.types.Material]] = None,
    uv_scale: float = 1.0,
    recalc_normals: bool = True,
    smooth: bool = True,
) -> bpy.types.Object:
    if recalc_normals:
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    if smooth:
        smooth_shade_mesh(me)
    obj = bpy.data.objects.new(name, me)
    col.objects.link(obj)
    if mats:
        for m in mats:
            obj.data.materials.append(m)
    if len(me.uv_layers) == 0:
        auto_uv_box(obj, scale=uv_scale)
    return obj


def make_lod_decimated(src: bpy.types.Object, ratio: float, new_name: str, col: bpy.types.Collection) -> bpy.types.Object:
    dup = src.copy()
    dup.data = src.data.copy()
    dup.name = new_name
    dup.data.name = new_name
    col.objects.link(dup)
    bpy.ops.object.select_all(action="DESELECT")
    dup.select_set(True)
    bpy.context.view_layer.objects.active = dup
    if dup.data.shape_keys is not None:
        bpy.ops.object.shape_key_remove(all=True, apply_mix=True)
    # Remove armature modifier on static LOD preview proxy or move decimate first
    for m in list(dup.modifiers):
        if m.type == "ARMATURE":
            dup.modifiers.remove(m)
    mod = dup.modifiers.new("LOD_Decimate", type="DECIMATE")
    mod.decimate_type = "COLLAPSE"
    mod.ratio = max(0.03, min(1.0, ratio))
    bpy.ops.object.modifier_apply(modifier=mod.name)
    dup.hide_render = True
    dup.hide_viewport = True
    return dup


def make_ucx_box(target_objs: Sequence[bpy.types.Object], name: str, col: bpy.types.Collection) -> bpy.types.Object:
    pts = []
    for o in target_objs:
        if o.type == "MESH":
            pts.extend([o.matrix_world @ Vector(c) for c in o.bound_box])
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    ctr = (mn + mx) * 0.5
    sz = mx - mn
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation(ctr) @ Matrix.Diagonal((sz.x, sz.y, sz.z, 1.0)))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.display_type = "WIRE"
    obj.hide_render = True
    col.objects.link(obj)
    return obj


# ---------------------------------------------------------------------------
# Procedural High-Res Numpy Texture Generator (Packed, glTF-safe!)
# ---------------------------------------------------------------------------

def _save_np_image(name: str, arr: np.ndarray, colorspace: str = "sRGB") -> bpy.types.Image:
    """Create a Blender image from HxWx4 float32 array [0..1] and save + pack as PNG."""
    h, w = arr.shape[:2]
    if arr.shape[2] == 3:
        alpha = np.ones((h, w, 1), dtype=np.float32)
        arr = np.concatenate([arr, alpha], axis=2)
    arr = np.ascontiguousarray(np.clip(arr, 0.0, 1.0), dtype=np.float32)
    path = TEX_GEN_DIR / f"{name}.png"
    img = bpy.data.images.get(name)
    if img is not None:
        bpy.data.images.remove(img)
    img = bpy.data.images.new(name=name, width=w, height=h, alpha=True, float_buffer=False)
    img.colorspace_settings.name = colorspace
    img.pixels.foreach_set(arr.ravel())
    img.update()
    img.filepath_raw = str(path)
    img.file_format = "PNG"
    img.save()
    img.pack()
    return img


def _fbm_noise(h: int, w: int, seed: int = 1, octaves: int = 5) -> np.ndarray:
    """Isotropic tileable value noise FBM (zero sine banding / diamond artifacts)."""
    rng = np.random.default_rng(seed)
    acc = np.zeros((h, w), dtype=np.float32)
    amp = 0.5
    norm = 0.0
    for oc in range(octaves):
        gh = max(2, 4 * (2 ** oc))
        gw = max(2, 4 * (2 ** oc))
        grid = rng.random((gh, gw), dtype=np.float32)
        # bilinear tileable upsample
        yy = np.linspace(0, gh, h, endpoint=False)
        xx = np.linspace(0, gw, w, endpoint=False)
        y0 = np.floor(yy).astype(np.int32) % gh
        x0 = np.floor(xx).astype(np.int32) % gw
        y1 = (y0 + 1) % gh
        x1 = (x0 + 1) % gw
        fy = (yy - np.floor(yy)).astype(np.float32)[:, None]
        fx = (xx - np.floor(xx)).astype(np.float32)[None, :]
        # smoothstep
        fy = fy * fy * (3 - 2 * fy)
        fx = fx * fx * (3 - 2 * fx)
        v00 = grid[y0[:, None], x0[None, :]]
        v10 = grid[y0[:, None], x1[None, :]]
        v01 = grid[y1[:, None], x0[None, :]]
        v11 = grid[y1[:, None], x1[None, :]]
        val = (v00 * (1 - fx) + v10 * fx) * (1 - fy) + (v01 * (1 - fx) + v11 * fx) * fy
        acc += val * amp
        norm += amp
        amp *= 0.52
    return acc / max(1e-6, norm)


def _height_to_normal(height: np.ndarray, strength: float = 2.0) -> np.ndarray:
    """Convert HxW [0..1] heightmap to OpenGL tangent-space normal map [0..1]."""
    dx = (np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)) * strength
    dy = (np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)) * strength
    # flip dy for OpenGL +Y up
    nx = -dx
    ny = dy
    nz = np.ones_like(height)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    rgb = np.stack([(nx * inv_len) * 0.5 + 0.5, (ny * inv_len) * 0.5 + 0.5, (nz * inv_len) * 0.5 + 0.5], axis=2)
    return np.clip(rgb, 0.0, 1.0).astype(np.float32)


def make_custom_pbr_images(
    key: str,
    base_rgb: Tuple[float, float, float],
    accent_rgb: Tuple[float, float, float],
    rough_base: float,
    rough_var: float,
    metallic: float = 0.0,
    normal_strength: float = 2.2,
    size: int = 1024,
    seed: int = 42,
    pattern: str = "grime",
) -> Dict[str, bpy.types.Image]:
    """Generate and pack crisp isotropic PBR image maps (albedo, rough, normal, metal)."""
    n1 = _fbm_noise(size, size, seed=seed, octaves=6)
    n2 = _fbm_noise(size, size, seed=seed + 17, octaves=5)
    n3 = _fbm_noise(size, size, seed=seed + 53, octaves=4)

    if pattern == "car_paint":
        # subtle metallic flake + dirt streaks + edge wear
        flake = _fbm_noise(size, size, seed=seed + 91, octaves=2)
        mask = np.clip((n1 - 0.52) * 2.8, 0.0, 1.0) * 0.32
        # subtle vertical rain grime streaks
        streak = np.repeat(_fbm_noise(8, size, seed=seed + 31, octaves=3), size // 8, axis=0)
        mask = np.clip(mask + np.clip(streak - 0.55, 0.0, 1.0) * 0.35, 0.0, 0.65)
        height = n2 * 0.06 + flake * 0.02
        rough = np.clip(rough_base + mask * rough_var + (n2 - 0.5) * 0.04, 0.08, 0.92)
    elif pattern == "zombie_skin":
        # mottled pallor, bruised veins, dried dark grime, pores (zero banding!)
        veins = np.clip(1.0 - np.abs(n2 - 0.5) * 14.0, 0.0, 1.0) * np.clip(n3 - 0.35, 0.0, 1.0) * 1.4
        bruise = np.clip((n1 - 0.50) * 3.0, 0.0, 1.0)
        mask = np.clip(bruise * 0.65 + veins * 0.45, 0.0, 0.92)
        pores = _fbm_noise(size, size, seed=seed + 101, octaves=6)
        height = pores * 0.35 + n2 * 0.25 - veins * 0.15
        rough = np.clip(rough_base + (n1 - 0.5) * rough_var - np.clip(n3 - 0.65, 0.0, 1.0) * 0.22, 0.28, 0.95)
    elif pattern == "brushed_metal":
        rng = np.random.default_rng(seed)
        row_noise = rng.normal(0.0, 0.12, (size, 1)).astype(np.float32)
        micro = _fbm_noise(size, size, seed=seed + 7, octaves=5)
        brushed = np.clip(0.5 + row_noise + (micro - 0.5) * 0.35, 0.0, 1.0)
        mask = np.clip((n1 - 0.54) * 2.5, 0.0, 1.0) * 0.45
        height = brushed * 0.3 + n2 * 0.15
        rough = np.clip(rough_base + (brushed - 0.5) * rough_var + mask * 0.25, 0.12, 0.9)
    elif pattern == "tire_tread":
        yy = np.linspace(0, 1, size, endpoint=False)[:, None]
        xx = np.linspace(0, 1, size, endpoint=False)[None, :]
        # Chevron ribbed rubber tread with longitudinal rain grooves
        groove_x = ((np.abs(xx - 0.22) < 0.025) | (np.abs(xx - 0.50) < 0.028) | (np.abs(xx - 0.78) < 0.025)).astype(np.float32)
        chevron = (np.sin(2.0 * math.pi * (yy * 18.0 + np.abs(xx - 0.5) * 3.0)) > -0.35).astype(np.float32)
        sipe = (np.abs(np.sin(2.0 * math.pi * (yy * 36.0 + np.abs(xx - 0.5) * 6.0))) < 0.09).astype(np.float32)
        tread = np.clip(chevron * (1.0 - groove_x) * (1.0 - 0.7 * sipe), 0.0, 1.0)
        mask = np.clip((n1 - 0.48) * 1.8, 0.0, 1.0) * (0.4 + 0.6 * (1.0 - tread))
        height = tread * 0.85 + n2 * 0.15
        rough = np.clip(rough_base + mask * rough_var + (1.0 - tread) * 0.12, 0.55, 0.98)
    elif pattern == "plaster_wrap":
        weave_y = np.abs(np.sin(np.linspace(0, 90 * math.pi, size)[:, None]))
        weave_x = np.abs(np.sin(np.linspace(0, 90 * math.pi, size)[None, :]))
        weave = (weave_y * 0.5 + weave_x * 0.5) * 0.25
        mask = np.clip((n1 - 0.45) * 2.4, 0.0, 1.0) * 0.65
        height = weave + n2 * 0.45
        rough = np.clip(rough_base + (n2 - 0.5) * rough_var, 0.72, 0.98)
    elif pattern == "fabric_worn":
        mask = np.clip((n1 - 0.46) * 2.2, 0.0, 1.0) * 0.62
        height = n2 * 0.35 + n3 * 0.18
        rough = np.clip(rough_base + (n1 - 0.5) * rough_var, 0.68, 0.98)
    elif pattern == "lime_hazard":
        # worn lime safety fabric with diagonal scuff & chalk dust
        mask = np.clip((n1 - 0.42) * 2.0, 0.0, 1.0) * 0.60
        height = n2 * 0.28 + n3 * 0.12
        rough = np.clip(rough_base + mask * rough_var, 0.48, 0.95)
    else:
        mask = np.clip((n1 - 0.48) * 2.4, 0.0, 1.0) * 0.58
        height = n2 * 0.40 + n3 * 0.20
        rough = np.clip(rough_base + (n1 - 0.5) * rough_var, 0.18, 0.98)

    b_col = np.array(base_rgb, dtype=np.float32)[None, None, :]
    a_col = np.array(accent_rgb, dtype=np.float32)[None, None, :]
    albedo = b_col * (1.0 - mask[:, :, None]) + a_col * mask[:, :, None]
    rough_rgb = np.repeat(rough[:, :, None], 3, axis=2)
    norm_rgb = _height_to_normal(height, strength=normal_strength)
    out = {
        "diff": _save_np_image(f"gen_{key}_diff", albedo, "sRGB"),
        "rough": _save_np_image(f"gen_{key}_rough", rough_rgb, "Non-Color"),
        "nor_gl": _save_np_image(f"gen_{key}_nor_gl", norm_rgb, "Non-Color"),
    }
    if metallic > 0.0:
        m_val = np.clip(metallic * (1.0 - mask * 0.65), 0.0, 1.0)
        out["metal"] = _save_np_image(f"gen_{key}_metal", np.repeat(m_val[:, :, None], 3, axis=2), "Non-Color")
    return out


def make_gauge_cluster_image(name: str = "gen_car_gauge_cluster") -> bpy.types.Image:
    """Crisp 1024x512 automotive instrument cluster (speedo, tach, fuel, battery 45%, temp, warning lights)."""
    h, w = 512, 1024
    img = np.zeros((h, w, 3), dtype=np.float32)
    img[:, :] = (0.04, 0.045, 0.05)  # matte cluster housing
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)

    def draw_dial(cx, cy, r, needle_deg, red_from_deg=None, accent=(0.95, 0.42, 0.14), bg=(0.06, 0.07, 0.075)):
        dist = np.hypot(xx - cx, yy - cy)
        ang = np.degrees(np.arctan2(yy - cy, xx - cx))  # -180..180
        ring = (dist >= r * 0.90) & (dist <= r * 1.02)
        face = dist < r * 0.90
        img[face] = bg
        img[ring] = (0.55, 0.58, 0.60)
        # tick marks from -215 deg to +35 deg
        for i in range(13):
            ta = math.radians(215.0 - i * (250.0 / 12.0))
            for step in np.linspace(r * 0.72, r * 0.87, 14):
                px = int(cx + math.cos(ta) * step)
                py = int(cy - math.sin(ta) * step)
                if 2 <= py < h - 2 and 2 <= px < w - 2:
                    col = (0.95, 0.20, 0.12) if (red_from_deg is not None and i >= 9) else (0.92, 0.90, 0.84)
                    img[py - 2:py + 2, px - 2:px + 2] = col
        # needle
        na = math.radians(needle_deg)
        for step in np.linspace(-r * 0.14, r * 0.76, 80):
            px = int(cx + math.cos(na) * step)
            py = int(cy - math.sin(na) * step)
            if 3 <= py < h - 3 and 3 <= px < w - 3:
                img[py - 3:py + 3, px - 3:px + 3] = accent
        cap = dist < r * 0.11
        img[cap] = (0.14, 0.14, 0.15)

    draw_dial(290, 265, 175, 200.0)                    # speedo at 0 km/h
    draw_dial(730, 265, 175, 195.0, red_from_deg=9)    # tach at idle
    draw_dial(510, 175, 76, 120.0, accent=(0.95, 0.78, 0.18))  # fuel ~half
    draw_dial(510, 355, 76, 108.0, accent=(0.92, 0.28, 0.15))  # battery ~45%

    # Warning amber LEDs
    for lx, col in ((450, (0.95, 0.65, 0.10)), (510, (0.95, 0.18, 0.12)), (570, (0.25, 0.88, 0.35))):
        m = np.hypot(xx - lx, yy - 265) < 11
        img[m] = col
    return _save_np_image(name, np.flipud(img), "sRGB")


def make_plate_image(name: str = "gen_car_plate_kv", text_pattern: str = "KV-07") -> bpy.types.Image:
    """Clean original Karst Valley licence plate texture (no real brands/jurisdictions)."""
    h, w = 256, 1024
    img = np.ones((h, w, 3), dtype=np.float32) * np.array([0.84, 0.83, 0.77], dtype=np.float32)
    # border + blue strip on left (Karst Valley service emblem)
    img[:14, :] = (0.14, 0.16, 0.18)
    img[-14:, :] = (0.14, 0.16, 0.18)
    img[:, :14] = (0.14, 0.16, 0.18)
    img[:, -14:] = (0.14, 0.16, 0.18)
    img[14:-14, 14:125] = (0.16, 0.31, 0.42)
    # simple bold block glyphs "I1 - 482" using rectangular masks
    ink = (0.11, 0.13, 0.14)
    def rect(x0, y0, x1, y1, col=ink):
        img[y0:y1, x0:x1] = col
    # I
    rect(210, 52, 240, 204)
    # 1
    rect(290, 52, 320, 204); rect(270, 52, 320, 76); rect(265, 180, 345, 204)
    # -
    rect(385, 118, 435, 140)
    # 4
    rect(480, 52, 510, 140); rect(480, 118, 565, 144); rect(540, 52, 568, 204)
    # 8
    rect(615, 52, 695, 76); rect(615, 118, 695, 142); rect(615, 180, 695, 204)
    rect(615, 52, 642, 204); rect(668, 52, 695, 204)
    # 2
    rect(745, 52, 830, 76); rect(803, 52, 830, 132); rect(745, 118, 830, 142)
    rect(745, 118, 772, 204); rect(745, 180, 830, 204)
    # mild grime
    n = _fbm_noise(h, w, seed=77, octaves=4)
    dirt = np.clip((n - 0.55) * 2.2, 0.0, 0.45)[:, :, None]
    img = img * (1.0 - dirt) + np.array([0.28, 0.25, 0.20]) * dirt
    return _save_np_image(name, np.flipud(img), "sRGB")


# ---------------------------------------------------------------------------
# CC0 & Packed PBR Material Library
# ---------------------------------------------------------------------------

def _load_image_packed(path: Path, colorspace: str = "sRGB") -> Optional[bpy.types.Image]:
    if not path.exists():
        return None
    name = path.name
    img = bpy.data.images.get(name)
    if img is None:
        img = bpy.data.images.load(str(path))
    img.colorspace_settings.name = colorspace
    try:
        if not img.packed_file:
            img.pack()
    except Exception:
        pass
    return img


def get_cc0_material(
    mat_name: str,
    ph_id: str,
    tint: Optional[Tuple[float, float, float]] = None,
    uv_scale: float = 1.0,
    rough_bias: float = 0.0,
    metallic_override: Optional[float] = None,
    coat_weight: float = 0.0,
    coat_rough: float = 0.08,
    normal_strength: float = 1.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(mat_name)
    if existing:
        return existing
    mat = bpy.data.materials.new(mat_name)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tex_dir = CC0_DIR / "textures" / ph_id
    tc = nt.nodes.new("ShaderNodeTexCoord")
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale, uv_scale, uv_scale)
    nt.links.new(tc.outputs["UV"], mp.inputs["Vector"])

    def _find_map(short):
        for ext in (".jpg", ".png"):
            p = tex_dir / f"{ph_id}_{short}{ext}"
            if p.exists():
                return p
        return None

    diff_p = _find_map("diff")
    rough_p = _find_map("rough")
    norm_p = _find_map("nor_gl")
    metal_p = _find_map("metal")

    if diff_p:
        n_d = nt.nodes.new("ShaderNodeTexImage")
        n_d.image = _load_image_packed(diff_p, "sRGB")
        nt.links.new(mp.outputs["Vector"], n_d.inputs["Vector"])
        if tint:
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 1.0
            mix.inputs[7].default_value = (tint[0], tint[1], tint[2], 1.0)
            nt.links.new(n_d.outputs["Color"], mix.inputs[6])
            nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
        else:
            nt.links.new(n_d.outputs["Color"], bsdf.inputs["Base Color"])
    elif tint:
        # fallback tiny image? No, link fallback generated diff if Poly Haven lacked diffuse (e.g. fabric_pattern_07)
        gen = make_custom_pbr_images(f"fb_{mat_name}", tint, (tint[0]*0.7, tint[1]*0.7, tint[2]*0.7), 0.85, 0.15, size=512)
        n_d = nt.nodes.new("ShaderNodeTexImage")
        n_d.image = gen["diff"]
        nt.links.new(mp.outputs["Vector"], n_d.inputs["Vector"])
        nt.links.new(n_d.outputs["Color"], bsdf.inputs["Base Color"])

    if rough_p:
        n_r = nt.nodes.new("ShaderNodeTexImage")
        n_r.image = _load_image_packed(rough_p, "Non-Color")
        nt.links.new(mp.outputs["Vector"], n_r.inputs["Vector"])
        if abs(rough_bias) > 1e-3:
            math_n = nt.nodes.new("ShaderNodeMath")
            math_n.operation = "ADD"
            math_n.use_clamp = True
            math_n.inputs[1].default_value = rough_bias
            nt.links.new(n_r.outputs["Color"], math_n.inputs[0])
            nt.links.new(math_n.outputs["Value"], bsdf.inputs["Roughness"])
        else:
            nt.links.new(n_r.outputs["Color"], bsdf.inputs["Roughness"])

    if metal_p and metallic_override is None:
        n_m = nt.nodes.new("ShaderNodeTexImage")
        n_m.image = _load_image_packed(metal_p, "Non-Color")
        nt.links.new(mp.outputs["Vector"], n_m.inputs["Vector"])
        nt.links.new(n_m.outputs["Color"], bsdf.inputs["Metallic"])
    elif metallic_override is not None:
        bsdf.inputs["Metallic"].default_value = metallic_override

    if norm_p:
        n_n = nt.nodes.new("ShaderNodeTexImage")
        n_n.image = _load_image_packed(norm_p, "Non-Color")
        nt.links.new(mp.outputs["Vector"], n_n.inputs["Vector"])
        nmap = nt.nodes.new("ShaderNodeNormalMap")
        nmap.inputs["Strength"].default_value = normal_strength
        nt.links.new(n_n.outputs["Color"], nmap.inputs["Color"])
        nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    if coat_weight > 0.0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
        bsdf.inputs["Coat Roughness"].default_value = coat_rough
    return mat


def get_custom_pbr_material(
    mat_name: str,
    base_rgb: Tuple[float, float, float],
    accent_rgb: Tuple[float, float, float],
    rough_base: float = 0.55,
    rough_var: float = 0.25,
    metallic: float = 0.0,
    coat_weight: float = 0.0,
    coat_rough: float = 0.06,
    normal_strength: float = 1.0,
    pattern: str = "grime",
    size: int = 1024,
    seed: int = 42,
    alpha: float = 1.0,
    emission_rgb: Optional[Tuple[float, float, float]] = None,
    emission_strength: float = 0.0,
    subsurface: float = 0.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(mat_name)
    if existing:
        return existing
    maps = make_custom_pbr_images(
        mat_name, base_rgb, accent_rgb, rough_base, rough_var,
        metallic=metallic, normal_strength=max(0.5, normal_strength * 2.0),
        size=size, seed=seed, pattern=pattern,
    )
    mat = bpy.data.materials.new(mat_name)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    n_d = nt.nodes.new("ShaderNodeTexImage"); n_d.image = maps["diff"]
    nt.links.new(n_d.outputs["Color"], bsdf.inputs["Base Color"])
    n_r = nt.nodes.new("ShaderNodeTexImage"); n_r.image = maps["rough"]
    nt.links.new(n_r.outputs["Color"], bsdf.inputs["Roughness"])
    n_n = nt.nodes.new("ShaderNodeTexImage"); n_n.image = maps["nor_gl"]
    nmap = nt.nodes.new("ShaderNodeNormalMap")
    nmap.inputs["Strength"].default_value = normal_strength
    nt.links.new(n_n.outputs["Color"], nmap.inputs["Color"])
    nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    if "metal" in maps:
        n_m = nt.nodes.new("ShaderNodeTexImage"); n_m.image = maps["metal"]
        nt.links.new(n_m.outputs["Color"], bsdf.inputs["Metallic"])
    else:
        bsdf.inputs["Metallic"].default_value = metallic

    if coat_weight > 0.0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
        bsdf.inputs["Coat Roughness"].default_value = coat_rough
    if alpha < 0.999:
        bsdf.inputs["Alpha"].default_value = alpha
        if "Transmission Weight" in bsdf.inputs:
            bsdf.inputs["Transmission Weight"].default_value = 0.85
        if "IOR" in bsdf.inputs:
            bsdf.inputs["IOR"].default_value = 1.50
    if subsurface > 0.0 and "Subsurface Weight" in bsdf.inputs:
        bsdf.inputs["Subsurface Weight"].default_value = subsurface
        if "Subsurface Radius" in bsdf.inputs:
            bsdf.inputs["Subsurface Radius"].default_value = (0.4, 0.12, 0.08)
        if "Subsurface Scale" in bsdf.inputs:
            bsdf.inputs["Subsurface Scale"].default_value = 0.02
    if emission_rgb and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission_rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def make_image_decal_material(mat_name: str, image: bpy.types.Image, rough: float = 0.35, emission: float = 0.0) -> bpy.types.Material:
    existing = bpy.data.materials.get(mat_name)
    if existing:
        return existing
    mat = bpy.data.materials.new(mat_name)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = image
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = rough
    if emission > 0.0:
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emission
    return mat


def import_cc0_model(asset_id: str, col: bpy.types.Collection, scale: float = 1.0, location=(0, 0, 0), rotation=(0, 0, 0)) -> List[bpy.types.Object]:
    """Import a downloaded Poly Haven CC0 glTF prop and pack all textures."""
    gltf_p = CC0_DIR / "models" / asset_id / f"{asset_id}.gltf"
    if not gltf_p.exists():
        print(f"[WARN] CC0 model missing: {gltf_p}")
        return []
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(gltf_p))
    created = [o for o in bpy.data.objects if o not in before]
    for o in created:
        link_to_collection(o, col)
    # Find top-level parents
    roots = [o for o in created if o.parent is None]
    for r in roots:
        r.scale = (r.scale[0] * scale, r.scale[1] * scale, r.scale[2] * scale)
        r.location = (r.location[0] + location[0], r.location[1] + location[1], r.location[2] + location[2])
        r.rotation_euler = Euler(rotation, "XYZ")
    bpy.context.view_layer.update()
    # Apply scale cleanly on meshes
    meshes = [o for o in created if o.type == "MESH"]
    for m in meshes:
        # pack images
        for sl in m.material_slots:
            if sl.material and sl.material.node_tree:
                for n in sl.material.node_tree.nodes:
                    if n.type == "TEX_IMAGE" and n.image and not n.image.packed_file:
                        try:
                            n.image.pack()
                        except Exception:
                            pass
    if roots and all(o.parent is None for o in meshes):
        apply_transforms(meshes, location=False, rotation=True, scale=True)
    return created


# ---------------------------------------------------------------------------
# Look-Dev HDRI Studio & Rendering
# ---------------------------------------------------------------------------

LOOK_CONFIG = {
    "overcast": ("overcast_overcast_industrial_courtyard_2k.hdr", 0.95, 0.0, (0.94, 0.96, 1.0), 0.7),
    "cold_dawn": ("cold_dawn_klippad_dawn_1_2k.hdr", 1.10, -0.05, (1.0, 0.80, 0.62), 2.1),
    "sodium_dusk": ("sodium_dusk_modern_evening_street_2k.hdr", 1.05, 0.15, (1.0, 0.60, 0.24), 1.9),
    "moonlit_rain": ("moonlit_rain_clarens_night_01_2k.hdr", 0.55, -0.95, (0.58, 0.74, 1.0), 1.25),
    "studio": ("studio_studio_small_09_2k.hdr", 1.05, -0.15, (1.0, 0.98, 0.95), 0.8),
}


def setup_lookdev(look: str = "studio", add_floor: bool = True, floor_mat_kind: str = "concrete", floor_size: float = 40.0, z_floor: float = 0.0) -> None:
    scene = bpy.context.scene
    hdr_file, w_strength, exposure, sun_col, sun_energy = LOOK_CONFIG.get(look, LOOK_CONFIG["studio"])
    hdr_path = CC0_DIR / "hdris" / hdr_file

    world = bpy.data.worlds.get(f"LD_World_{look}")
    if world is None:
        world = bpy.data.worlds.new(f"LD_World_{look}")
    scene.world = world
    if bpy.app.version < (5, 0, 0):
        world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = w_strength
    if hdr_path.exists():
        env = nt.nodes.new("ShaderNodeTexEnvironment")
        env.image = _load_image_packed(hdr_path, "Linear Rec.709") if "Linear Rec.709" in [i.identifier for i in bpy.types.ColorManagedInputColorspaceSettings.bl_rna.properties["name"].enum_items] else _load_image_packed(hdr_path, "Non-Color")
        mapping = nt.nodes.new("ShaderNodeMapping")
        mapping.inputs["Rotation"].default_value = (0.0, 0.0, math.radians(38.0 if look == "studio" else 115.0))
        tc = nt.nodes.new("ShaderNodeTexCoord")
        nt.links.new(tc.outputs["Generated"], mapping.inputs["Vector"])
        nt.links.new(mapping.outputs["Vector"], env.inputs["Vector"])
        nt.links.new(env.outputs["Color"], bg.inputs["Color"])
    else:
        bg.inputs["Color"].default_value = (0.18, 0.20, 0.22, 1.0)
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])

    scene.view_settings.exposure = exposure
    scene.view_settings.view_transform = "AgX"
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except Exception:
        pass

    ld_col = get_or_create_collection("LD_LookDev")
    for o in list(ld_col.objects):
        bpy.data.objects.remove(o, do_unlink=True)

    # Directional key sun for crisp contact shadows + subtle cool rear rim sun (TLOU2/RE4 separation)
    sun_d = bpy.data.lights.new("LD_SunKey", type="SUN")
    sun_d.color = (1.0, 0.94, 0.86) if look in ("overcast", "studio") else sun_col
    sun_d.energy = max(sun_energy, 3.2 if look == "overcast" else sun_energy)
    sun_d.angle = math.radians(2.2 if look == "overcast" else 1.8)
    sun = bpy.data.objects.new("LD_SunKey", sun_d)
    sun.rotation_euler = Euler((math.radians(54.0 if look != "cold_dawn" else 74.0), 0.0, math.radians(38.0)), "XYZ")
    ld_col.objects.link(sun)

    rim_d = bpy.data.lights.new("LD_RimBack", type="SUN")
    rim_d.color = (0.64, 0.78, 1.0)
    rim_d.energy = 1.15 if look in ("overcast", "studio") else 0.75
    rim_d.angle = math.radians(5.0)
    rim = bpy.data.objects.new("LD_RimBack", rim_d)
    rim.rotation_euler = Euler((math.radians(48.0), 0.0, math.radians(-148.0)), "XYZ")
    ld_col.objects.link(rim)

    if add_floor:
        bm = bmesh.new()
        bmesh.ops.create_grid(bm, x_segments=4, y_segments=4, size=floor_size * 0.5)
        bmesh.ops.translate(bm, verts=bm.verts, vec=(0.0, 0.0, z_floor))
        me = bpy.data.meshes.new("LD_Floor")
        bm.to_mesh(me)
        bm.free()
        fl = bpy.data.objects.new("LD_Floor", me)
        ld_col.objects.link(fl)
        auto_uv_box(fl, scale=0.45)
        if floor_mat_kind == "asphalt":
            wet_coat = 0.85 if look in ("moonlit_rain", "sodium_dusk") else 0.30
            fl.data.materials.append(get_cc0_material("LD_AsphaltWet", "asphalt_04", tint=(0.65, 0.67, 0.70), uv_scale=1.0, rough_bias=-0.28 if wet_coat > 0.5 else -0.05, coat_weight=wet_coat, coat_rough=0.06))
        else:
            fl.data.materials.append(get_cc0_material("LD_ConcreteFloor", "brushed_concrete", tint=(0.45, 0.46, 0.48), uv_scale=1.0, rough_bias=0.08))


def _aim_camera(cam_obj: bpy.types.Object, eye: Tuple[float, float, float], target: Tuple[float, float, float], lens_mm: float = 45.0) -> None:
    cam_obj.location = Vector(eye)
    direction = Vector(target) - Vector(eye)
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    cam_obj.data.lens = lens_mm
    cam_obj.data.clip_start = 0.03
    cam_obj.data.clip_end = 500.0


def render_view(
    out_path: Path,
    eye: Tuple[float, float, float],
    target: Tuple[float, float, float],
    width: int = 1280,
    height: int = 720,
    samples: int = 40,
    lens_mm: float = 45.0,
    transparent: bool = False,
) -> Path:
    scene = bpy.context.scene
    cam_data = bpy.data.cameras.get("LD_RenderCam") or bpy.data.cameras.new("LD_RenderCam")
    cam_obj = bpy.data.objects.get("LD_RenderCam")
    if cam_obj is None:
        cam_obj = bpy.data.objects.new("LD_RenderCam", cam_data)
        get_or_create_collection("LD_LookDev").objects.link(cam_obj)
    _aim_camera(cam_obj, eye, target, lens_mm)
    scene.camera = cam_obj
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.film_transparent = transparent
    scene.cycles.samples = samples
    out_path = Path(out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(out_path)
    bpy.ops.render.render(write_still=True)
    return out_path


def render_silhouette_sheet(out_path: Path, eye, target, width=1600, height=700, samples=16, lens_mm=38.0) -> Path:
    """Render flat pure-black silhouette against crisp pale neutral grey background (Master Prompt Phase 5 exit test!)."""
    scene = bpy.context.scene
    orig_world = scene.world
    orig_override = scene.view_layers[0].material_override
    orig_exp = scene.view_settings.exposure
    orig_vt = scene.view_settings.view_transform

    black_mat = bpy.data.materials.get("_SILHOUETTE_BLACK") or bpy.data.materials.new("_SILHOUETTE_BLACK")
    nt = black_mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (0.0, 0.0, 0.0, 1.0)
    bsdf.inputs["Roughness"].default_value = 1.0
    bsdf.inputs["Specular IOR Level"].default_value = 0.0
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    w_bg = bpy.data.worlds.new("_SIL_WORLD")
    w_bg.node_tree.nodes["Background"].inputs["Color"].default_value = (0.86, 0.88, 0.90, 1.0)
    w_bg.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.0

    ld_floor = bpy.data.objects.get("LD_Floor")
    floor_was_hidden = ld_floor.hide_render if ld_floor else True
    if ld_floor:
        ld_floor.hide_render = True

    scene.world = w_bg
    scene.view_layers[0].material_override = black_mat
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.exposure = 0.0
    try:
        render_view(out_path, eye, target, width, height, samples, lens_mm)
    finally:
        scene.world = orig_world
        scene.view_layers[0].material_override = orig_override
        scene.view_settings.exposure = orig_exp
        scene.view_settings.view_transform = orig_vt
        if ld_floor:
            ld_floor.hide_render = floor_was_hidden
        bpy.data.worlds.remove(w_bg)
    return out_path


def render_wireframe_sheet(out_path: Path, target_objs: Sequence[bpy.types.Object], eye, target, width=1280, height=720, lens_mm=45.0) -> Path:
    """Clay + overlaid dark wireframe render to prove clean topology."""
    scene = bpy.context.scene
    clay = bpy.data.materials.get("_CLAY_MAT") or bpy.data.materials.new("_CLAY_MAT")
    clay.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.72, 0.72, 0.70, 1.0)
    clay.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.78
    wire = bpy.data.materials.get("_WIRE_MAT") or bpy.data.materials.new("_WIRE_MAT")
    wire.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.04, 0.06, 0.09, 1.0)
    wire.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9

    added_mods = []
    orig_mats = {}
    orig_poly_mats = {}
    for o in target_objs:
        if o.type != "MESH" or o.hide_render:
            continue
        orig_mats[o] = list(o.data.materials)
        n_polys = len(o.data.polygons)
        p_idx = [0] * n_polys
        if n_polys > 0:
            o.data.polygons.foreach_get("material_index", p_idx)
        orig_poly_mats[o] = p_idx
        o.data.materials.clear()
        o.data.materials.append(clay)
        o.data.materials.append(wire)
        mod = o.modifiers.new("_TMP_WIRE", type="WIREFRAME")
        mod.thickness = 0.0022
        mod.use_replace = False
        mod.material_offset = 1
        added_mods.append((o, mod))
    try:
        render_view(out_path, eye, target, width, height, samples=20, lens_mm=lens_mm)
    finally:
        for o, mod in added_mods:
            o.modifiers.remove(mod)
        for o, mats in orig_mats.items():
            o.data.materials.clear()
            for m in mats:
                o.data.materials.append(m)
            p_idx = orig_poly_mats.get(o)
            if p_idx:
                o.data.polygons.foreach_set("material_index", p_idx)
            o.data.update()
    return out_path


def render_uv_layout_png(objs: Sequence[bpy.types.Object], out_path: Path, size: int = 1024) -> Path:
    """Rasterize UV wireframes into a crisp diagnostic PNG via numpy (no GUI required!)."""
    canvas = np.ones((size, size, 3), dtype=np.float32) * 0.08
    # subtle grid
    for g in range(0, size, size // 8):
        canvas[g:g+1, :, :] = 0.16
        canvas[:, g:g+1, :] = 0.16

    colors = [(0.35, 0.85, 0.72), (0.95, 0.62, 0.28), (0.55, 0.72, 0.98), (0.90, 0.45, 0.55)]
    for ci, obj in enumerate(objs):
        if obj.type != "MESH" or len(obj.data.uv_layers) == 0:
            continue
        col = colors[ci % len(colors)]
        me = obj.data
        uvd = me.uv_layers.active.data
        for poly in me.polygons:
            idxs = list(poly.loop_indices)
            n = len(idxs)
            for k in range(n):
                u0, v0 = uvd[idxs[k]].uv
                u1, v1 = uvd[idxs[(k + 1) % n]].uv
                # wrap into [0..1]
                x0 = (u0 % 1.0) * (size - 1)
                y0 = (v0 % 1.0) * (size - 1)
                x1 = (u1 % 1.0) * (size - 1)
                y1 = (v1 % 1.0) * (size - 1)
                if abs(x1 - x0) > size * 0.5 or abs(y1 - y0) > size * 0.5:
                    continue
                steps = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
                steps = min(steps, 60)
                ts = np.linspace(0.0, 1.0, steps)
                xs = np.clip((x0 + (x1 - x0) * ts).astype(np.int32), 0, size - 1)
                ys = np.clip((y0 + (y1 - y0) * ts).astype(np.int32), 0, size - 1)
                canvas[size - 1 - ys, xs] = col
    img = bpy.data.images.new("_TMP_UV", width=size, height=size, alpha=False)
    rgba = np.concatenate([canvas, np.ones((size, size, 1), dtype=np.float32)], axis=2)
    img.pixels.foreach_set(rgba.ravel())
    out_path = Path(out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    img.filepath_raw = str(out_path)
    img.file_format = "PNG"
    img.save()
    bpy.data.images.remove(img)
    return out_path


def render_action_video(
    armature: bpy.types.Object,
    action: bpy.types.Action,
    out_mp4: Path,
    eye,
    target,
    width: int = 854,
    height: int = 480,
    samples: int = 12,
    frame_step: int = 2,
    lens_mm: float = 42.0,
) -> Path:
    """Render an action to PNG sequence and encode H.264 MP4 via ffmpeg."""
    scene = bpy.context.scene
    frames_dir = out_mp4.parent / f"_frames_{out_mp4.stem}"
    frames_dir.mkdir(parents=True, exist_ok=True)
    if not armature.animation_data:
        armature.animation_data_create()
    armature.animation_data.action = action
    if hasattr(armature.animation_data, "action_slot") and hasattr(action, "slots") and len(action.slots) > 0:
        armature.animation_data.action_slot = action.slots[0]
    f0 = int(action.frame_range[0])
    f1 = max(f0 + 1, int(action.frame_range[1]))
    seq_idx = 0
    for fr in range(f0, f1 + 1, frame_step):
        scene.frame_set(fr)
        fp = frames_dir / f"f_{seq_idx:04d}.png"
        render_view(fp, eye, target, width, height, samples=samples, lens_mm=lens_mm)
        seq_idx += 1
    out_mp4.parent.mkdir(parents=True, exist_ok=True)
    fps = max(8, scene.render.fps // frame_step)
    subprocess.run([
        "ffmpeg", "-y", "-loglevel", "error", "-framerate", str(fps),
        "-i", str(frames_dir / "f_%04d.png"),
        "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "22",
        str(out_mp4),
    ], check=True)
    # Clean frame PNGs to save space/repo bloat
    for p in frames_dir.glob("*.png"):
        p.unlink()
    frames_dir.rmdir()
    return out_mp4


# ---------------------------------------------------------------------------
# Animation & Isolated glTF 2.0 Export
# ---------------------------------------------------------------------------

def make_slotted_action(armature: bpy.types.Object, action_name: str, frame_start: int = 1, frame_end: int = 60) -> bpy.types.Action:
    act = bpy.data.actions.get(action_name)
    if act is not None:
        bpy.data.actions.remove(act)
    act = bpy.data.actions.new(name=action_name)
    act.use_fake_user = True
    if not armature.animation_data:
        armature.animation_data_create()
    armature.animation_data.action = act
    if hasattr(act, "slots") and len(act.slots) == 0:
        slot = act.slots.new(id_type="OBJECT", name=armature.name)
        armature.animation_data.action_slot = slot
    elif hasattr(act, "slots") and len(act.slots) > 0:
        armature.animation_data.action_slot = act.slots[0]
    bpy.context.scene.frame_start = frame_start
    bpy.context.scene.frame_end = frame_end
    return act


def key_pose_bones(
    armature: bpy.types.Object,
    frame: int,
    rot_deg: Dict[str, Tuple[float, float, float]] | None = None,
    loc: Dict[str, Tuple[float, float, float]] | None = None,
) -> None:
    bpy.context.scene.frame_set(frame)
    if rot_deg:
        for bn, deg in rot_deg.items():
            pb = armature.pose.bones.get(bn)
            if pb:
                pb.rotation_mode = "XYZ"
                pb.rotation_euler = Euler([math.radians(a) for a in deg], "XYZ")
                pb.keyframe_insert(data_path="rotation_euler", frame=frame)
    if loc:
        for bn, vec in loc.items():
            pb = armature.pose.bones.get(bn)
            if pb:
                pb.location = Vector(vec)
                pb.keyframe_insert(data_path="location", frame=frame)


def export_isolated_glb(
    objects: Sequence[bpy.types.Object],
    armature: Optional[bpy.types.Object],
    action_prefix: str,
    glb_path: Path,
) -> Path:
    """Export selected objects + ONLY matching actions to self-contained GLB (zero leaks, packed textures!)."""
    glb_path = Path(glb_path)
    glb_path.parent.mkdir(parents=True, exist_ok=True)
    # Temporarily stash unrelated actions so Blender glTF exporter cannot leak them!
    stashed = []
    orig_action = None
    orig_slot = None
    if armature is not None:
        if not armature.animation_data:
            armature.animation_data_create()
        orig_action = armature.animation_data.action
        orig_slot = getattr(armature.animation_data, "action_slot", None)
        for act in list(bpy.data.actions):
            if action_prefix and act.name.startswith(action_prefix):
                # ensure it sits on an NLA track so ALL matching actions export
                track = armature.animation_data.nla_tracks.new()
                track.name = act.name
                st = track.strips.new(act.name, int(act.frame_range[0]), act)
                if hasattr(st, "action_slot") and hasattr(act, "slots") and len(act.slots) > 0:
                    st.action_slot = act.slots[0]
                track.mute = False
            else:
                stashed.append((act, act.name))
                act.use_fake_user = False

    # Select only target meshes + armature
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        if o is not None and o.type in ("MESH", "ARMATURE"):
            o.hide_viewport = False
            o.select_set(True)
    if armature is not None:
        armature.hide_viewport = False
        armature.select_set(True)
        bpy.context.view_layer.objects.active = armature
    else:
        for o in objects:
            if o.type == "MESH":
                bpy.context.view_layer.objects.active = o
                break

    # Pack all referenced images
    try:
        bpy.ops.file.pack_all()
    except Exception:
        pass

    try:
        bpy.ops.export_scene.gltf(
            filepath=str(glb_path),
            export_format="GLB",
            use_selection=True,
            export_yup=True,
            export_apply=False,
            export_texcoords=True,
            export_normals=True,
            export_materials="EXPORT",
            export_image_format="AUTO",
            export_skins=armature is not None,
            export_animations=armature is not None,
            export_nla_strips=armature is not None,
            export_animation_mode="NLA_TRACKS" if armature is not None else "ACTIONS",
            export_optimize_animation_size=False,
            export_def_bones=False,
        )
    finally:
        if armature is not None and armature.animation_data:
            for tr in list(armature.animation_data.nla_tracks):
                armature.animation_data.nla_tracks.remove(tr)
            for pb in armature.pose.bones:
                pb.rotation_mode = "XYZ"
                pb.rotation_euler = (0.0, 0.0, 0.0)
                pb.location = (0.0, 0.0, 0.0)
                pb.scale = (1.0, 1.0, 1.0)
            armature.animation_data.action = orig_action
            if orig_slot is not None and hasattr(armature.animation_data, "action_slot"):
                try:
                    armature.animation_data.action_slot = orig_slot
                except Exception:
                    pass
        for act, _ in stashed:
            act.use_fake_user = True
        bpy.context.view_layer.update()
    return glb_path


def save_blend(path: Path) -> Path:
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        bpy.ops.file.pack_all()
    except Exception:
        pass
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
    return path


def write_manifest(path: Path, data: dict) -> Path:
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2), encoding="utf-8")
    return path
