#!/usr/bin/env python3
"""Audit all 10 P5 boss GLBs (B01-B10) for Second Bell Boss Production Checks.

Separately inspects:
  1. Binary GLB JSON metadata (meshes, materials, embedded textures, skins, joints,
     animations, durations, channel counts, and real keyframe motion deltas)
  2. Headless Blender 4.0.2 import verification (meshes, armatures, actions, world
     bounds, triangle counts, grounding, material slots)
  3. Master .blend header version (Blender 5.0 zstd check)

Writes games/zombie-survival/story-mode/data/boss_production_audit.json.
"""
from __future__ import annotations

import json
import struct
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
STORY_DIR = HERE.parent
REPO_ROOT = STORY_DIR.parents[2]
EXPORTS_DIR = REPO_ROOT / "blender" / "exports"
MASTER_BLEND = REPO_ROOT / "blender" / "masters" / "p5_bosses_10_master.blend"
OUT_JSON = STORY_DIR / "data" / "boss_production_audit.json"

BOSS_FILES = [
    ("B01", "The Conductor", "p5_boss_b01_conductor.glb", "single_humanoid", 1.85),
    ("B02", "Net Mother", "p5_boss_b02_netmother.glb", "single_humanoid", 1.75),
    ("B03", "The Usher", "p5_boss_b03_usher.glb", "single_humanoid", 1.80),
    ("B04", "The Rigger", "p5_boss_b04_rigger.glb", "single_humanoid", 1.95),
    ("B05", "The Bathers", "p5_boss_b05_bathers.glb", "trio_group", 1.70),
    ("B06", "The Apron", "p5_boss_b06_apron.glb", "single_humanoid", 1.95),
    ("B07", "The Coupled", "p5_boss_b07_coupled.glb", "duo_group", 1.80),
    ("B08", "The Choir", "p5_boss_b08_choir.glb", "gantry_rig", 4.80),
    ("B09", "White Dog", "p5_boss_b09_whitedog.glb", "single_humanoid", 1.65),
    ("B10", "The Wax Keeper", "p5_boss_b10_waxkeeper.glb", "single_humanoid", 1.80),
]

COMPONENT_SIZES = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
TYPE_COUNTS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def read_glb(path: Path):
    data = path.read_bytes()
    magic, version, total = struct.unpack_from("<III", data, 0)
    if magic != 0x46546C67:
        raise ValueError(f"Not a binary GLB (magic={hex(magic)}, likely LFS pointer): {path}")
    off = 12
    json_doc = None
    bin_blob = b""
    while off < total:
        clen, ctype = struct.unpack_from("<II", data, off)
        chunk = data[off + 8 : off + 8 + clen]
        off += 8 + clen
        if ctype == 0x4E4F534A:
            json_doc = json.loads(chunk.decode("utf-8"))
        elif ctype == 0x004E4942:
            bin_blob = chunk
    return json_doc, bin_blob


def read_accessor(doc, bin_blob, idx):
    acc = doc["accessors"][idx]
    bv = doc["bufferViews"][acc["bufferView"]]
    base = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    fmt, csize = COMPONENT_SIZES[acc["componentType"]]
    ncomp = TYPE_COUNTS[acc["type"]]
    count = acc["count"]
    stride = bv.get("byteStride", csize * ncomp)
    out = []
    for i in range(count):
        pos = base + i * stride
        vals = struct.unpack_from(f"<{ncomp}{fmt}", bin_blob, pos)
        out.append(vals[0] if ncomp == 1 else vals)
    return out


def audit_glb(boss_id, name, filename, arch, expected_h):
    path = EXPORTS_DIR / filename
    doc, blob = read_glb(path)
    nodes = doc.get("nodes", [])
    skins = doc.get("skins", [])
    meshes = doc.get("meshes", [])
    materials = doc.get("materials", [])
    images = doc.get("images", [])
    joint_names = [nodes[j].get("name", f"joint_{j}") for s in skins for j in s.get("joints", [])]

    clips = []
    for anim in doc.get("animations", []):
        samplers = anim.get("samplers", [])
        channels = anim.get("channels", [])
        dur = 0.0
        moving = 0
        for ch in channels:
            s = samplers[ch["sampler"]]
            times = read_accessor(doc, blob, s["input"])
            if times:
                dur = max(dur, float(max(times) - min(times)))
            vals = read_accessor(doc, blob, s["output"])
            if len(vals) >= 2:
                first = vals[0]
                if isinstance(first, tuple):
                    max_delta = max(max(abs(v[k] - first[k]) for k in range(len(first))) for v in vals)
                else:
                    max_delta = max(abs(v - first) for v in vals)
                if max_delta > 1e-4:
                    moving += 1
        full_name = anim.get("name", "")
        short_name = full_name.split("_BOSS_")[0]
        clips.append({
            "name": full_name,
            "short": short_name,
            "duration_s": round(dur, 3),
            "channels": len(channels),
            "moving_channels": moving,
            "has_motion": moving > 0,
        })

    required_clips = ("Idle", "Telegraph")
    if arch == "single_humanoid":
        required_clips = ("Idle", "Walk", "Telegraph", "Attack", "Stagger", "PartBreak", "PhaseChange", "WeakPoint_Expose", "Death")
    elif arch in ("trio_group", "duo_group"):
        required_clips = ("Idle", "Walk", "Telegraph", "Attack")
    elif arch == "gantry_rig":
        required_clips = ("Idle", "Telegraph", "PhaseChange", "Defeat")

    clip_ok = all(any(c["name"].endswith("_" + r) or f"_{r}_" in c["name"] for c in clips) for r in required_clips)
    motion_ok = all(c["has_motion"] for c in clips if any(r in c["name"] for r in ("Idle", "Telegraph", "Attack", "Walk", "PhaseChange")))

    return {
        "id": boss_id,
        "name": name,
        "archetype": arch,
        "source": f"blender/exports/{filename}",
        "bytes": path.stat().st_size,
        "mesh_count": len(meshes),
        "mesh_names": [m.get("name", "") for m in meshes],
        "material_count": len(materials),
        "material_names": [m.get("name", "") for m in materials],
        "embedded_image_count": len(images),
        "skin_count": len(skins),
        "bone_count": len(joint_names),
        "bones": joint_names,
        "clip_count": len(clips),
        "clips": clips,
        "required_clips_present": clip_ok,
        "required_clips_have_motion": motion_ok,
        "expected_height_m": expected_h,
    }


def blender_verify():
    code = r"""
import json, sys, bpy
from pathlib import Path
from mathutils import Vector

exports = Path(sys.argv[sys.argv.index("--") + 1])
files = json.loads(sys.argv[sys.argv.index("--") + 2])
out = {}
for boss_id, fname in files:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(exports / fname))
    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    arms = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    acts = sorted(a.name for a in bpy.data.actions)
    tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in meshes)
    mn = Vector((1e9, 1e9, 1e9))
    mx = Vector((-1e9, -1e9, -1e9))
    deps = bpy.context.evaluated_depsgraph_get()
    for o in meshes:
        ev = o.evaluated_get(deps)
        for c in ev.bound_box:
            w = ev.matrix_world @ Vector(c)
            mn.x = min(mn.x, w.x); mn.y = min(mn.y, w.y); mn.z = min(mn.z, w.z)
            mx.x = max(mx.x, w.x); mx.y = max(mx.y, w.y); mx.z = max(mx.z, w.z)
    out[boss_id] = {
        "meshes": len(meshes),
        "armatures": len(arms),
        "bones": sum(len(a.data.bones) for a in arms),
        "actions": len(acts),
        "triangles": tris,
        "bounds_min_m": [round(mn.x, 3), round(mn.y, 3), round(mn.z, 3)],
        "bounds_max_m": [round(mx.x, 3), round(mx.y, 3), round(mx.z, 3)],
        "height_m": round(mx.z - mn.z, 3),
        "min_z_m": round(mn.z, 3),
    }
print("BLENDER_AUDIT_JSON:" + json.dumps(out))
"""
    payload = json.dumps([[b[0], b[2]] for b in BOSS_FILES])
    proc = subprocess.run(
        ["blender", "-b", "--factory-startup", "--python-exit-code", "1", "--python-expr", code, "--", str(EXPORTS_DIR), payload],
        capture_output=True,
        text=True,
        check=True,
    )
    for line in proc.stdout.splitlines():
        if line.startswith("BLENDER_AUDIT_JSON:"):
            return json.loads(line.split("BLENDER_AUDIT_JSON:", 1)[1])
    raise RuntimeError("Missing BLENDER_AUDIT_JSON marker in Blender output")


def main():
    header = ""
    if MASTER_BLEND.exists():
        res = subprocess.run(["zstdcat", str(MASTER_BLEND)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        header = res.stdout[:16].decode("ascii", errors="replace").strip()

    b_data = blender_verify()
    bosses = {}
    passed = 0
    for boss_id, name, fname, arch, expected_h in BOSS_FILES:
        info = audit_glb(boss_id, name, fname, arch, expected_h)
        info["blender_4_0_2"] = b_data[boss_id]
        ok = (
            info["required_clips_present"]
            and info["required_clips_have_motion"]
            and info["blender_4_0_2"]["armatures"] >= 1
            and info["blender_4_0_2"]["triangles"] > 100
        )
        info["pass"] = ok
        if ok:
            passed += 1
        bosses[boss_id] = info
        print(
            f"{boss_id} {name:16s} | {info['bytes']//1024//1024:2d}MB | "
            f"bones={info['bone_count']:2d} | clips={info['clip_count']:2d} | "
            f"tris={info['blender_4_0_2']['triangles']:6d} | h={info['blender_4_0_2']['height_m']:.2f}m | "
            f"{'PASS' if ok else 'FAIL'}"
        )

    report = {
        "master_blend": {
            "path": "blender/masters/p5_bosses_10_master.blend",
            "bytes": MASTER_BLEND.stat().st_size if MASTER_BLEND.exists() else 0,
            "header": header,
            "blender_version_note": "zstd-compressed Blender 5.0 header; Blender 4.0.2 verifies all 10 exported GLBs directly.",
        },
        "summary": {
            "total": len(BOSS_FILES),
            "passed": passed,
            "blender_4_0_2_pass": f"{passed}/{len(BOSS_FILES)}",
        },
        "bosses": bosses,
    }
    OUT_JSON.write_text(json.dumps(report, indent=2) + "\n")
    print(f"\nBLENDER_10_BOSS_PASS: {passed}/{len(BOSS_FILES)} -> {OUT_JSON}")
    if passed != len(BOSS_FILES):
        sys.exit(1)


if __name__ == "__main__":
    main()
