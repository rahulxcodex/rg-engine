"""Stage local web GLBs. Limit decoded texture memory without touching source models."""
import csv
import io
import json
import struct
import wave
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
    for mat in model.get("materials", []):
        pbr = mat.get("pbrMetallicRoughness")
        if isinstance(pbr, dict):
            for key in ("roughnessFactor", "metallicFactor"):
                val = pbr.get(key)
                if isinstance(val, (int, float)) and not (0.0 <= val <= 1.0):
                    pbr[key] = max(0.0, min(1.0, float(val)))
    model['buffers'][0]['byteLength'] = len(binary)
    body = chunk(b'JSON', json.dumps(model).encode(), b' ') + chunk(b'BIN\0', binary, b'\0')
    target.write_bytes(struct.pack('<4sII', b'glTF', 2, len(body)+12) + body)


if '--free-roam' in sys.argv[1:]:
    import os
    from concurrent.futures import ThreadPoolExecutor

    dest = here.parent / 'free-roam/app'
    dest.mkdir(parents=True, exist_ok=True)
    tex_limit = int(os.environ.get('KARST_TEX_LIMIT', '512'))
    hero_limit = int(os.environ.get('KARST_HERO_TEX_LIMIT', '1024'))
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
    hero_prefixes = ('ART09_', 'BLDG_A1_', 'BLDG_A4_', 'BLDG_C1_', 'BLDG_D1_', 'BLDG_L2_')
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


if '--infected-arena' in sys.argv[1:]:
    rigs = sorted(assets.glob('p5_inf[0-9][0-9]_*.glb'))
    if len(rigs) != 10:
        raise ValueError("Expected ten P5 infected rigs")
    for rig in rigs:
        stage(rig, out / rig.name)
    sys.exit(0)


rifle = here.parent/'blender/exports/art02_ar30_rigged.glb'
if not (out/'rifle.glb').exists() or (out/'rifle.glb').stat().st_mtime < max(rifle.stat().st_mtime, Path(__file__).stat().st_mtime):
    stage(rifle, out/'rifle.glb', limit=1024)

for item, model in {
    'IC05': 'phase03/P3_FragGrenade',
    'IC06': 'phase03/P3_SmokeGrenade',
    'IC07': 'phase03/P3_StunGrenade',
    'IC34': 'phase03/P3_TinDecoy',
    'IC52': 'phase03/P3_GlassBottle',
    'IC53': 'phase13_cde_assets/equipment/IC53_Chalk_Pouch',
    'IC54': 'phase03/P3_RoadFlare',
    'IC55': 'phase14_fgh_assets/equipment/IC55_Paint_Pot',
}.items():
    stage(assets/(model+'.glb'), out/(item+'.glb'), limit=256)

# Other equipped models are fetched only when selected in the field.
for source in [
    here.parent/'blender/exports/art03_s8_breacher_rigged.glb',
    here.parent/'blender/exports/art04_p15_sidearm_rigged.glb',
    *(assets / f'art17_{name}_rigged.glb' for name in
      ('service_rifle', 'coil_carbine', 'rescue_bow', 'flare_pistol')),
]:
    target = out / source.name
    if not target.exists() or source.stat().st_mtime > target.stat().st_mtime:
        stage(source, target, limit=1024)

# Keep the small proxy available while the first-person maps stream.
hero = out / 'rifle-hero.glb'
if not hero.exists() or hero.stat().st_mtime < max(rifle.stat().st_mtime, Path(__file__).stat().st_mtime):
    stage(rifle, hero, limit=2048)

for name, path in {
    'walker': 'p5_inf01_walker',
    'deer': 'phase08_nature/ANIM_ValleyDeer_B04',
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
    # Limit the additional GPU working set to ~8 MiB including mipmaps.
    for channel in ('normal', 'roughness'):
        with Image.open(path.with_name(channel + '.jpg')) as image:
            image.thumbnail((512, 512), Image.Resampling.LANCZOS)
            image.save(out / f'{surface}_{channel}.jpg', quality=91, subsampling=0)

for name in ('pack-v1.glb', 'medkit-v1.glb'):
    (out/name).write_bytes((here.parent/'web/outbreak/assets'/name).read_bytes())

for name in ('pack', 'ring', 'shot', 'metal', 'reload', 'growl', 'grit',
             'wind', 'room', 'hiss'):
    (out / (name+'.wav')).write_bytes((here.parent/'art/deadzone'/(name+'.wav')).read_bytes())

# Deadzone stores four equal takes per surface. Stage individual HTML Audio clips.
for surface in ('asphalt', 'tile', 'gravel'):
    with wave.open(str(here.parent/'art/deadzone'/(surface+'.wav')), 'rb') as source:
        for take in range(4):
            with wave.open(str(out/f'{surface}-{take}.wav'), 'wb') as clip:
                clip.setparams(source.getparams())
                clip.writeframes(source.readframes(source.getnframes() // 4))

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
for source in sorted((here.parent / 'blender/exports/second_bell_phase1').glob('ic6[12345]_*.glb')):
    raw = source.read_bytes()
    if raw[:4] != b'glTF':
        raise ValueError(f"Unresolved LFS pointer or invalid GLB: {source}")
    (out / source.name).write_bytes(raw)

# Stream named characters separately. Never bake the source lineup transforms into world positions.
for source in sorted((assets / 'phase04').glob('P4_*.glb')):
    target = out / source.name
    if not target.exists() or source.stat().st_mtime > target.stat().st_mtime:
        stage(source, target, limit=512)


def generate_crown_atlas_fallback(target: Path):
    """Generate a deterministic 256x128 RGBA pine/birch crown atlas when Blender bake isn't present."""
    from PIL import ImageDraw
    W, H = 256, 128
    img = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    # Deterministic LCG
    state = 1337
    def rnd():
        nonlocal state
        state = (state * 1664525 + 1013904223) & 0xFFFFFFFF
        return state / 4294967296.0
    # Left half: Scots pine
    draw.rectangle([60, 48, 67, 127], fill=(92, 65, 45, 255))
    for cx, cy, rx, ry in [(64, 26, 18, 12), (46, 42, 16, 11), (82, 42, 16, 11), (64, 52, 22, 13), (50, 62, 18, 10), (78, 62, 18, 10)]:
        for _ in range(18):
            x = cx + (rnd() * 2 - 1) * rx
            y = cy + (rnd() * 2 - 1) * ry
            r = 4 + rnd() * 6
            s = 0.78 + (1 - y / 96) * 0.28
            draw.ellipse([x - r, y - r * 0.7, x + r, y + r * 0.7], fill=(int(48 * s), int(78 * s), int(46 * s), 255))
    # Right half: silver birch
    draw.rectangle([189, 58, 194, 127], fill=(212, 206, 194, 255))
    for y in range(66, 124, 9):
        draw.rectangle([189, y, 193, y + 2], fill=(54, 50, 45, 255))
    for cx, cy, rx, ry in [(192, 34, 20, 16), (174, 48, 14, 13), (210, 48, 14, 13), (186, 62, 16, 12), (200, 62, 16, 12)]:
        for _ in range(20):
            x = cx + (rnd() * 2 - 1) * rx
            y = cy + (rnd() * 2 - 1) * ry
            r = 3.5 + rnd() * 5.5
            s = 0.8 + (1 - y / 96) * 0.25
            draw.ellipse([x - r, y - r, x + r, y + r], fill=(int(92 * s), int(124 * s), int(62 * s), 255))
    img.save(target, format='PNG', optimize=True)


crown_atlas = out / 'crown-atlas.png'
if not crown_atlas.exists():
    generate_crown_atlas_fallback(crown_atlas)


def stage_basis_transcoder():
    """Stage local Three.js Basis transcoder JS/WASM into pkg/basis/ for offline KTX2 support."""
    import shutil
    basis_src = here / 'node_modules/three/examples/jsm/libs/basis'
    if not basis_src.exists():
        print(f'Basis transcoder source not found at {basis_src}')
        return False
    basis_dst = out / 'basis'
    basis_dst.mkdir(exist_ok=True)
    staged = 0
    for fname in ('basis_transcoder.js', 'basis_transcoder.wasm'):
        src = basis_src / fname
        if src.exists():
            shutil.copy2(src, basis_dst / fname)
            staged += 1
    print(f'Staged {staged} Basis transcoder file(s) into {basis_dst}.')
    return staged == 2


def maybe_compress_ktx2():
    """Optional post-staging KTX2 pass via glTF Transform / KTX-Software when installed.

    Writes compressed copies to pkg/ktx2/ so uncompressed fallback GLBs stay intact.
    Uses ETC1S for opaque albedo (baseColorTexture) and UASTC for normal/ORM/emissive data.
    """
    import shutil
    import subprocess
    stage_basis_transcoder()
    gltf_transform = shutil.which('gltf-transform')
    toktx = shutil.which('toktx')
    if not gltf_transform or not toktx:
        # An empty manifest explicitly selects GLBs and avoids a startup 404.
        (out / 'ktx2').mkdir(exist_ok=True)
        (out / 'ktx2' / 'ktx2_staging_report.json').write_text('[]', encoding='utf8')
        print('KTX2 tools (gltf-transform/toktx) not installed; keeping uncompressed GLB fallback.')
        return
    ktx_out = out / 'ktx2'
    ktx_out.mkdir(exist_ok=True)
    targets = sorted(out.glob('*.glb'))
    districts_dir = out / 'districts'
    if districts_dir.exists():
        targets.extend(sorted(districts_dir.glob('*.glb')))
    report = []
    for glb in targets:
        before = glb.stat().st_size
        rel_name = glb.relative_to(out)
        dst = ktx_out / rel_name
        dst.parent.mkdir(parents=True, exist_ok=True)
        mid = dst.with_suffix('.mid.glb')
        # First pass: ETC1S for opaque albedo only; second pass: UASTC for linear data & cutout slots.
        r1 = subprocess.run(
            [gltf_transform, 'etc1s', str(glb), str(mid), '--slots', 'baseColorTexture', '--quality', '128'],
            capture_output=True, text=True,
        )
        src_for_uastc = mid if r1.returncode == 0 and mid.exists() else glb
        r2 = subprocess.run(
            [gltf_transform, 'uastc', str(src_for_uastc), str(dst), '--slots', 'normalTexture,metallicRoughnessTexture,occlusionTexture,emissiveTexture', '--level', '2'],
            capture_output=True, text=True,
        )
        mid.unlink(missing_ok=True)
        if r2.returncode == 0 and dst.exists():
            report.append({'file': str(rel_name), 'raw_bytes': before, 'ktx2_bytes': dst.stat().st_size})
        else:
            dst.unlink(missing_ok=True)
            report.append({'file': str(rel_name), 'raw_bytes': before, 'error': r2.stderr.strip()[:200]})
    (ktx_out / 'ktx2_staging_report.json').write_text(json.dumps(report, indent=2), encoding='utf8')
    print(f'KTX2 processed {len(report)} GLB(s) into {ktx_out}.')


if '--ktx2' in sys.argv[1:]:
    maybe_compress_ktx2()
