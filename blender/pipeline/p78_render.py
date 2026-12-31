"""Phase 7 & 8 HDRI look-dev studio, review camera suite, UV/wireframe/LOD sheets & ffmpeg video renderer.

Uses real CC0 Poly Haven HDRIs (ZERO rectangular area-light card reflections!) and Cycles CPU + OIDN.
"""

from __future__ import annotations

import math
import subprocess
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Vector

from .p78_geom import HDRI_DIR, ensure_node_tree


HDRI_CONFIG = {
    "overcast": ("overcast.hdr", 1.15, 0.0, (0.95, 0.97, 1.0), 1.4),
    "cold_dawn": ("cold_dawn.hdr", 1.00, 0.8, (1.0, 0.82, 0.62), 2.3),
    "sodium_dusk": ("sodium_dusk.hdr", 0.42, 1.9, (1.0, 0.56, 0.20), 3.6),
    "moonlit_rain": ("moonlit_rain.hdr", 1.05, 3.1, (0.66, 0.82, 1.0), 2.2),
}


def configure_cycles(scene: bpy.types.Scene, width: int = 1024, height: int = 640, samples: int = 32, transparent: bool = False) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.04
    scene.cycles.use_denoising = "OPENIMAGEDENOISE" in [i.identifier for i in scene.cycles.bl_rna.properties["denoiser"].enum_items]
    if scene.cycles.use_denoising: scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 4
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 2
    scene.cycles.transmission_bounces = 3
    scene.cycles.transparent_max_bounces = 32  # prevents black cutouts through stacked grass/foliage alpha cards!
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


def _reset_rig_col() -> bpy.types.Collection:
    old = bpy.data.collections.get("_P78LookDev")
    if old is not None:
        for o in list(old.objects):
            bpy.data.objects.remove(o, do_unlink=True)
        bpy.data.collections.remove(old)
    c = bpy.data.collections.new("_P78LookDev")
    bpy.context.scene.collection.children.link(c)
    return c


def aim_at(obj: bpy.types.Object, target: Vector) -> None:
    d = target - obj.location
    if d.length > 1e-6:
        obj.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()


def setup_hdri_look(
    scene: bpy.types.Scene,
    look: str = "overcast",
    sun_strength_mult: float = 1.0,
    ground_mat=None,
    ground_size: float = 80.0,
    ground_z: float = 0.0,
    center: Sequence[float] = (0.0, 0.0, 0.0),
    add_default_sodium: bool = True,
) -> bpy.types.Collection:
    """Apply real CC0 HDRI sky dome + subtle directional sun (zero flat area-light squares!)."""
    fname, strength, rot_z, sun_col, sun_e = HDRI_CONFIG.get(look, HDRI_CONFIG["overcast"])
    col = _reset_rig_col()
    world = bpy.data.worlds.get(f"P78World_{look}") or bpy.data.worlds.new(f"P78World_{look}")
    scene.world = world
    nt = ensure_node_tree(world)
    nodes = nt.nodes
    links = nt.links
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
        bg.inputs["Color"].default_value = (0.38, 0.44, 0.50, 1.0)

    # Subtle directional sun for crisp architectural contact shadows & rim separation
    if sun_strength_mult > 0.0:
        ld = bpy.data.lights.new("P78_Sun", type="SUN")
        ld.color = sun_col
        ld.energy = sun_e * sun_strength_mult
        ld.angle = math.radians(14.0 if look == "overcast" else (4.0 if look == "cold_dawn" else 8.0))
        lo = bpy.data.objects.new("P78_Sun", ld)
        elev = 0.55 if look == "overcast" else (0.28 if look == "cold_dawn" else (0.24 if look == "sodium_dusk" else 0.62))
        lo.rotation_euler = (math.pi * 0.5 - elev, 0.0, rot_z + 0.85)
        col.objects.link(lo)

    # Signature ~2100K sodium streetlamp pool for sodium_dusk (reads unmistakably as amber dusk!)
    if look == "sodium_dusk" and add_default_sodium:
        sd = bpy.data.lights.new("P78_SodiumPool", type="SPOT")
        sd.color = (1.0, 0.56, 0.16)
        sd.energy = 14000.0
        sd.spot_size = math.radians(78.0)
        sd.spot_blend = 0.55
        sd.shadow_soft_size = 0.8
        so = bpy.data.objects.new("P78_SodiumPool", sd)
        so.location = (center[0] - 8.5, center[1] - 11.5, center[2] + 7.5)
        aim_at(so, Vector((center[0], center[1] - 2.0, center[2] * 0.4)))
        col.objects.link(so)

    # Readable cool moonlight fill so moonlit_rain never crushes front facades to pitch black
    if look == "moonlit_rain":
        md = bpy.data.lights.new("P78_MoonFill", type="AREA")
        md.shape = "DISK"
        md.size = 18.0
        md.color = (0.58, 0.74, 0.98)
        md.energy = 2600.0
        mo = bpy.data.objects.new("P78_MoonFill", md)
        mo.location = (center[0] - 12.0, center[1] - 16.0, center[2] + 9.0)
        mo.visible_glossy = False
        aim_at(mo, Vector(center))
        col.objects.link(mo)

    if ground_mat is not None:
        gs = max(ground_size, 180.0)
        bm = bmesh.new()
        s = gs * 0.5
        cx, cy = center[0], center[1]
        v0 = bm.verts.new((cx - s, cy - s, ground_z))
        v1 = bm.verts.new((cx + s, cy - s, ground_z))
        v2 = bm.verts.new((cx + s, cy + s, ground_z))
        v3 = bm.verts.new((cx - s, cy + s, ground_z))
        f = bm.faces.new((v0, v1, v2, v3))
        uv = bm.loops.layers.uv.new("UVMap")
        for lp, uvc in zip(f.loops, ((0, 0), (gs * 0.25, 0), (gs * 0.25, gs * 0.25), (0, gs * 0.25))):
            lp[uv].uv = uvc
        me = bpy.data.meshes.new("P78_Ground")
        bm.to_mesh(me)
        bm.free()
        go = bpy.data.objects.new("P78_Ground", me)
        go.data.materials.append(ground_mat)
        col.objects.link(go)
    return col


def make_camera(col: bpy.types.Collection, loc: Sequence[float], target: Sequence[float], lens: float = 35.0, ortho_scale: Optional[float] = None) -> bpy.types.Object:
    cd = bpy.data.cameras.new("P78_Cam")
    if ortho_scale is not None:
        cd.type = "ORTHO"
        cd.ortho_scale = ortho_scale
    else:
        cd.type = "PERSP"
        cd.lens = lens
    cd.clip_start = 0.05
    cd.clip_end = 500.0
    co = bpy.data.objects.new("P78_Cam", cd)
    co.location = Vector(loc)
    aim_at(co, Vector(target))
    col.objects.link(co)
    bpy.context.scene.camera = co
    return co


def render_camera(
    scene: bpy.types.Scene,
    filepath: Path,
    loc: Sequence[float],
    target: Sequence[float],
    lens: float = 35.0,
    width: int = 1024,
    height: int = 640,
    samples: int = 28,
    look: str = "overcast",
    ground_mat=None,
    ground_size: float = 80.0,
    ground_z: float = 0.0,
    ortho_scale: Optional[float] = None,
    sun_mult: float = 1.0,
    add_default_sodium: bool = True,
) -> Path:
    col = setup_hdri_look(
        scene, look=look, sun_strength_mult=sun_mult, ground_mat=ground_mat,
        ground_size=ground_size, ground_z=ground_z, center=target,
        add_default_sodium=add_default_sodium,
    )
    make_camera(col, loc, target, lens=lens, ortho_scale=ortho_scale)
    configure_cycles(scene, width=width, height=height, samples=samples)
    filepath.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(filepath)
    bpy.ops.render.render(write_still=True)
    return filepath


def render_orbit_set(
    scene: bpy.types.Scene,
    out_dir: Path,
    center: Sequence[float],
    radius: float,
    ground_mat=None,
    ground_z: float = 0.0,
    width: int = 960,
    height: int = 600,
    samples: int = 24,
    lens: float = 38.0,
    elev_deg: float = 14.0,
    dist_mult: float = 2.45,
) -> Dict[str, str]:
    """Render front, side, back, three_quarter, and gameplay eye-level PNGs for an asset."""
    out_dir.mkdir(parents=True, exist_ok=True)
    cx, cy, cz = center
    dist = max(radius * dist_mult, 2.2)
    el = math.radians(elev_deg)
    views = {
        "front": (0.0, el, dist),
        "side": (-90.0, el, dist),
        "back": (180.0, el, dist),
        "three_quarter": (-34.0, math.radians(elev_deg + 6.0), dist * 1.05),
    }
    saved = {}
    for vname, (az_d, el_r, d) in views.items():
        az = math.radians(az_d)
        loc = (cx + d * math.cos(el_r) * math.sin(az), cy - d * math.cos(el_r) * math.cos(az), max(ground_z + 0.6, cz + d * math.sin(el_r)))
        p = out_dir / f"{vname}.png"
        render_camera(scene, p, loc, center, lens=lens, width=width, height=height, samples=samples, look="overcast", ground_mat=ground_mat, ground_size=max(80.0, radius * 14), ground_z=ground_z)
        saved[vname] = str(p)
    return saved


def render_wireframe_png(scene: bpy.types.Scene, filepath: Path, objs: Sequence[bpy.types.Object], loc: Sequence[float], target: Sequence[float], lens: float = 38.0, width: int = 960, height: int = 600) -> Path:
    """Render a clean clay + wireframe-edge preview using Cycles ShaderNodeWireframe."""
    orig_mats = {}
    wire_mat = bpy.data.materials.get("_P78WireMat") or bpy.data.materials.new("_P78WireMat")
    nt = ensure_node_tree(wire_mat)
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    wf = nt.nodes.new("ShaderNodeWireframe")
    wf.use_pixel_size = True
    wf.inputs["Size"].default_value = 1.25
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.inputs["A"].default_value = (0.58, 0.60, 0.63, 1.0)
    mix.inputs["B"].default_value = (0.04, 0.05, 0.06, 1.0)
    nt.links.new(wf.outputs["Fac"], mix.inputs["Factor"])
    nt.links.new(mix.outputs["Result"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.72
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    # Temporarily override material slots cleanly
    for o in objs:
        if o.type != "MESH":
            continue
        orig_mats[o.name] = [s.material for s in o.material_slots]
        for s in o.material_slots:
            s.material = wire_mat
        if len(o.material_slots) == 0:
            o.data.materials.append(wire_mat)
    try:
        render_camera(scene, filepath, loc, target, lens=lens, width=width, height=height, samples=12, look="overcast", sun_mult=0.6)
    finally:
        for o in objs:
            if o.name in orig_mats:
                for i, m in enumerate(orig_mats[o.name]):
                    o.material_slots[i].material = m
    return filepath


def save_uv_layout_png(objs: Sequence[bpy.types.Object], out_path: Path, size: int = 1024) -> Path:
    """Draw deterministic UV wireframe PNG via PIL (works reliably headless without opengl context)."""
    from PIL import Image, ImageDraw
    img = Image.new("RGBA", (size, size), (22, 24, 28, 255))
    draw = ImageDraw.Draw(img)
    # Draw subtle grid
    for g in range(0, size, size // 8):
        draw.line([(g, 0), (g, size)], fill=(45, 50, 58, 255))
        draw.line([(0, g), (size, g)], fill=(45, 50, 58, 255))
    palette = [(80, 190, 230, 180), (235, 165, 70, 180), (110, 215, 130, 180), (220, 100, 140, 180)]
    for idx, o in enumerate(objs):
        if o.type != "MESH" or not o.data.uv_layers:
            continue
        me = o.data
        uvs = me.uv_layers.active.data
        col = palette[idx % len(palette)]
        step = max(1, len(me.polygons) // 2500)
        for pi in range(0, len(me.polygons), step):
            poly = me.polygons[pi]
            pts = []
            for li in poly.loop_indices:
                u, v = uvs[li].uv
                u = u % 1.0
                v = v % 1.0
                pts.append((int(u * (size - 1)), int((1.0 - v) * (size - 1))))
            if len(pts) >= 3:
                draw.polygon(pts, outline=col)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    img.convert("RGB").save(str(out_path))
    return out_path


def make_contact_sheet(image_paths: Sequence[Tuple[str, Path]], out_path: Path, cols: int = 3, tile_w: int = 640, tile_h: int = 400) -> Path:
    """Stitch labeled review tiles into one crisp comparison contact sheet PNG."""
    from PIL import Image, ImageDraw
    valid = [(lbl, p) for lbl, p in image_paths if p.exists()]
    if not valid:
        return out_path
    rows = math.ceil(len(valid) / cols)
    canvas = Image.new("RGB", (cols * tile_w, rows * tile_h), (18, 20, 24))
    draw = ImageDraw.Draw(canvas)
    for i, (lbl, p) in enumerate(valid):
        im = Image.open(str(p)).convert("RGB")
        im.thumbnail((tile_w - 8, tile_h - 32))
        x0 = (i % cols) * tile_w + (tile_w - im.width) // 2
        y0 = (i // cols) * tile_h + 4 + (tile_h - 32 - im.height) // 2
        canvas.paste(im, (x0, y0))
        tx = (i % cols) * tile_w + 10
        ty = (i // cols) * tile_h + tile_h - 24
        draw.rectangle([(tx - 4, ty - 2), (tx + len(lbl) * 7 + 8, ty + 18)], fill=(12, 14, 18))
        draw.text((tx, ty), lbl, fill=(235, 240, 245))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(str(out_path))
    return out_path


def encode_mp4(frames_dir: Path, pattern: str, out_mp4: Path, fps: int = 24) -> bool:
    out_mp4.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        "ffmpeg", "-y", "-framerate", str(fps),
        "-i", str(frames_dir / pattern),
        "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
        "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "23", "-movflags", "+faststart",
        str(out_mp4),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"ENCODE_MP4_ERROR ({out_mp4.name}):", res.stderr[-400:])
    return res.returncode == 0

