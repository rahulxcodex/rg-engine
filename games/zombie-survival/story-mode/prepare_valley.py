"""Stage local web GLBs. Limit decoded texture memory without touching source models."""
import csv
import io
import json
import struct
import sys
from pathlib import Path

from PIL import Image

here = Path(__file__).resolve().parent
assets = here.parents[2] / "blender/exports"
out = here / "pkg"
out.mkdir(exist_ok=True)


def chunk(tag, data, pad):
    data += pad * (-len(data) % 4)
    return struct.pack("<I", len(data)) + tag + data


def stage(source, target, limit=512, prefer_jpeg=False, jpeg_quality=88):
    raw = source.read_bytes()
    if raw[:4] != b'glTF':
        raise ValueError(f"Run git lfs pull for {source}")
    size, = struct.unpack_from("<I", raw, 12)
    model = json.loads(raw[20:20+size])
    buf = memoryview(raw)[28+size:]
    images = {image["bufferView"]: image for image in model.get("images", [])}
    binary = bytearray()
    for i, view in enumerate(model["bufferViews"]):
        start = view.get("byteOffset", 0)
        data = buf[start:start+view["byteLength"]]
        if i in images:
            im = Image.open(io.BytesIO(data))
            resized = False
            if max(im.size) > limit:
                im.thumbnail((limit, limit), Image.Resampling.LANCZOS)
                resized = True
            has_alpha = im.mode in ("RGBA", "LA") or (im.mode == "P" and "transparency" in im.info)
            if has_alpha:
                # Only keep alpha channel if any pixel is actually transparent
                alpha_min = im.convert("RGBA").getchannel("A").getextrema()[0]
                if alpha_min == 255:
                    has_alpha = False
            if prefer_jpeg and not has_alpha and (resized or images[i].get("mimeType") == "image/png" or len(data) > 120_000):
                stream = io.BytesIO()
                rgb = im.convert("RGB")
                rgb.save(stream, format="JPEG", quality=jpeg_quality, optimize=True)
                images[i]["mimeType"] = "image/jpeg"
                data = stream.getvalue()
            elif resized:
                stream = io.BytesIO()
                im.save(stream, format="PNG", optimize=True)
                images[i]["mimeType"] = "image/png"
                data = stream.getvalue()
        binary.extend(bytes(-len(binary) % 4))
        view.update(byteOffset=len(binary), byteLength=len(data))
        binary.extend(data)
    model['buffers'][0]['byteLength'] = len(binary)
    body = chunk(b'JSON', json.dumps(model).encode(), b' ') + chunk(b'BIN\0', binary, b'\0')
    target.write_bytes(struct.pack('<4sII', b'glTF', 2, len(body)+12) + body)


if sys.argv[1:] == ['--free-roam']:
    import os
    from concurrent.futures import ThreadPoolExecutor

    dest = here.parent / 'free-roam/app'
    dest.mkdir(parents=True, exist_ok=True)
    tex_limit = int(os.environ.get('KARST_TEX_LIMIT', '1024'))
    hero_limit = int(os.environ.get('KARST_HERO_TEX_LIMIT', '1536'))
    force = os.environ.get('KARST_FORCE_RESTAGE', '0') == '1'
    script_mtime = Path(__file__).stat().st_mtime

    world = json.loads((dest / 'world.json').read_text())
    jobs = [
        (here.parent/'blender/exports/art02_ar30_rigged.glb', dest/'rifle.glb', hero_limit),
        (assets/'art17_flare_pistol_rigged.glb', dest/'pistol.glb', hero_limit),
    ]
    names = {o['file'] for o in world['objects']}
    names.update([
        'P8_Tree_Birch.glb',
        'P8_Tree_ScotsPine_Hero.glb',
        'P8_Karst_Rocks.glb',
        'PROP_B_DeadSnag_R09_Bark.glb',
        'P9_Water_Systems.glb',
    ])
    for ea in world.get('extra_assets', []):
        names.add(ea['file'])
    sources = {}
    for path in assets.rglob('*.glb'):
        if path.name in names:
            if path.name in sources:
                raise ValueError(f"Ambiguous export {path.name}")
            sources[path.name] = path
    hero_prefixes = ('ART09_', 'BLDG_A1_', 'BLDG_A4_', 'BLDG_C1_', 'BLDG_D1_', 'BLDG_L2_', 'p6_art10_')
    for name in sorted(names):
        if name not in sources:
            raise FileNotFoundError(f"Missing source GLB for {name}")
        lim = hero_limit if name.startswith(hero_prefixes) else tex_limit
        jobs.append((sources[name], dest / name, lim))

    def run_job(job):
        src, dst, lim = job
        if not force and dst.exists() and dst.stat().st_mtime >= max(src.stat().st_mtime, script_mtime):
            return False
        stage(src, dst, limit=lim, prefer_jpeg=True, jpeg_quality=88)
        return True

    with ThreadPoolExecutor(max_workers=min(4, os.cpu_count() or 2)) as pool:
        results = list(pool.map(run_job, jobs))
    print(f"Staged {sum(results)}/{len(jobs)} GLBs (limit={tex_limit}, hero={hero_limit}, jpeg_q=88)")
    sys.exit(0)


if sys.argv[1:] == ['--infected-arena']:
    rigs = sorted(assets.glob('p5_inf[0-9][0-9]_*.glb'))
    if len(rigs) != 10:
        raise ValueError("Expected ten P5 infected rigs")
    for rig in rigs:
        stage(rig, out / rig.name)
    sys.exit(0)


rifle = here.parent/'blender/exports/art02_ar30_rigged.glb'
if not (out/'rifle.glb').exists() or (out/'rifle.glb').stat().st_mtime < max(rifle.stat().st_mtime, Path(__file__).stat().st_mtime):
    stage(rifle, out/'rifle.glb')

# Keep the small proxy available while the first-person maps stream.
hero = out / 'rifle-hero.glb'
if not hero.exists() or hero.stat().st_mtime < max(rifle.stat().st_mtime, Path(__file__).stat().st_mtime):
    stage(rifle, hero, limit=2048)

for name, path in {
    'walker': 'p5_inf01_walker',
    'clinic': 'phase07_buildings/ART09_I1_WestRoad_Clinic',
    'cottage': 'phase07_buildings/ART11_I4_Deni_Cottage',
    'relay': 'phase07_buildings/BLDG_D4_Master_relay',
    'pine': 'phase08_nature/P8_Tree_ScotsPine_Hero',
    'birch': 'phase08_nature/P8_Tree_Birch',
    'rocks': 'phase08_nature/P8_Karst_Rocks',
    'hatchback': 'p6_art10_west_road_hatchback',
    'van': 'p6_art20_utility_van',
    'pickup': 'p6_art20_service_pickup',
}.items():
    src, dst = assets/(path+'.glb'), out/(name+'.glb')
    if not dst.exists() or dst.stat().st_mtime < max(src.stat().st_mtime, Path(__file__).stat().st_mtime):
        stage(src, dst)

with (here/'plan/master/Critical-path.csv').open(encoding='utf8') as source:
    routes = list(csv.DictReader(source))
assert len(routes) == 40
(out/'routes.json').write_text(json.dumps(routes), encoding='utf8')

for surface in ('forest_floor', 'asphalt', 'gravel'):
    path = assets.parent/'textures/cc0'/surface/'color.jpg'
    (out/(surface+'.jpg')).write_bytes(path.read_bytes())

for name in ('pack', 'ring', 'shot', 'metal', 'reload', 'growl', 'grit'):
    (out / (name+'.wav')).write_bytes((here.parent/'art/deadzone'/(name+'.wav')).read_bytes())

# B061 is separate from the legacy Deadzone effects.
for name in ('breath_brisk', 'breath_exhausted', 'pain_breath', 'cold', 'cough', 'dive', 'surface'):
    source = here / 'assets/audio/second-bell/masters' / (name + '.wav')
    (out / source.name).write_bytes(source.read_bytes())

# District assets are streamed on approach, outside the opening load.
for source in [
    *(assets / ('p6_art21_' + name + '.glb') for name in (
        'grounded_tug', 'pontoon_mooring', 'rail_coach', 'rail_crossing_signals',
        'rail_service_cart', 'rowable_skiff')),
    assets / 'phase02_hands/FPSArms_V1_OliveField.glb',
]:
    target = out / source.name
    if not target.exists() or source.stat().st_mtime > target.stat().st_mtime:
        stage(source, target, limit=256)
for source in sorted((here.parent / 'blender/exports/second_bell_phase1').glob('ic6[234]_*.glb')):
    (out / source.name).write_bytes(source.read_bytes())

# Stream named characters separately. Never bake the source lineup transforms into world positions.
for source in sorted((assets / 'phase04').glob('P4_*.glb')):
    target = out / source.name
    if not target.exists() or source.stat().st_mtime > target.stat().st_mtime:
        stage(source, target, limit=512)
