#!/usr/bin/env python3
"""Validate armatures, skinning weights, required action clips, and non-root motion.

Usage:
  blender -b <file.blend> --python-exit-code 1 -P blender/pipeline/validate_rig.py -- [--require-clips c1,c2] [--json out.json]
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bpy


def parse_args() -> dict:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    opts = {"require_clips": [], "json": None}
    i = 0
    while i < len(argv):
        if argv[i] == "--require-clips" and i + 1 < len(argv):
            opts["require_clips"] = [c.strip() for c in argv[i + 1].split(",") if c.strip()]
            i += 2
        elif argv[i] == "--json" and i + 1 < len(argv):
            opts["json"] = argv[i + 1]
            i += 2
        else:
            i += 1
    return opts


def action_bone_channels(action: bpy.types.Action) -> set[str]:
    bones = set()
    if bpy.app.version >= (5, 0, 0) and hasattr(action, "layers"):
        for layer in action.layers:
            for strip in layer.strips:
                for cb in getattr(strip, "channelbags", []):
                    for fc in cb.fcurves:
                        dp = fc.data_path
                        if dp.startswith('pose.bones["'):
                            bname = dp.split('"', 2)[1]
                            bones.add(bname)
    elif hasattr(action, "fcurves"):
        for fc in action.fcurves:
            dp = fc.data_path
            if dp.startswith('pose.bones["'):
                bname = dp.split('"', 2)[1]
                bones.add(bname)
    return bones


def main() -> None:
    opts = parse_args()
    errors: list[str] = []
    warnings: list[str] = []

    armatures = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    if not armatures:
        errors.append("No armatures found in scene")

    arm_info = []
    for arm in armatures:
        bones = [b.name for b in arm.data.bones]
        children = [o for o in bpy.data.objects if o.type == "MESH" and (o.parent == arm or any(m.type == "ARMATURE" and m.object == arm for m in o.modifiers))]
        unweighted = {}
        for ch in children:
            if ch.parent_type == "BONE" and ch.parent_bone:
                continue
            if any(m.type == "ARMATURE" and m.object == arm for m in ch.modifiers):
                bad = 0
                over4 = 0
                for v in ch.data.vertices:
                    nz = [g for g in v.groups if g.weight > 1e-4]
                    if len(nz) == 0:
                        bad += 1
                    if len(nz) > 4:
                        over4 += 1
                if bad > 0:
                    unweighted[ch.name] = bad
                    errors.append(f"{ch.name}: {bad} unweighted vertices on armature {arm.name}")
                if over4 > 0:
                    warnings.append(f"{ch.name}: {over4} vertices exceed 4 bone influences")
        arm_info.append({"name": arm.name, "bones": len(bones), "bound_meshes": len(children), "unweighted": unweighted})

    action_names = [a.name for a in bpy.data.actions]
    for req in opts["require_clips"]:
        if not any(req in an for an in action_names):
            errors.append(f"Missing required animation clip matching '{req}'")

    root_only_clips = []
    for act in bpy.data.actions:
        bset = action_bone_channels(act)
        if bset and bset == {"Root"}:
            root_only_clips.append(act.name)
            warnings.append(f"Action '{act.name}' only keyframes 'Root' bone (no moving parts)")

    report = {
        "file": bpy.data.filepath,
        "armatures": arm_info,
        "actions_count": len(action_names),
        "actions": action_names,
        "root_only_clips": root_only_clips,
        "warnings": warnings,
        "errors": errors,
        "passed": len(errors) == 0,
    }
    if opts["json"]:
        p = Path(opts["json"])
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(f"[validate_rig] file={Path(bpy.data.filepath).name} armatures={len(armatures)} actions={len(action_names)} warnings={len(warnings)} errors={len(errors)}")
    for e in errors[:30]:
        print("  ERROR:", e)
    for w in warnings[:15]:
        print("  WARN:", w)
    if errors:
        sys.exit(1)
    print("[validate_rig] PASS")


if __name__ == "__main__":
    main()
