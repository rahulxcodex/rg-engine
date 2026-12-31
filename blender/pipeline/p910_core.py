"""Phase 9 & 10 shared Blender 5.2 LTS pipeline core.

Provides:
- Canonical output directories strictly under blender/
- Metric bmesh geometry helpers (beveled boxes, lathed profiles, helical cords, clean UVs)
- High-craft PBR material builders using existing CC0 textures in blender/textures/cc0/
  plus crisp Pillow-generated painted decals, dials, stencils & seamless textures
- AgX HDRI lookdev (overcast, cold_dawn, sodium_dusk, moonlit_rain) using Poly Haven HDRIs
- Cycles CPU + OpenImageDenoise rendering & ffmpeg MP4 encoding
"""

from __future__ import annotations

import math
import subprocess
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
BLENDER_ROOT = REPO_ROOT / "blender"
TEX_DIR = BLENDER_ROOT / "textures"
CC0_DIR = TEX_DIR / "cc0"
TEX_P9 = TEX_DIR / "phase09"
FLIPBOOK_DIR = TEX_P9 / "flipbooks"
TEX_P10 = TEX_DIR / "phase10"
HDRI_DIR = BLENDER_ROOT / "hdri"

MASTERS_P9 = BLENDER_ROOT / "masters" / "phase09_water_vfx"
MASTERS_P10 = BLENDER_ROOT / "masters" / "phase10_props_icons"
EXPORTS_P9 = BLENDER_ROOT / "exports" / "phase09_water_vfx"
EXPORTS_P10 = BLENDER_ROOT / "exports" / "phase10_props_icons"
RENDERS_P9 = BLENDER_ROOT / "renders" / "phase09"
RENDERS_P10 = BLENDER_ROOT / "renders" / "phase10"
ICONS_DIR = RENDERS_P10 / "icons"
MANIFESTS_DIR = BLENDER_ROOT / "manifests"

for _d in (
    TEX_P9, FLIPBOOK_DIR, TEX_P10,
    MASTERS_P9, MASTERS_P10,
    EXPORTS_P9, EXPORTS_P10,
    RENDERS_P9, RENDERS_P10, ICONS_DIR,
    MANIFESTS_DIR,
):
    _d.mkdir(parents=True, exist_ok=True)


HDRI_CONFIG = {
    "overcast": ("overcast.hdr", 1.15, 0.0, (0.95, 0.97, 1.0), 1.6),
    "cold_dawn": ("cold_dawn.hdr", 1.05, 0.9, (1.0, 0.80, 0.58), 2.8),
    "sodium_dusk": ("sodium_dusk.hdr", 0.45, 2.0, (1.0, 0.56, 0.22), 3.4),
    "moonlit_rain": ("moonlit_rain.hdr", 1.10, 3.1, (0.64, 0.80, 1.0), 2.5),
}


def clear_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.render.fps = 24
    scene.frame_start = 1
    scene.frame_end = 48
    return scene


def ensure_node_tree(id_block):
    if bpy.app.version < (5, 0, 0):
        id_block.use_nodes = True
    return id_block.node_tree


def get_col(name: str, parent: Optional[bpy.types.Collection] = None) -> bpy.types.Collection:
    col = bpy.data.collections.get(name)
    if col is None:
        col = bpy.data.collections.new(name)
        tgt = parent if parent is not None else bpy.context.scene.collection
        tgt.children.link(col)
    return col


def link_obj(obj: bpy.types.Object, col: bpy.types.Collection) -> bpy.types.Object:
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)
    return obj


def set_smooth(mesh: bpy.types.Mesh, smooth: bool = True) -> None:
    vals = [smooth] * len(mesh.polygons)
    if vals:
        mesh.polygons.foreach_set("use_smooth", vals)


def box_uv(mesh: bpy.types.Mesh, scale: float = 1.0, layer_name: str = "UVMap") -> None:
    uv_layer = mesh.uv_layers.get(layer_name) or mesh.uv_layers.new(name=layer_name)
    uvs = uv_layer.data
    verts = mesh.vertices
    for poly in mesh.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            co = verts[mesh.loops[li].vertex_index].co
            if az >= ax and az >= ay:
                uvs[li].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                uvs[li].uv = (co.y * scale, co.z * scale)
            else:
                uvs[li].uv = (co.x * scale, co.z * scale)


def assign_mat_to_faces(faces, mat_idx: int) -> None:
    for f in faces:
        if f.is_valid:
            f.material_index = mat_idx


def bm_add_box(
    bm: bmesh.types.BMesh,
    size: Sequence[float],
    center: Sequence[float] = (0.0, 0.0, 0.0),
    rot_euler: Sequence[float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    segments: int = 2,
    mat_idx: int = 0,
) -> List[bmesh.types.BMFace]:
    """Create a box with optional bevel and GUARANTEE mat_idx on all beveled faces."""
    sx, sy, sz = size
    mat = (
        Matrix.Translation(Vector(center))
        @ Euler(rot_euler, "XYZ").to_matrix().to_4x4()
        @ Matrix.Diagonal((sx, sy, sz, 1.0))
    )
    ret = bmesh.ops.create_cube(bm, size=1.0, matrix=mat)
    verts = ret["verts"]
    vert_set = set(verts)
    faces = [f for f in bm.faces if all(v in vert_set for v in f.verts)]
    edges = [e for e in bm.edges if all(v in vert_set for v in e.verts)]
    if bevel > 0.0:
        bev = bmesh.ops.bevel(
            bm,
            geom=edges,
            offset=bevel,
            segments=segments,
            profile=0.5,
            affect="EDGES",
            clamp_overlap=True,
        )
        faces = list(set(faces) | set(bev.get("faces", [])))
        # Ensure new bevel cap/strip faces share the material index
        for v in bev.get("verts", []):
            for f in v.link_faces:
                if f.is_valid:
                    faces.append(f)
    assign_mat_to_faces(set(faces), mat_idx)
    return list({f for f in faces if f.is_valid})


def bm_add_cyl(
    bm: bmesh.types.BMesh,
    radius1: float,
    radius2: float,
    depth: float,
    segs: int = 24,
    center: Sequence[float] = (0.0, 0.0, 0.0),
    rot_euler: Sequence[float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    mat_idx: int = 0,
    cap_ends: bool = True,
) -> List[bmesh.types.BMFace]:
    mat = Matrix.Translation(Vector(center)) @ Euler(rot_euler, "XYZ").to_matrix().to_4x4()
    ret = bmesh.ops.create_cone(
        bm,
        cap_ends=cap_ends,
        cap_tris=False,
        segments=segs,
        radius1=radius1,
        radius2=radius2,
        depth=depth,
        matrix=mat,
    )
    vset = set(ret["verts"])
    faces = [f for f in bm.faces if all(v in vset for v in f.verts)]
    if bevel > 0.0 and cap_ends:
        # Bevel rim edges (connecting cap to wall)
        rim_edges = [
            e for e in bm.edges
            if all(v in vset for v in e.verts)
            and len(e.link_faces) == 2
            and e.link_faces[0].normal.dot(e.link_faces[1].normal) < 0.65
        ]
        if rim_edges:
            bev = bmesh.ops.bevel(
                bm, geom=rim_edges, offset=bevel, segments=2,
                profile=0.5, affect="EDGES", clamp_overlap=True,
            )
            for f in bev.get("faces", []):
                faces.append(f)
    assign_mat_to_faces(set(faces), mat_idx)
    return list({f for f in faces if f.is_valid})


def bm_add_sphere(
    bm: bmesh.types.BMesh,
    radius: float,
    segs: int = 20,
    rings: int = 12,
    center: Sequence[float] = (0.0, 0.0, 0.0),
    scale: Sequence[float] = (1.0, 1.0, 1.0),
    mat_idx: int = 0,
) -> List[bmesh.types.BMFace]:
    mat = (
        Matrix.Translation(Vector(center))
        @ Matrix.Diagonal((scale[0], scale[1], scale[2], 1.0))
    )
    ret = bmesh.ops.create_uvsphere(
        bm, u_segments=segs, v_segments=rings, radius=radius, matrix=mat
    )
    vset = set(ret["verts"])
    faces = [f for f in bm.faces if all(v in vset for v in f.verts)]
    assign_mat_to_faces(faces, mat_idx)
    return faces


def bm_add_tube_along_points(
    bm: bmesh.types.BMesh,
    points: Sequence[Vector],
    radii: Sequence[float],
    segs: int = 12,
    mat_idx: int = 0,
    cap_ends: bool = True,
) -> List[bmesh.types.BMFace]:
    """Sweep a circular cross-section along an arbitrary 3D polyline."""
    if len(points) < 2:
        return []
    rings: List[List[bmesh.types.BMVert]] = []
    up_ref = Vector((0.0, 0.0, 1.0))
    for i, pt in enumerate(points):
        if i == 0:
            tangent = (points[1] - points[0]).normalized()
        elif i == len(points) - 1:
            tangent = (points[-1] - points[-2]).normalized()
        else:
            tangent = (points[i + 1] - points[i - 1]).normalized()
        if tangent.length < 1e-6:
            tangent = Vector((0.0, 0.0, 1.0))
        if abs(tangent.dot(up_ref)) > 0.95:
            up_ref = Vector((1.0, 0.0, 0.0))
        side = tangent.cross(up_ref).normalized()
        up = side.cross(tangent).normalized()
        up_ref = up
        r = radii[i] if i < len(radii) else radii[-1]
        ring = []
        for s in range(segs):
            ang = 2.0 * math.pi * s / segs
            offset = (side * math.cos(ang) + up * math.sin(ang)) * r
            ring.append(bm.verts.new(pt + offset))
        rings.append(ring)

    faces = []
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(segs):
            sn = (s + 1) % segs
            try:
                f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
                f.material_index = mat_idx
                faces.append(f)
            except ValueError:
                pass
    if cap_ends and rings:
        try:
            f0 = bm.faces.new(list(reversed(rings[0])))
            f0.material_index = mat_idx
            faces.append(f0)
        except ValueError:
            pass
        try:
            f1 = bm.faces.new(rings[-1])
            f1.material_index = mat_idx
            faces.append(f1)
        except ValueError:
            pass
    return faces


def finalize_mesh(
    name: str,
    bm: bmesh.types.BMesh,
    materials: Sequence[bpy.types.Material],
    col: bpy.types.Collection,
    uv_scale: float = 1.0,
    smooth: bool = True,
    recalc_normals: bool = True,
) -> bpy.types.Object:
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-6, edges=bm.edges)
    if recalc_normals and len(bm.faces) > 0:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in materials:
        mesh.materials.append(m)
    if smooth:
        set_smooth(mesh, True)
    if len(mesh.uv_layers) == 0:
        box_uv(mesh, scale=uv_scale)
    obj = bpy.data.objects.new(name, mesh)
    link_obj(obj, col)
    return obj


def _find_cc0_map(folder: Path, keywords: Tuple[str, ...]) -> Optional[Path]:
    if not folder.exists():
        return None
    for p in sorted(folder.iterdir()):
        low = p.name.lower()
        if p.suffix.lower() in (".jpg", ".jpeg", ".png") and any(k in low for k in keywords):
            return p
    return None


def make_cc0_pbr_mat(
    name: str,
    cc0_key: str,
    uv_scale: float = 1.0,
    tint: Optional[Tuple[float, float, float]] = None,
    rough_mult: float = 1.0,
    metallic: float = 0.0,
    normal_strength: float = 1.0,
    coat_weight: float = 0.0,
    coat_rough: float = 0.08,
) -> bpy.types.Material:
    """Create a PBR material backed by real CC0 ambientCG image maps in blender/textures/cc0/."""
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Metallic"].default_value = metallic
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
        bsdf.inputs["Coat Roughness"].default_value = coat_rough
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tc = nodes.new("ShaderNodeTexCoord")
    mp = nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale, uv_scale, uv_scale)
    links.new(tc.outputs["UV"], mp.inputs["Vector"])

    folder = CC0_DIR / cc0_key
    col_p = _find_cc0_map(folder, ("color", "albedo", "diffuse", "_col"))
    rgh_p = _find_cc0_map(folder, ("rough",))
    nrm_p = _find_cc0_map(folder, ("normalgl", "normal"))
    ao_p = _find_cc0_map(folder, ("ambientocclusion", "_ao"))

    if col_p is not None:
        t_col = nodes.new("ShaderNodeTexImage")
        im = bpy.data.images.load(str(col_p), check_existing=True)
        im.colorspace_settings.name = "sRGB"
        t_col.image = im
        links.new(mp.outputs["Vector"], t_col.inputs["Vector"])
        col_out = t_col.outputs["Color"]
        if tint is not None:
            mix = nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 1.0
            mix.inputs["B"].default_value = (tint[0], tint[1], tint[2], 1.0)
            links.new(col_out, mix.inputs["A"])
            col_out = mix.outputs["Result"]
        if ao_p is not None:
            t_ao = nodes.new("ShaderNodeTexImage")
            im_ao = bpy.data.images.load(str(ao_p), check_existing=True)
            im_ao.colorspace_settings.name = "Non-Color"
            t_ao.image = im_ao
            links.new(mp.outputs["Vector"], t_ao.inputs["Vector"])
            mix_ao = nodes.new("ShaderNodeMix")
            mix_ao.data_type = "RGBA"
            mix_ao.blend_type = "MULTIPLY"
            mix_ao.inputs["Factor"].default_value = 0.65
            links.new(col_out, mix_ao.inputs["A"])
            links.new(t_ao.outputs["Color"], mix_ao.inputs["B"])
            col_out = mix_ao.outputs["Result"]
        links.new(col_out, bsdf.inputs["Base Color"])
    else:
        bsdf.inputs["Base Color"].default_value = (*(tint or (0.5, 0.5, 0.5)), 1.0)

    if rgh_p is not None:
        t_r = nodes.new("ShaderNodeTexImage")
        im_r = bpy.data.images.load(str(rgh_p), check_existing=True)
        im_r.colorspace_settings.name = "Non-Color"
        t_r.image = im_r
        links.new(mp.outputs["Vector"], t_r.inputs["Vector"])
        if abs(rough_mult - 1.0) > 1e-3:
            math_n = nodes.new("ShaderNodeMath")
            math_n.operation = "MULTIPLY"
            math_n.use_clamp = True
            math_n.inputs[1].default_value = rough_mult
            links.new(t_r.outputs["Color"], math_n.inputs[0])
            links.new(math_n.outputs["Value"], bsdf.inputs["Roughness"])
        else:
            links.new(t_r.outputs["Color"], bsdf.inputs["Roughness"])

    if nrm_p is not None:
        t_n = nodes.new("ShaderNodeTexImage")
        im_n = bpy.data.images.load(str(nrm_p), check_existing=True)
        im_n.colorspace_settings.name = "Non-Color"
        t_n.image = im_n
        links.new(mp.outputs["Vector"], t_n.inputs["Vector"])
        nm = nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = normal_strength
        links.new(t_n.outputs["Color"], nm.inputs["Color"])
        links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    return mat


def make_pbr_solid(
    name: str,
    color: Tuple[float, float, float],
    roughness: float = 0.45,
    metallic: float = 0.0,
    coat_weight: float = 0.0,
    coat_rough: float = 0.08,
    bump_scale: float = 65.0,
    bump_strength: float = 0.08,
    emission: Optional[Tuple[float, float, float]] = None,
    emission_strength: float = 0.0,
    transmission: float = 0.0,
    ior: float = 1.45,
    alpha: float = 1.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["IOR"].default_value = ior
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
        bsdf.inputs["Coat Roughness"].default_value = coat_rough
    if "Transmission Weight" in bsdf.inputs and transmission > 0.0:
        bsdf.inputs["Transmission Weight"].default_value = transmission
    if alpha < 1.0:
        bsdf.inputs["Alpha"].default_value = alpha
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    if bump_strength > 0.0 and transmission < 0.8:
        tc = nodes.new("ShaderNodeTexCoord")
        ns = nodes.new("ShaderNodeTexNoise")
        ns.inputs["Scale"].default_value = bump_scale
        ns.inputs["Detail"].default_value = 6.0
        ns.inputs["Roughness"].default_value = 0.55
        bmp = nodes.new("ShaderNodeBump")
        bmp.inputs["Strength"].default_value = bump_strength
        bmp.inputs["Distance"].default_value = 0.004
        # Slight roughness breakup driven by the same noise
        rmp = nodes.new("ShaderNodeMapRange")
        rmp.inputs["From Min"].default_value = 0.25
        rmp.inputs["From Max"].default_value = 0.75
        rmp.inputs["To Min"].default_value = max(0.04, roughness - 0.09)
        rmp.inputs["To Max"].default_value = min(0.98, roughness + 0.09)
        links.new(tc.outputs["Object"], ns.inputs["Vector"])
        links.new(ns.outputs["Fac"], bmp.inputs["Height"])
        links.new(bmp.outputs["Normal"], bsdf.inputs["Normal"])
        links.new(ns.outputs["Fac"], rmp.inputs["Value"])
        links.new(rmp.outputs["Result"], bsdf.inputs["Roughness"])
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_image_mat(
    name: str,
    image_path: Path,
    roughness: float = 0.35,
    metallic: float = 0.0,
    coat_weight: float = 0.0,
    emission_strength: float = 0.0,
    use_alpha: bool = False,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
    t_img = nodes.new("ShaderNodeTexImage")
    im = bpy.data.images.load(str(image_path), check_existing=True)
    im.colorspace_settings.name = "sRGB"
    t_img.image = im
    t_img.extension = "CLIP"
    links.new(t_img.outputs["Color"], bsdf.inputs["Base Color"])
    if emission_strength > 0.0:
        links.new(t_img.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    if use_alpha:
        links.new(t_img.outputs["Alpha"], bsdf.inputs["Alpha"])
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def configure_cycles(
    scene: bpy.types.Scene,
    width: int = 1024,
    height: int = 640,
    samples: int = 36,
    transparent: bool = False,
) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.035
    scene.cycles.use_denoising = "OPENIMAGEDENOISE" in [i.identifier for i in scene.cycles.bl_rna.properties["denoiser"].enum_items]
    if scene.cycles.use_denoising: scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 6
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 3
    scene.cycles.transmission_bounces = 6
    scene.cycles.transparent_max_bounces = 32
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = transparent
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA" if transparent else "RGB"
    vts = [i.identifier for i in scene.view_settings.bl_rna.properties["view_transform"].enum_items]
    scene.view_settings.view_transform = "AgX" if "AgX" in vts else "Standard"
    looks = [i.identifier for i in scene.view_settings.bl_rna.properties["look"].enum_items]
    scene.view_settings.look = "AgX - Medium High Contrast" if "AgX - Medium High Contrast" in looks else "None"
    scene.view_settings.exposure = 0.0


def aim_at(obj: bpy.types.Object, target: Vector) -> None:
    d = target - obj.location
    if d.length > 1e-6:
        obj.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()


def _reset_rig_col() -> bpy.types.Collection:
    old = bpy.data.collections.get("_P910LookDev")
    if old is not None:
        for o in list(old.objects):
            bpy.data.objects.remove(o, do_unlink=True)
        bpy.data.collections.remove(old)
    c = bpy.data.collections.new("_P910LookDev")
    bpy.context.scene.collection.children.link(c)
    return c


def setup_hdri_look(
    scene: bpy.types.Scene,
    look: str = "overcast",
    sun_strength_mult: float = 1.0,
    exposure: float = 0.0,
) -> bpy.types.Collection:
    fname, strength, rot_z, sun_col, sun_e = HDRI_CONFIG.get(look, HDRI_CONFIG["overcast"])
    col = _reset_rig_col()
    world = bpy.data.worlds.get(f"P910World_{look}") or bpy.data.worlds.new(f"P910World_{look}")
    scene.world = world
    nt = ensure_node_tree(world)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputWorld")
    bg = nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = strength
    links.new(bg.outputs["Background"], out.inputs["Surface"])

    hdr_path = HDRI_DIR / fname
    if hdr_path.exists():
        tc = nodes.new("ShaderNodeTexCoord")
        mp = nodes.new("ShaderNodeMapping")
        mp.inputs["Rotation"].default_value = (0.0, 0.0, rot_z)
        env = nodes.new("ShaderNodeTexEnvironment")
        im = bpy.data.images.load(str(hdr_path), check_existing=True)
        env.image = im
        links.new(tc.outputs["Generated"], mp.inputs["Vector"])
        links.new(mp.outputs["Vector"], env.inputs["Vector"])
        links.new(env.outputs["Color"], bg.inputs["Color"])
    else:
        bg.inputs["Color"].default_value = (0.35, 0.40, 0.46, 1.0)

    if sun_strength_mult > 0.0:
        ld = bpy.data.lights.new("P910_Sun", type="SUN")
        ld.color = sun_col
        ld.energy = sun_e * sun_strength_mult
        ld.angle = math.radians(10.0 if look == "overcast" else 3.2)
        lo = bpy.data.objects.new("P910_Sun", ld)
        elev = 0.58 if look == "overcast" else (0.30 if look == "cold_dawn" else (0.28 if look == "sodium_dusk" else 0.65))
        lo.rotation_euler = (math.pi * 0.5 - elev, 0.0, rot_z + 0.85)
        col.objects.link(lo)

    scene.view_settings.exposure = exposure
    return col


def make_camera(
    name: str,
    location: Sequence[float],
    target: Sequence[float],
    lens: float = 42.0,
    col: Optional[bpy.types.Collection] = None,
) -> bpy.types.Object:
    cam_d = bpy.data.cameras.new(name)
    cam_d.lens = lens
    cam_d.clip_start = 0.01
    cam_d.clip_end = 500.0
    cam_o = bpy.data.objects.new(name, cam_d)
    cam_o.location = Vector(location)
    aim_at(cam_o, Vector(target))
    (col or bpy.context.scene.collection).objects.link(cam_o)
    return cam_o


def render_png(scene: bpy.types.Scene, cam: bpy.types.Object, out_path: Path) -> Path:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    scene.camera = cam
    scene.render.filepath = str(out_path)
    bpy.ops.render.render(write_still=True)
    return out_path


def render_frames_to_mp4(
    scene: bpy.types.Scene,
    cam: bpy.types.Object,
    out_mp4: Path,
    frame_start: int = 1,
    frame_end: int = 48,
    fps: int = 24,
) -> Path:
    """Render animation frames to a temp folder, encode H.264 MP4 via ffmpeg, clean frames."""
    tmp_dir = out_mp4.parent / f"_frames_{out_mp4.stem}"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    scene.camera = cam
    old_start, old_end = scene.frame_start, scene.frame_end
    scene.frame_start = frame_start
    scene.frame_end = frame_end
    for f in range(frame_start, frame_end + 1):
        scene.frame_set(f)
        scene.render.filepath = str(tmp_dir / f"frame_{f:04d}.png")
        bpy.ops.render.render(write_still=True)
    scene.frame_start, scene.frame_end = old_start, old_end
    out_mp4.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", str(fps),
            "-start_number", str(frame_start),
            "-i", str(tmp_dir / "frame_%04d.png"),
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20",
            "-movflags", "+faststart",
            str(out_mp4),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    for p in tmp_dir.glob("*.png"):
        p.unlink()
    tmp_dir.rmdir()
    return out_mp4


def export_glb(out_path: Path, objects: Optional[List[bpy.types.Object]] = None) -> Path:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    if objects is not None:
        for o in objects:
            if o.name in bpy.data.objects:
                o.select_set(True)
        use_sel = True
    else:
        for o in bpy.context.scene.objects:
            if o.type in ("MESH", "ARMATURE") and not o.name.startswith("P910_") and not o.name.startswith("_"):
                o.select_set(True)
        use_sel = True
    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        use_selection=use_sel,
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_animations=True,
        export_skins=True,
    )
    return out_path
