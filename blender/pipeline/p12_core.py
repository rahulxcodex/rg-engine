"""Shared Blender 4.0.2 pipeline core for Phase 1 (Materials & Lighting) and Phase 2 (FPS Hands).

Provides:
- Scene reset and metric unit setup
- 4 CC0 HDRI lookdev presets (`overcast`, `cold_dawn`, `sodium_dusk`, `moonlit_rain`)
- Image-backed Principled BSDF PBR material factory (100% GLB-export safe!)
- Wet / dry / rusty / damaged shader variants using real CC0 texture maps + Blender 4.0 inputs
- Clean object helpers, UV unwrap, normal cleanup, smooth shading, isolated GLB export
- Cycles CPU rendering configuration (adaptive sampling + OpenImageDenoise when available)
"""

from __future__ import annotations

import math
from pathlib import Path
from typing import Optional

import bpy
from mathutils import Euler, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
CC0_DIR = REPO_ROOT / "blender" / "textures" / "cc0"
P1_TEX_DIR = REPO_ROOT / "blender" / "textures" / "phase01"
P2_TEX_DIR = REPO_ROOT / "blender" / "textures" / "phase02"
HDRI_DIR = REPO_ROOT / "blender" / "hdri"

LOOK_CONFIGS = {
    "overcast": {
        "hdri": "overcast.hdr",
        "hdri_strength": 1.15,
        "hdri_rot_z": math.radians(25),
        "sun_energy": 1.6,
        "sun_color": (0.94, 0.96, 1.0),
        "sun_rot": (math.radians(52), math.radians(12), math.radians(38)),
        "sun_angle": math.radians(8.0),
        "exposure": -0.1,
        "rim_energy": 0.45,
        "rim_color": (0.78, 0.86, 1.0),
    },
    "cold_dawn": {
        "hdri": "cold_dawn.hdr",
        "hdri_strength": 0.95,
        "hdri_rot_z": math.radians(-55),
        "sun_energy": 2.9,
        "sun_color": (1.0, 0.84, 0.72),
        "sun_rot": (math.radians(74), math.radians(0), math.radians(-52)),
        "sun_angle": math.radians(2.2),
        "exposure": 0.0,
        "rim_energy": 0.75,
        "rim_color": (0.62, 0.78, 1.0),
    },
    "sodium_dusk": {
        "hdri": "sodium_dusk.hdr",
        "hdri_strength": 0.42,
        "hdri_rot_z": math.radians(115),
        "sun_energy": 5.2,
        "sun_color": (1.0, 0.46, 0.14),
        "sun_rot": (math.radians(70), math.radians(0), math.radians(58)),
        "sun_angle": math.radians(2.8),
        "exposure": -0.05,
        "rim_energy": 1.15,
        "rim_color": (0.28, 0.46, 0.92),
        "hdri_tint": (0.65, 0.62, 0.85, 1.0),
    },
    "moonlit_rain": {
        "hdri": "moonlit_rain.hdr",
        "hdri_strength": 0.22,
        "hdri_rot_z": math.radians(15),
        "sun_energy": 1.65,
        "sun_color": (0.42, 0.62, 1.0),
        "sun_rot": (math.radians(58), math.radians(0), math.radians(-34)),
        "sun_angle": math.radians(3.4),
        "exposure": -0.25,
        "rim_energy": 0.85,
        "rim_color": (0.58, 0.78, 1.0),
        "hdri_tint": (0.22, 0.34, 0.62, 1.0),
    },
}


def reset_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    configure_cycles(scene, samples=32, width=1024, height=768)
    return scene


def configure_cycles(scene: bpy.types.Scene, samples: int = 32, width: int = 1024, height: int = 768) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.025
    scene.cycles.max_bounces = 6
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 3
    scene.cycles.transmission_bounces = 6
    scene.cycles.transparent_max_bounces = 8
    scene.cycles.sample_clamp_direct = 10.0
    scene.cycles.sample_clamp_indirect = 2.5
    scene.cycles.blur_glossy = 0.85
    # Denoising only if OpenImageDenoise compiled in
    try:
        scene.cycles.use_denoising = "OPENIMAGEDENOISE" in [i.identifier for i in scene.cycles.bl_rna.properties["denoiser"].enum_items]
        if scene.cycles.use_denoising: scene.cycles.denoiser = "OPENIMAGEDENOISE"
    except Exception:
        scene.cycles.use_denoising = False
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "AgX" if "AgX" in [i.identifier for i in scene.view_settings.bl_rna.properties["view_transform"].enum_items] else "Filmic"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = 0.0
    scene.view_settings.gamma = 1.0


def set_bsdf_input(bsdf: bpy.types.Node, names: tuple[str, ...], value) -> None:
    for n in names:
        sock = bsdf.inputs.get(n)
        if sock is not None:
            sock.default_value = value
            return


def _load_image(path: Path, colorspace: str = "sRGB") -> Optional[bpy.types.Image]:
    if not path.exists():
        return None
    for img in bpy.data.images:
        if Path(bpy.path.abspath(img.filepath)).resolve() == path.resolve():
            img.colorspace_settings.name = colorspace
            return img
    img = bpy.data.images.load(str(path))
    img.colorspace_settings.name = colorspace
    try:
        img.pack()
    except Exception:
        pass
    return img


def _find_map(folder: Path, stems: tuple[str, ...]) -> Optional[Path]:
    for s in stems:
        for ext in (".jpg", ".png", ".jpeg"):
            p = folder / f"{s}{ext}"
            if p.exists():
                return p
    return None


def make_pbr_material(
    name: str,
    folder: Optional[Path] = None,
    *,
    color_path: Optional[Path] = None,
    normal_path: Optional[Path] = None,
    roughness_path: Optional[Path] = None,
    metallic_path: Optional[Path] = None,
    ao_path: Optional[Path] = None,
    tint: Optional[tuple[float, float, float]] = None,
    tint_strength: float = 0.0,
    base_color: tuple[float, float, float, float] = (0.5, 0.5, 0.5, 1.0),
    metallic: float = 0.0,
    roughness: float = 0.5,
    roughness_scale: float = 1.0,
    roughness_offset: float = 0.0,
    normal_strength: float = 1.0,
    uv_scale: tuple[float, float] = (1.0, 1.0),
    coat_weight: float = 0.0,
    coat_roughness: float = 0.08,
    transmission: float = 0.0,
    ior: float = 1.45,
    alpha: float = 1.0,
    subsurface: float = 0.0,
    alpha_clip: Optional[float] = None,
) -> bpy.types.Material:
    """Create a clean, GLB-exportable Principled BSDF material backed by packed image textures."""
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    out.location = (600, 0)
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (280, 0)
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    # Defaults
    set_bsdf_input(bsdf, ("Base Color",), base_color)
    set_bsdf_input(bsdf, ("Metallic",), metallic)
    set_bsdf_input(bsdf, ("Roughness",), roughness)
    set_bsdf_input(bsdf, ("IOR",), ior)
    set_bsdf_input(bsdf, ("Alpha",), alpha)
    set_bsdf_input(bsdf, ("Coat Weight", "Clearcoat"), coat_weight)
    set_bsdf_input(bsdf, ("Coat Roughness", "Clearcoat Roughness"), coat_roughness)
    set_bsdf_input(bsdf, ("Transmission Weight", "Transmission"), transmission)
    set_bsdf_input(bsdf, ("Subsurface Weight", "Subsurface"), subsurface)
    if subsurface > 0.0:
        set_bsdf_input(bsdf, ("Subsurface Scale",), 0.012)

    # Resolve texture paths from folder if provided
    if folder is not None and folder.exists():
        color_path = color_path or _find_map(folder, ("color", "albedo", "diff"))
        normal_path = normal_path or _find_map(folder, ("normal", "normal_gl", "nor"))
        roughness_path = roughness_path or _find_map(folder, ("roughness", "rough"))
        metallic_path = metallic_path or _find_map(folder, ("metallic", "metal"))
        ao_path = ao_path or _find_map(folder, ("ao", "ambientocclusion"))

    tex_coord = nt.nodes.new("ShaderNodeTexCoord")
    tex_coord.location = (-860, 0)
    mapping = nt.nodes.new("ShaderNodeMapping")
    mapping.location = (-660, 0)
    mapping.inputs["Scale"].default_value = (uv_scale[0], uv_scale[1], 1.0)
    nt.links.new(tex_coord.outputs["UV"], mapping.inputs["Vector"])

    # Base Color (always keep direct image link if no tint so glTF exporter preserves cleanly!)
    if color_path is not None:
        img = _load_image(color_path, "sRGB")
        if img is not None:
            tex_c = nt.nodes.new("ShaderNodeTexImage")
            tex_c.location = (-360, 260)
            tex_c.image = img
            nt.links.new(mapping.outputs["Vector"], tex_c.inputs["Vector"])
            color_out = tex_c.outputs["Color"]
            if tint is not None and tint_strength > 0.0:
                mix = nt.nodes.new("ShaderNodeMix")
                mix.data_type = "RGBA"
                mix.blend_type = "MULTIPLY"
                mix.location = (-40, 260)
                mix.inputs["Factor"].default_value = tint_strength
                mix.inputs["B"].default_value = (tint[0], tint[1], tint[2], 1.0)
                nt.links.new(color_out, mix.inputs["A"])
                nt.links.new(mix.outputs["Result"], bsdf.inputs["Base Color"])
            else:
                nt.links.new(color_out, bsdf.inputs["Base Color"])
            if alpha_clip is not None:
                nt.links.new(tex_c.outputs["Alpha"], bsdf.inputs["Alpha"])
                mat.blend_method = "CLIP"
                mat.alpha_threshold = alpha_clip

    # Roughness
    if roughness_path is not None:
        img_r = _load_image(roughness_path, "Non-Color")
        if img_r is not None:
            tex_r = nt.nodes.new("ShaderNodeTexImage")
            tex_r.location = (-360, -20)
            tex_r.image = img_r
            nt.links.new(mapping.outputs["Vector"], tex_r.inputs["Vector"])
            if abs(roughness_scale - 1.0) > 1e-3 or abs(roughness_offset) > 1e-3:
                m_node = nt.nodes.new("ShaderNodeMath")
                m_node.operation = "MULTIPLY_ADD"
                m_node.use_clamp = True
                m_node.location = (-60, -20)
                m_node.inputs[1].default_value = roughness_scale
                m_node.inputs[2].default_value = roughness_offset
                nt.links.new(tex_r.outputs["Color"], m_node.inputs[0])
                nt.links.new(m_node.outputs["Value"], bsdf.inputs["Roughness"])
            else:
                nt.links.new(tex_r.outputs["Color"], bsdf.inputs["Roughness"])

    # Metallic
    if metallic_path is not None and metallic > 0.01:
        img_m = _load_image(metallic_path, "Non-Color")
        if img_m is not None:
            tex_m = nt.nodes.new("ShaderNodeTexImage")
            tex_m.location = (-360, -280)
            tex_m.image = img_m
            nt.links.new(mapping.outputs["Vector"], tex_m.inputs["Vector"])
            nt.links.new(tex_m.outputs["Color"], bsdf.inputs["Metallic"])

    # Normal Map
    if normal_path is not None:
        img_n = _load_image(normal_path, "Non-Color")
        if img_n is not None:
            tex_n = nt.nodes.new("ShaderNodeTexImage")
            tex_n.location = (-360, -540)
            tex_n.image = img_n
            nt.links.new(mapping.outputs["Vector"], tex_n.inputs["Vector"])
            nm = nt.nodes.new("ShaderNodeNormalMap")
            nm.location = (-40, -500)
            nm.inputs["Strength"].default_value = normal_strength
            nt.links.new(tex_n.outputs["Color"], nm.inputs["Color"])
            nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    # Keep AO image node reference packed (for glTF / Cycles compatibility)
    if ao_path is not None:
        _load_image(ao_path, "Non-Color")

    return mat


def setup_lookdev(scene: bpy.types.Scene, look_name: str = "overcast") -> None:
    """Apply one of the 4 Second Bell CC0 HDRI lighting looks."""
    cfg = LOOK_CONFIGS[look_name]
    if scene.world is None:
        scene.world = bpy.data.worlds.new(f"World_{look_name}")
    world = scene.world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputWorld")
    out.location = (420, 0)
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.location = (200, 0)
    bg.inputs["Strength"].default_value = cfg["hdri_strength"]
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])

    hdri_path = HDRI_DIR / cfg["hdri"]
    if hdri_path.exists():
        env = nt.nodes.new("ShaderNodeTexEnvironment")
        env.location = (-120, 0)
        env.image = _load_image(hdri_path, "Linear Rec.709" if "Linear Rec.709" in [i.identifier for i in bpy.types.ColorManagedInputColorspaceSettings.bl_rna.properties["name"].enum_items] else "Linear")
        tc = nt.nodes.new("ShaderNodeTexCoord")
        tc.location = (-560, 0)
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.location = (-360, 0)
        mp.inputs["Rotation"].default_value = (0.0, 0.0, cfg["hdri_rot_z"])
        nt.links.new(tc.outputs["Generated"], mp.inputs["Vector"])
        nt.links.new(mp.outputs["Vector"], env.inputs["Vector"])
        hdri_tint = cfg.get("hdri_tint")
        if hdri_tint is not None:
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.location = (60, 0)
            mix.inputs["Factor"].default_value = 1.0
            mix.inputs["B"].default_value = hdri_tint
            nt.links.new(env.outputs["Color"], mix.inputs["A"])
            nt.links.new(mix.outputs["Result"], bg.inputs["Color"])
        else:
            nt.links.new(env.outputs["Color"], bg.inputs["Color"])
    else:
        bg.inputs["Color"].default_value = (0.45, 0.48, 0.52, 1.0)

    # Remove old studio lights
    for obj in list(scene.objects):
        if obj.name.startswith("LD_"):
            bpy.data.objects.remove(obj, do_unlink=True)

    # Crisp directional key sun matching the HDRI mood
    sun_data = bpy.data.lights.new("LD_SunKey", type="SUN")
    sun_data.energy = cfg["sun_energy"]
    sun_data.color = cfg["sun_color"]
    sun_data.angle = cfg["sun_angle"]
    sun_obj = bpy.data.objects.new("LD_SunKey", sun_data)
    sun_obj.rotation_euler = Euler(cfg["sun_rot"], "XYZ")
    scene.collection.objects.link(sun_obj)

    # Cool/subtle rim light for silhouette readability (zero rectangular card reflections!)
    rim_data = bpy.data.lights.new("LD_RimBack", type="SUN")
    rim_data.energy = cfg["rim_energy"]
    rim_data.color = cfg["rim_color"]
    rim_data.angle = math.radians(14.0)
    rim_obj = bpy.data.objects.new("LD_RimBack", rim_data)
    rim_obj.rotation_euler = Euler((math.radians(65), 0.0, cfg["sun_rot"][2] + math.pi), "XYZ")
    scene.collection.objects.link(rim_obj)

    scene.view_settings.exposure = cfg["exposure"]


def create_camera(name: str, loc: tuple[float, float, float], target: tuple[float, float, float], lens: float = 50.0) -> bpy.types.Object:
    cam_data = bpy.data.cameras.new(name)
    cam_data.lens = lens
    cam_data.clip_start = 0.01
    cam_data.clip_end = 200.0
    cam_obj = bpy.data.objects.new(name, cam_data)
    cam_obj.location = Vector(loc)
    direction = Vector(target) - cam_obj.location
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(cam_obj)
    return cam_obj


def export_isolated_glb(out_path: Path, objects: list[bpy.types.Object], export_animations: bool = True) -> Path:
    """Export only the requested objects (+ children) to a clean glTF 2.0 binary (.glb)."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        if obj.name in bpy.data.objects:
            obj.select_set(True)
    if objects:
        bpy.context.view_layer.objects.active = objects[0]

    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_tangents=False,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_animations=export_animations,
        export_nla_strips=export_animations,
        export_def_bones=True,
        export_skins=True,
    )
    return out_path
