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


def stage(source, target, limit=512):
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
            if max(im.size) > limit:
                im.thumbnail((limit, limit), Image.Resampling.LANCZOS)
                stream = io.BytesIO()
                im.save(stream, format="PNG")
                images[i]["mimeType"] = "image/png"
                data = stream.getvalue()
        binary.extend(bytes(-len(binary) % 4))
        view.update(byteOffset=len(binary), byteLength=len(data))
        binary.extend(data)
    model['buffers'][0]['byteLength'] = len(binary)
    body = chunk(b'JSON', json.dumps(model).encode(), b' ') + chunk(b'BIN\0', binary, b'\0')
    target.write_bytes(struct.pack('<4sII', b'glTF', 2, len(body)+12) + body)


if sys.argv[1:] == ['--free-roam']:
    dest = here.parent / 'free-roam/app'
    world = json.loads((dest / 'world.json').read_text())
    stage(here.parent/'blender/exports/art02_ar30_rigged.glb', dest/'rifle.glb')
    stage(assets/'art17_flare_pistol_rigged.glb', dest/'pistol.glb')
    names = {o['file'] for o in world['objects']}
    names.update(['P8_Tree_Birch.glb', 'P8_Tree_ScotsPine_Hero.glb'])
    sources = {}
    for path in assets.rglob('*.glb'):
        if path.name in names:
            if path.name in sources:
                raise ValueError(f"Ambiguous export {path.name}")
            sources[path.name] = path
    for name in sorted(names):
        stage(sources[name], dest / name)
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
