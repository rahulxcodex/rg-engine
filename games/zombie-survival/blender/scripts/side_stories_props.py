"""Build editable Blender hero props, GLB exports, and Cycles lookdev renders
for all 24 Second Bell side stories (S01-S24).

Usage:
  blender -b --factory-startup --python-exit-code 1 -P side_stories_props.py -- --batch 1
  blender -b --factory-startup --python-exit-code 1 -P side_stories_props.py -- --all
"""
import argparse
import math
import shutil
import sys
from pathlib import Path

import bpy
from mathutils import Vector

SCRIPT_DIR = Path(__file__).resolve().parent
BLENDER_DIR = SCRIPT_DIR.parent
STORY_DIR = BLENDER_DIR.parent / "story-mode"
TEX_DIR = BLENDER_DIR / "textures" / "side_stories"
MASTERS_DIR = BLENDER_DIR / "masters" / "side_stories"
EXPORTS_DIR = BLENDER_DIR / "exports" / "side_stories"
STAGED_DIR = STORY_DIR / "data" / "props"
RENDERS_DIR = BLENDER_DIR / "renders" / "side_stories"

for d in (MASTERS_DIR, EXPORTS_DIR, STAGED_DIR, RENDERS_DIR):
    d.mkdir(parents=True, exist_ok=True)


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = bpy.data.collections.new("Prop")
    bpy.context.scene.collection.children.link(col)
    return col


def make_mat(name, color, roughness=0.55, metallic=0.0, alpha=1.0, emission=None, emission_strength=0.0, image_name=None):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if alpha < 1.0:
        bsdf.inputs["Alpha"].default_value = alpha
        mat.blend_method = "BLEND"
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    if image_name:
        img_path = TEX_DIR / image_name
        if img_path.exists():
            img = bpy.data.images.load(str(img_path), check_existing=True)
            img.pack()
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = img
            nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    return mat


def palette():
    return {
        "iron": make_mat("Iron", (0.16, 0.20, 0.22), roughness=0.42, metallic=0.82),
        "steel": make_mat("Steel", (0.52, 0.56, 0.59), roughness=0.30, metallic=0.88),
        "brass": make_mat("Brass", (0.78, 0.58, 0.22), roughness=0.28, metallic=0.90),
        "copper": make_mat("Copper", (0.76, 0.40, 0.20), roughness=0.30, metallic=0.88),
        "wood": make_mat("Wood", (0.20, 0.12, 0.06), roughness=0.70),
        "limewood": make_mat("Limewood", (0.58, 0.42, 0.24), roughness=0.66),
        "cream": make_mat("Cream", (0.86, 0.82, 0.72), roughness=0.62),
        "paper": make_mat("Paper", (0.90, 0.87, 0.78), roughness=0.85),
        "paper_wet": make_mat("PaperWet", (0.82, 0.86, 0.90), roughness=0.32, alpha=0.78),
        "slate": make_mat("Slate", (0.20, 0.24, 0.27), roughness=0.74),
        "stone": make_mat("Stone", (0.44, 0.43, 0.39), roughness=0.88),
        "cobalt": make_mat("Cobalt", (0.07, 0.24, 0.56), roughness=0.28),
        "resin": make_mat("ResinJar", (0.76, 0.86, 0.82), roughness=0.14, alpha=0.52),
        "frost": make_mat("Frost", (0.78, 0.92, 0.99), roughness=0.34, alpha=0.84),
        "ice": make_mat("Ice", (0.56, 0.82, 0.96), roughness=0.10, alpha=0.72),
        "red_wax": make_mat("RedWax", (0.52, 0.08, 0.07), roughness=0.26),
        "red_paint": make_mat("RedPaint", (0.58, 0.10, 0.08), roughness=0.42),
        "green_paint": make_mat("GreenPaint", (0.10, 0.30, 0.18), roughness=0.58),
        "grass": make_mat("Grass", (0.12, 0.28, 0.12), roughness=0.88),
        "green_glass": make_mat("GreenGlass", (0.18, 0.56, 0.34), roughness=0.18, alpha=0.72, emission=(0.15, 0.65, 0.32), emission_strength=0.6),
        "amber": make_mat("Amber", (0.88, 0.56, 0.16), roughness=0.24, emission=(0.95, 0.62, 0.18), emission_strength=0.8),
        "yellow": make_mat("Yellow", (0.86, 0.68, 0.12), roughness=0.46),
        "black": make_mat("Black", (0.05, 0.06, 0.07), roughness=0.58),
        "rubber": make_mat("Rubber", (0.11, 0.11, 0.12), roughness=0.82),
        "leather": make_mat("Leather", (0.18, 0.10, 0.06), roughness=0.60),
        "snow": make_mat("Snow", (0.88, 0.92, 0.96), roughness=0.76),
        "luminous": make_mat("Luminous", (0.76, 0.96, 0.78), roughness=0.35, emission=(0.55, 0.95, 0.60), emission_strength=1.4),
        "orange": make_mat("Orange", (0.78, 0.32, 0.09), roughness=0.60),
        "cloth_blue": make_mat("ClothBlue", (0.16, 0.32, 0.48), roughness=0.86),
        "cloth_gray": make_mat("ClothGray", (0.38, 0.40, 0.39), roughness=0.88),
        "rope": make_mat("Rope", (0.58, 0.46, 0.28), roughness=0.92),
        "glass": make_mat("Glass", (0.78, 0.88, 0.92), roughness=0.08, alpha=0.35),
        "blue_ink": make_mat("BlueInk", (0.07, 0.24, 0.68), roughness=0.32, alpha=0.86),
        "plinth": make_mat("PlinthWood", (0.11, 0.10, 0.10), roughness=0.72),
    }


def link(obj, col):
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)
    obj.select_set(False)
    return obj


def add_box(col, name, loc, size, mat, rot=(0, 0, 0), bevel=0.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel > 0.0:
        m = obj.modifiers.new("Bevel", "BEVEL")
        m.width = bevel
        m.segments = 2
        bpy.ops.object.modifier_apply(modifier=m.name)
    obj.data.materials.append(mat)
    return link(obj, col)


def add_cyl(col, name, loc, radius, height, mat, rot=(0, 0, 0), verts=24, bevel=0.0):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=height, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    if bevel > 0.0:
        m = obj.modifiers.new("Bevel", "BEVEL")
        m.width = bevel
        m.segments = 2
        bpy.ops.object.modifier_apply(modifier=m.name)
    obj.data.materials.append(mat)
    for p in obj.data.polygons:
        p.use_smooth = True
    return link(obj, col)


def add_cone(col, name, loc, r1, r2, height, mat, rot=(0, 0, 0), verts=24):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=height, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.data.materials.append(mat)
    for p in obj.data.polygons:
        p.use_smooth = True
    return link(obj, col)


def add_sphere(col, name, loc, radius, mat, scale=(1, 1, 1), segs=20, rings=14):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=radius, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    obj.data.materials.append(mat)
    for p in obj.data.polygons:
        p.use_smooth = True
    return link(obj, col)


def add_torus(col, name, loc, major, minor, mat, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major, minor_radius=minor, major_segments=28, minor_segments=12,
        location=loc, rotation=rot,
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.data.materials.append(mat)
    for p in obj.data.polygons:
        p.use_smooth = True
    return link(obj, col)


def add_card(col, name, loc, w, h, mat, rot=(math.pi / 2, 0, 0)):
    bpy.ops.mesh.primitive_plane_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = (w, h, 1.0)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    obj.data.materials.append(mat)
    return link(obj, col)


def add_base_plinth(col, mats, w=0.95, d=0.65, h=0.045):
    return add_box(col, "base_plinth", (0, 0, h / 2), (w, d, h), mats["plinth"], bevel=0.008)


# ---------------------------------------------------------------------------
# 24 Bespoke Side Story Hero Props (S01 - S24)
# ---------------------------------------------------------------------------

def build_s01(col, m):
    """S01: G03 resin medicine jar w/ cobalt pharmacy lid + 2 shallow ice trays + laundry fridge base."""
    add_base_plinth(col, m, 1.08, 0.70, 0.04)
    # Laundry fridge corner housing w/ dark gasket & vent louvers
    add_box(col, "fridge_shell", (-0.31, 0.14, 0.34), (0.38, 0.30, 0.60), m["cream"], bevel=0.015)
    add_box(col, "fridge_gasket", (-0.31, -0.012, 0.34), (0.355, 0.012, 0.565), m["black"])
    add_box(col, "fridge_door", (-0.31, -0.025, 0.34), (0.34, 0.026, 0.545), m["steel"], bevel=0.008)
    add_box(col, "fridge_handle", (-0.18, -0.055, 0.38), (0.022, 0.036, 0.17), m["iron"], bevel=0.005)
    for k in range(3):
        add_box(col, f"fridge_vent_{k}", (-0.31, -0.04, 0.12 + k * 0.025), (0.24, 0.008, 0.01), m["iron"])
    # Hero G03 resin jar + new cobalt pharmacy lid + seated curved label
    add_cyl(col, "jar_body", (0.10, 0.03, 0.18), 0.095, 0.28, m["resin"], verts=32, bevel=0.012)
    add_cyl(col, "jar_liquid", (0.10, 0.03, 0.14), 0.082, 0.17, m["cobalt"], verts=28)
    add_cyl(col, "jar_neck", (0.10, 0.03, 0.335), 0.078, 0.04, m["resin"], verts=28)
    add_cyl(col, "jar_lid_blue", (0.10, 0.03, 0.375), 0.088, 0.045, m["cobalt"], verts=32, bevel=0.007)
    lbl = make_mat("S01Label", (1, 1, 1), roughness=0.72, image_name="s01_label.png")
    add_card(col, "jar_label", (0.10, -0.068, 0.19), 0.145, 0.088, lbl, rot=(math.pi / 2, 0, 0))
    # Two shallow ice trays clearly separated with retreating frost layers
    for i, (tx, ty) in enumerate(((0.38, 0.08), (0.18, -0.20))):
        add_box(col, f"ice_tray_{i+1}", (tx, ty, 0.066), (0.22, 0.135, 0.048), m["steel"], bevel=0.006)
        add_box(col, f"frost_{'left' if i == 0 else 'right'}", (tx, ty, 0.095), (0.195, 0.11, 0.016), m["frost"], bevel=0.004)
        for c in (-0.055, 0.0, 0.055):
            add_box(col, f"cube_{i}_{c}", (tx + c, ty, 0.085), (0.042, 0.075, 0.024), m["ice"], bevel=0.003)


def build_s02(col, m):
    """S02: Visor portrait photo + checked sleeve under skylight frame + spinning key on nail + picket garden gate."""
    add_base_plinth(col, m, 1.08, 0.66, 0.04)
    # Skylight timber backboard & recessed frame
    add_box(col, "skylight_frame", (0.0, 0.18, 0.38), (0.94, 0.055, 0.68), m["wood"], bevel=0.01)
    add_box(col, "skylight_glass", (0.0, 0.155, 0.57), (0.80, 0.018, 0.22), m["glass"])
    # Pinned visor portrait photo
    photo = make_mat("S02Photo", (1, 1, 1), roughness=0.45, image_name="s02_photo.png")
    add_card(col, "visor_photo", (-0.23, 0.145, 0.34), 0.24, 0.32, photo)
    add_sphere(col, "photo_pin", (-0.23, 0.135, 0.48), 0.016, m["red_paint"])
    # Real checked sleeve (fine planar UV front face over folded backing)
    checked = make_mat("S02Checked", (1, 1, 1), roughness=0.86, image_name="s02_checked.png")
    add_box(col, "checked_sleeve_back", (0.14, 0.135, 0.33), (0.19, 0.032, 0.30), m["cloth_blue"], bevel=0.008)
    add_card(col, "checked_sleeve", (0.14, 0.116, 0.33), 0.185, 0.29, checked)
    add_box(col, "sleeve_cuff", (0.14, 0.125, 0.185), (0.20, 0.042, 0.050), m["cream"], bevel=0.006)
    # Spinning brass key on iron nail
    add_cyl(col, "key_nail", (0.37, 0.12, 0.42), 0.009, 0.10, m["iron"], rot=(math.pi / 2, 0, 0))
    add_torus(col, "key_spin", (0.37, 0.085, 0.37), 0.032, 0.008, m["brass"], rot=(math.pi / 2, 0, 0))
    add_box(col, "key_shaft", (0.37, 0.085, 0.30), (0.014, 0.010, 0.10), m["brass"])
    add_box(col, "key_bit", (0.39, 0.085, 0.265), (0.032, 0.010, 0.025), m["brass"])
    # Freshly cut grass turf + picket garden gate with rails & brass latch
    add_box(col, "cut_grass_turf", (-0.22, -0.15, 0.052), (0.40, 0.22, 0.026), m["grass"], bevel=0.006)
    for ry in (0.09, 0.18):
        add_box(col, f"gate_rail_{ry}", (0.22, -0.15, ry), (0.42, 0.022, 0.022), m["green_paint"])
    for k in range(5):
        add_box(col, f"gate_picket_{k}", (0.05 + k * 0.085, -0.15, 0.135), (0.042, 0.018, 0.185), m["green_paint"], bevel=0.004)
    add_box(col, "garden_gate_latch", (0.40, -0.165, 0.16), (0.055, 0.02, 0.03), m["brass"])


def build_s03(col, m):
    """S03: Three linked shivering shutter handles + good tin w/ flat date wheel + grounded cart handle."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Shutter frame housing
    add_box(col, "shutter_back", (-0.12, 0.14, 0.32), (0.68, 0.06, 0.56), m["slate"], bevel=0.01)
    for i, hx in enumerate((-0.34, -0.12, 0.10)):
        add_box(col, f"shutter_slat_{i+1}", (hx, 0.10, 0.32), (0.19, 0.03, 0.48), m["steel"], bevel=0.005)
        add_box(col, f"shutter_handle_{i+1}", (hx, 0.04, 0.22 + i * 0.03), (0.035, 0.08, 0.14), m["brass"], bevel=0.006)
    # Linking tie bar
    add_box(col, "shutter_link_bar", (-0.12, 0.06, 0.18), (0.50, 0.02, 0.025), m["iron"])
    # Good ration tin with planar-UV circular date wheel dial on top
    add_cyl(col, "good_tin", (0.34, -0.06, 0.15), 0.115, 0.22, m["steel"], verts=28, bevel=0.008)
    wheel = make_mat("S03Wheel", (1, 1, 1), roughness=0.45, image_name="s03_date_wheel.png")
    add_card(col, "tin_date_wheel", (0.34, -0.06, 0.264), 0.142, 0.142, wheel, rot=(0.0, 0.0, 0.0))
    # Dented spare tin beside it
    add_cyl(col, "dented_tin", (0.15, -0.18, 0.11), 0.085, 0.14, m["iron"], verts=24, bevel=0.005)
    # Grounded porter trolley push bar with twin iron stanchions
    add_box(col, "cart_handle", (-0.28, -0.16, 0.20), (0.38, 0.032, 0.032), m["brass"], bevel=0.005)
    for sx in (-0.44, -0.12):
        add_cyl(col, f"cart_stanchion_{sx}", (sx, -0.16, 0.12), 0.014, 0.16, m["iron"])


def build_s04(col, m):
    """S04: Wet census sheet translucent on open slatted bakery rack + blue ink runoff tray + leather dry folio."""
    add_base_plinth(col, m, 1.05, 0.68, 0.04)
    # Open 4-leg timber bakery vent rack
    for lx in (-0.36, 0.02):
        for ly in (-0.11, 0.23):
            add_box(col, f"rack_leg_{lx}_{ly}", (lx, ly, 0.235), (0.036, 0.036, 0.39), m["wood"], bevel=0.004)
    for lx in (-0.36, 0.02):
        add_box(col, f"rack_rail_{lx}", (lx, 0.06, 0.42), (0.032, 0.38, 0.028), m["wood"], bevel=0.004)
    for i in range(6):
        add_box(col, f"rack_slat_{i}", (-0.17, -0.09 + i * 0.06, 0.436), (0.42, 0.026, 0.016), m["limewood"])
    # Wet census sheet with blue ink runoff draped across slats
    census = make_mat("S04Census", (1, 1, 1), roughness=0.32, image_name="s04_census.png")
    add_card(col, "census_sheet", (-0.17, 0.06, 0.448), 0.34, 0.40, census, rot=(0.0, 0.0, 0.0))
    # Blue ink runoff drain tray underneath
    add_box(col, "ink_tray", (-0.17, 0.06, 0.062), (0.42, 0.34, 0.040), m["slate"], bevel=0.005)
    add_box(col, "ink_pool", (-0.17, 0.06, 0.086), (0.34, 0.24, 0.012), m["blue_ink"])
    # Rich dark leather dry folio sleeve (B branch) with brass clasp & spine
    add_box(col, "dry_folio", (0.30, 0.0, 0.070), (0.28, 0.36, 0.052), m["leather"], bevel=0.008)
    add_box(col, "folio_spine", (0.435, 0.0, 0.070), (0.024, 0.36, 0.056), m["black"], bevel=0.004)
    add_box(col, "folio_clasp", (0.16, 0.0, 0.092), (0.032, 0.085, 0.022), m["brass"], bevel=0.004)


def build_s05(col, m):
    """S05: Twin stop lines five fingers apart + trolley pointer arm + stamped governor plate & latch."""
    add_base_plinth(col, m, 1.08, 0.65, 0.04)
    # Rail track section
    for ry in (-0.12, 0.12):
        add_box(col, f"rail_{ry}", (0.0, ry, 0.07), (0.98, 0.045, 0.06), m["steel"], bevel=0.005)
    # Twin painted stop lines (five fingers apart)
    add_box(col, "stop_line_1", (-0.10, 0.0, 0.046), (0.035, 0.42, 0.01), m["cream"])
    add_box(col, "stop_line_2", (0.02, 0.0, 0.046), (0.035, 0.42, 0.01), m["red_paint"])
    # Test trolley chassis + scratching pointer arm
    add_box(col, "trolley_bed", (-0.28, 0.0, 0.16), (0.34, 0.30, 0.06), m["iron"], bevel=0.008)
    for wx in (-0.38, -0.18):
        for wy in (-0.12, 0.12):
            add_cyl(col, f"wheel_{wx}_{wy}", (wx, wy, 0.115), 0.055, 0.03, m["iron"], rot=(math.pi / 2, 0, 0))
    add_box(col, "pointer_arm", (-0.08, -0.18, 0.14), (0.28, 0.025, 0.025), m["brass"], bevel=0.004)
    add_cone(col, "pointer_needle", (0.05, -0.18, 0.09), 0.014, 0.003, 0.09, m["steel"], rot=(math.pi, 0, 0))
    # Stamped brass governor plate (A branch)
    gov = make_mat("S05Gov", (1, 1, 1), roughness=0.35, metallic=0.6, image_name="s05_governor.png")
    add_box(col, "gov_stand", (0.30, 0.06, 0.22), (0.30, 0.06, 0.22), m["iron"], bevel=0.008)
    add_card(col, "governor_plate", (0.30, 0.026, 0.23), 0.26, 0.13, gov)


def build_s06(col, m):
    """S06: Disputed luggage case w/ white shoe + two folded signal flags (high/low pair) + silhouette post."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Open honeymoon luggage case
    add_box(col, "case_base", (-0.22, 0.0, 0.10), (0.44, 0.30, 0.12), m["leather"], bevel=0.012)
    add_box(col, "case_lid", (-0.22, 0.15, 0.26), (0.44, 0.04, 0.28), m["leather"], rot=(-0.22, 0, 0), bevel=0.01)
    # White shoe resting over flags
    add_box(col, "white_shoe_sole", (-0.26, -0.02, 0.18), (0.18, 0.08, 0.03), m["cream"], bevel=0.008)
    add_box(col, "white_shoe_upper", (-0.29, -0.02, 0.22), (0.12, 0.075, 0.065), m["cream"], bevel=0.012)
    # Two folded signal flags (green high / orange low)
    fh = make_mat("S06High", (1, 1, 1), roughness=0.82, image_name="s06_flag_high.png")
    fl = make_mat("S06Low", (1, 1, 1), roughness=0.82, image_name="s06_flag_low.png")
    add_cyl(col, "flag_pole_high", (0.18, 0.06, 0.34), 0.014, 0.60, m["wood"])
    add_card(col, "flag_high", (0.31, 0.06, 0.51), 0.24, 0.20, fh)
    add_cyl(col, "flag_pole_low", (0.18, -0.10, 0.26), 0.014, 0.44, m["wood"])
    add_card(col, "flag_low", (0.31, -0.10, 0.20), 0.24, 0.18, fl)


def build_s07(col, m):
    """S07: Slack eel net between two brass rings + submerged weights on fish scale post + coiled lifeline."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Fish scale post & crossbeam supporting both brass rings
    add_cyl(col, "scale_post", (-0.32, 0.08, 0.36), 0.036, 0.64, m["wood"])
    add_cyl(col, "scale_post_r", (0.28, 0.08, 0.36), 0.028, 0.64, m["wood"])
    add_box(col, "scale_arm", (-0.02, 0.08, 0.64), (0.64, 0.04, 0.04), m["iron"], bevel=0.005)
    add_cyl(col, "scale_dial", (0.02, 0.06, 0.56), 0.09, 0.04, m["brass"], rot=(math.pi / 2, 0, 0))
    # Two brass rings hung from crossbeam & slack net cords
    for rx in (-0.18, 0.20):
        add_cyl(col, f"ring_hanger_{rx}", (rx, 0.04, 0.48), 0.008, 0.32, m["rope"])
        add_torus(col, f"brass_ring_{rx}", (rx, 0.0, 0.28), 0.075, 0.016, m["brass"], rot=(math.pi / 2, 0, 0))
    for i in range(5):
        t = i / 4.0
        x = -0.18 + t * 0.38
        sag = 0.08 * math.sin(t * math.pi)
        add_box(col, f"net_strand_{i}", (x, 0.0, 0.28 - sag), (0.018, 0.018, 0.18), m["rope"])
        add_sphere(col, f"net_weight_{i}", (x, 0.0, 0.15 - sag * 0.5), 0.022, m["brass"])
    for hz in (0.31, 0.23, 0.16):
        add_cyl(col, f"net_cross_{hz}", (0.01, 0.0, hz), 0.009, 0.39, m["rope"], rot=(0, math.pi / 2, 0))
    # Coiled rescue lifeline (B branch)
    for k in range(3):
        add_torus(col, f"lifeline_coil_{k}", (0.34, -0.14, 0.058 + k * 0.026), 0.095, 0.015, m["rope"])


def build_s08(col, m):
    """S08: Red wax witness seal w/ mast shadow + brass collar chain + dock ribbon & stamp pad."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Ferry mast miniature marker
    add_cyl(col, "ferry_mast", (-0.32, 0.10, 0.36), 0.032, 0.64, m["wood"])
    add_box(col, "mast_yard", (-0.32, 0.10, 0.52), (0.34, 0.025, 0.025), m["wood"])
    # Sealed docket & embossed red wax witness seal
    add_box(col, "witness_packet", (0.05, 0.0, 0.07), (0.42, 0.30, 0.06), m["paper"], bevel=0.008)
    wax_mat = make_mat("S08Wax", (1, 1, 1), roughness=0.28, image_name="s08_wax_seal.png")
    add_cyl(col, "wax_seal", (0.05, 0.0, 0.115), 0.095, 0.035, m["red_wax"], verts=32, bevel=0.008)
    add_card(col, "wax_seal_face", (0.05, 0.0, 0.135), 0.118, 0.118, wax_mat, rot=(0, 0, 0))
    # Brass collar chain
    for i in range(6):
        ang = i * math.pi / 3
        add_torus(col, f"chain_link_{i}", (0.05 + math.cos(ang) * 0.14, math.sin(ang) * 0.12, 0.105), 0.022, 0.006, m["brass"])
    # Dock ribbon & stamp pad
    add_box(col, "stamp_pad", (0.36, -0.14, 0.065), (0.18, 0.14, 0.045), m["cobalt"], bevel=0.006)
    add_box(col, "dock_ribbon", (-0.18, -0.16, 0.050), (0.28, 0.05, 0.014), m["red_paint"])


def build_s09(col, m):
    """S09: Three winding coils w/ cutout-varied tags + 8 cm carved limewood saint + grounded crane hook."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Three copper winding coils with distinct tag cards
    for i, cx in enumerate((-0.30, 0.0, 0.30)):
        add_cyl(col, f"winding_core_{i+1}", (cx, 0.08, 0.17), 0.095, 0.24, m["copper"], verts=28, bevel=0.008)
        add_cyl(col, f"winding_flange_b_{i+1}", (cx, 0.08, 0.055), 0.125, 0.025, m["iron"], verts=28)
        add_cyl(col, f"winding_flange_t_{i+1}", (cx, 0.08, 0.29), 0.125, 0.025, m["iron"], verts=28)
        tmat = make_mat(f"S09Tag{i+1}", (1, 1, 1), roughness=0.72, image_name=f"s09_tag_{i+1}.png")
        add_card(col, f"winding_tag_{i+1}", (cx, -0.11, 0.13), 0.13, 0.18, tmat, rot=(math.pi / 2.2, 0, 0))
    # Carved limewood saint figure grounded on plinth
    add_cyl(col, "saint_robe", (0.0, -0.20, 0.13), 0.042, 0.18, m["limewood"], verts=16)
    add_sphere(col, "saint_head", (0.0, -0.20, 0.24), 0.032, m["limewood"])
    add_torus(col, "saint_halo", (0.0, -0.18, 0.25), 0.048, 0.007, m["brass"], rot=(math.pi / 2, 0, 0))
    # Grounded crane hook (B branch) resting on plinth block
    add_box(col, "hook_block", (0.36, -0.20, 0.065), (0.14, 0.10, 0.05), m["iron"], bevel=0.005)
    add_torus(col, "crane_hook", (0.36, -0.20, 0.135), 0.055, 0.015, m["yellow"], rot=(math.pi / 2, 0, 0))


def build_s10(col, m):
    """S10: Shallow tin w/ twelve folded pay packet edges + movable lid + work lamp & folded thermal coat."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Shallow dented blue tin holding 12 pay packets
    add_box(col, "pay_tin_base", (-0.16, 0.0, 0.10), (0.44, 0.30, 0.12), m["cloth_blue"], bevel=0.012)
    pmat = make_mat("S10Packet", (1, 1, 1), roughness=0.82, image_name="s10_packet.png")
    for i in range(12):
        px = -0.34 + i * 0.031
        add_box(col, f"packet_{i+1}", (px, 0.0, 0.16), (0.018, 0.24, 0.09), pmat, bevel=0.002)
    # Movable tin lid leaning against rear edge
    add_box(col, "pay_tin_lid", (-0.16, 0.20, 0.16), (0.45, 0.025, 0.28), m["cloth_blue"], rot=(-0.35, 0, 0), bevel=0.01)
    # Work lamp (A branch: lit path)
    add_cyl(col, "lamp_base", (0.30, 0.10, 0.065), 0.09, 0.05, m["iron"])
    add_cyl(col, "lamp_cage", (0.30, 0.10, 0.185), 0.07, 0.18, m["amber"], verts=18)
    add_cyl(col, "lamp_cap", (0.30, 0.10, 0.285), 0.095, 0.035, m["iron"])
    # Folded thermal coat (B branch)
    add_box(col, "thermal_coat", (0.30, -0.14, 0.085), (0.28, 0.22, 0.09), m["orange"], bevel=0.018)


def build_s11(col, m):
    """S11: Staggered strip of six bell cups (dead cup 5 tilted half-stroke) + grounded green shade + latch."""
    add_base_plinth(col, m, 1.12, 0.62, 0.04)
    # Staggered mount strip on twin wood stanchions
    for sx in (-0.42, 0.42):
        add_box(col, f"strip_leg_{sx}", (sx, 0.08, 0.19), (0.05, 0.06, 0.30), m["wood"], bevel=0.004)
    add_box(col, "bell_strip", (0.0, 0.08, 0.34), (0.98, 0.06, 0.22), m["wood"], bevel=0.008)
    for i in range(6):
        bx = -0.40 + i * 0.16
        bz = 0.38 if i % 2 == 0 else 0.28
        tilt = 0.42 if i == 4 else 0.0  # Dead cup 5 rocks half-stroke
        add_cone(col, f"bell_cup_{i+1}", (bx, 0.02, bz), 0.055, 0.025, 0.10, m["iron"] if i == 4 else m["brass"], rot=(tilt, 0, 0))
        add_sphere(col, f"bell_clapper_{i+1}", (bx, 0.01, bz - 0.055), 0.014, m["steel"])
    # Grounded green landing shade lamp (A branch)
    add_cyl(col, "shade_stem", (-0.30, -0.16, 0.10), 0.014, 0.12, m["iron"])
    add_cone(col, "green_shade", (-0.30, -0.16, 0.165), 0.11, 0.04, 0.10, m["green_glass"])
    # Balcony latch (B branch)
    add_box(col, "balcony_latch", (0.32, -0.16, 0.068), (0.22, 0.06, 0.05), m["brass"], bevel=0.005)


def build_s12(col, m):
    """S12: Broken vent w/ paired envelopes + grounded curtain frame w/ 3 hooks + two facing chairs."""
    add_base_plinth(col, m, 1.08, 0.65, 0.04)
    # Broken vent divider wall
    add_box(col, "vent_wall", (0.0, 0.08, 0.28), (0.08, 0.42, 0.48), m["cream"], bevel=0.008)
    # Paired envelopes threaded through opposite leaves
    add_box(col, "envelope_left", (-0.11, 0.08, 0.24), (0.14, 0.18, 0.015), m["paper"], rot=(0, 0.25, 0))
    add_box(col, "envelope_right", (0.11, 0.08, 0.24), (0.14, 0.18, 0.015), m["paper"], rot=(0, -0.25, 0))
    # Overhead curtain rod supported by twin iron posts + three hooks + rolled curtain panel
    for px in (-0.42, 0.42):
        add_cyl(col, f"rod_post_{px}", (px, 0.08, 0.30), 0.016, 0.52, m["iron"])
    add_cyl(col, "curtain_rod", (0.0, 0.08, 0.56), 0.015, 0.88, m["iron"], rot=(0, math.pi / 2, 0))
    for hx in (-0.28, 0.0, 0.28):
        add_torus(col, f"hook_{hx}", (hx, 0.08, 0.54), 0.025, 0.006, m["brass"], rot=(math.pi / 2, 0, 0))
    add_box(col, "curtain_panel", (0.0, 0.08, 0.45), (0.58, 0.03, 0.16), m["cloth_blue"], bevel=0.006)
    # Two facing chairs grounded cleanly
    for cx in (-0.34, 0.34):
        add_box(col, f"chair_seat_{cx}", (cx, -0.14, 0.145), (0.20, 0.20, 0.03), m["wood"], bevel=0.005)
        add_box(col, f"chair_back_{cx}", (cx + (-0.09 if cx < 0 else 0.09), -0.14, 0.255), (0.03, 0.20, 0.22), m["wood"], bevel=0.005)
        for lx in (-0.08, 0.08):
            add_cyl(col, f"chair_leg_{cx}_{lx}", (cx + lx, -0.14, 0.09), 0.016, 0.10, m["wood"])


def build_s13(col, m):
    """S13: Cloakroom ticket w/ charcoal profile + hearing aid in collar fold + loop control panel."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Cloakroom ticket display easel
    add_box(col, "ticket_board", (-0.24, 0.08, 0.28), (0.34, 0.04, 0.44), m["wood"], rot=(-0.18, 0, 0), bevel=0.006)
    tmat = make_mat("S13Ticket", (1, 1, 1), roughness=0.78, image_name="s13_ticket.png")
    add_card(col, "cloak_ticket", (-0.24, 0.056, 0.29), 0.28, 0.38, tmat, rot=(math.pi / 2 - 0.18, 0, 0))
    # Folded cardigan collar + nested hearing aid
    add_box(col, "collar_fold", (0.14, -0.06, 0.09), (0.30, 0.26, 0.08), m["cloth_gray"], bevel=0.025)
    add_torus(col, "hearing_aid_loop", (0.14, -0.06, 0.145), 0.048, 0.014, m["cream"], rot=(0.2, 0.3, 0))
    add_sphere(col, "hearing_aid_pod", (0.18, -0.09, 0.14), 0.022, m["brass"])
    # Loop control switch box (A branch)
    add_box(col, "loop_panel", (0.36, 0.12, 0.20), (0.20, 0.14, 0.28), m["slate"], bevel=0.008)
    add_cyl(col, "loop_dial", (0.36, 0.045, 0.24), 0.045, 0.03, m["red_paint"], rot=(math.pi / 2, 0, 0))


def build_s14(col, m):
    """S14: Shallow dish w/ dissolving false border + chipped stone tile + sealed declaration folio."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Shallow porcelain wash dish + translucent water + false dissolving ring
    add_cyl(col, "wash_dish", (-0.26, -0.04, 0.085), 0.18, 0.075, m["cream"], verts=32, bevel=0.01)
    add_cyl(col, "dish_water", (-0.26, -0.04, 0.11), 0.155, 0.02, m["ice"], verts=32)
    add_torus(col, "false_border_ring", (-0.26, -0.04, 0.122), 0.09, 0.014, m["red_wax"])
    # Chipped limestone impression tile
    smat = make_mat("S14Stone", (1, 1, 1), roughness=0.88, image_name="s14_stone.png")
    add_box(col, "stone_tile", (0.14, 0.08, 0.09), (0.30, 0.30, 0.09), m["stone"], bevel=0.008)
    add_card(col, "stone_face", (0.14, 0.08, 0.138), 0.27, 0.27, smat, rot=(0, 0, 0))
    # Sworn declaration folio (A branch)
    add_box(col, "declaration_folio", (0.36, -0.14, 0.075), (0.24, 0.20, 0.05), m["paper"], bevel=0.005)
    add_cyl(col, "declaration_seal", (0.36, -0.14, 0.105), 0.042, 0.018, m["red_wax"])


def build_s15(col, m):
    """S15: Staggered pawprint plaques (clawed vs square) + flat rescue harness + kennel latch post."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Chalk pawprint comparison slab
    pmat = make_mat("S15Prints", (1, 1, 1), roughness=0.85, image_name="s15_prints.png")
    add_box(col, "print_slab", (-0.22, 0.0, 0.07), (0.44, 0.44, 0.05), m["slate"], bevel=0.006)
    add_card(col, "print_top", (-0.22, 0.0, 0.098), 0.40, 0.40, pmat, rot=(0, 0, 0))
    # Flat-settled orange/leather rescue harness with brass clasps
    add_torus(col, "harness_loop_a", (0.24, 0.04, 0.075), 0.12, 0.022, m["orange"])
    add_box(col, "harness_strap", (0.24, -0.06, 0.072), (0.32, 0.055, 0.02), m["leather"], bevel=0.004)
    for cx in (0.12, 0.36):
        add_box(col, f"harness_clasp_{cx}", (cx, -0.06, 0.085), (0.045, 0.065, 0.03), m["brass"], bevel=0.004)
    # Kennel latch post
    add_cyl(col, "kennel_post", (0.38, 0.18, 0.24), 0.035, 0.40, m["wood"])


def build_s16(col, m):
    """S16: Two misaligned range poles (yellow/black end caps + sliding vernier) + ballast witness block."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    vmat = make_mat("S16Vernier", (1, 1, 1), roughness=0.45, image_name="s16_vernier.png")
    # Two range poles with slight offset + sliding brass vernier
    for i, (px, tilt) in enumerate(((-0.20, 0.08), (-0.02, -0.05))):
        add_cyl(col, f"range_pole_{i+1}", (px, 0.04, 0.38), 0.028, 0.66, vmat, rot=(0, tilt, 0))
        add_cyl(col, f"pole_cap_top_{i+1}", (px + math.sin(tilt) * 0.33, 0.04, 0.71), 0.034, 0.05, m["yellow"] if i == 0 else m["black"])
        add_cyl(col, f"pole_cap_bot_{i+1}", (px - math.sin(tilt) * 0.33, 0.04, 0.07), 0.034, 0.05, m["black"] if i == 0 else m["yellow"])
    add_box(col, "sliding_vernier", (-0.11, 0.0, 0.38), (0.28, 0.07, 0.06), m["brass"], bevel=0.006)
    # Ballast witness weight block
    add_box(col, "ballast_block", (0.28, 0.0, 0.16), (0.28, 0.28, 0.24), m["iron"], bevel=0.012)
    add_box(col, "witness_mark", (0.28, -0.145, 0.16), (0.14, 0.01, 0.035), m["cream"])


def build_s17(col, m):
    """S17: Twelve left work boots around lamp hooks + stitch-color right boots + folded stretcher cloth."""
    add_base_plinth(col, m, 1.10, 0.66, 0.04)
    # Central lamp hook stand
    add_cyl(col, "lamp_stand", (0.0, 0.04, 0.34), 0.03, 0.60, m["iron"])
    add_cyl(col, "lamp_glow", (0.0, 0.04, 0.60), 0.07, 0.12, m["amber"])
    # Circle of miniature left boots around the stand + paired right boot
    for i in range(12):
        ang = i * (2 * math.pi / 12)
        bx = math.cos(ang) * 0.24
        by = 0.04 + math.sin(ang) * 0.20
        mat = m["orange"] if i % 3 == 0 else m["leather"]
        add_box(col, f"left_boot_{i+1}", (bx, by, 0.075), (0.055, 0.10, 0.065), mat, rot=(0, 0, ang), bevel=0.008)
    # Folded stretcher cloth (B branch)
    add_box(col, "stretcher_cloth", (0.38, -0.14, 0.085), (0.22, 0.26, 0.08), m["cream"], bevel=0.014)
    add_box(col, "stretcher_band", (0.38, -0.14, 0.128), (0.22, 0.04, 0.015), m["red_paint"])


def build_s18(col, m):
    """S18: Bunk frames w/ pinned salvage flags + red-thread clinic key & white-ribbon communal key."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Double bunk corner frame
    for x in (-0.38, 0.04):
        for y in (-0.12, 0.18):
            add_cyl(col, f"bunk_post_{x}_{y}", (x, y, 0.32), 0.02, 0.56, m["iron"])
    add_box(col, "bunk_lower", (-0.17, 0.03, 0.18), (0.42, 0.30, 0.05), m["cloth_gray"], bevel=0.01)
    add_box(col, "bunk_upper", (-0.17, 0.03, 0.44), (0.42, 0.30, 0.05), m["cloth_gray"], bevel=0.01)
    # Pinned salvage flag curtain
    add_box(col, "salvage_curtain", (-0.17, -0.12, 0.31), (0.38, 0.02, 0.26), m["orange"], bevel=0.005)
    # Key board peg bar grounding both steward keys
    add_box(col, "key_board", (0.32, 0.05, 0.18), (0.30, 0.04, 0.28), m["wood"], bevel=0.006)
    for kx, col_key, ribbon, label in ((0.24, "red_paint", "red_paint", "clinic"), (0.40, "brass", "cream", "communal")):
        add_cyl(col, f"key_{label}_peg", (kx, 0.015, 0.22), 0.008, 0.05, m["iron"], rot=(math.pi / 2, 0, 0))
        add_torus(col, f"key_{label}_head", (kx, 0.0, 0.18), 0.034, 0.009, m["brass"], rot=(math.pi / 2, 0, 0))
        add_box(col, f"key_{label}_shaft", (kx, 0.0, 0.105), (0.013, 0.009, 0.105), m["brass"])
        add_box(col, f"key_{label}_ribbon", (kx, -0.025, 0.22), (0.055, 0.014, 0.022), m[ribbon], bevel=0.004)


def build_s19(col, m):
    """S19: Three stepped snow caps over copper return conductor + ski tow wheel + storm pennant post."""
    add_base_plinth(col, m, 1.08, 0.65, 0.04)
    # Exposed copper return conductor running beneath 3 stepped snow caps
    add_cyl(col, "copper_conductor", (0.0, 0.0, 0.095), 0.022, 0.90, m["copper"], rot=(0, math.pi / 2, 0))
    for i, sx in enumerate((-0.26, 0.0, 0.26)):
        add_sphere(col, f"snow_cap_{i+1}", (sx, 0.0, 0.105 + i * 0.02), 0.13, m["snow"], scale=(1.0, 0.95, 0.45))
    # Abandoned ski tow wheel mounted cleanly on vertical axle
    add_torus(col, "tow_wheel", (-0.34, 0.16, 0.34), 0.14, 0.024, m["iron"], rot=(0, 0, 0))
    add_cyl(col, "tow_axle", (-0.34, 0.16, 0.19), 0.028, 0.30, m["iron"])
    # Storm pennant post (B branch)
    add_cyl(col, "pennant_post", (0.36, 0.16, 0.36), 0.022, 0.64, m["wood"])
    add_cone(col, "storm_pennant", (0.46, 0.16, 0.58), 0.055, 0.006, 0.22, m["red_paint"], rot=(0, math.pi / 2, 0))


def build_s20(col, m):
    """S20: Minute tape strip under glass + two waveform cards w/ bird marks + hunter's map pocket."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Glass specimen frame holding minute tape strip
    add_box(col, "tape_base", (-0.18, 0.10, 0.09), (0.50, 0.22, 0.08), m["wood"], bevel=0.008)
    add_box(col, "minute_tape", (-0.18, 0.10, 0.136), (0.42, 0.055, 0.012), m["black"])
    add_box(col, "glass_cover", (-0.18, 0.10, 0.155), (0.46, 0.18, 0.018), m["glass"], bevel=0.004)
    # Two waveform cards with identical bird marks
    wmat = make_mat("S20Wave", (1, 1, 1), roughness=0.72, image_name="s20_waveform.png")
    add_card(col, "wave_card_1", (-0.22, -0.14, 0.14), 0.32, 0.17, wmat, rot=(math.pi / 3, 0, 0))
    add_card(col, "wave_card_2", (0.14, -0.12, 0.14), 0.32, 0.17, wmat, rot=(math.pi / 3, 0, -0.12))
    # Hunter's map pocket (B branch)
    add_box(col, "hunter_pocket", (0.36, 0.12, 0.09), (0.22, 0.24, 0.07), m["green_paint"], bevel=0.01)


def build_s21(col, m):
    """S21: Hanging guest book by ribbon w/ hinged lining + grounded annex roof frame + luminous sheets."""
    add_base_plinth(col, m, 1.05, 0.65, 0.04)
    # Tilted pool annex roof frame on twin support struts
    for sx in (-0.42, -0.02):
        add_cyl(col, f"annex_strut_{sx}", (sx, 0.24, 0.18), 0.022, 0.28, m["iron"])
    add_box(col, "annex_roof", (-0.22, 0.10, 0.28), (0.48, 0.42, 0.06), m["slate"], rot=(0.24, 0.16, 0), bevel=0.008)
    # Hanging guest book suspended from iron roof arm by red ribbon
    add_box(col, "hook_arm", (-0.20, -0.04, 0.46), (0.04, 0.20, 0.03), m["iron"])
    add_box(col, "ribbon_drop", (-0.20, -0.12, 0.36), (0.025, 0.012, 0.20), m["red_paint"])
    gmat = make_mat("S21Book", (1, 1, 1), roughness=0.75, image_name="s21_guestbook.png")
    add_box(col, "guestbook_cover", (-0.20, -0.12, 0.20), (0.26, 0.04, 0.20), m["leather"], bevel=0.006)
    add_card(col, "guestbook_lining", (-0.20, -0.145, 0.20), 0.23, 0.17, gmat)
    # Luminous guide sheets (B branch)
    for i in range(3):
        add_box(col, f"luminous_sheet_{i+1}", (0.26, -0.06 + i * 0.08, 0.056 + i * 0.014), (0.26, 0.18, 0.012), m["luminous"], rot=(0, 0, i * 0.08))


def build_s22(col, m):
    """S22: Eight-mark ballast dock scale w/ scuffed luggage cases + roller axle rack & grounded pulley."""
    add_base_plinth(col, m, 1.12, 0.65, 0.04)
    # Eight-mark ballast dock scale backboard
    smat = make_mat("S22Scale", (1, 1, 1), roughness=0.62, image_name="s22_scale.png")
    add_box(col, "scale_board", (-0.16, 0.16, 0.20), (0.62, 0.05, 0.32), m["slate"], bevel=0.008)
    add_card(col, "scale_gauge", (-0.16, 0.132, 0.20), 0.56, 0.28, smat)
    # Scuffed luggage cases (A branch)
    add_box(col, "case_a", (-0.30, -0.08, 0.12), (0.24, 0.18, 0.16), m["leather"], bevel=0.012)
    add_box(col, "case_b", (-0.04, -0.08, 0.105), (0.22, 0.18, 0.13), m["cloth_blue"], bevel=0.012)
    # Roller axle rack (B branch)
    for i in range(3):
        add_cyl(col, f"roller_{i+1}", (0.30, -0.14 + i * 0.10, 0.072), 0.032, 0.28, m["steel"], rot=(0, math.pi / 2, 0))
    # Grounded wooden pulley post & swinging test rope
    add_cyl(col, "pulley_post", (0.30, 0.16, 0.20), 0.025, 0.32, m["wood"])
    add_torus(col, "test_rope", (0.30, 0.12, 0.32), 0.070, 0.015, m["rope"], rot=(math.pi / 2, 0, 0))


def build_s23(col, m):
    """S23: Three dirty-to-clean spillway window panes framing red stripe + far-gate silhouette & tape."""
    add_base_plinth(col, m, 1.12, 0.65, 0.04)
    wd = make_mat("S23Dirty", (1, 1, 1), roughness=0.58, image_name="s23_window_dirty.png")
    wc = make_mat("S23Clean", (1, 1, 1), roughness=0.16, image_name="s23_window_clean.png")
    for i, wx in enumerate((-0.34, 0.0, 0.34)):
        add_box(col, f"win_frame_{i+1}", (wx, 0.08, 0.24), (0.28, 0.05, 0.40), m["iron"], bevel=0.008)
        add_card(col, f"wipe_pane_{i+1}", (wx, 0.052, 0.24), 0.24, 0.34, wc if i == 2 else wd)
    # Reflective trail tape roll (B branch)
    add_torus(col, "reflective_tape", (0.28, -0.14, 0.068), 0.08, 0.025, m["luminous"])
    # Lookout silhouette block (A branch)
    add_cyl(col, "observer_marker", (-0.28, -0.14, 0.14), 0.045, 0.20, m["red_paint"])


def build_s24(col, m):
    """S24: Scratched speech cylinder + crank missing wooden grip + grounded horn w/ shutter & lamp."""
    add_base_plinth(col, m, 1.08, 0.65, 0.04)
    # Phonograph base deck
    add_box(col, "player_deck", (-0.08, 0.0, 0.10), (0.64, 0.36, 0.12), m["wood"], bevel=0.01)
    # Twin brass spindle uprights grounding the cylinder
    for sx in (-0.28, 0.04):
        add_box(col, f"spindle_post_{sx}", (sx, 0.0, 0.19), (0.03, 0.05, 0.10), m["brass"], bevel=0.004)
    # Scratched wax speech cylinder on spindle
    cmat = make_mat("S24Cyl", (1, 1, 1), roughness=0.35, image_name="s24_cylinder.png")
    add_cyl(col, "speech_cylinder", (-0.12, 0.0, 0.22), 0.075, 0.24, cmat, rot=(0, math.pi / 2, 0), verts=32)
    add_cyl(col, "spindle", (-0.12, 0.0, 0.22), 0.016, 0.38, m["steel"], rot=(0, math.pi / 2, 0))
    # Crank arm mounted on right deck edge missing its wooden grip
    add_box(col, "crank_arm", (0.20, 0.0, 0.24), (0.025, 0.025, 0.16), m["iron"])
    add_cyl(col, "crank_bare_pin", (0.24, 0.0, 0.31), 0.012, 0.08, m["steel"], rot=(0, math.pi / 2, 0))
    # Grounded brass horn mount + horn + flush front shutter disc (zero clipping)
    add_cyl(col, "horn_stand", (0.34, 0.08, 0.17), 0.020, 0.26, m["brass"])
    add_cone(col, "speech_horn", (0.34, 0.04, 0.34), 0.042, 0.145, 0.24, m["brass"], rot=(math.pi / 2 - 0.18, 0.0, 0.0))
    add_cyl(col, "horn_shutter", (0.34, -0.095, 0.365), 0.132, 0.014, m["iron"], rot=(math.pi / 2 - 0.18, 0.0, 0.0))
    # Interrupt indicator lamp
    add_cyl(col, "interrupt_lamp", (-0.32, -0.10, 0.195), 0.042, 0.07, m["amber"])


BUILDERS = {
    1: build_s01, 2: build_s02, 3: build_s03, 4: build_s04,
    5: build_s05, 6: build_s06, 7: build_s07, 8: build_s08,
    9: build_s09, 10: build_s10, 11: build_s11, 12: build_s12,
    13: build_s13, 14: build_s14, 15: build_s15, 16: build_s16,
    17: build_s17, 18: build_s18, 19: build_s19, 20: build_s20,
    21: build_s21, 22: build_s22, 23: build_s23, 24: build_s24,
}


# ---------------------------------------------------------------------------
# Studio Lookdev Render & Export
# ---------------------------------------------------------------------------

def setup_studio(col):
    # Subtle warm studio floor (not exported to GLB)
    bpy.ops.mesh.primitive_plane_add(size=12.0, location=(0, 0, 0))
    floor = bpy.context.active_object
    floor.name = "_studio_floor"
    fmat = make_mat("_StudioFloor", (0.12, 0.13, 0.15), roughness=0.82)
    floor.data.materials.append(fmat)

    world = bpy.data.worlds.new("StudioWorld")
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = (0.16, 0.19, 0.23, 1.0)
    bg.inputs["Strength"].default_value = 0.85

    def area(name, loc, target, energy, color, size):
        bpy.ops.object.light_add(type="AREA", location=loc)
        l = bpy.context.active_object
        l.name = name
        l.data.energy = energy
        l.data.color = color
        l.data.size = size
        direction = Vector(target) - Vector(loc)
        l.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
        return l

    area("_key", (1.6, -2.0, 1.9), (0, 0, 0.25), 95, (1.0, 0.94, 0.84), 1.4)
    area("_fill", (-1.8, -1.4, 1.2), (0, 0, 0.25), 45, (0.78, 0.88, 1.0), 1.8)
    area("_rim", (-0.6, 2.1, 1.7), (0, 0, 0.25), 75, (0.85, 0.92, 1.0), 1.2)

    bpy.ops.object.camera_add(location=(1.05, -1.55, 0.96))
    cam = bpy.context.active_object
    cam.name = "_studio_cam"
    cam.data.lens = 48
    direction = Vector((0.0, 0.02, 0.24)) - cam.location
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.camera = cam


def render_prop(sid, out_path):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 24
    scene.cycles.use_denoising = False
    scene.render.resolution_x = 640
    scene.render.resolution_y = 480
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = str(out_path)
    scene.view_settings.view_transform = "Filmic"
    bpy.ops.render.render(write_still=True)


def export_prop(col, sid):
    bpy.ops.object.select_all(action="DESELECT")
    for obj in col.objects:
        if obj.type == "MESH":
            obj.select_set(True)
    code = f"s{sid:02d}"
    glb_path = EXPORTS_DIR / f"{code}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        use_selection=True,
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )
    shutil.copy2(glb_path, STAGED_DIR / f"{code}.glb")
    blend_path = MASTERS_DIR / f"{code}.blend"
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))
    return glb_path


def run_batch(ids, skip_render=False):
    for sid in ids:
        col = reset_scene()
        mats = palette()
        BUILDERS[sid](col, mats)
        glb = export_prop(col, sid)
        if not skip_render:
            setup_studio(col)
            png = RENDERS_DIR / f"s{sid:02d}.png"
            render_prop(sid, png)
            print(f"[S{sid:02d}] exported {glb.name} ({glb.stat().st_size} B) & rendered {png.name}")
        else:
            print(f"[S{sid:02d}] exported {glb.name} ({glb.stat().st_size} B)")


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    p = argparse.ArgumentParser()
    p.add_argument("--batch", type=int, default=0)
    p.add_argument("--all", action="store_true")
    p.add_argument("--skip-render", action="store_true")
    args = p.parse_args(argv)
    if args.all:
        ids = list(range(1, 25))
    elif 1 <= args.batch <= 6:
        start = (args.batch - 1) * 4 + 1
        ids = list(range(start, start + 4))
    else:
        ids = [1, 2, 3, 4]
    run_batch(ids, skip_render=args.skip_render)


if __name__ == "__main__":
    main()
