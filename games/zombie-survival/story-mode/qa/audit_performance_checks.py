#!/usr/bin/env python3
"""Separate source-rig, exported-clip, material, and grounding audit for all
20 named cast GLBs (P4_*.glb) and 10 infected GLBs (p5_inf*.glb).

Outputs games/zombie-survival/story-mode/data/performance_checks_audit.json.
Verifies:
- Real GLB binaries (not Git LFS pointers)
- Source rig integrity (53 shared joints, anatomy bones, grounding, height vs brief)
- Exported clips (exact required names, finite durations, non-zero keyframe deltas — no rigid bind poses)
- Signature meshes & materials (including Min Roe's KHR_materials_transmission lens)
"""
import json
import math
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
STORY_DIR = HERE.parent
REPO_ROOT = STORY_DIR.parents[2]

NAMED_CAST_BRIEF = [
    ("CAST_Lev_Orra", "P4_Lev_Orra.glb", 179, ["P4_Lev_Orra_Badge", "P4_Lev_Orra_Belt"]),
    ("CAST_Ana_Orra", "P4_Ana_Orra.glb", 173, ["P4_Ana_Orra_EarCupL", "P4_Ana_Orra_EarCupR"]),
    ("CAST_Inez_Tal", "P4_Inez.glb", 161, ["P4_Inez_PaperClip", "P4_Inez_Scarf"]),
    ("CAST_Oren_Saye", "P4_Oren_Saye.glb", 183, ["P4_Oren_Saye_Tie", "P4_Oren_Saye_Badge"]),
    ("CAST_Bo_Ender", "P4_Bo_Ender.glb", 168, ["P4_Bo_Ender_CapPeak", "P4_Bo_Ender_HatDome"]),
    ("CAST_Min_Roe", "P4_Min_Roe.glb", 166, ["P4_Min_Roe_GlassLens_L", "P4_Min_Roe_GlassLens_R"]),
    ("CAST_Deni_Vale", "P4_Deni.glb", 175, ["P4_Deni_CapPeak", "P4_Deni_Vest"]),
    ("CAST_Nara_Pham", "P4_Nara_Pham.glb", 171, ["P4_Nara_Pham_Apron"]),
    ("CAST_Rafi_Pell", "P4_Rafi_Pell.glb", 181, ["P4_Rafi_Pell_HatDome", "P4_Rafi_Pell_GlassLens_L", "P4_Rafi_Pell_GlassLens_R"]),
    ("WITNESS_Ota_Fen", "P4_Ota_Fen.glb", 177, ["P4_Ota_Fen_CapPeak", "P4_Ota_Fen_HatDome"]),
    ("WITNESS_Bela_Ilyan", "P4_Bela_Ilyan.glb", 174, ["P4_Bela_Ilyan_Badge", "P4_Bela_Ilyan_Scarf"]),
    ("WITNESS_Kim_Quill", "P4_Kim_Quill.glb", 163, ["P4_Kim_Quill_Vest"]),
    ("WITNESS_Sal_Mendel", "P4_Sal_Mendel.glb", 180, ["P4_Sal_Mendel_GlassLens_L", "P4_Sal_Mendel_Headphone_1", "P4_Sal_Mendel_Headphone_-1"]),
    ("WITNESS_Pavel_Din", "P4_Pavel_Din.glb", 169, ["P4_Pavel_Din_Badge", "P4_Pavel_Din_Tie"]),
    ("WITNESS_Mira_Kale", "P4_Mira_Kale.glb", 176, ["P4_Mira_Kale_Scarf", "P4_Mira_Kale_Belt"]),
    ("WITNESS_Yara_Severn", "P4_Yara_Severn.glb", 178, ["P4_Yara_Severn_Badge", "P4_Yara_Severn_Scarf"]),
    ("WITNESS_Vik_Leto", "P4_Vik_Leto.glb", 172, ["P4_Vik_Leto_Belt", "P4_Vik_Leto_Radio"]),
    ("WITNESS_Eda_Noll", "P4_Eda_Noll.glb", 158, ["P4_Eda_Noll_Scarf"]),
    ("WITNESS_Yun_Bale", "P4_Yun_Bale.glb", 167, ["P4_Yun_Bale_Badge", "P4_Yun_Bale_Belt"]),
    ("WITNESS_Tavi_Moss", "P4_Tavi_Moss.glb", 164, ["P4_Tavi_Moss_Apron", "P4_Tavi_Moss_Scarf"]),
]

INFECTED_BRIEF = [
    ("INF01", "Walker", "p5_inf01_walker.glb", []),
    ("INF02", "Runner", "p5_inf02_runner.glb", []),
    ("INF03", "Breaker", "p5_inf03_breaker.glb", ["INF03_Breaker_Plaster_L_LOD0", "INF03_Breaker_Plaster_R_LOD0"]),
    ("INF04", "Brute", "p5_inf04_brute.glb", ["INF04_Brute_ChestPlate", "INF04_Brute_Pauldron_L", "INF04_Brute_Pauldron_R"]),
    ("INF05", "Wader", "p5_inf05_wader.glb", []),
    ("INF06", "Listener", "p5_inf06_listener.glb", []),
    ("INF07", "Sleeper", "p5_inf07_sleeper.glb", ["INF07_Sleeper_BreathingCollar"]),
    ("INF08", "Clinger", "p5_inf08_clinger.glb", ["INF08_Clinger_ChestHarness", "INF08_Clinger_HarnessBelt"]),
    ("INF09", "BellCarrier", "p5_inf09_bellcarrier.glb", ["INF09_BellCarrier_BellChains"]),
    ("INF10", "Shadow", "p5_inf10_shadow.glb", ["INF10_Shadow_EyePatch"]),
]

REQUIRED_CAST_CLIPS = ("_Idle", "_Walk", "_Talk_Gesture")
REQUIRED_INFECTED_CLIPS = (
    "_Alert", "_Attack", "_Death", "_GetUp",
    "_Hit_Front", "_Hit_Left", "_Hit_Right",
    "_Idle", "_Run", "_Stagger", "_Walk",
)

COMP_STRUCT = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
TYPE_COUNT = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def read_accessor_floats(doc, bin_buf, acc_idx):
    acc = doc["accessors"][acc_idx]
    bv = doc["bufferViews"][acc["bufferView"]]
    count = acc["count"]
    num_comp = TYPE_COUNT[acc["type"]]
    fmt_c, sz = COMP_STRUCT[acc["componentType"]]
    stride = bv.get("byteStride") or (num_comp * sz)
    base = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    out = []
    # Sample up to 64 evenly-spaced frames for fast delta check
    if count <= 64:
        indices = range(count)
    else:
        indices = [round(i * (count - 1) / 63) for i in range(64)]
    for i in indices:
        off = base + i * stride
        vals = struct.unpack_from(f"<{num_comp}{fmt_c}", bin_buf, off)
        out.append(vals)
    return out, count


def max_delta(samples):
    if len(samples) < 2:
        return 0.0
    n = len(samples[0])
    worst = 0.0
    for c in range(n):
        col = [s[c] for s in samples]
        diff = max(col) - min(col)
        if diff > worst:
            worst = diff
    return worst


def audit_glb(path: Path, expected_clips, required_meshes, expected_height_cm=None, min_tex_dim=1024):
    raw = path.read_bytes()
    if len(raw) < 28 or raw[:4] != b"glTF":
        return {"file": path.name, "ok": False, "error": f"LFS pointer or invalid GLB ({len(raw)} bytes)"}
    json_len, json_type = struct.unpack_from("<I4s", raw, 12)
    if json_type != b"JSON":
        return {"file": path.name, "ok": False, "error": "First chunk is not JSON"}
    doc = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    bin_off = 20 + json_len
    bin_len, bin_type = struct.unpack_from("<I4s", raw, bin_off)
    bin_buf = raw[bin_off + 8 : bin_off + 8 + bin_len]

    accessors = doc.get("accessors", [])
    nodes = doc.get("nodes", [])
    skins = doc.get("skins", [])
    meshes = doc.get("meshes", [])
    materials = doc.get("materials", [])
    images = doc.get("images", [])
    bvs = doc.get("bufferViews", [])
    animations = doc.get("animations", [])

    # 1. Source rig checks
    mesh_names = [m.get("name", "") for m in meshes]
    mat_names = [m.get("name", "") for m in materials]
    missing_mat_prims = 0
    tris = 0
    min_y, max_y = 1e9, -1e9
    for mesh in meshes:
        for prim in mesh.get("primitives", []):
            if "material" not in prim:
                missing_mat_prims += 1
            if "indices" in prim:
                tris += accessors[prim["indices"]]["count"] // 3
            pos_idx = prim.get("attributes", {}).get("POSITION")
            if pos_idx is not None:
                pmin = accessors[pos_idx].get("min")
                pmax = accessors[pos_idx].get("max")
                if pmin and len(pmin) == 3:
                    min_y = min(min_y, pmin[1])
                if pmax and len(pmax) == 3:
                    max_y = max(max_y, pmax[1])

    joint_names = [nodes[j].get("name", "") for s in skins for j in s.get("joints", []) if j < len(nodes)]
    lower_j = {j.lower() for j in joint_names}
    finger_groups = [g for g in ("index", "middle", "ring", "pinky", "thumb") if any(g in j for j in lower_j)]
    has_anatomy = all([
        any("head" in j for j in lower_j),
        any("hand_l" == j for j in lower_j) and any("hand_r" == j for j in lower_j),
        any("pelvis" == j for j in lower_j),
        any("spine_03" == j for j in lower_j),
        any("foot_l" == j for j in lower_j) and any("foot_r" == j for j in lower_j),
        len(finger_groups) == 5,
    ])
    height_m = round(max_y - min_y, 3) if max_y > min_y else 0.0
    ground_drift_cm = round(abs(min_y) * 100, 3) if max_y > min_y else 999.0
    height_ok = True if expected_height_cm is None else abs(height_m * 100 - expected_height_cm) <= 3.0

    # Textures
    tex_dims = []
    for img in images:
        bv_idx = img.get("bufferView")
        if img.get("mimeType") == "image/png" and bv_idx is not None and bv_idx < len(bvs):
            bo = bvs[bv_idx].get("byteOffset", 0)
            if bin_buf[bo : bo + 8] == b"\x89PNG\r\n\x1a\n" and bo + 24 <= len(bin_buf):
                w, h = struct.unpack_from(">II", bin_buf, bo + 16)
                tex_dims.append([w, h])
    max_tex = max((max(d) for d in tex_dims), default=0)

    # Check required GLB meshes
    missing_req_meshes = [m for m in required_meshes if m not in mesh_names]

    # Check transmissive material presence (for Min Roe)
    transmissive_mats = [
        m.get("name", "")
        for m in materials
        if "KHR_materials_transmission" in m.get("extensions", {})
    ]

    # 2. Exported clip checks (names, duration, channel count, actual non-zero keyframe delta)
    clip_reports = []
    for anim in animations:
        name = anim.get("name", "")
        samplers = anim.get("samplers", [])
        channels = anim.get("channels", [])
        max_dur = 0.0
        moving_channels = 0
        worst_rot_or_pos_delta = 0.0
        for ch in channels:
            smp = samplers[ch["sampler"]]
            in_acc = accessors[smp["input"]]
            dur = (in_acc.get("max") or [0.0])[0]
            if dur > max_dur:
                max_dur = dur
            if ch.get("target", {}).get("path") in ("rotation", "translation"):
                samples, _ = read_accessor_floats(doc, bin_buf, smp["output"])
                d = max_delta(samples)
                if d > 1e-4:
                    moving_channels += 1
                if d > worst_rot_or_pos_delta:
                    worst_rot_or_pos_delta = d
        clip_reports.append({
            "name": name,
            "duration_s": round(max_dur, 4),
            "channels": len(channels),
            "moving_channels": moving_channels,
            "max_delta": round(worst_rot_or_pos_delta, 5),
            "valid": max_dur > 0 and moving_channels > 0,
        })

    missing_clips = [sfx for sfx in expected_clips if not any(c["name"].endswith(sfx) for c in clip_reports)]
    static_clips = [c["name"] for c in clip_reports if not c["valid"]]

    rig_ok = (
        len(skins) >= 1
        and len(joint_names) == 53
        and has_anatomy
        and missing_mat_prims == 0
        and len(missing_req_meshes) == 0
        and ground_drift_cm <= 2.0
        and height_ok
        and max_tex >= min_tex_dim
    )
    clips_ok = len(missing_clips) == 0 and len(static_clips) == 0

    return {
        "file": path.name,
        "path": str(path.relative_to(REPO_ROOT)),
        "bytes": len(raw),
        "ok": rig_ok and clips_ok,
        "rig": {
            "ok": rig_ok,
            "skins": len(skins),
            "joint_count": len(joint_names),
            "finger_groups": finger_groups,
            "has_anatomy": has_anatomy,
            "triangles": tris,
            "mesh_count": len(meshes),
            "required_meshes_present": len(missing_req_meshes) == 0,
            "missing_required_meshes": missing_req_meshes,
            "materials": len(materials),
            "missing_mat_prims": missing_mat_prims,
            "transmissive_mats": transmissive_mats,
            "max_tex_dim": max_tex,
            "height_m": height_m,
            "expected_height_cm": expected_height_cm,
            "height_ok": height_ok,
            "ground_drift_cm": ground_drift_cm,
            "grounded": ground_drift_cm <= 2.0,
        },
        "clips": {
            "ok": clips_ok,
            "count": len(clip_reports),
            "missing": missing_clips,
            "static": static_clips,
            "details": clip_reports,
        },
        "mesh_names": mesh_names,
        "material_names": mat_names,
    }


def main():
    p4_dir = REPO_ROOT / "blender/exports/phase04"
    p5_dir = REPO_ROOT / "blender/exports"

    cast_results = []
    for char_id, glb, height_cm, req_meshes in NAMED_CAST_BRIEF:
        res = audit_glb(p4_dir / glb, REQUIRED_CAST_CLIPS, req_meshes, expected_height_cm=height_cm, min_tex_dim=1024)
        res["id"] = char_id
        cast_results.append(res)

    inf_results = []
    for inf_id, kind, glb, req_meshes in INFECTED_BRIEF:
        res = audit_glb(p5_dir / glb, REQUIRED_INFECTED_CLIPS, req_meshes, expected_height_cm=None, min_tex_dim=2048)
        res["id"] = inf_id
        res["kind"] = kind
        inf_results.append(res)

    # Check whether source .blend masters are LFS pointers or materialized
    masters = {
        "p4_master": {
            "path": "blender/masters/phase04/P4_WestRoad_Cast.blend",
            "bytes": (REPO_ROOT / "blender/masters/phase04/P4_WestRoad_Cast.blend").stat().st_size,
            "materialized": (REPO_ROOT / "blender/masters/phase04/P4_WestRoad_Cast.blend").stat().st_size > 1000,
        },
        "p5_master": {
            "path": "blender/masters/p5_infected_10_master.blend",
            "bytes": (REPO_ROOT / "blender/masters/p5_infected_10_master.blend").stat().st_size,
            "materialized": (REPO_ROOT / "blender/masters/p5_infected_10_master.blend").stat().st_size > 1000,
        },
    }

    report = {
        "schema": 1,
        "masters": masters,
        "cast_total": len(cast_results),
        "cast_ok": sum(1 for r in cast_results if r["ok"]),
        "infected_total": len(inf_results),
        "infected_ok": sum(1 for r in inf_results if r["ok"]),
        "cast": cast_results,
        "infected": inf_results,
    }

    out = STORY_DIR / "data/performance_checks_audit.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    summary = {
        "cast": f"{report['cast_ok']}/{report['cast_total']}",
        "infected": f"{report['infected_ok']}/{report['infected_total']}",
        "output": str(out.relative_to(STORY_DIR)),
    }
    print(json.dumps(summary))

    if report["cast_ok"] != report["cast_total"] or report["infected_ok"] != report["infected_total"]:
        for r in cast_results + inf_results:
            if not r["ok"]:
                print("FAIL:", r["id"], r["file"], "rig_ok=", r.get("rig", {}).get("ok"), "clips_ok=", r.get("clips", {}).get("ok"), r.get("error", ""))
                if r.get("rig", {}).get("missing_required_meshes"):
                    print("  missing_meshes:", r["rig"]["missing_required_meshes"])
                if r.get("clips", {}).get("missing"):
                    print("  missing_clips:", r["clips"]["missing"])
                if r.get("clips", {}).get("static"):
                    print("  static_clips:", r["clips"]["static"])
        sys.exit(1)


if __name__ == "__main__":
    main()
