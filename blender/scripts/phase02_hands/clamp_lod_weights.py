#!/usr/bin/env python3
"""Clamp and normalize vertex weights to max 4 bone influences across all LOD meshes in a .blend file."""

from __future__ import annotations

import sys
from pathlib import Path

import bpy


def clamp_max_influences(obj: bpy.types.Object, max_inf: int = 4) -> int:
    fixed = 0
    for v in obj.data.vertices:
        groups = [(g.group, g.weight) for g in v.groups if g.weight > 1e-4]
        if len(groups) > max_inf:
            groups.sort(key=lambda x: x[1], reverse=True)
            keep = groups[:max_inf]
            total = sum(w for _, w in keep)
            if total <= 1e-8:
                continue
            drop_ids = {gid for gid, _ in groups[max_inf:]}
            for gid in drop_ids:
                obj.vertex_groups[gid].remove([v.index])
            for gid, w in keep:
                obj.vertex_groups[gid].add([v.index], w / total, "REPLACE")
            fixed += 1
    return fixed


def main() -> None:
    total = 0
    for obj in sorted(bpy.data.objects, key=lambda o: o.name):
        if obj.type == "MESH" and obj.vertex_groups:
            n = clamp_max_influences(obj, 4)
            if n:
                print(f"Clamped {obj.name}: {n} vertices fixed (<=4 influences)")
                total += n
    if total > 0:
        bpy.ops.wm.save_as_mainfile(filepath=bpy.data.filepath)
        print(f"Saved {Path(bpy.data.filepath).name} ({total} total verts clamped)")
    else:
        print(f"No vertices exceeded 4 influences in {Path(bpy.data.filepath).name}")


if __name__ == "__main__":
    main()
