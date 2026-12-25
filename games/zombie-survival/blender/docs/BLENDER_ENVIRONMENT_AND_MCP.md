# Blender 5.2.6 LTS & MCP Remote Environment Setup

This environment runs strictly headless on Linux (Ubuntu 24.04 x86_64, 4 vCPU, 15 GiB RAM, CPU Cycles + OpenImageDenoise + Xvfb/llvmpipe) without touching gameplay/story-mode code.

## Installed Components (Outside Git Repo at `/home/antigravity/blender-studio/`)

| Component | Version / Source | Path | Status |
|---|---|---|---|
| **Blender LTS** | `5.2.6 LTS` (official linux-x64 release, Python 3.13.13) | `/home/antigravity/blender-studio/blender` (symlinked at `~/.local/bin/blender`) | Verified (`Cycles CPU` + `OIDN` 512×512 test render in 8.19 s) |
| **System Headless Libs** | `xvfb`, `libgl1`, `libglu1-mesa`, `libegl1`, `libxrender1`, `libxi6`, `libxkbcommon0`, `libsm6`, `libice6`, `libtbb12`, etc. | OS packages | Installed |
| **`ahujasid/mcp-for-blender`** | `v2.7.0` (formerly `blender-mcp`) | Repo: `/home/antigravity/blender-studio/mcp/mcp-for-blender`, CLI: `mcp-for-blender` (`uv tool`), Add-on: `~/.config/blender/5.2/scripts/addons/mcp_for_blender.py` | Installed |
| **`djeada/blender-mcp-server`** | Latest main (83 recipes, typed tools, headless mode) | Repo & `.venv`: `/home/antigravity/blender-studio/mcp/blender-mcp-server`, Extension: `bl_ext.user_default.blender_mcp_bridge` (enabled in Blender 5.2) | Installed & enabled |
| **`TMHSDigital/Blender-Developer-Tools`** | Latest main (26 skills, 26 rules, `bpy_lint.py`, 80 examples, 80 showcases) | `/home/antigravity/blender-studio/skills/Blender-Developer-Tools` | Cloned & enforced |

## MCP Client Configuration (Claude Code / Cursor / Codex / Antigravity)

### Option A — `ahujasid/mcp-for-blender` (Socket bridge on port 9876)
```json
{
  "mcpServers": {
    "blender": {
      "command": "mcp-for-blender",
      "args": []
    }
  }
}
```
Launch Blender headlessly with Xvfb + add-on active when driving interactively:
```bash
xvfb-run -a blender --python-expr "import bpy; bpy.ops.preferences.addon_enable(module='mcp_for_blender')"
```

### Option B — `djeada/blender-mcp-server` (Typed tools + 83 recipes + headless)
```json
{
  "mcpServers": {
    "blender-mcp-server": {
      "command": "/home/antigravity/blender-studio/mcp/blender-mcp-server/.venv/bin/blender-mcp-server",
      "args": []
    }
  }
}
```
Or launch its built-in bridge script: `/home/antigravity/blender-studio/mcp/blender-mcp-server/scripts/start.sh none`.

## Lint & Headless Build Commands
```bash
# Lint any Blender Python builder for Blender 5.2 LTS compatibility
python3 /home/antigravity/blender-studio/skills/Blender-Developer-Tools/tools/bpy_lint.py blender/pipeline blender/scripts

# Run any phase script deterministically
blender -b --factory-startup --python-exit-code 1 -P blender/scripts/phase01_materials_studio.py
```

## Key Blender 5.2 LTS API Rules Enforced
1. **Slotted Actions**: Never use `action.fcurves` (removed in 5.0). Use `obj.keyframe_insert` or `action_ensure_channelbag_for_slot`.
2. **Geometry Nodes Modifier Inputs**: Never use `mod["Socket_N"] = val` (fails in 5.2). Look up identifier via `tree.interface.items_tree` and write `getattr(mod.properties.inputs, ident).value`.
3. **Principled BSDF v2**: Use `Emission Color`, `Specular IOR Level`, `Coat Weight`, `Transmission Weight`, `Sheen Weight`, and guard `Thin Wall`.
4. **EEVEE ID & `use_nodes`**: Branch `'BLENDER_EEVEE'` (5.x) vs `'BLENDER_EEVEE_NEXT'` (4.x); only call `use_nodes = True` on `< (5, 0, 0)`.
5. **glTF 2.0 Export**: Always `export_yup=True` with `1 unit = 1 meter`.
