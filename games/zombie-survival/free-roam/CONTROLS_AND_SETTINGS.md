Developer stress scene only. See [campaign controls](../story-mode/README.md) for the Windows build.

# Karst Valley • Free Roam — Controls, Settings & Save Guide

## Launch & Offline Use
Extract the entire `KarstValley` folder from the ZIP to any path (paths with spaces are supported). Keep all DLLs, `locales/`, and `resources/` beside `KarstValley.exe`, then double-click `KarstValley.exe`. No internet connection, Blender installation, or campaign save is required. The build is unsigned.

## Renderer Information
- **Default executable renderer:** Chromium / Electron v39.2.7 + Three.js 0.180.0 (WebGL2 linear-light PBR with ACES Filmic tone mapping, HDR procedural sky & PMREM environment, 8-layer PBR ground splatting, Phase 08 alpha-cutout wind foliage, animated Fresnel water, texel-snapped PCF soft shadows, and 60 Hz `rg.wasm` survival rules from `rg-modes`).
- **Native Rust/wgpu (`rg-render`):** Verified incrementally on Mesa Lavapipe Vulkan 1.3 with sRGB-correct mipmap generation and 8× anisotropic filtering (`engine/crates/demo` reference room 4/4 tests passing). Full Karst Valley native parity is not yet complete, so the Windows executable ships the verified WebGL2/Electron free-roam path.

## Controls
| Key / Input | Action |
|---|---|
| `WASD` | Move |
| `Mouse` | Look (click scene to capture cursor) |
| `Shift` | Sprint (consumes stamina) |
| `Space` | Jump |
| `F` | Toggle tactical LED flashlight / vehicle headlights |
| `Left Click` | Fire (combat is enabled by default; press `P` to toggle Peaceful mode) |
| `P` | Toggle Peaceful mode (holsters/draws weapon) |
| `R` | Reload |
| `1` / `2` | Switch between Rifle and Sidearm |
| `H` | Use medkit |
| `E` | Open/close building doors, enter/exit vehicles, or request supplies from a nearby survivor |
| `V` | Toggle Chase / Hood camera while driving |
| `F5` / `F9` | Quicksave / Quickload |
| `F11` | Toggle fullscreen |
| `Esc` | Pause / open settings menu |
| `Alt+F4` | Exit |

## Graphics Presets & Settings
| Preset | Resolution Scale | Shadow Map | Foliage Density | Color / Data Tex Cap | Tile Radius |
|---|---|---|---|---|---|
| Low (default) | 80% | Off (1024 when enabled) | 55% | 256 / 128 px | 2 |
| Medium | 100% | 1536 | 65% | 384 / 256 px | 3 |
| High | 100% | 2048 | 90% | 512 / 256 px | 3 |
| Ultra | 100% | 2048 | 100% | 768 / 384 px | 4 |

On existing profiles, choose Low or reset defaults, then relaunch to disable multisampling. Low caps device pixel ratio at 1 before applying the resolution scale. Restart after increasing quality to reload full textures. Material texture estimates exclude render targets, geometry and driver overhead. Actual 2 GB performance needs hardware verification.

Additional options in **Display, weather & controls**: Time & Weather selector (`Midday Sun`, `Golden Sunset`, `Cold Dawn`, `Overcast`, `Moonlit Night`, `Valley Fog`, `Thunderstorm`), Field of View (`55–105`), Brightness (`70–150%`), Frame Cap (`Uncapped / 60 / 30`), Sun Shadows toggle, **Reduced flash (lightning)** accessibility option, Show FPS and approximate material texture memory, Peaceful mode toggle (`P`), Autosave toggle, and **Reset defaults**.

## Save Path & Compatibility
All free-roam saves and display settings use `localStorage` keys prefixed `karst.roam.v1.*` stored inside the Windows user's Electron profile directory:
```text
%APPDATA%\karst-valley-free-roam\
```
Five slots are supported: `Manual 1`, `Manual 2`, `Manual 3`, `Quick` (`F5`/`F9`), and `Auto` (every 60 s of active simulation and on exit when autosave is enabled). Saves are completely isolated from Second Bell story-mode saves. Back up `%APPDATA%\karst-valley-free-roam\` before clearing app data.
