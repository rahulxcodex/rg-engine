"""Build Story Mode's authored routes and streamed district models."""
import io, json, struct, hashlib
from pathlib import Path
from PIL import Image

here = Path(__file__).resolve().parent
out = here / 'pkg'
models = out / 'districts'
models.mkdir(exist_ok=True, parents=True)
layout = json.loads((here/'data/karst_valley_layout.json').read_text())
images = {}

def chunk(tag, data, pad):
    data += pad * (-len(data) % 4)
    return struct.pack('<I', len(data)) + tag + data

def compact(src, dst):
    if dst.exists() and dst.stat().st_mtime > max(src.stat().st_mtime, Path(__file__).stat().st_mtime):
        return
    raw = src.read_bytes()
    if raw[:4] != b'glTF':
        raise ValueError(f'Unresolved model {src}')
    n, = struct.unpack_from('<I', raw, 12)
    gltf = json.loads(raw[20:20+n])
    data = memoryview(raw)[28+n:]
    refs = {im['bufferView']:im for im in gltf.get('images', [])}
    binary = bytearray()
    for i, view in enumerate(gltf['bufferViews']):
        start = view.get('byteOffset', 0)
        buf = data[start:start+view['byteLength']]
        if i in refs:
            key = hashlib.sha256(buf).digest()
            if key not in images:
                im = Image.open(io.BytesIO(buf))
                im.thumbnail((256,256), Image.Resampling.LANCZOS)
                stream = io.BytesIO()
                alpha = 'A' in im.getbands() or 'transparency' in im.info
                fmt = 'PNG' if alpha else 'JPEG'
                im.convert('RGBA' if alpha else 'RGB').save(stream, fmt, quality=90)
                images[key] = stream.getvalue(), 'image/'+fmt.lower()
            buf, refs[i]['mimeType'] = images[key]
        binary.extend(bytes(-len(binary)%4))
        view.update(byteOffset=len(binary),byteLength=len(buf))
        binary.extend(buf)
    for mat in gltf.get('materials', []):
        pbr = mat.get('pbrMetallicRoughness')
        if isinstance(pbr, dict):
            for key in ('roughnessFactor', 'metallicFactor'):
                val = pbr.get(key)
                if isinstance(val, (int, float)) and not (0.0 <= val <= 1.0):
                    pbr[key] = max(0.0, min(1.0, float(val)))
    gltf['buffers'][0]['byteLength'] = len(binary)
    body = chunk(b'JSON',json.dumps(gltf).encode(),b' ') + chunk(b'BIN\0',bytes(binary),b'\0')
    dst.write_bytes(struct.pack('<4sII',b'glTF',2,len(body)+12)+body)

for category in ['anchors','extra_structures','homes','vehicles']:
    for obj in layout[category]:
        src = here.parents[2] / obj['glb_rel_path']
        if obj['id'] in ('I1','I01','I4') or src.stem.startswith('p6_art21_'):
            continue
        name = src.stem if category=='vehicles' else obj['id']
        compact(src, models/(name+'.glb'))
        obj['model'] = 'districts/'+name
    print(category, flush=True)
(out/'campaign.json').write_text(json.dumps(layout,separators=(',',':')))

for number in range(2,11):
    src, = (here.parents[2]/'blender/exports').glob(f'p5_inf{number:02}_*.glb')
    compact(src,models/f'INF{number:02}.glb')

# Keep authored rigs and clips; only compact embedded textures for streaming.
# B01 and B02 are also home IDs. Give every arena rig a distinct path.
for number in range(1, 11):
    boss = f'B{number:02}'
    src, = (here.parents[2]/'blender/exports').glob(f'p5_boss_{boss.lower()}_*.glb')
    target = models/f'boss_{boss}.glb'
    compact(src, target)
    with target.open('rb') as file:
        file.seek(12)
        size, tag = struct.unpack('<I4s', file.read(8))
        doc = json.loads(file.read(size))
    clips = [a['name'] for a in doc.get('animations', [])]
    if tag != b'JSON' or not doc.get('skins') or not all(
        any(boss in name and name.endswith('_' + action) for name in clips)
        for action in ('Idle', 'Telegraph')
    ):
        raise ValueError(f'Missing arena rig or clips in {target}')
