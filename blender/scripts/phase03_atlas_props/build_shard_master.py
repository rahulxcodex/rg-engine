"""
Blender 4.0.2 build & review-render script for R00_Shard_Master (Round 2 polish).

Spec from Second-Bell-Equipment-Atlas.md:
- Lopsided 35 mm black glass wedge with one smooth concave bowl face and a raw silver seam
- Off-center groove variant for the journal replica
- 4 mm wrist splinter, shallow empty socket decal, loose pickup, and 15 x 10 cm paper rubbing
- Exports: blender/masters/phase03/R00_Shard_Master.blend, blender/exports/phase03/R00_Shard_Master.glb
- Renders (all required views) to: blender/renders/phase03/R00_Shard_Master/
"""

import json
import math
import os
import random
import subprocess

import bmesh
import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ASSET_NAME = "R00_Shard_Master"
PHASE = "phase03"
MASTER_PATH = os.path.join(REPO_ROOT, "blender", "masters", PHASE, f"{ASSET_NAME}.blend")
EXPORT_PATH = os.path.join(REPO_ROOT, "blender", "exports", PHASE, f"{ASSET_NAME}.glb")
RENDER_DIR = os.path.join(REPO_ROOT, "blender", "renders", PHASE, ASSET_NAME)
MANIFEST_PATH = os.path.join(REPO_ROOT, "blender", "manifests", f"{PHASE}_shard_master.json")

os.makedirs(os.path.dirname(MASTER_PATH), exist_ok=True)
os.makedirs(os.path.dirname(EXPORT_PATH), exist_ok=True)
os.makedirs(RENDER_DIR, exist_ok=True)
os.makedirs(os.path.dirname(MANIFEST_PATH), exist_ok=True)


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_obsidian_material(name="MAT_Shard_BlackGlass"):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (0.012, 0.014, 0.018, 1.0)
    bsdf.inputs["Metallic"].default_value = 0.06
    bsdf.inputs["IOR"].default_value = 1.52
    bsdf.inputs["Specular IOR Level"].default_value = 0.58
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = 0.25
        bsdf.inputs["Coat Roughness"].default_value = 0.14

    texcoord = nt.nodes.new("ShaderNodeTexCoord")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 190.0
    noise.inputs["Detail"].default_value = 7.0
    noise.inputs["Roughness"].default_value = 0.48

    wave = nt.nodes.new("ShaderNodeTexWave")
    wave.wave_type = "RINGS"
    wave.rings_direction = "SPHERICAL"
    wave.inputs["Scale"].default_value = 58.0
    wave.inputs["Distortion"].default_value = 3.2
    wave.inputs["Detail"].default_value = 4.0

    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.20
    ramp.color_ramp.elements[0].color = (0.14, 0.14, 0.14, 1.0)
    ramp.color_ramp.elements[1].position = 0.85
    ramp.color_ramp.elements[1].color = (0.34, 0.34, 0.34, 1.0)

    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.28
    bump.inputs["Distance"].default_value = 0.0005

    nt.links.new(texcoord.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(texcoord.outputs["Object"], wave.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Roughness"])
    nt.links.new(wave.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_silver_seam_material(name="MAT_Shard_SilverSeam"):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (0.86, 0.89, 0.94, 1.0)
    bsdf.inputs["Metallic"].default_value = 0.98
    bsdf.inputs["Roughness"].default_value = 0.20

    texcoord = nt.nodes.new("ShaderNodeTexCoord")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 420.0
    noise.inputs["Detail"].default_value = 10.0
    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.45
    bump.inputs["Distance"].default_value = 0.0004

    nt.links.new(texcoord.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_simple_mat(name, color, roughness=0.80, metallic=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    return mat


def create_shard_wedge(name, mat_glass, mat_seam, scale_m=0.035, subdiv=3, groove=False, seed=7):
    """True fractured lopsided obsidian glass wedge from a deformed icosphere (no flat brick caps)."""
    rng = random.Random(seed)
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=0.5)

    for v in bm.verts:
        p = v.co.copy()
        # Elongate along Y (35 mm total), pinch steeply toward +Y tip and -Y heel
        t = p.y * 2.0  # roughly -1..+1
        # Asymmetric blade taper: sharp razor tip at +Y, thicker chipped butt at -Y
        width_taper = max(0.08, (1.0 - max(0.0, t) * 0.86) * (0.72 + 0.28 * (1.0 + t) * 0.5))
        height_taper = max(0.08, (1.0 - max(0.0, t) * 0.82) * (0.85 - 0.15 * t))

        x = p.x * 0.62 * width_taper
        y = p.y * 1.05
        z = p.z * 0.42 * height_taper

        # Skew into lopsided wedge crest leaning toward -X
        x += 0.095 * math.sin(y * 3.8 + 0.4) + 0.06 * z
        z -= 0.04 * (y * y)

        # Sharp keel / ridge along the top (+Z)
        if z > 0.0:
            x *= 0.82 - 0.35 * min(1.0, z / 0.18)

        # Smooth concave conchoidal bowl scoop on the front-left flank (-X)
        d_bowl = math.sqrt(((y + 0.05) / 0.34) ** 2 + ((z - 0.01) / 0.15) ** 2)
        if x < 0.0 and d_bowl < 1.0:
            x += 0.125 * ((1.0 - d_bowl) ** 1.6)

        # Chiseled stepped fracture facets on the back-right flank (+X)
        if x > 0.0:
            f1 = math.sin(y * 13.0 + z * 9.0)
            f2 = math.cos(y * 7.5 - z * 16.0)
            x += 0.028 * (f1 * 0.6 + f2 * 0.4)
            z += 0.014 * rng.uniform(-1.0, 1.0)

        # Flatten underside slightly so the shard rests naturally on a surface
        if z < -0.10:
            z = -0.10 + (z + 0.10) * 0.25

        # Optional off-center groove (journal replica only)
        if groove and x > 0.01 and abs(y - 0.08) < 0.032 and abs(z) < 0.08:
            x -= 0.030

        v.co = Vector((x, y, z)) * scale_m

    # Keep the obsidian silhouette crisp (no spiky per-face extrusion).
    # Assign silver seam material along a smooth continuous ridge band + shader blending.
    for f in bm.faces:
        c = f.calc_center_median() / scale_m
        jag = 0.010 * math.sin(c.y * 19.0) + 0.005 * math.cos(c.y * 37.0)
        vein_x = 0.03 * c.y + 0.01 + jag
        if abs(c.x - vein_x) < 0.014 and c.z > 0.01:
            f.material_index = 1
        else:
            f.material_index = 0

    # Shift bottom to Z = 0
    min_z = min(v.co.z for v in bm.verts)
    for v in bm.verts:
        v.co.z -= min_z

    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()

    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat_glass)
    obj.data.materials.append(mat_seam)

    # Smooth the concave bowl and silver seam slightly; keep back fracture facets sharp
    for p in obj.data.polygons:
        c = p.center / scale_m
        p.use_smooth = (c.x < -0.01 or p.material_index == 1)

    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.04)
    bpy.ops.object.mode_set(mode="OBJECT")
    obj.select_set(False)
    return obj


def create_cyclorama(mat_cyc):
    """Curved seamless backdrop so no hard ground horizon edge cuts through the render."""
    bm = bmesh.new()
    width = 0.9
    pts = [
        (-0.45, 0.0),
        (0.10, 0.0),
        (0.18, 0.02),
        (0.24, 0.07),
        (0.28, 0.16),
        (0.30, 0.45),
    ]
    rings = []
    for y, z in pts:
        v0 = bm.verts.new((-width * 0.5, y, z))
        v1 = bm.verts.new((width * 0.5, y, z))
        rings.append((v0, v1))
    for i in range(len(rings) - 1):
        bm.faces.new((rings[i][0], rings[i][1], rings[i + 1][1], rings[i + 1][0]))
    mesh = bpy.data.meshes.new("Cyclorama")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("Cyclorama", mesh)
    obj.data.materials.append(mat_cyc)
    for p in obj.data.polygons:
        p.use_smooth = True
    bpy.context.collection.objects.link(obj)
    return obj


def create_socket_decal(name, mat_socket, location):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=24, radius1=0.014, radius2=0.019, depth=0.004)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat_socket)
    obj.location = location
    bpy.context.collection.objects.link(obj)
    return obj


def create_rubbing_card(name, mat_card, location):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * 0.15, v.co.y * 0.10, v.co.z * 0.0012))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat_card)
    obj.location = location
    bpy.context.collection.objects.link(obj)
    return obj


def add_inspect_animation(obj):
    obj.animation_data_create()
    obj.animation_data.action = bpy.data.actions.new("Shard_Pulse_Inspect")
    for f in [1, 8, 15, 22, 30]:
        a = math.radians(360.0 * (f - 1) / 29.0)
        obj.rotation_euler = (math.radians(6.0) * math.sin(a), math.radians(4.0) * math.cos(a), a)
        obj.keyframe_insert(data_path="rotation_euler", frame=f)


def setup_world_lighting(look="overcast"):
    world = bpy.context.scene.world or bpy.data.worlds.new("World")
    bpy.context.scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")

    for o in list(bpy.data.objects):
        if o.type == "LIGHT":
            bpy.data.objects.remove(o, do_unlink=True)

    if look == "overcast":
        bg.inputs["Color"].default_value = (0.30, 0.33, 0.38, 1.0)
        bg.inputs["Strength"].default_value = 0.72
        key_col, key_eng = (0.94, 0.96, 1.0), 0.075
        rim_col, rim_eng = (0.72, 0.84, 1.0), 0.055
    elif look == "sodium_dusk":
        bg.inputs["Color"].default_value = (0.09, 0.11, 0.16, 1.0)
        bg.inputs["Strength"].default_value = 0.38
        key_col, key_eng = (1.0, 0.58, 0.24), 0.115
        rim_col, rim_eng = (0.40, 0.58, 0.95), 0.070
    else:  # cold_dawn
        bg.inputs["Color"].default_value = (0.19, 0.26, 0.36, 1.0)
        bg.inputs["Strength"].default_value = 0.58
        key_col, key_eng = (0.86, 0.93, 1.0), 0.090
        rim_col, rim_eng = (1.0, 0.78, 0.56), 0.050

    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])

    def add_area(name, loc, target, energy, color, size):
        data = bpy.data.lights.new(name, type="AREA")
        data.energy = energy
        data.color = color
        data.size = size
        light = bpy.data.objects.new(name, data)
        light.location = loc
        light.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        bpy.context.collection.objects.link(light)

    # Wider, gentler grazing key to showcase conchoidal bowl & silver vein without clipping
    add_area("Key_Grazing", (0.11, -0.07, 0.075), (0.0, 0.0, 0.008), key_eng, key_col, 0.11)
    add_area("Rim_Back", (-0.09, 0.09, 0.055), (0.0, 0.0, 0.008), rim_eng, rim_col, 0.08)


def setup_camera(loc, target, lens=55.0):
    cam = bpy.context.scene.camera
    if cam is None:
        cam_data = bpy.data.cameras.new("ReviewCam")
        cam = bpy.data.objects.new("ReviewCam", cam_data)
        bpy.context.collection.objects.link(cam)
        bpy.context.scene.camera = cam
    cam.data.lens = lens
    cam.data.clip_start = 0.001
    cam.data.clip_end = 100.0
    cam.location = loc
    cam.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()


def configure_render(rx=512, ry=512, samples=32):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = False
    s.render.resolution_x = rx
    s.render.resolution_y = ry
    s.render.image_settings.file_format = "PNG"


def render_to(filename):
    p = os.path.join(RENDER_DIR, filename)
    bpy.context.scene.render.filepath = p
    bpy.ops.render.render(write_still=True)
    return p


def save_uv_layout_png(obj, path):
    img = Image.new("RGB", (512, 512), (24, 26, 30))
    draw = ImageDraw.Draw(img)
    uv_layer = obj.data.uv_layers.active
    if uv_layer:
        for poly in obj.data.polygons:
            pts = [(uv_layer.data[li].uv.x * 500 + 6, (1.0 - uv_layer.data[li].uv.y) * 500 + 6) for li in poly.loop_indices]
            if len(pts) >= 3:
                draw.polygon(pts, outline=(120, 210, 255), fill=(44, 62, 78))
    draw.text((12, 10), f"UV Layout: {obj.name}", fill=(235, 240, 245))
    img.save(path)


def make_reference_side_by_side(hero_path, out_path):
    hero = Image.open(hero_path).convert("RGB").resize((512, 512))
    canvas = Image.new("RGB", (1024, 512), (22, 24, 28))
    canvas.paste(hero, (0, 0))
    draw = ImageDraw.Draw(canvas)
    draw.rectangle((532, 24, 1000, 488), outline=(90, 96, 108), width=2)
    draw.text((552, 42), "SPEC REFERENCE: R00_Shard_Master (Round 2)", fill=(235, 240, 245))
    draw.text((552, 74), "- 35 mm lopsided black glass wedge", fill=(190, 198, 210))
    draw.text((552, 96), "- One smooth concave bowl face", fill=(190, 198, 210))
    draw.text((552, 118), "- Continuous jagged raw silver seam", fill=(190, 198, 210))
    draw.text((552, 140), "- 4 mm wrist splinter + socket + 15x10 cm card", fill=(190, 198, 210))
    draw.rectangle((552, 190, 682, 290), fill=(16, 18, 22), outline=(120, 125, 135))
    draw.text((552, 300), "Black Glass\nrough 0.14-0.34", fill=(200, 206, 215))
    draw.rectangle((706, 190, 836, 290), fill=(219, 227, 240), outline=(120, 125, 135))
    draw.text((706, 300), "Silver Seam\nmetal 0.98", fill=(200, 206, 215))
    draw.rectangle((860, 190, 980, 290), fill=(209, 196, 166), outline=(120, 125, 135))
    draw.text((860, 300), "Rubbing Card\nrough 0.82", fill=(200, 206, 215))
    canvas.save(out_path)


def main():
    clear_scene()
    mat_glass = make_obsidian_material()
    mat_seam = make_silver_seam_material()
    mat_card = make_simple_mat("MAT_Rubbing_Card", (0.82, 0.77, 0.65), 0.82)
    mat_socket = make_simple_mat("MAT_Empty_Socket", (0.14, 0.14, 0.16), 0.76)
    mat_cyc = make_simple_mat("MAT_Cyclorama", (0.22, 0.23, 0.26), 0.88)

    hero = create_shard_wedge("R00_Shard_LOD0", mat_glass, mat_seam, scale_m=0.035, subdiv=4, groove=False, seed=7)
    add_inspect_animation(hero)

    lod1 = create_shard_wedge("R00_Shard_LOD1", mat_glass, mat_seam, scale_m=0.035, subdiv=3, groove=False, seed=7)
    lod1.location = (0.042, 0.0, 0.0)

    lod2 = create_shard_wedge("R00_Shard_LOD2", mat_glass, mat_seam, scale_m=0.035, subdiv=2, groove=False, seed=7)
    lod2.location = (0.080, 0.0, 0.0)

    splinter = create_shard_wedge("R00_WristSplinter_4mm", mat_glass, mat_seam, scale_m=0.004, subdiv=1, groove=False, seed=11)
    splinter.location = (-0.030, -0.025, 0.0)

    journal_copy = create_shard_wedge("R00_JournalReplica_Grooved", mat_glass, mat_seam, scale_m=0.035, subdiv=3, groove=True, seed=7)
    journal_copy.location = (-0.055, 0.025, 0.0)

    socket = create_socket_decal("R00_EmptySocket_Decal", mat_socket, (-0.032, 0.025, 0.002))
    card = create_rubbing_card("R00_RubbingCard_15x10cm", mat_card, (0.0, 0.085, 0.0006))
    create_cyclorama(mat_cyc)

    bpy.ops.wm.save_as_mainfile(filepath=MASTER_PATH)

    bpy.ops.object.select_all(action="DESELECT")
    for o in [hero, lod1, lod2, splinter, journal_copy, socket, card]:
        o.select_set(True)
    bpy.ops.export_scene.gltf(filepath=EXPORT_PATH, use_selection=True, export_format="GLB")

    for o in [lod1, lod2, splinter, journal_copy, socket, card]:
        o.hide_render = True

    configure_render(512, 512, samples=36)
    setup_world_lighting("overcast")
    target = (0.0, 0.0, 0.006)

    setup_camera((0.0, -0.068, 0.016), target); render_to("front.png")
    setup_camera((0.068, 0.0, 0.016), target); render_to("side.png")
    setup_camera((0.0, 0.068, 0.016), target); render_to("back.png")
    setup_camera((-0.048, -0.048, 0.034), target); tq = render_to("three_quarter.png")
    setup_camera((-0.028, -0.022, 0.022), (-0.001, 0.001, 0.007), lens=72.0); render_to("closeup.png")
    setup_camera((0.0, -0.28, 0.14), target, lens=35.0); render_to("gameplay_distance.png")

    setup_camera((-0.048, -0.048, 0.034), target)
    setup_world_lighting("overcast"); render_to("lighting_overcast.png")
    setup_world_lighting("sodium_dusk"); render_to("lighting_sodium_dusk.png")
    setup_world_lighting("cold_dawn"); render_to("lighting_cold_dawn.png")

    # LOD comparison pulled back cleanly so all 3 LODs fit with generous margin
    setup_world_lighting("overcast")
    lod1.hide_render = False
    lod2.hide_render = False
    setup_camera((0.040, -0.175, 0.072), (0.040, 0.0, 0.006), lens=45.0)
    render_to("lod_comparison.png")
    lod1.hide_render = True
    lod2.hide_render = True

    wf_mod = hero.modifiers.new("TempWire", type="WIREFRAME")
    wf_mod.thickness = 0.00028
    wf_mod.use_replace = False
    setup_camera((-0.048, -0.048, 0.034), target)
    render_to("wireframe.png")
    hero.modifiers.remove(wf_mod)

    save_uv_layout_png(hero, os.path.join(RENDER_DIR, "uv_layout.png"))
    make_reference_side_by_side(tq, os.path.join(RENDER_DIR, "reference_side_by_side.png"))

    anim_dir = os.path.join(RENDER_DIR, "_anim_frames")
    os.makedirs(anim_dir, exist_ok=True)
    configure_render(384, 384, samples=12)
    setup_camera((-0.048, -0.048, 0.034), target)
    for frame in range(1, 31, 2):
        bpy.context.scene.frame_set(frame)
        bpy.context.scene.render.filepath = os.path.join(anim_dir, f"frame_{frame:03d}.png")
        bpy.ops.render.render(write_still=True)

    subprocess.run([
        "ffmpeg", "-y", "-framerate", "12",
        "-pattern_type", "glob", "-i", os.path.join(anim_dir, "frame_*.png"),
        "-c:v", "libx264", "-pix_fmt", "yuv420p",
        os.path.join(RENDER_DIR, "inspect_anim.mp4"),
    ], check=True)

    def tri_count(o):
        return sum(max(0, len(p.vertices) - 2) for p in o.data.polygons)

    manifest = {
        "asset": ASSET_NAME,
        "phase": PHASE,
        "round": 3,
        "blender_version": bpy.app.version_string,
        "tris": {
            "LOD0": tri_count(hero),
            "LOD1": tri_count(lod1),
            "LOD2": tri_count(lod2),
            "wrist_splinter_4mm": tri_count(splinter),
            "journal_replica": tri_count(journal_copy),
            "empty_socket": tri_count(socket),
            "rubbing_card_15x10cm": tri_count(card),
        },
        "exports": {
            "blend": os.path.relpath(MASTER_PATH, REPO_ROOT),
            "glb": os.path.relpath(EXPORT_PATH, REPO_ROOT),
            "glb_bytes": os.path.getsize(EXPORT_PATH),
        },
        "renders": sorted(f for f in os.listdir(RENDER_DIR) if not f.startswith("_")),
    }
    with open(MANIFEST_PATH, "w", encoding="utf-8") as fh:
        json.dump(manifest, fh, indent=2)
    print("MANIFEST:", json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
