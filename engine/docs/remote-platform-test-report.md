# RG Engine — Remote Multi-Platform Test Report

Tested commit `e768a6a` (`main`) on the remote VM (`Ubuntu 24.04.5 LTS`, `x86_64`, 4 vCPU, 15 GiB RAM, 85 GiB free disk) with pinned Rust `1.100.1`.

> [!NOTE]
> The prompt mentioned "NVM4" — assuming speech-to-text for "engine for", matching [README.md](../README.md) and [platform.rs](../crates/infra/src/platform.rs): **Linux/PC**, **Chrome Browser (WASM/WebGPU)**, and **Android**.

## Remote VM Capabilities & Constraints

| Capability | Status on this VM | Strategy used |
|---|---|---|
| Hardware GPU (`/dev/dri`) | Absent | Installed `mesa-vulkan-drivers` (`llvmpipe`, LLVM 20.1.2, Vulkan `1.4.318`) and used Chrome SwiftShader |
| KVM (`/dev/kvm`) | Absent | Used Android Emulator software TCG (`ANDROID_I_WANT_MY_TCG=yes -accel off`) |
| Container Android (`/dev/binder*`, `/dev/ashmem*`) | Absent | Used full QEMU/Android Emulator instead of Redroid/Waydroid |
| Android SDK | Preinstalled (`build-tools` 33–35, `platforms` 34–36, `adb`) | Added `ndk;27.3.13750724`, `emulator` `37.3.10`, and `system-images;android-34;default;x86_64` |
| Chrome / Playwright | Preinstalled (`Google Chrome 158.0.8127.36`, `Playwright 1.65.2`) | Added `wasm32-unknown-unknown` and `wasm-bindgen 0.2.130` |
| Android APK / `GameActivity` shell | Not yet in repo | Verified ARM64 `librg_demo.so` linking and executed `x86_64-linux-android` Bionic binaries via `adb` |

## Summary Matrix

| Platform | Check | Result | Notes |
|---|---|---|---|
| **Linux x86_64** | `cargo test --locked --workspace --all-features` | **PASS** | 53 suites, **197 passed, 0 failed, 1 ignored** (doctest in `rg-input`) |
| **Linux x86_64** | `rg-headless` (30/60/120 fps) | **PASS** | Reference room & bot investigation identical across frame rates |
| **Linux x86_64** | `cargo check -p rg-demo --features desktop,dynamics` | **PASS** | Built cleanly; interactive window not launched |
| **Linux Vulkan** | `rg-capture --software` (7 scenarios) | **PASS** | `open.ppm` == `restore.ppm` byte-for-byte (`sha256: 4ec1c34f...`) |
| **Chrome WebGPU** | Direct swapchain (`/`) | **PARTIAL** | Zero errors, `visible: 70`, `tick: 5`, **blank compositor canvas** (dark on ANGLE SwiftShader-WebGL, white on ANGLE Vulkan) |
| **Chrome WebGPU** | Readback path (`?readback=1`) desktop | **PASS** | Zero errors, toggled Smoke/Optic/Low quality, resized `960×540` → `800×450`, crossed checkpoint (`tick: 903`) |
| **Chrome WebGPU** | Readback path (`?readback=1`) mobile (`390×844`) | **PASS** | Zero errors, `pointer: coarse` detected, virtual left stick + Crouch + Jump visible in play mode |
| **Android ARM64** | `cargo check --workspace --lib --target aarch64-linux-android` | **PASS** | All 18 crates compile |
| **Android ARM64** | `librg_demo.so` (`graphics,dynamics`) link | **PASS** | 129M unstripped ARM64 ELF; `NEEDED` only `libdl.so`, `libc.so` |
| **Android x86_64** | `rg-headless` on API 34 emulator (`adb shell`) | **PASS** | Exact 4-decimal match with Linux output at 30/60/120 fps |
| **Android x86_64** | `rg-capture` on API 34 emulator (`vulkan.ranchu.so`) | **FAIL (emulator)** | Created `VkInstance` + `VkDevice`, then emulator logged `SPIR-V ERROR: 0:0 Invalid source language operand: 10` and segfaulted |

---

## 1. Linux (Ubuntu 24.04 + Lavapipe Vulkan)

- **Workspace tests**: 53 suites, **197 passed, 0 failed, 1 ignored** (`rg-input` doctest).
- **Headless deterministic replays** (`rg-headless`):
  - `Reference room | 360 ticks | foot position Vec3(-0.0000, 0.0015, -6.6239) m | grounded travel 10.0243 m | checkpoint crossed | 30/60/120 fps identical`
  - `Bot investigation | 360 ticks | foot position Vec3(0.0000, 0.0010, -4.3346) m | grounded travel 7.7346 m | checkpoint crossed | 30/60/120 fps identical`
- **Vulkan captures** (`llvmpipe (LLVM 20.1.2, 256 bits) Vulkan`, 960×540):
  - `closed`, `open`, `smoke`, `low`, `restore`: `visible: 66`, `draw_calls: 16`, `shadow_casters: 34`, `dropped_point_lights: 0`, `cluster_overflow: 0`
  - `optic`: `draw_calls: 30` · `cluster`: `draw_calls: 21`
  - `open.ppm` vs `restore.ppm`: **byte-for-byte identical** (`4ec1c34f1b0d38fd6e86bf76955d11b95b3c3271750b7bf51a0a52a9dc5b88b6`)

### Linux Vulkan Captures

| Closed door | Open door (byte-identical to restore) |
|---|---|
| ![Linux Vulkan — closed door](remote-platform-test-media/linux-vulkan-closed.png) | ![Linux Vulkan — open door](remote-platform-test-media/linux-vulkan-open.png) |

| Second-view optic | Smoke sphere |
|---|---|
| ![Linux Vulkan — second-view optic](remote-platform-test-media/linux-vulkan-optic.png) | ![Linux Vulkan — smoke sphere](remote-platform-test-media/linux-vulkan-smoke.png) |

| Clustered lighting & 2 shadow cascades | Low quality (0.5x scale) |
|---|---|
| ![Linux Vulkan — clustered lighting](remote-platform-test-media/linux-vulkan-cluster.png) | ![Linux Vulkan — low quality](remote-platform-test-media/linux-vulkan-low.png) |

Minor visual note: `smoke.png` shows a crisp sphere silhouette edge where the volumetric sphere intersects background geometry.

---

## 2. Chrome Browser (WASM + WebGPU)

Built `rg-demo` release bundle with `wasm-bindgen 0.2.130`: `web/pkg/rg_demo_bg.wasm` (`2.4M`), `web/pkg/rg_demo.js` (`66K`), `node --check web/room.js` passed. Served on `http://localhost:<port>/` and tested in `Google Chrome 158.0.8127.36` via Playwright `1.65.2`.

- **Direct WebGPU surface** (`/`): Initializes SwiftShader adapter (`google / swiftshader`, `visible: 70`, `tick: 5`) with zero console/page errors, **but the compositor canvas is blank** (dark under `--use-angle=swiftshader-webgl`, with warning `"A valid external Instance reference no longer exists."`; white under `--use-angle=vulkan`, washing out the white header text). Matches the software-compositor issue documented in [rendering-physics-implementation.md](rendering-physics-implementation.md).
- **Canvas 2D readback** (`?readback=1`): Zero console/page errors across desktop and mobile:
  - Desktop `960×540`: Full room rendered (`1001/1001` sampled pixels non-black), resized cleanly to `800×450`, toggled `Smoke`/`Optic`/`Low quality` (`aria-pressed` flipped `true` → `false`), entered play mode, walked through open door with `KeyW`, and displayed **`Checkpoint reached`** (`tick: 903`).
  - Phone `390×844` (`has_touch=True`, `pointer: coarse`): Showed touch prompt, entered play mode, and rendered `#touch-controls` (left stick, `Crouch`, `Jump`, `display: block`, `opacity: 1`).

### Chrome WebGPU Captures

| Direct WebGPU (SwiftShader-WebGL) — blank compositor canvas | Readback — initial room (960×540) |
|---|---|
| ![Chrome direct WebGPU](remote-platform-test-media/chrome-direct-swiftshader.png) | ![Chrome readback initial](remote-platform-test-media/chrome-readback-initial.png) |

| Readback — smoke + optic + low quality | Readback — Checkpoint reached |
|---|---|
| ![Chrome readback smoke optic low](remote-platform-test-media/chrome-readback-smoke-optic-low.png) | ![Chrome readback checkpoint](remote-platform-test-media/chrome-readback-checkpoint.png) |

**Readback — mobile touch controls (390×844):**

![Chrome readback mobile touch controls](remote-platform-test-media/chrome-readback-phone.png)

Minor UI notes: at `390×844`, the `#controls` buttons wrap tightly beside the `"Reference Room"` subtitle; in `?readback=1`, the frame image lags slightly behind `room.tick()` under software SwiftShader while `#checkpoint` already flips visible.

---

## 3. Android (NDK `27.3.13750724` + API 34 Emulator)

- **Workspace & ARM64 linking**:
  - `cargo check --locked --workspace --lib --target aarch64-linux-android` passed across all 18 crates.
  - `librg_demo.so` (`aarch64-linux-android`, `--features graphics,dynamics`) linked cleanly; `llvm-readelf -d` shows `NEEDED` only `libdl.so` and `libc.so` (Vulkan is loaded dynamically).
- **Live execution on Android 14 (API 34, `x86_64` AVD `rg_api34`)**:
  - Booted kernel `6.1.23-android14-4-00257-g7e35917775b8-ab9964412` with `/vendor/lib64/hw/vulkan.ranchu.so` under `ANDROID_I_WANT_MY_TCG=yes -accel off -gpu swiftshader_indirect`.
  - **`rg-headless` (3.8M stripped Bionic ELF)**: **PASSED**, identical to Linux to 4 decimal places:
    - `Reference room | 360 ticks | foot position Vec3(-0.0000, 0.0015, -6.6239) m | grounded travel 10.0243 m | checkpoint crossed | 30/60/120 fps identical`
    - `Bot investigation | 360 ticks | foot position Vec3(0.0000, 0.0010, -4.3346) m | grounded travel 7.7346 m | checkpoint crossed | 30/60/120 fps identical`
  - **`rg-capture` (20M stripped Bionic ELF)**: Connected through `vulkan.ranchu.so` and created host `VkInstance` + `VkDevice` (`ASTC emulation:on`), then hit:
    ```text
    SPIR-V ERROR: 0:0 Invalid source language operand: 10
    SPIR-V WARNING: 0:0 Invalid source language operand: 10
    ```
    immediately before the Android Emulator `37.3.10` process crashed with a `Segmentation fault`. That points to a compatibility issue between `naga 29.0.4`'s SPIR-V output (source language operand `10`, WGSL) and the older SwiftShader bundled inside the emulator image.

---

## How to Proceed for Full Release-Gate Testing

1. **Android Vulkan & APK testing**:
   - **CI with KVM**: GitHub Actions `ubuntu-latest` runners expose `/dev/kvm`, enabling hardware-accelerated `reactivecircus/android-emulator-runner` (much faster and avoids TCG).
   - **Add a minimal `GameActivity` + Gradle shell** (`AndroidManifest.xml`, `android-activity`, `jniLibs/arm64-v8a/librg_demo.so`) so an actual APK can be installed and tested via `adb` on emulators and real-device farms (Firebase Test Lab / BrowserStack / local ARM64 phones).
   - **Investigate the SPIR-V operand `10` warning/crash**: Verify on a physical Android Vulkan driver and consider checking `wgpu`/`naga` SPIR-V source-language options or newer emulator/SwiftShader builds.
2. **Browser direct WebGPU swapchain**:
   - Test `/` (without `?readback=1`) on hardware-GPU Chrome (desktop & Android), Firefox, and Safari/WebKit to confirm direct swapchain presentation works outside software SwiftShader.
3. **CI expansion**:
   - Extend [.github/workflows/ci.yml](../../.github/workflows/ci.yml) with Lavapipe `rg-capture --software` + `open`/`restore` byte-comparison, WASM + Playwright `?readback=1` checks, and `aarch64-linux-android` NDK library build checks.
