# Rendering on a physical Android phone

The RMX3388 ran the ARM64 release binaries on Android 13 using the Mali-G57 MC2 Vulkan driver. The native tests use an offscreen texture. They exercise the real GPU without installing an APK.

| Previous room | Updated room |
|---|---|
| ![Previous room](main.png) | ![Updated room](after.png) |

## Frame times

The low preset cut median frame time by about **31%**. Full quality improved by about **5%** at the median, but its 95th percentile got worse in both runs. Neither preset consistently met a 16.67 ms budget. Use low on this device when responsiveness matters.

| Preset and scene | Build | Median ms, runs 1 / 2 | 95th percentile ms, runs 1 / 2 |
|---|---|---|---|
| Full, closed | Previous | 35.44 / 35.41 | 38.73 / 38.07 |
| Full, closed | Updated | 33.37 / 33.99 | 45.03 / 38.91 |
| Low, open | Previous | 27.67 / 27.76 | 28.70 / 29.40 |
| Low, open | Updated | 18.95 / 19.07 | 20.76 / 20.21 |

The [paired run log](paired.log.txt) alternates the order across two rounds on the same device. The baseline was 028a395 with only the benchmark added (622f596). The updated build used 3a957d1. Compare within each preset. Both output 960×540. Low captures use half-size internal targets and a 512-pixel shadow map. The interactive low preset uses 55% scale. Percent changes compare averages of the two medians.

The capture benchmark warms up for 30 frames and measures 120 more using a monotonic timer around render, submission and a blocking device poll. It reports nearest-rank percentiles. It excludes initialization, physics, scene publication, readback and display presentation. The same static view is reused within each sample. These observations cannot establish sustained FPS, input latency or thermal stability.

## Changes

- The room uses generated sheet metal albedo and normal maps with fasteners, vents, beveled edges and shutter markings. Cooler stair markers and paired wall lights make the two routes easier to distinguish. The updated room has 47 visible instances versus 65 in the earlier Android capture. The number of draw calls stays at 16. Scenery details are cached. Physics geometry is unchanged.
- The post pass uses hardware bilinear reconstruction. Bloom reuses the four edge samples and adds four filtered samples. Low quality turns bloom off and skips the spatial edge filter below 75% scale. Tone mapping, smoke and the output-resolution HUD remain enabled.
- The single-cascade pass uses four filtered comparisons. Back-facing fragments skip the sun shadow lookup. Lighting skips out-of-range point lights and stops at the first empty light slot. Both CPU list builders pack valid entries first. The first cascade shares the view uniform, and per-object mode reuses a fixed empty cluster buffer.
- Touch devices using direct WebGPU start at up to 921,600 output pixels. Below 29 successful submissions per second over 1.5 seconds, the browser steps down to 640,000, 409,600 or 262,144 pixels. Three consecutive windows at 52 or more allow a step back up. The manual low setting still controls internal render scale and shadows. Readback and desktop output sizing are unchanged. Run `node web/resolution.test.mjs` to check caps, skipped frames, recovery and pauses.

## Device checks

| Open | Low quality |
|---|---|
| ![Open](open.png) | ![Low](low.png) |
| Smoke | Optic |
| ![Smoke](smoke.png) | ![Optic](optic.png) |
| Clustered lights | Device restoration |
| ![Cluster](cluster.png) | The restored open image matched the open image byte for byte. |

The headless room and bot crossed the checkpoint with matching results at 30, 60 and 120 Hz. No capture reported a dropped point light or cluster overflow. The four checked-in 320×180 regression images use Linux software Vulkan with all demo features, including dynamics. They differ from the Android graphics-only captures above. The image error thresholds are unchanged.

## Other platforms

The release WebAssembly build and resolution controller tests passed. A live phone browser test is still needed. The bundled headless Chromium shell did not expose a WebGPU adapter on this PC. With installed Chrome, the keyboard checkpoint run, simulated touch readback and a high-DPI direct touch run all passed. Run `$env:RG_BROWSER_CHANNEL="chrome"` then `py scripts/browser_smoke.py` in PowerShell after building the web package. The touch checks simulate a phone on the PC.

![Touch controls in installed Chrome on Windows](touch.png)

GitHub Actions ran 213 tests successfully with one ignored, and passed formatting, Clippy, deterministic replays and the Android, Windows and WebAssembly compile checks on 3b84db8.

The Windows PC rendered the room on the Intel UHD Graphics 620 via Direct3D 12, with dynamics enabled. The four software D3D12 image tests matched the Linux goldens when run serially. Parallel captures crashed on this host, so the test binary serializes GPU capture on Windows. This does not serialize gameplay. Use GNU Binutils with the Windows GNU toolchain. Mixing LLVM dlltool with the bundled GNU linker produced startup crashes here. Rebuilding the Windows dependencies with GNU dlltool and GNU as cleared those crashes.

![Windows Direct3D 12 capture](windows.png)

All 39 Windows infrastructure tests passed after fixing save flushes. The Windows backend flushes file contents with a writable handle and checks that the parent directory still exists. It cannot promise Unix-style directory metadata persistence after power loss. The existing directory sync remains on other platforms.

## Reproduce

Use the pinned Rust toolchain, Android NDK and platform tools. Set the Cargo linker to the installed NDK's aarch64-linux-android26-clang wrapper. On Windows use its .cmd path. Run the following with one authorized device connected.

```sh
rustup target add aarch64-linux-android
cargo build --locked --release --target aarch64-linux-android -p rg-demo --features graphics --bin rg-headless --bin rg-capture
adb shell mkdir -p /data/local/tmp/rg-profile
adb push target/aarch64-linux-android/release/rg-headless target/aarch64-linux-android/release/rg-capture /data/local/tmp/rg-profile/
adb shell 'cd /data/local/tmp/rg-profile && chmod 755 rg-headless rg-capture && ./rg-headless && ./rg-capture --bench closed.ppm closed && ./rg-capture --bench low.ppm low'
adb pull /data/local/tmp/rg-profile/closed.ppm
```

## Remaining engineering work

1. Profile a moving camera and smoke plus optic stress cases with GPU timestamps and a display trace. Separate shadow, material, post and queue costs before changing lighting again. Test mipmaps for distant panel shimmer and measure the memory cost of the generated maps.
2. Add a native Android surface host with touch input, lifecycle recovery, audio focus and an installable package. Validate orientation, suspension and device loss during play.
3. Repeat the [release checks](../release-review.md) on a second GPU family and both memory tiers. Capture 20-minute thermal runs, frame pacing and touch latency. Keep package, creator-tool and multiplayer release gates separate from renderer results.
