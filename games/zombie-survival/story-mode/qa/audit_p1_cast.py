#!/usr/bin/env python3
"""Headless Blender audit of all 21 P4 character GLBs and 10 P5 infected GLBs.
Inspects bones, sockets, meshes, triangle counts, materials, textures, animations,
and bounding box heights / pelvis grounding, writing data/p1_cast_audit.json.
"""
import json
import struct
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
story_dir = here.parent
repo_root = story_dir.parents[2]


def parse_glb_meta(path: Path) -> dict:
    raw = path.read_bytes()
    if len(raw) < 28 or raw[:4] != b"glTF":
        return {"file": path.name, "ok": False, "error": f"invalid or LFS pointer ({len(raw)} B)"}
    json_len, json_type = struct.unpack_from("<I4s", raw, 12)
    if json_type != b"JSON":
        return {"file": path.name, "ok": False, "error": "first chunk not JSON"}
    doc = json.loads(raw[20 : 20 + json_len].decode("utf-8"))

    accessors = doc.get("accessors", [])
    nodes = doc.get("nodes", [])
    skins = doc.get("skins", [])
    meshes = doc.get("meshes", [])
    materials = doc.get("materials", [])
    textures = doc.get("textures", [])
    images = doc.get("images", [])
    animations = doc.get("animations", [])

    tris = 0
    missing_mat_prims = 0
    min_y, max_y = 1e9, -1e9
    for mesh in meshes:
        for prim in mesh.get("primitives", []):
            if "material" not in prim:
                missing_mat_prims += 1
            if "indices" in prim and prim["indices"] < len(accessors):
                tris += accessors[prim["indices"]]["count"] // 3
            elif "POSITION" in prim.get("attributes", {}):
                pos = accessors[prim["attributes"]["POSITION"]]
                tris += pos["count"] // 3
            pos_idx = prim.get("attributes", {}).get("POSITION")
            if pos_idx is not None and pos_idx < len(accessors):
                pmin = accessors[pos_idx].get("min")
                pmax = accessors[pos_idx].get("max")
                if pmin and len(pmin) == 3:
                    min_y = min(min_y, pmin[1])
                if pmax and len(pmax) == 3:
                    max_y = max(max_y, pmax[1])

    joint_names = []
    for skin in skins:
        for j in skin.get("joints", []):
            if j < len(nodes) and nodes[j].get("name"):
                joint_names.append(nodes[j]["name"])

    node_names = [n.get("name", "") for n in nodes if n.get("name")]
    anim_names = [a.get("name", "") for a in animations]

    height_m = round(max_y - min_y, 3) if max_y > min_y else 0.0
    pelvis_grounded = abs(min_y) <= 0.15 if max_y > min_y else False

    tex_dims = []
    for img in images:
        bv_idx = img.get("bufferView")
        if img.get("mimeType") == "image/png" and bv_idx is not None:
            bvs = doc.get("bufferViews", [])
            if bv_idx < len(bvs):
                bo = 20 + json_len + 8 + bvs[bv_idx].get("byteOffset", 0)
                if raw[bo : bo + 8] == b"\x89PNG\r\n\x1a\n" and bo + 24 <= len(raw):
                    w, h = struct.unpack_from(">II", raw, bo + 16)
                    tex_dims.append([w, h])

    lower_joints = {n.lower() for n in joint_names}
    has_head = any("head" in j for j in lower_joints)
    has_hand = any("hand" in j for j in lower_joints)
    has_hip = any("hip" in j or "pelvis" in j or "root" in j for j in lower_joints)
    has_spine = any("spine" in j or "chest" in j or "torso" in j for j in lower_joints)
    has_leg = any("thigh" in j or "leg" in j or "shin" in j or "calf" in j or "foot" in j for j in lower_joints)

    return {
        "file": path.name,
        "path": str(path.relative_to(repo_root)),
        "ok": missing_mat_prims == 0 and len(meshes) > 0 and len(skins) > 0,
        "bytes": len(raw),
        "meshes": len(meshes),
        "triangles": tris,
        "materials": len(materials),
        "missing_mat_prims": missing_mat_prims,
        "textures": len(textures),
        "max_tex_dim": max((max(d) for d in tex_dims), default=0),
        "skins": len(skins),
        "joint_count": len(joint_names),
        "has_head": has_head,
        "has_hand": has_hand,
        "has_hip": has_hip,
        "has_spine": has_spine,
        "has_leg": has_leg,
        "joints_sample": joint_names[:20],
        "has_node_head": any(n.lower() == "head" for n in node_names),
        "animation_count": len(anim_names),
        "animations": anim_names,
        "min_y_m": round(min_y, 3) if max_y > min_y else 0.0,
        "max_y_m": round(max_y, 3) if max_y > min_y else 0.0,
        "height_m": height_m,
        "pelvis_grounded": pelvis_grounded,
    }


def main():
    p4_dir = repo_root / "blender/exports/phase04"
    p5_dir = repo_root / "blender/exports"

    characters = [parse_glb_meta(p) for p in sorted(p4_dir.glob("P4_*.glb"))]
    infected = [parse_glb_meta(p) for p in sorted(p5_dir.glob("p5_inf*.glb"))]

    report = {
        "characters_total": len(characters),
        "characters_ok": sum(1 for c in characters if c["ok"]),
        "infected_total": len(infected),
        "infected_ok": sum(1 for c in infected if c["ok"]),
        "characters": characters,
        "infected": infected,
    }
    out = story_dir / "data/p1_cast_audit.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "characters": f"{report['characters_ok']}/{report['characters_total']}",
        "infected": f"{report['infected_ok']}/{report['infected_total']}",
        "output": str(out.relative_to(story_dir)),
    }))
    if report["characters_ok"] != report["characters_total"] or report["infected_ok"] != report["infected_total"]:
        for entry in characters + infected:
            if not entry["ok"]:
                print("FAIL:", entry["file"], entry.get("error", f"missing_mat={entry.get('missing_mat_prims')} skins={entry.get('skins')}"))
        sys.exit(1)


if __name__ == "__main__":
    main()
