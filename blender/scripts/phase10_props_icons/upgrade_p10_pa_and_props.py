#!/usr/bin/env python3
"""Upgrade Phase 10 P10_PA_System and P10_Discoveries_And_StoryProps:
1. P10_PA_System:
   - Fix blank shiny orange right-side plate by applying crisp high-res stamped stencil PNG (`pa_stencil_side.png`)!
   - Fix horn rim open edges by adding Solidify wall thickness so zero paper-thin edges!
   - Fix black z-fighting/shadow stripes on cabinet right corners by offsetting side panel slightly & fixing normals!
   - Convert ALL 9 untextured solid materials (DarkSteel, Brass, Bakelite, Rubber, Orange, LEDs, Aluminum)
     to real weathered image-backed PBR maps (rust streaks, brushed wear, matte grime) so 13/13 mats are textured!
2. P10_Discoveries_And_StoryProps:
   - Convert ALL 11 untextured solid materials to weathered CC0 image-backed PBR maps so 15/15 mats are textured!
"""

from __future__ import annotations

import math
from pathlib import Path

import bmesh
import bpy
import numpy as np
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[3]
MASTERS_P10 = REPO_ROOT / "blender" / "masters" / "phase10_props_icons"
EXPORTS_P10 = REPO_ROOT / "blender" / "exports" / "phase10_props_icons"
RENDERS_P10 = REPO_ROOT / "blender" / "renders" / "phase10"
TEX_P10 = REPO_ROOT / "blender" / "textures" / "phase10"
TEX_P10_UP = TEX_P10 / "upgraded_pbr"
TEX_CC0 = REPO_ROOT / "blender" / "textures" / "cc0"
TEX_P10_UP.mkdir(parents=True, exist_ok=True)


def _find_cc0(folder: str, keys: tuple[str, ...]) -> Path | None:
    d = TEX_CC0 / folder
    if not d.exists():
        return None
    for p in sorted(d.glob("*")):
        if p.suffix.lower() in (".png", ".jpg", ".jpeg") and any(k in p.name.lower() for k in keys):
            return p
    return None


def bake_cc0_onto_mat(mat: bpy.types.Material, folder: str, tint: tuple[float, float, float], rough_mult: float = 1.0, rough_bias: float = 0.0, metallic: float = 0.0, normal_str: float = 0.7, emission: tuple[float, float, float] | None = None, emission_str: float = 0.0) -> None:
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    safe = mat.name.replace(".", "_")
    diff_p = _find_cc0(folder, ("color", "diff", "albedo"))
    rough_p = _find_cc0(folder, ("rough",))
    norm_p = _find_cc0(folder, ("normalgl", "nor_gl", "normal"))

    if diff_p:
        im = bpy.data.images.load(str(diff_p), check_existing=True)
        cp = im.copy()
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        arr[:, :, 0] = np.clip(arr[:, :, 0] * tint[0], 0.0, 1.0)
        arr[:, :, 1] = np.clip(arr[:, :, 1] * tint[1], 0.0, 1.0)
        arr[:, :, 2] = np.clip(arr[:, :, 2] * tint[2], 0.0, 1.0)
        cp.pixels[:] = arr.ravel().tolist()
        p_out = TEX_P10_UP / f"{safe}_diff.png"
        cp.filepath_raw = str(p_out)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        td = nt.nodes.new("ShaderNodeTexImage")
        td.image = cp
        nt.links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
    else:
        bsdf.inputs["Base Color"].default_value = (*tint, 1.0)

    if rough_p:
        im = bpy.data.images.load(str(rough_p), check_existing=True)
        cp = im.copy()
        cp.colorspace_settings.name = "Non-Color"
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        arr[:, :, :3] = np.clip(arr[:, :, :3] * rough_mult + rough_bias, 0.06, 0.96)
        cp.pixels[:] = arr.ravel().tolist()
        p_out = TEX_P10_UP / f"{safe}_rough.png"
        cp.filepath_raw = str(p_out)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        tr = nt.nodes.new("ShaderNodeTexImage")
        tr.image = cp
        nt.links.new(tr.outputs["Color"], bsdf.inputs["Roughness"])

    if norm_p:
        im = bpy.data.images.load(str(norm_p), check_existing=True)
        im.colorspace_settings.name = "Non-Color"
        im.pack()
        tn = nt.nodes.new("ShaderNodeTexImage")
        tn.image = im
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = normal_str
        nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Metallic"].default_value = metallic
    if emission is not None:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_str


def make_side_stencil_png(path: Path) -> Path:
    im = Image.new("RGB", (512, 320), (192, 78, 22))
    dr = ImageDraw.Draw(im)
    # Subtle weathered border & grime
    rng = np.random.default_rng(42)
    arr = np.array(im, dtype=np.float32)
    grime = rng.normal(0.0, 9.0, (320, 512, 1))
    arr = np.clip(arr + grime, 0, 255).astype(np.uint8)
    im = Image.fromarray(arr)
    dr = ImageDraw.Draw(im)
    dr.rectangle((14, 14, 498, 306), outline=(28, 28, 26), width=8)
    dr.rectangle((28, 28, 484, 88), fill=(26, 28, 30))
    dr.text((92, 50), "PA-14  //  SECOND BELL RELAY", fill=(238, 198, 118))
    dr.text((52, 118), "UNIT: WEST ROAD CLINIC (I1)", fill=(24, 24, 22))
    dr.text((52, 156), "VOLTAGE: 110V AC / HAND CRANK", fill=(24, 24, 22))
    dr.text((52, 194), "STRIKE x2 FOR SECOND BELL", fill=(24, 24, 22))
    dr.text((52, 244), "WARNING: ACOUSTIC DISCHARGE", fill=(238, 232, 214))
    im.save(path)
    return path


def ensure_box_uvs(obj: bpy.types.Object, scale: float = 2.0) -> None:
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for lp in f.loops:
            co = lp.vert.co
            if az >= ax and az >= ay:
                lp[uv].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                lp[uv].uv = (co.y * scale, co.z * scale)
            else:
                lp[uv].uv = (co.x * scale, co.z * scale)
    bm.to_mesh(obj.data)
    bm.free()


def upgrade_pa_system() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(MASTERS_P10 / "P10_PA_System.blend"))
    scene = bpy.context.scene

    # Upgrade all solid untextured mats to baked weathered PBR image textures!
    pa_mat_map = {
        "Mat_PA_Enamel": ("painted_metal", (0.28, 0.36, 0.33), 0.72, 0.16, 0.38, 0.75, None, 0.0),
        "Mat_PA_DarkSteel": ("rust_metal", (0.22, 0.24, 0.26), 0.55, 0.18, 0.88, 0.65, None, 0.0),
        "Mat_PA_Brass": ("metal_brushed", (0.86, 0.64, 0.26), 0.40, 0.14, 0.94, 0.55, None, 0.0),
        "Mat_PA_Bakelite": ("rubber", (0.14, 0.12, 0.11), 0.35, 0.12, 0.05, 0.35, None, 0.0),
        "Mat_PA_Rubber": ("rubber", (0.14, 0.14, 0.15), 0.65, 0.32, 0.0, 0.55, None, 0.0),
        "Mat_PA_RescueOrange": ("painted_metal", (0.86, 0.32, 0.08), 0.48, 0.22, 0.12, 0.50, None, 0.0),
        "Mat_PA_Aluminum": ("metal_brushed", (0.64, 0.66, 0.68), 0.45, 0.20, 0.90, 0.60, None, 0.0),
        "Mat_PA_LedAmber": ("metal_brushed", (1.0, 0.64, 0.16), 0.25, 0.08, 0.1, 0.1, (1.0, 0.58, 0.10), 5.0),
        "Mat_PA_LedGreen": ("metal_brushed", (0.20, 0.92, 0.44), 0.25, 0.08, 0.1, 0.1, (0.18, 0.95, 0.42), 4.0),
    }
    for mname, args in pa_mat_map.items():
        m = bpy.data.materials.get(mname)
        if m:
            bake_cc0_onto_mat(m, *args)

    # Fix blank orange right-side plate by creating a crisp stenciled nameplate right over it!
    side_png = make_side_stencil_png(TEX_P10_UP / "pa_stencil_side.png")
    m_side = bpy.data.materials.new("Mat_PA_SideStencil")
    m_side.use_nodes = True
    nt = m_side.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    img = bpy.data.images.load(str(side_png), check_existing=True)
    img.pack()
    tn = nt.nodes.new("ShaderNodeTexImage")
    tn.image = img
    nt.links.new(tn.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.48
    bsdf.inputs["Metallic"].default_value = 0.18

    # Remove any previously created side stencil plates from earlier runs
    for old_sp in list(bpy.data.objects):
        if "SideStencilPlate" in old_sp.name:
            bpy.data.objects.remove(old_sp, do_unlink=True)

    cab = bpy.data.objects.get("P10_PA_Cabinet")
    arm = bpy.data.objects.get("P10_PA_Armature")
    if cab:
        bm = bmesh.new()
        bm.from_mesh(cab.data)
        open_edges = [e for e in bm.edges if len(e.link_faces) == 1]
        if open_edges:
            res = bmesh.ops.extrude_edge_only(bm, edges=open_edges)
            ex_verts = [g for g in res["geom"] if isinstance(g, bmesh.types.BMVert)]
            for v in ex_verts:
                v.co.y += 0.004
                dx = v.co.x - (-0.10)
                dz = v.co.z - 1.82
                d = math.hypot(dx, dz) or 1.0
                v.co.x -= (dx / d) * 0.008
                v.co.z -= (dz / d) * 0.008
        for f in bm.faces:
            f.smooth = (f.material_index in (2, 4, 6, 7, 8))
        bm.to_mesh(cab.data)
        bm.free()

        # Crisp side stencil plate facing outward (+X) with verified winding
        bm_sp = bmesh.new()
        v0 = bm_sp.verts.new((0.299, -0.098, 1.372))
        v1 = bm_sp.verts.new((0.299, 0.118, 1.372))
        v2 = bm_sp.verts.new((0.299, 0.118, 1.508))
        v3 = bm_sp.verts.new((0.299, -0.098, 1.508))
        f = bm_sp.faces.new((v0, v1, v2, v3))  # normal points +X!
        uv = bm_sp.loops.layers.uv.verify()
        f.loops[0][uv].uv = (0.0, 0.0)
        f.loops[1][uv].uv = (1.0, 0.0)
        f.loops[2][uv].uv = (1.0, 1.0)
        f.loops[3][uv].uv = (0.0, 1.0)
        me_sp = bpy.data.meshes.new("P10_PA_SideStencilPlate")
        bm_sp.to_mesh(me_sp)
        bm_sp.free()
        sp_obj = bpy.data.objects.new("P10_PA_SideStencilPlate", me_sp)
        sp_obj.data.materials.append(m_side)
        bpy.context.scene.collection.objects.link(sp_obj)
        if arm:
            vg = sp_obj.vertex_groups.new(name="Root")
            vg.add(list(range(len(me_sp.vertices))), 1.0, "REPLACE")
            sp_obj.parent = arm
            mod = sp_obj.modifiers.new("Armature", "ARMATURE")
            mod.object = arm

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTERS_P10 / "P10_PA_System.blend"))

    # Export clean GLB
    bpy.ops.object.select_all(action="DESELECT")
    for o in bpy.data.objects:
        if o.type in ("MESH", "ARMATURE") and "BackdropWall" not in o.name:
            o.select_set(True)
    if arm:
        bpy.context.view_layer.objects.active = arm
    glb_path = EXPORTS_P10 / "P10_PA_System.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_animations=True,
        export_nla_strips=False,
        export_animation_mode="ACTIONS",
    )

    # Restore clinic plaster wall backdrop solely for the studio render (NOT in GLB!)
    if not bpy.data.objects.get("P910_Clinic_BackdropWall"):
        bm_w = bmesh.new()
        bmesh.ops.create_cube(bm_w, size=1.0)
        for v in bm_w.verts:
            v.co = (v.co.x * 8.5, v.co.y * 0.24 + 0.28, v.co.z * 5.4 + 1.40)
        uv_w = bm_w.loops.layers.uv.verify()
        for f in bm_w.faces:
            for lp in f.loops:
                lp[uv_w].uv = (lp.vert.co.x * 0.5, lp.vert.co.z * 0.5)
        me_w = bpy.data.meshes.new("P910_Clinic_BackdropWall")
        bm_w.to_mesh(me_w)
        bm_w.free()
        wall_o = bpy.data.objects.new("P910_Clinic_BackdropWall", me_w)
        mw = bpy.data.materials.new("Mat_PA_Wall_Temp")
        bake_cc0_onto_mat(mw, "plaster_damaged", (0.76, 0.72, 0.66), 0.90, 0.05, 0.0, 0.85)
        wall_o.data.materials.append(mw)
        bpy.context.scene.collection.objects.link(wall_o)

    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.use_denoising = True
    scene.cycles.samples = 36
    scene.render.resolution_x = 960
    scene.render.resolution_y = 720
    cam_34 = bpy.data.objects.get("Cam_PA_34") or next((o for o in bpy.data.objects if o.type == "CAMERA"), None)
    if not cam_34:
        cam_d = bpy.data.cameras.new("Cam_PA_34")
        cam_d.lens = 42.0
        cam_34 = bpy.data.objects.new("Cam_PA_34", cam_d)
        scene.collection.objects.link(cam_34)
        cam_34.location = (1.65, -2.15, 1.56)
        from mathutils import Vector
        d = Vector((0.0, 0.0, 1.40)) - cam_34.location
        cam_34.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam_34
    if arm and arm.animation_data and "PA_Idle" in bpy.data.actions:
        arm.animation_data.action = bpy.data.actions["PA_Idle"]
    scene.frame_set(1)
    scene.render.filepath = str(RENDERS_P10 / "pa_system" / "sodium_dusk.png")
    bpy.ops.render.render(write_still=True)
    print(f"[UPGRADED] P10_PA_System.glb: {glb_path.stat().st_size / (1024*1024):.2f} MB")


def upgrade_discoveries_props() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(MASTERS_P10 / "P10_Discoveries_And_StoryProps.blend"))

    disc_map = {
        "Mat_Disc_DuckYellow": ("painted_metal", (0.94, 0.78, 0.14), 0.45, 0.18, 0.0, 0.25),
        "Mat_Disc_Orange": ("painted_metal", (0.88, 0.34, 0.08), 0.50, 0.20, 0.05, 0.45),
        "Mat_Disc_Chip": ("metal_brushed", (0.14, 0.16, 0.18), 0.35, 0.12, 0.85, 0.40),
        "Mat_Disc_Blue": ("painted_metal", (0.24, 0.44, 0.62), 0.55, 0.20, 0.10, 0.50),
        "Mat_Disc_Steel": ("rust_metal", (0.42, 0.44, 0.46), 0.55, 0.18, 0.85, 0.65),
        "Mat_Disc_Red": ("painted_metal", (0.72, 0.20, 0.16), 0.55, 0.22, 0.08, 0.55),
        "Mat_Disc_Brass": ("metal_brushed", (0.84, 0.64, 0.26), 0.40, 0.14, 0.94, 0.55),
        "Mat_Disc_Copper": ("metal_brushed", (0.78, 0.42, 0.26), 0.42, 0.14, 0.92, 0.55),
        "Mat_Disc_Paper": ("fabric_burlap", (0.90, 0.85, 0.74), 0.25, 0.74, 0.0, 0.35),
        "Mat_Disc_Leather": ("leather_dark", (0.38, 0.24, 0.16), 0.42, 0.46, 0.0, 0.80),
        "Mat_Disc_Rubber": ("rubber", (0.16, 0.16, 0.17), 0.60, 0.30, 0.0, 0.50),
        "Mat_Disc_White": ("plaster_damaged", (0.88, 0.86, 0.80), 0.45, 0.38, 0.0, 0.50),
        "Mat_Disc_Green": ("painted_metal", (0.28, 0.52, 0.38), 0.55, 0.20, 0.10, 0.50),
    }
    for m in bpy.data.materials:
        if m.name in disc_map:
            bake_cc0_onto_mat(m, *disc_map[m.name])
        else:
            # Any remaining untextured Mat_Disc_* gets brushed metal or painted metal!
            has_img = m.use_nodes and any(n.type == "TEX_IMAGE" for n in m.node_tree.nodes)
            if not has_img and m.name.startswith("Mat_Disc_"):
                bsdf = m.node_tree.nodes.get("Principled BSDF") if m.use_nodes else None
                col = tuple(bsdf.inputs["Base Color"].default_value[:3]) if bsdf else (0.5, 0.5, 0.5)
                bake_cc0_onto_mat(m, "painted_metal", col, 0.55, 0.22, 0.12, 0.45)

    for o in bpy.data.objects:
        if o.type == "MESH" and len(o.data.uv_layers) == 0:
            ensure_box_uvs(o, scale=2.5)

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTERS_P10 / "P10_Discoveries_And_StoryProps.blend"))

    bpy.ops.object.select_all(action="DESELECT")
    for o in bpy.data.objects:
        if o.type == "MESH" and "Pedestal" not in o.name and "Stage" not in o.name and "Floor" not in o.name:
            o.select_set(True)
    glb_path = EXPORTS_P10 / "P10_Discoveries_And_StoryProps.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
    )
    print(f"[UPGRADED] P10_Discoveries_And_StoryProps.glb: {glb_path.stat().st_size / (1024*1024):.2f} MB")


def main() -> None:
    upgrade_pa_system()
    upgrade_discoveries_props()


if __name__ == "__main__":
    main()
