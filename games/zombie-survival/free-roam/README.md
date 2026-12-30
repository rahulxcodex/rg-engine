# Karst Valley developer stress scene

The Windows package now launches [Second Bell](../story-mode/README.md). These instructions cover only the separate browser test scene.

Choose **Explore valley** to start. Combat is enabled on a new profile. Press **P** to toggle peaceful mode if your saved settings hide the weapon. Use the landmark list to travel to any of 60 sites in districts A through L. Travel preserves health and defeated enemies. Walking across district boundaries is continuous.

| Control | Action |
|---|---|
| WASD, mouse, Shift, Space | Walk, look, sprint, jump |
| Escape, F11 | Pause, toggle fullscreen |
| Left mouse, R, 1, 2 | Fire, reload, rifle, sidearm |
| H, E | Use medkit, interact with nearby doors, vehicles or survivors |
| W/S, A/D, Space, V | Drive or reverse, steer, brake, switch driving camera |
| F, P | Toggle flashlight or headlights, toggle peaceful mode |
| F5, F9 | Write or restore the quicksave |
| Alt+F4 | Exit |

Use the pause menu to save or load three manual slots. The separate Auto slot updates after each minute of simulation and on normal page exit if autosaving is enabled. Select a populated slot and press Load, then Resume. Saves and settings belong to the local browser profile and origin. They are separate from story saves. Back up the profile before clearing application data.

## Scope

The preview streams authored models, terrain tiles and vegetation. Generated cottages and sheds have retracting doors. Authored buildings support interaction where their models include door pivots. Some landmark facades are decorative. Approach a door or vehicle and look for the E prompt. Use Travel if stuck.

Low is the starting preset for a fresh profile. See [the controls guide](CONTROLS_AND_SETTINGS.md) and [graphics improvement plan](GEMINI_GRAPHICS_PLAN.md) for settings and hardware validation.

RG Modes handles weapons, magazines, sprint, health, armor and supplies at 60 Hz. The host provides simple local enemy pursuit and melee attacks. Bosses have extra health and damage. There are no scripted boss phases, conversations, quests or missions. NPCs offer supplies. The sidearm uses the exported flare pistol model. Reduce resolution scale and disable shadows on slower graphics hardware.

## Rebuild from source

In a checkout with Git LFS assets available, use the repository Rust toolchain with wasm32-unknown-unknown, Blender 4.3, Python 3 with Pillow, Node 22 or newer, npm and Bash. From games/zombie-survival/free-roam run the following commands on Linux.

```sh
rustup target add wasm32-unknown-unknown
bash build.sh
npm test
```

For browser testing use python3 -m http.server 8071 -d app and visit http://localhost:8071/.
