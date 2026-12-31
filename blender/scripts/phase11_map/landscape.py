"""Terrain construction in world metres. Each tile has a one-metre perimeter."""

import math
import random
import bpy
import numpy as np
from mathutils import noise, Vector


def ground_material(root):
    mat = bpy.data.materials.new("Karst | scanned ground layers")
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    link = nt.links.new

    def node(kind, x, y):
        n = nt.nodes.new("ShaderNode" + kind)
        n.location = (x, y)
        return n

    pos = node("NewGeometry", -1500, 0).outputs["Position"]
    shader = None
    # Later layers override earlier ones through continuous terrain fields.
    for i, (slot, mask, scale) in enumerate(
        [
            ("limestone", None, 3.5),
            ("sand_soil", "Dust", 3),
            ("forest_floor", "Litter", 3),
            ("moss_foliage", "Moss", 2),
            ("mud_soil", "Drainage", 2.5),
            ("concrete_damaged", "Apron", 4),
            ("gravel", "Ballast", 2),
            ("asphalt", "Road", 4),
        ]
    ):
        y = -1050 * i
        uv = node("VectorMath", -1230, y)
        uv.operation = "SCALE"
        link(pos, uv.inputs[0])
        uv.inputs["Scale"].default_value = 1 / scale
        maps = {}
        for j, key in enumerate(("color", "ao", "normal", "roughness")):
            path = root / slot / (key + ".jpg")
            if not path.exists():
                continue
            tex = node("TexImage", -1000, y - 250 * j)
            tex.image = bpy.data.images.load(str(path), check_existing=True)
            if key != "color":
                tex.image.colorspace_settings.name = "Non-Color"
            link(uv.outputs[0], tex.inputs[0])
            maps[key] = tex.outputs[0]
        bs = node("BsdfPrincipled", -180, y)
        bs.label = slot
        col = node("MixRGB", -670, y)
        col.blend_type = "MULTIPLY"
        col.inputs[0].default_value = 0.72
        link(maps["color"], col.inputs[1])
        link(maps.get("ao", maps["roughness"]), col.inputs[2])
        # Macro world-space variation (200m-2km wavelengths) to eliminate repeating polka-dot tiling
        macro_noise = node("TexNoise", -980, y + 180)
        macro_noise.inputs["Scale"].default_value = 0.0035
        macro_noise.inputs["Detail"].default_value = 4.0
        link(pos, macro_noise.inputs["Vector"])
        macro_ramp = node("ValToRGB", -780, y + 180)
        macro_ramp.color_ramp.elements[0].position = 0.25
        macro_ramp.color_ramp.elements[0].color = (0.74, 0.76, 0.70, 1.0)
        macro_ramp.color_ramp.elements[1].position = 0.78
        macro_ramp.color_ramp.elements[1].color = (1.12, 1.10, 1.02, 1.0)
        link(macro_noise.outputs["Fac"], macro_ramp.inputs[0])
        macro_mix = node("MixRGB", -500, y + 120)
        macro_mix.blend_type = "MULTIPLY"
        macro_mix.inputs[0].default_value = 0.55
        link(col.outputs[0], macro_mix.inputs[1])
        link(macro_ramp.outputs["Color"], macro_mix.inputs[2])
        surface = macro_mix.outputs[0]
        if mask in ("Road", "Apron"):
            # Fracture lines broken up by weathering, with intermittent oily patches.
            cracks = node("TexVoronoi", -990, y - 940)
            cracks.feature = "DISTANCE_TO_EDGE"
            cracks.inputs["Scale"].default_value = 1.8
            link(uv.outputs[0], cracks.inputs["Vector"])
            dirt = node("TexNoise", -990, y - 1280)
            dirt.inputs["Scale"].default_value = 2.7
            dirt.inputs["Detail"].default_value = 7
            link(uv.outputs[0], dirt.inputs["Vector"])
            line = node("Math", -690, y - 940)
            line.operation = "LESS_THAN"
            line.inputs[1].default_value = 0.004
            link(cracks.outputs["Distance"], line.inputs[0])
            stain = node("ValToRGB", -670, y - 1190)
            stain.color_ramp.elements[0].position = 0.52
            stain.color_ramp.elements[1].position = 0.69
            link(dirt.outputs[0], stain.inputs[0])
            combined = node("Math", -380, y - 990)
            combined.operation = "MAXIMUM"
            link(line.outputs[0], combined.inputs[0])
            link(stain.outputs[0], combined.inputs[1])
            dark = node("MixRGB", -370, y - 200)
            link(combined.outputs[0], dark.inputs[0])
            link(surface, dark.inputs[1])
            dark.inputs[2].default_value = (0.027, 0.023, 0.021, 1)
            surface = dark.outputs[0]
        link(surface, bs.inputs["Base Color"])
        link(maps["roughness"], bs.inputs["Roughness"])
        normal = node("NormalMap", -700, y - 430)
        normal.space = "OBJECT"
        link(maps["normal"], normal.inputs["Color"])
        bump = node("Bump", -440, y - 450)
        bump.inputs["Distance"].default_value = 0.045
        link(normal.outputs[0], bump.inputs["Normal"])
        # The CC0 sets lack displacement scans. Use AO as a microheight proxy.
        link(maps.get("ao", maps["color"]), bump.inputs["Height"])
        link(bump.outputs[0], bs.inputs["Normal"])
        if shader is None:
            shader = bs.outputs[0]
        else:
            attr = node("Attribute", 200, y + 250)
            attr.attribute_name = mask
            mix = node("MixShader", 420, y)
            link(attr.outputs["Fac"], mix.inputs[0])
            link(shader, mix.inputs[1])
            link(bs.outputs[0], mix.inputs[2])
            shader = mix.outputs[0]
    link(shader, node("OutputMaterial", 740, y).inputs[0])
    return mat


def grid(step):
    # Split boundary edges even on coarse tiles to eliminate T junctions.
    coords = []
    indices = {}

    def index(x, y):
        if (x, y) not in indices:
            indices[x, y] = len(coords)
            coords.append((x, y))
        return indices[x, y]

    faces = []
    for y in range(0, 100, step):
        for x in range(0, 100, step):
            face = []
            for dx, dy, ex, ey, edge in [
                (0, 0, 1, 0, y == 0),
                (step, 0, 0, 1, x + step == 100),
                (step, step, -1, 0, y + step == 100),
                (0, step, 0, -1, x == 0),
            ]:
                for k in range(step if edge else 1):
                    face.append(index(x + dx + k * ex, y + dy + k * ey))
            faces.append(face)
    return np.array(coords, dtype=float).T, faces


def clamp(a):
    return np.clip(a, 0, 1)


def terrain(
    world,
    col,
    width,
    x_min=0,
    y_min=4000,
    y_max=6000,
    sample_fn=None,
    routes_data=None,
    sites_data=None,
    forest_fn=None,
    drainage_fn=None,
    dust_fn=None,
    tile_prefix="Karst",
    material=None,
    point_to_seg_fn=None,
    flatten_sites=True,
    preserve_void_fn=None,
):
    grids = {s: grid(s) for s in (1, 2, 5)}
    if material is None:
        material = ground_material(world.CC0_TEX)
    if sample_fn is None:
        sample_fn = world.sample_elevation
    if point_to_seg_fn is None:
        point_to_seg_fn = world.point_to_seg_dist
    if routes_data is None:
        routes_data = world.ROUTES_DATA
    if sites_data is None:
        sites_data = [
            (x, y, 20 + i % 4 * 3, 16 + i % 3 * 3)
            for i, (x, y, *_) in enumerate(world.ANCHORS.values())
        ]
        sites_data.extend((x, y, 11, 9) for _, x, y in world.homes())
        sites_data.extend((v["east_m"], v["north_m"], 4, 3) for v in world.VEHICLES_DATA)
    segments = []
    for route in routes_data:
        if route["kind"] == "overhead":
            continue
        pts = [(p["east_m"], p["north_m"]) for p in route["points"]]
        for (x, y), (u, v) in zip(pts, pts[1:]):
            segments.append(
                (x, y, u - x, v - y, route["width_m"] / 2, route["kind"] == "road")
            )
    sites = sites_data
    for ox in range(int(x_min), int(width), 100):
        for oy in range(int(y_min), int(y_max), 100):
            cx, cy = ox + 50, oy + 50
            near = min(math.hypot(cx - a, cy - b) for a, b, _, _ in sites)
            routes = [
                r
                for r in segments
                if point_to_seg_fn(cx, cy, r[0], r[1], r[0] + r[2], r[1] + r[3]) < 90
            ]
            step = 1 if routes or near < 150 else 2 if near < 350 else 5
            (u, v), faces = grids[step]
            x, y = u + ox, v + oy
            # Sample the regional relief separately from local erosion.
            base = np.array(
                [
                    [sample_fn(ox + a, oy + b) for a in range(0, 101, 10)]
                    for b in range(0, 101, 10)
                ]
            )
            i = np.minimum((u / 10).astype(int), 9)
            j = np.minimum((v / 10).astype(int), 9)
            tx, ty = u / 10 - i, v / 10 - j
            z = (1 - ty) * ((1 - tx) * base[j, i] + tx * base[j, i + 1]) + ty * (
                (1 - tx) * base[j + 1, i] + tx * base[j + 1, i + 1]
            )
            grain = np.sin(x * 0.83 + y * 0.62) * np.cos(y * 0.95 - x * 0.28)
            ripple = np.sin(0.16 * x + 0.24 * y) + np.cos(0.19 * y - 0.14 * x)
            patch = (
                np.cos(0.025 * x + 0.051 * y)
                + np.sin(0.073 * x - 0.038 * y)
                + ripple * 0.35
            )
            dist = np.full_like(x, 100)
            asphalt = np.zeros_like(x)
            tyre = np.zeros_like(x)
            for a, b, dx, dy, r, road in routes:
                t = clamp(((x - a) * dx + (y - b) * dy) / max(dx * dx + dy * dy, 1e-9))
                d = np.hypot(x - a - t * dx, y - b - t * dy)
                dist = np.minimum(dist, d - r)
                if road:
                    asphalt = np.maximum(asphalt, clamp(r - d + 0.42 + 0.22 * grain))
                if r > 1.4:
                    tyre = np.maximum(tyre, clamp(1 - abs(d - 0.95) * 1.8))
            yard = np.zeros_like(x)
            for a, b, w, h in sites:
                if abs(cx - a) > 90 or abs(cy - b) > 90:
                    continue
                edge = np.maximum(abs(x - a + 0.18 * (y - b)) - w, abs(y - b) - h)
                flat = clamp(1 - edge / 6)
                if flatten_sites:
                    z = z * (1 - flat) + sample_fn(a, b) * flat
                yard = np.maximum(
                    yard, clamp(0.65 - edge * 0.4 + ripple * 0.25 + grain * 0.3)
                )
            ditch = clamp(1 - abs(dist - 1.65 + 0.24 * ripple) * 0.83)
            wear = clamp(0.65 - dist + 0.35 * ripple)
            pits = clamp((grain - 0.66) * 3) * wear
            void_mask = (
                preserve_void_fn(x, y, z)
                if preserve_void_fn is not None
                else np.ones_like(x)
            )
            z += (
                (0.13 * ripple + 0.06 * grain + 0.26 * patch)
                * clamp(dist / 6)
                * (1 - yard)
                * void_mask
            )
            z -= (0.24 * ditch + 0.055 * tyre + 0.11 * pits) * (1 - yard) * void_mask
            woods = (
                forest_fn(x, y, z, patch)
                if forest_fn is not None
                else clamp((x - 1850) / 300 + 0.13 * patch)
            )
            extra_drain = drainage_fn(x, y, z, patch) if drainage_fn is not None else 0.0
            extra_dust = dust_fn(x, y, z, patch) if dust_fn is not None else 0.0
            masks = dict(
                Dust=clamp(0.45 + 0.32 * patch + extra_dust),
                Litter=woods,
                Moss=woods * clamp(0.33 + 0.45 * patch),
                Drainage=clamp(
                    ditch + 0.6 * pits + woods * clamp(-patch - 0.9) + extra_drain
                ),
                Apron=yard,
                Ballast=clamp(wear + 0.55 * yard + 0.33 * tyre + 0.23 * grain * yard),
                Road=asphalt * (1 - 0.8 * pits - 0.28 * tyre),
            )
            me = bpy.data.meshes.new(f"{tile_prefix}_{ox}_{oy}_{step}m")
            me.from_pydata(np.column_stack((x, y, z)).tolist(), [], faces)
            for name, values in masks.items():
                attr = me.attributes.new(name, "FLOAT", "POINT")
                attr.data.foreach_set("value", values.astype("f"))
            me.materials.append(material)
            me.polygons.foreach_set("use_smooth", np.ones(len(faces), dtype=bool))
            obj = bpy.data.objects.new(me.name, me)
            col.objects.link(obj)


def mountains(world, col, width, x_min=0, y_min=4000, y_max=6000, name_prefix="Slate", base_z=65):
    cx = (x_min + width) / 2
    cy = (y_min + y_max) / 2
    span_x = (width - x_min) * 0.72
    span_y = (y_max - y_min) * 0.725
    for layer in range(3):
        mat = world.make_mat(
            f"{name_prefix} {layer}",
            (0.10 + 0.04 * layer, 0.14 + 0.04 * layer, 0.17 + 0.05 * layer, 1),
        )
        verts = []
        faces = []
        for j in range(41):
            for k in range(512):
                a = k * math.tau / 512
                r = 400 + layer * 780 + j * 36
                x = cx + (span_x + r) * math.cos(a)
                y = cy + (span_y + r) * math.sin(a)
                n = noise.ridged_multi_fractal(
                    Vector((x / 530, y / 530, layer + 0.5)), 1, 2, 6, 1, 2
                )
                verts.append(
                    (
                        x,
                        y,
                        base_z + math.sin(math.pi * j / 40) * (190 + layer * 145 + 265 * n),
                    )
                )
                if j:
                    p = j * 512 + k
                    q = j * 512 + (k + 1) % 512
                    faces.append((p - 512, p, q, q - 512))
        me = bpy.data.meshes.new(mat.name)
        me.from_pydata(verts, [], faces)
        if faces:
            me.polygons.foreach_set("use_smooth", np.ones(len(faces), dtype=bool))
        me.update()
        me.materials.append(mat)
        col.objects.link(bpy.data.objects.new(me.name, me))


def foliage(world, key):
    from blender.pipeline.p78_materials import make_alpha_foliage_mat

    mat = make_alpha_foliage_mat(key, world.CC0_TEX.parent / "phase08" / (key + ".png"))
    mesh = bpy.data.meshes.new(key)
    verts = []
    for a in (0, math.pi / 3, 2 * math.pi / 3):
        for sign, z in ((-1, 0), (1, 0), (1, 1), (-1, 1)):
            verts.append((sign * 0.6 * math.cos(a), sign * 0.6 * math.sin(a), z))
    mesh.from_pydata(verts, [], [tuple(range(i, i + 4)) for i in (0, 4, 8)])
    uv = mesh.uv_layers.new()
    for i, loop in enumerate(uv.data):
        loop.uv = ((0, 0), (1, 0), (1, 1), (0, 1))[i % 4]
    mesh.materials.append(mat)
    return mesh


def forest_debris(world):
    """Small linked root fans, needles and curled litter around near trunks."""
    rng = random.Random(84)
    verts, faces, slots = [], [], []
    for arm in range(5):
        a = arm * math.tau / 5
        for k in range(7):
            radius = 0.12 * (1 - k / 7)
            bend = a + 0.17 * math.sin(k + arm)
            x, y = 0.25 * k * math.cos(bend), 0.25 * k * math.sin(bend)
            for j in range(5):
                theta = math.tau * j / 5
                verts.append(
                    (
                        x - radius * math.sin(bend) * math.cos(theta),
                        y + radius * math.cos(bend) * math.cos(theta),
                        radius * (0.32 + math.sin(theta)) - 0.012 * k,
                    )
                )
                if k:
                    idx = len(verts) - 1
                    nxt = idx + 1 if j < 4 else idx - 4
                    faces.append((idx - 5, nxt - 5, nxt, idx))
                    slots.append(0)
    for k in range(90):
        a = rng.random() * math.tau
        r = rng.uniform(0.18, 1.45)
        x, y = r * math.sin(a), r * math.cos(a)
        a = rng.random() * math.tau
        length, width = (0.09, 0.003) if k % 3 else (0.06, 0.032)
        for u, v, z in [(-1, 0, 0.01), (0, 1, 0.022), (1, 0, 0.014), (0, -1, 0.007)]:
            verts.append(
                (
                    x + length * u * math.cos(a) - width * v * math.sin(a),
                    y + length * u * math.sin(a) + width * v * math.cos(a),
                    z,
                )
            )
        faces.append(tuple(range(len(verts) - 4, len(verts))))
        slots.append(1 + k % 2)
    mesh = bpy.data.meshes.new("Understory_Roots_Leaf_Litter")
    mesh.from_pydata(verts, [], faces)
    for name, color in [
        ("Root", (0.09, 0.055, 0.029, 1)),
        ("Ochre", (0.23, 0.12, 0.036, 1)),
        ("Needle", (0.12, 0.085, 0.032, 1)),
    ]:
        mesh.materials.append(world.make_mat(name, color))
    for poly, index in zip(mesh.polygons, slots):
        poly.material_index = index
    return mesh


def scatter(
    world,
    tiles,
    col,
    forest_fn=None,
    exclude_fn=None,
    route_dist_fn=None,
    anchor_filter=None,
    tile_prefix="Karst",
    seed=2026,
    dense_samples=(220, 75),
    coarse_samples=(75, 23),
    return_counts=False,
):
    litter = forest_debris(world)
    rng = random.Random(seed)
    pine, birch = [
        world.import_glb_mesh(world.EXPORTS / "phase08_nature" / (name + ".glb"), name)
        for name in ("P8_Tree_ScotsPine_Hero", "P8_Tree_Birch")
    ]
    snag_paths = sorted(
        (world.EXPORTS / "phase12_ab_assets" / "district_b").glob("PROP_B_DeadSnag*.glb")
    )
    if snag_paths:
        snag = world.import_glb_mesh(snag_paths[0], "Deadwood")
    elif hasattr(world, "authored"):
        snag = world.import_glb_mesh(
            world.authored("district_b/PROP_B_DeadSnag*"), "Deadwood"
        )
    else:
        snag = pine
    rocks = world.import_split_karst_boulders(
        world.EXPORTS / "phase08_nature/P8_Karst_Rocks.glb"
    )
    cards = [
        foliage(world, key)
        for key in (
            "grass_clump_dry",
            "grass_clump_meadow",
            "fern_frond",
            "shrub_spray",
        )
    ]
    # Retain a lighter linked canopy for distant tiles.
    tmp = bpy.data.objects.new("Simplify", pine)
    col.objects.link(tmp)
    tmp.modifiers.new("Distant", "DECIMATE").ratio = 0.22
    far = bpy.data.meshes.new_from_object(
        tmp.evaluated_get(bpy.context.evaluated_depsgraph_get())
    )
    bpy.data.objects.remove(tmp, do_unlink=True)
    bpy.context.view_layer.update()
    batches = {}
    stats = {
        "canopy": 0,
        "saplings": 0,
        "snags": 0,
        "understory": 0,
        "rocks": 0,
        "debris": 0,
    }
    prefix = tile_prefix + "_"
    for obj in tiles.objects:
        if not obj.name.startswith(prefix):
            continue
        parts = obj.name.split("_")
        a, b, step = parts[-3], parts[-2], parts[-1]
        tile_forest = (
            forest_fn(int(a) + 50, int(b) + 50)
            if forest_fn is not None
            else (int(a) >= 2000)
        )
        n_samples = (
            (dense_samples[0] if tile_forest else dense_samples[1])
            if step == "1m"
            else (coarse_samples[0] if tile_forest else coarse_samples[1])
        )
        for _ in range(n_samples):
            x, y = int(a) + 100 * rng.random(), int(b) + 100 * rng.random()
            if exclude_fn is not None and exclude_fn(x, y):
                continue
            ok, hit, n, idx = obj.ray_cast((x, y, 800), (0, 0, -1))
            if not ok or n.z < 0.78:
                continue
            mesh = obj.data
            corner = mesh.polygons[idx].vertices[0]
            if mesh.attributes["Road"].data[corner].value > 0.1:
                continue
            apron = mesh.attributes["Apron"].data[corner].value
            shoulder = mesh.attributes["Ballast"].data[corner].value
            if apron > 0.86 or shoulder > 0.88:
                continue
            if apron + shoulder > 0.15 and rocks:
                proto, r, h = rng.choice(rocks)
                for _ in range(7):
                    size = rng.choice((0.035, 0.07, 0.14)) / r
                    key = (proto, size, 0, rng.randrange(6))
                    batches.setdefault(key, []).append(
                        (
                            x + rng.uniform(-0.4, 0.4),
                            y + rng.uniform(-0.4, 0.4),
                            hit.z - h * size * 0.21,
                        )
                    )
                    stats["rocks"] += 1
                continue
            shade = (
                0.5 + 0.23 * math.sin(x * 0.08) + 0.2 * math.cos(y * 0.13) - 0.25 * n.y
            )
            wet = shade + (220 - hit.z) / 220
            roll = rng.random()
            tilt = 0
            if roll < (0.62 if tile_forest else 0.32) and shade > 0.24:
                rdist = (
                    route_dist_fn(x, y)
                    if route_dist_fn is not None
                    else world.min_route_dist(x, y)
                )
                if rdist < 3:
                    continue
                proto = far if step == "5m" else pine
                is_snag = False
                if rng.random() < 0.16:
                    proto = birch
                if rng.random() < 0.09:
                    proto = snag
                    is_snag = True
                scale = rng.choice((0.35, 0.65, 0.95, 1.2))
                if is_snag:
                    stats["snags"] += 1
                elif scale < 0.5:
                    stats["saplings"] += 1
                else:
                    stats["canopy"] += 1
                if step == "1m" and n.z > 0.995:
                    batches.setdefault((litter, scale, 0, int(x) % 6), []).append(
                        tuple(hit)
                    )
                    stats["debris"] += 1
            elif roll > 0.83 and rocks:
                proto, r, h = rng.choice(rocks)
                scale = rng.choice((0.15, 0.45, 1.3)) / r
                hit.z -= h * scale * 0.24
                stats["rocks"] += 1
            elif roll > 0.78:
                proto = snag
                tilt = math.pi / 2
                scale = 0.3
                stats["snags"] += 1
            else:
                proto = rng.choice(cards[1:] if wet > 0.55 else cards[:2])
                scale = rng.choice((0.3, 0.55, 0.95))
                stats["understory"] += 1
            key = (proto, scale, tilt, rng.randrange(6))
            batches.setdefault(key, []).append(tuple(hit))
    # Local clusters of loose scree and weeds around site equipment.
    for aid, (ax, ay, az, *_) in world.ANCHORS.items():
        if anchor_filter is not None:
            if not anchor_filter(aid, ax, ay) or not rocks:
                continue
        elif ax >= world.X_MAX or not rocks:
            continue
        for _ in range(110):
            a = rng.random() * math.tau
            radius = rng.uniform(11, 23)
            x, y = ax + radius * math.cos(a), ay + radius * math.sin(a)
            if exclude_fn is not None and exclude_fn(x, y):
                continue
            rdist = (
                route_dist_fn(x, y)
                if route_dist_fn is not None
                else world.min_route_dist(x, y)
            )
            if rdist < 0.6:
                continue
            proto, r, h = rng.choice(rocks)
            for _ in range(8):
                size = rng.choice((0.04, 0.09, 0.16)) / r
                key = (proto, size, 0, rng.randrange(6))
                batches.setdefault(key, []).append(
                    (
                        x + rng.gauss(0, 0.45),
                        y + rng.gauss(0, 0.4),
                        az - h * size * 0.18,
                    )
                )
                stats["rocks"] += 1
            batches.setdefault((cards[0], 0.29, 0, rng.randrange(6)), []).append(
                (x, y, az - 0.015)
            )
            stats["understory"] += 1
    for (mesh, size, tilt, angle), points in batches.items():
        cloud = bpy.data.meshes.new("Locations")
        cloud.from_pydata(points, [], [])
        parent = bpy.data.objects.new(mesh.name + "_scatter", cloud)
        col.objects.link(parent)
        parent.instance_type = "VERTS"
        parent.show_instancer_for_render = False
        parent.show_instancer_for_viewport = False
        child = world.place_mesh(mesh.name, mesh, 0, 0, 0, col, angle * 1.04, size)
        child.rotation_euler.x = tilt
        child.parent = parent
    total = sum(map(len, batches.values()))
    print("Instances", total, stats, flush=True)
    if return_counts:
        return total, stats
    return total
