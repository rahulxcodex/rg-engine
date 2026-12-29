# Karst Valley • Windows x64 free-roam preview

Extract the whole ZIP, keep the DLLs, locales and resources beside KarstValley.exe, then launch it. No network connection, Blender installation or campaign save is required. The preview is unsigned.

Choose **Explore valley** for peaceful exploration. Open **Display, sound & controls** and uncheck **Peaceful mode** to enable shooting, pursuit and damage. Use the landmark list to travel to any of 60 sites in districts A through L. Travel preserves health and defeated enemies. Walking across district boundaries is continuous.

| Control | Action |
|---|---|
| WASD, mouse, Shift, Space | Walk, look, sprint, jump |
| Escape, F11 | Pause, toggle fullscreen |
| Left mouse, R, 1, 2 | Fire, reload, rifle, sidearm |
| H, E | Use medkit, get supplies from a nearby NPC |
| F5, F9 | Write or restore the quicksave |
| Alt+F4 | Exit |

Use the pause menu to save or load three manual slots. The separate Auto slot updates after each minute of simulation and on normal page exit if autosaving is enabled. Select a populated slot and press Load, then Resume. Saves and settings belong to this Windows user under the Electron profile for karst-valley-free-roam. They are separate from story saves. Back up the profile before clearing application data.

## Scope

This standalone renderer samples the Phase 11 Blender generator at 10 m intervals. It streams local models around the player, stages textures up to 512 pixels per axis, and generates vegetation deterministically. Roads, service lanes, paths and rail alignments are surface masks. Overhead routes, lifts, grade-separated crossings, full water simulation and the master scene's exact scatter and lighting are not reproduced. Boats and vehicles are scenery. Collision uses terrain, tree clearance and horizontal rays against static models. Interiors, swimming, vehicle driving and vertical traversal are incomplete. Use Travel if stuck.

RG Modes handles weapons, magazines, sprint, health, armor and supplies at 60 Hz. The host provides simple local enemy pursuit and melee attacks. Bosses have extra health and damage. There are no scripted boss phases, conversations, quests or missions. NPCs offer supplies. The sidearm uses the exported flare pistol model. Reduce resolution scale and disable shadows on slower graphics hardware.

## Rebuild from source

In a checkout with Git LFS assets available, use the repository Rust toolchain with wasm32-unknown-unknown, Blender 4.3, Python 3 with Pillow, Node 22 or newer, npm and Bash. From games/zombie-survival/free-roam run the following commands on Linux.

```sh
rustup target add wasm32-unknown-unknown
bash build.sh
bash package-win.sh
```

Packaging uses curl, sha256sum, unzip and zip. Start with a fresh KarstValley output directory and archive path. Run npm test after staging to verify the exported files and engine bindings. For browser testing use python3 -m http.server 8071 -d app and visit http://localhost:8071/.
