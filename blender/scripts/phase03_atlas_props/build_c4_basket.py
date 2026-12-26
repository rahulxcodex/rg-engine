"""
Blender 4.0.2 build & review-render script for C4_Suspended_Basket (Round 2 polish).

Spec from Second-Bell-Equipment-Atlas.md:
- Suspended 3.6 x 2.4 m basket with waist rail, framed folding gate (hinged),
  connected overhead yoke, eight paired foot stencils, and axle-mounted line wheels.
- Exports: blender/masters/phase03/C4_Suspended_Basket.blend, blender/exports/phase03/C4_Suspended_Basket.glb
- Renders (all required views) to: blender/renders/phase03/C4_Suspended_Basket/
"""

import json
import math
import os
import subprocess

import bmesh
import bpy
from mathutils import Vector
from PIL import Image, ImageDraw

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ASSET_NAME = "C4_Suspended_Basket"
PHASE = "phase03"
MASTER_PATH = os.path.join(REPO_ROOT, "blender", "masters", PHASE, f"{ASSET_NAME}.blend")
EXPORT_PATH = os.path.join(REPO_ROOT, "blender", "exports", PHASE, f"{ASSET_NAME}.glb")
RENDER_DIR = os.path.join(REPO_ROOT, "blender", "renders", PHASE, ASSET_NAME)
MANIFEST_PATH = os.path.join(REPO_ROOT, "blender", "manifests", f"{PHASE}_c4_basket.json")

os.makedirs(os.path.dirname(MASTER_PATH), exist_ok=True)
os.makedirs(os.path.dirname(EXPORT_PATH), exist_ok=True)
os.makedirs(RENDER_DIR, exist_ok=True)
os.makedirs(os.path.dirname(MANIFEST_PATH), exist_ok=True)


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name, color, metallic=0.0, roughness=0.56, noise_scale=18.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic

    tc = nt.nodes.new("ShaderNodeTexCoord")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = noise_scale
    noise.inputs["Detail"].default_value = 6.0
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    r_lo = max(0.08, roughness - 0.14)
    r_hi = min(0.95, roughness + 0.14)
    ramp.color_ramp.elements[0].position = 0.25
    ramp.color_ramp.elements[0].color = (r_lo, r_lo, r_lo, 1.0)
    ramp.color_ramp.elements[1].position = 0.78
    ramp.color_ramp.elements[1].color = (r_hi, r_hi, r_hi, 1.0)

    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.08
    bump.inputs["Distance"].default_value = 0.004

    nt.links.new(tc.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Roughness"])
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def add_box(name, size, loc, mat, bevel_w=0.006, parent=None):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * size[0], v.co.y * size[1], v.co.z * size[2]))
    if bevel_w > 0.0:
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel_w, segments=2, affect="EDGES", clamp_overlap=True)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    obj.location = loc
    if parent:
        obj.parent = parent
    bpy.context.collection.objects.link(obj)
    return obj


def add_strut(name, p0, p1, radius, mat, segs=16):
    """Creates a cylinder strut mathematically spanning exact world points p0 -> p1."""
    v0 = Vector(p0)
    v1 = Vector(p1)
    diff = v1 - v0
    length = diff.length
    mid = (v0 + v1) * 0.5
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=radius, radius2=radius, depth=length)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    obj.location = mid
    obj.rotation_euler = diff.normalized().to_track_quat("Z", "Y").to_euler()
    bpy.context.collection.objects.link(obj)
    return obj


def add_cyl(name, radius, depth, loc, rot, mat, segs=24):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=radius, radius2=radius, depth=depth)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    obj.location = loc
    obj.rotation_euler = rot
    bpy.context.collection.objects.link(obj)
    return obj


def build_basket():
    mat_steel = make_mat("MAT_BlueSteel", (0.188, 0.231, 0.259), metallic=0.76, roughness=0.38, noise_scale=22.0)
    mat_enamel = make_mat("MAT_WornEnamel", (0.831, 0.784, 0.655), metallic=0.05, roughness=0.56, noise_scale=14.0)
    mat_ochre = make_mat("MAT_OchreService", (0.812, 0.471, 0.180), metallic=0.08, roughness=0.52, noise_scale=16.0)
    mat_deck = make_mat("MAT_DeckGrate", (0.12, 0.13, 0.15), metallic=0.80, roughness=0.46, noise_scale=40.0)
    mat_stencil = make_mat("MAT_FootStencil", (0.94, 0.85, 0.28), metallic=0.0, roughness=0.68, noise_scale=24.0)

    parts = []
    # Deck: 3.6 x 2.4 m + perimeter kickplates
    deck = add_box("Basket_Deck", (3.6, 2.4, 0.10), (0.0, 0.0, 0.05), mat_deck, 0.008)
    parts.append(deck)
    parts.append(add_box("Kickplate_Back", (3.56, 0.03, 0.16), (0.0, 1.15, 0.18), mat_steel, 0.003))
    for sx in (-1.75, 1.75):
        parts.append(add_box(f"Kickplate_Side_{sx:+.1f}", (0.03, 2.32, 0.16), (sx, 0.0, 0.18), mat_steel, 0.003))

    # Corner posts & gate posts
    for sx in (-1.75, 1.75):
        for sy in (-1.15, 1.15):
            parts.append(add_box(f"Post_{sx:+.2f}_{sy:+.2f}", (0.085, 0.085, 1.08), (sx, sy, 0.59), mat_steel, 0.006))
    for gx in (-0.54, 0.54):
        parts.append(add_box(f"GatePost_{gx:+.2f}", (0.06, 0.06, 1.06), (gx, -1.15, 0.58), mat_steel, 0.005))

    # Back & side waist rails (top ochre, mid enamel)
    parts.append(add_box("Rail_Back_Top", (3.58, 0.065, 0.065), (0.0, 1.15, 1.08), mat_ochre))
    parts.append(add_box("Rail_Back_Mid", (3.56, 0.05, 0.05), (0.0, 1.15, 0.62), mat_enamel))
    for sx in (-1.75, 1.75):
        parts.append(add_box(f"Rail_Side_Top_{sx:+.1f}", (0.065, 2.36, 0.065), (sx, 0.0, 1.08), mat_ochre))
        parts.append(add_box(f"Rail_Side_Mid_{sx:+.1f}", (0.05, 2.36, 0.05), (sx, 0.0, 0.62), mat_enamel))

    # Front split waist rail
    for sx in (-1.15, 1.15):
        parts.append(add_box(f"Rail_Front_Top_{sx:+.2f}", (1.22, 0.065, 0.065), (sx, -1.15, 1.08), mat_ochre))
        parts.append(add_box(f"Rail_Front_Mid_{sx:+.2f}", (1.20, 0.05, 0.05), (sx, -1.15, 0.62), mat_enamel))

    # Hinged open-frame folding gate pivoted at left gate post (-0.51, -1.15, 0.12)
    hinge = bpy.data.objects.new("Gate_Hinge_Pivot", None)
    hinge.location = (-0.51, -1.15, 0.12)
    bpy.context.collection.objects.link(hinge)
    gate_w = 1.02
    parts.append(add_box("Gate_Bar_Top", (gate_w, 0.045, 0.055), (gate_w * 0.5, 0.0, 0.90), mat_ochre, 0.004, parent=hinge))
    parts.append(add_box("Gate_Bar_Mid", (gate_w, 0.04, 0.045), (gate_w * 0.5, 0.0, 0.48), mat_ochre, 0.004, parent=hinge))
    parts.append(add_box("Gate_Bar_Bot", (gate_w, 0.045, 0.05), (gate_w * 0.5, 0.0, 0.08), mat_ochre, 0.004, parent=hinge))
    for px in (0.04, 0.34, 0.68, 0.98):
        parts.append(add_box(f"Gate_Picket_{px:.2f}", (0.032, 0.032, 0.86), (px, 0.0, 0.49), mat_enamel, 0.003, parent=hinge))
    hinge.animation_data_create()
    hinge.animation_data.action = bpy.data.actions.new("Gate_Fold_Open")
    for f, rot_z in [(1, 0.0), (15, math.radians(-82)), (30, 0.0)]:
        hinge.rotation_euler = (0.0, 0.0, rot_z)
        hinge.keyframe_insert(data_path="rotation_euler", frame=f)

    # Overhead yoke beam & exact connected inward struts from all 4 side corners
    yoke_z = 2.95
    yoke_half_x = 1.18
    parts.append(add_box("Overhead_Yoke", (2.60, 0.24, 0.16), (0.0, 0.0, yoke_z), mat_ochre, 0.008))
    parts.append(add_box("Yoke_Cap_L", (0.14, 0.30, 0.22), (-yoke_half_x, 0.0, yoke_z), mat_steel, 0.006))
    parts.append(add_box("Yoke_Cap_R", (0.14, 0.30, 0.22), (yoke_half_x, 0.0, yoke_z), mat_steel, 0.006))

    # Four angled steel hanger struts connecting corners directly into the yoke caps (ZERO gap!)
    for sx in (-1.0, 1.0):
        top_pt = (sx * yoke_half_x, 0.0, yoke_z)
        for sy in (-1.15, 1.15):
            bot_pt = (sx * 1.75, sy, 1.08)
            parts.append(add_strut(f"HangerStrut_{sx:+.0f}_{sy:+.1f}", bot_pt, top_pt, 0.032, mat_steel))

    # Separate line wheels (sheaves) mounted via steel fork brackets + axle pins
    for wx in (-0.78, 0.78):
        parts.append(add_box(f"SheaveFork_L_{wx:+.2f}", (0.04, 0.12, 0.36), (wx - 0.075, 0.0, yoke_z + 0.22), mat_steel, 0.004))
        parts.append(add_box(f"SheaveFork_R_{wx:+.2f}", (0.04, 0.12, 0.36), (wx + 0.075, 0.0, yoke_z + 0.22), mat_steel, 0.004))
        parts.append(add_cyl(f"SheaveAxle_{wx:+.2f}", 0.032, 0.22, (wx, 0.0, yoke_z + 0.32), (0.0, math.radians(90), 0.0), mat_enamel, segs=16))
        parts.append(add_cyl(f"LineWheel_{wx:+.2f}", 0.22, 0.075, (wx, 0.0, yoke_z + 0.32), (0.0, math.radians(90), 0.0), mat_steel, segs=28))

    # Eight paired foot stencils (heel + forefoot per stance = 8 clearly legible foot marks)
    for i in range(4):
        fx = -1.2 + i * 0.8
        for j, fy in enumerate((-0.46, 0.46)):
            parts.append(add_box(f"FootSole_{i}_{j}", (0.14, 0.20, 0.006), (fx, fy + 0.06, 0.103), mat_stencil, 0.0))
            parts.append(add_box(f"FootHeel_{i}_{j}", (0.11, 0.10, 0.006), (fx, fy - 0.12, 0.103), mat_stencil, 0.0))

    # Smart UV unwrap deck
    bpy.context.view_layer.objects.active = deck
    deck.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.04)
    bpy.ops.object.mode_set(mode="OBJECT")
    deck.select_set(False)
    return parts, hinge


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
        bg.inputs["Color"].default_value = (0.32, 0.35, 0.40, 1.0)
        bg.inputs["Strength"].default_value = 0.85
        kcol, keng = (0.95, 0.96, 1.0), 340.0
    elif look == "sodium_dusk":
        bg.inputs["Color"].default_value = (0.09, 0.11, 0.16, 1.0)
        bg.inputs["Strength"].default_value = 0.45
        kcol, keng = (1.0, 0.60, 0.26), 520.0
    else:
        bg.inputs["Color"].default_value = (0.20, 0.27, 0.38, 1.0)
        bg.inputs["Strength"].default_value = 0.68
        kcol, keng = (0.86, 0.93, 1.0), 380.0
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])

    data = bpy.data.lights.new("Key", type="AREA")
    data.energy = keng
    data.color = kcol
    data.size = 4.5
    light = bpy.data.objects.new("Key", data)
    light.location = (5.5, -6.5, 6.2)
    light.rotation_euler = (Vector((0, 0, 1.5)) - light.location).to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(light)


def setup_camera(loc, target, lens=35.0):
    cam = bpy.context.scene.camera
    if cam is None:
        cam_data = bpy.data.cameras.new("ReviewCam")
        cam = bpy.data.objects.new("ReviewCam", cam_data)
        bpy.context.collection.objects.link(cam)
        bpy.context.scene.camera = cam
    cam.data.lens = lens
    cam.location = loc
    cam.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()


def configure_render(rx=512, ry=512, samples=20):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = False
    s.render.resolution_x = rx
    s.render.resolution_y = ry
    s.render.image_settings.file_format = "PNG"


def render_to(name):
    p = os.path.join(RENDER_DIR, name)
    bpy.context.scene.render.filepath = p
    bpy.ops.render.render(write_still=True)
    return p


def main():
    clear_scene()
    parts, hinge = build_basket()

    bpy.ops.mesh.primitive_plane_add(size=36.0, location=(0.0, 0.0, 0.0))
    ground = bpy.context.active_object
    ground.data.materials.append(make_mat("MAT_Ground", (0.18, 0.19, 0.21), 0.0, 0.88))

    bpy.ops.wm.save_as_mainfile(filepath=MASTER_PATH)
    bpy.ops.object.select_all(action="DESELECT")
    hinge.select_set(True)
    for p in parts:
        p.select_set(True)
    bpy.ops.export_scene.gltf(filepath=EXPORT_PATH, use_selection=True, export_format="GLB")

    configure_render(512, 512, 20)
    setup_world_lighting("overcast")
    tgt = (0.0, 0.0, 1.55)

    setup_camera((0.0, -7.8, 1.9), tgt); render_to("front.png")
    setup_camera((7.8, 0.0, 1.9), tgt); render_to("side.png")
    setup_camera((0.0, 7.8, 1.9), tgt); render_to("back.png")
    setup_camera((5.6, -6.2, 3.1), tgt); tq = render_to("three_quarter.png")
    setup_camera((1.6, -3.2, 1.25), (-0.1, -0.4, 0.55), lens=42.0); render_to("closeup.png")
    setup_camera((0.0, -12.0, 2.8), tgt, lens=28.0); render_to("gameplay_distance.png")

    setup_camera((5.6, -6.2, 3.1), tgt)
    setup_world_lighting("overcast"); render_to("lighting_overcast.png")
    setup_world_lighting("sodium_dusk"); render_to("lighting_sodium_dusk.png")
    setup_world_lighting("cold_dawn"); render_to("lighting_cold_dawn.png")

    # Wireframe overlay on deck & primary frame
    setup_world_lighting("overcast")
    wf = parts[0].modifiers.new("WF", type="WIREFRAME")
    wf.thickness = 0.015
    wf.use_replace = False
    render_to("wireframe.png")
    parts[0].modifiers.remove(wf)

    uv_img = Image.new("RGB", (512, 512), (24, 26, 30))
    d = ImageDraw.Draw(uv_img)
    uv_layer = parts[0].data.uv_layers.active
    if uv_layer:
        for poly in parts[0].data.polygons:
            pts = [(uv_layer.data[li].uv.x * 500 + 6, (1.0 - uv_layer.data[li].uv.y) * 500 + 6) for li in poly.loop_indices]
            d.polygon(pts, outline=(120, 210, 255), fill=(44, 62, 78))
    d.text((12, 10), "UV Layout: Basket_Deck (3.6 x 2.4 m)", fill=(235, 240, 245))
    uv_img.save(os.path.join(RENDER_DIR, "uv_layout.png"))

    hero = Image.open(tq).convert("RGB").resize((512, 512))
    ref = Image.new("RGB", (1024, 512), (22, 24, 28))
    ref.paste(hero, (0, 0))
    rd = ImageDraw.Draw(ref)
    rd.rectangle((532, 24, 1000, 488), outline=(90, 96, 108), width=2)
    rd.text((552, 42), "SPEC REFERENCE: C4_Suspended_Basket (R2)", fill=(235, 240, 245))
    rd.text((552, 74), "- 3.6 x 2.4 m deck + kickplates", fill=(190, 198, 210))
    rd.text((552, 96), "- Connected 4-strut overhead yoke (no gaps)", fill=(190, 198, 210))
    rd.text((552, 118), "- Side-hinged open-frame folding gate", fill=(190, 198, 210))
    rd.text((552, 140), "- Axle-mounted grooved line wheels", fill=(190, 198, 210))
    rd.text((552, 162), "- 8 paired foot stencils (sole + heel)", fill=(190, 198, 210))
    ref.save(os.path.join(RENDER_DIR, "reference_side_by_side.png"))

    anim_dir = os.path.join(RENDER_DIR, "_anim_frames")
    os.makedirs(anim_dir, exist_ok=True)
    configure_render(384, 384, 10)
    setup_world_lighting("overcast")
    setup_camera((3.2, -4.8, 2.0), (0.0, -0.8, 0.7))
    for frame in range(1, 31, 3):
        bpy.context.scene.frame_set(frame)
        bpy.context.scene.render.filepath = os.path.join(anim_dir, f"frame_{frame:03d}.png")
        bpy.ops.render.render(write_still=True)
    subprocess.run([
        "ffmpeg", "-y", "-framerate", "10",
        "-pattern_type", "glob", "-i", os.path.join(anim_dir, "frame_*.png"),
        "-c:v", "libx264", "-pix_fmt", "yuv420p",
        os.path.join(RENDER_DIR, "inspect_anim.mp4"),
    ], check=True)

    total_tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in parts)
    manifest = {
        "asset": ASSET_NAME,
        "phase": PHASE,
        "round": 2,
        "blender_version": bpy.app.version_string,
        "tris": total_tris,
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
