//! Platform abstraction, capability probing, launch-profile DAG resolution,
//! startup unwind guard, window/safe-area state, and host lifecycle controller
//! (`docs/logic/00.1`, `12.1`, `12.5`).

use crate::InfraError;
use rg_core::PlatformLifecycleEvent;
use std::collections::{BTreeMap, BTreeSet};

/// Supported RG Engine runtime targets (`docs/logic/12.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetPlatform {
    /// Android ARM64 via GameActivity, Vulkan (`wgpu`), CPAL.
    AndroidArm64,
    /// Browser WebAssembly with WebGPU and Web Audio.
    BrowserWasm,
    /// Windows x64 via Direct3D 12 (`wgpu`).
    WindowsDx12,
    /// Linux x64 via Vulkan (`wgpu`).
    LinuxVulkan,
    /// Display-free Linux authoritative server host (no window, GPU, or audio).
    HeadlessLinux,
}

impl TargetPlatform {
    /// Human-readable target label for diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AndroidArm64 => "android-arm64",
            Self::BrowserWasm => "browser-wasm",
            Self::WindowsDx12 => "windows-dx12",
            Self::LinuxVulkan => "linux-vulkan",
            Self::HeadlessLinux => "headless-linux",
        }
    }
}

/// Optional platform permission category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PermissionKind {
    /// Device gyroscope / motion sensor.
    Gyroscope,
    /// Browser Web Audio unlock gesture.
    AudioUnlock,
    /// Browser pointer lock.
    PointerLock,
    /// Diagnostic telemetry export consent.
    Diagnostics,
    /// Network / online transport access.
    Network,
    /// Local persistent document/file picker access.
    Storage,
}

/// Current state of a platform permission.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PermissionState {
    /// Granted by user or OS.
    Granted,
    /// Denied — only the dependent optional feature is disabled.
    Denied,
    /// Not yet requested.
    #[default]
    Prompt,
}

/// Runtime capabilities reported by a platform adapter at startup (`docs/logic/12.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformCapabilities {
    /// Active target platform.
    pub target: TargetPlatform,
    /// Whether a GPU device is present.
    pub has_gpu: bool,
    /// Whether a windowing surface is available.
    pub has_window: bool,
    /// Whether an audio output device is available.
    pub has_audio_output: bool,
    /// Whether the browser origin is secure (HTTPS or localhost).
    pub is_secure_origin: bool,
    /// Whether OS worker threads are available (`false` on single-threaded WASM).
    pub supports_multithreading: bool,
    /// Whether WebGPU/GPU compute passes are supported.
    pub supports_compute: bool,
    /// Whether clustered lighting meets target limits.
    pub supports_clustered_lighting: bool,
    /// Maximum 2D texture dimension in pixels.
    pub max_texture_dim: u32,
    /// Compressed texture family support flags.
    pub supports_bc: bool,
    /// Compressed texture family support flags.
    pub supports_astc: bool,
    /// Compressed texture family support flags.
    pub supports_etc2: bool,
    /// Available storage quota in bytes.
    pub storage_quota_bytes: u64,
    /// Tracked engine memory budget in bytes.
    pub memory_budget_bytes: u64,
    /// Permission states keyed by category.
    pub permissions: BTreeMap<PermissionKind, PermissionState>,
}

impl PlatformCapabilities {
    /// Constructs baseline headless Linux host capabilities.
    pub fn headless_linux(memory_budget_bytes: u64, storage_quota_bytes: u64) -> Self {
        let mut permissions = BTreeMap::new();
        permissions.insert(PermissionKind::Network, PermissionState::Granted);
        permissions.insert(PermissionKind::Storage, PermissionState::Granted);
        Self {
            target: TargetPlatform::HeadlessLinux,
            has_gpu: false,
            has_window: false,
            has_audio_output: false,
            is_secure_origin: true,
            supports_multithreading: true,
            supports_compute: false,
            supports_clustered_lighting: false,
            max_texture_dim: 0,
            supports_bc: false,
            supports_astc: false,
            supports_etc2: false,
            storage_quota_bytes,
            memory_budget_bytes,
            permissions,
        }
    }

    /// Queries a permission state (defaults to `Prompt` if unrecorded).
    pub fn permission(&self, kind: PermissionKind) -> PermissionState {
        self.permissions
            .get(&kind)
            .copied()
            .unwrap_or(PermissionState::Prompt)
    }
}

/// Minimum platform requirements declared by a project profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileRequirements {
    /// Whether rendering GPU access is mandatory.
    pub require_gpu: bool,
    /// Whether a presentation window/surface is mandatory.
    pub require_window: bool,
    /// Whether audio output hardware is mandatory.
    pub require_audio_output: bool,
    /// Whether a secure origin is mandatory (browsers).
    pub require_secure_origin: bool,
    /// Minimum required 2D texture dimension when `require_gpu` is true.
    pub min_texture_dim: u32,
    /// Minimum required memory budget in bytes.
    pub min_memory_bytes: u64,
    /// Minimum required storage quota in bytes.
    pub min_storage_bytes: u64,
    /// Optional capability fallback switches.
    pub prefer_gyro: bool,
    /// Whether clustered lighting is desired (falls back to per-object if unsupported).
    pub prefer_clustered_lighting: bool,
}

impl ProfileRequirements {
    /// Headless server requirements (no GPU, window, or audio output).
    pub const fn headless(min_memory_bytes: u64, min_storage_bytes: u64) -> Self {
        Self {
            require_gpu: false,
            require_window: false,
            require_audio_output: false,
            require_secure_origin: false,
            min_texture_dim: 0,
            min_memory_bytes,
            min_storage_bytes,
            prefer_gyro: false,
            prefer_clustered_lighting: false,
        }
    }

    /// Interactive client requirements.
    pub const fn client(
        min_texture_dim: u32,
        min_memory_bytes: u64,
        min_storage_bytes: u64,
    ) -> Self {
        Self {
            require_gpu: true,
            require_window: true,
            require_audio_output: false,
            require_secure_origin: true,
            min_texture_dim,
            min_memory_bytes,
            min_storage_bytes,
            prefer_gyro: true,
            prefer_clustered_lighting: true,
        }
    }
}

/// Named fallback selected during startup capability negotiation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallbackChoice {
    /// Feature name.
    pub feature: &'static str,
    /// Named fallback path selected.
    pub fallback: &'static str,
    /// Explanation of why the fallback was selected.
    pub reason: &'static str,
}

/// Negotiated capability report emitted before loading the entry world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityReport {
    /// Target platform label.
    pub target: TargetPlatform,
    /// Whether gyro input is active (false selects touch controls fallback).
    pub use_gyro: bool,
    /// Whether clustered lighting is enabled (false selects per-object lights).
    pub use_clustered_lighting: bool,
    /// Whether background worker threads are active (false uses bounded single-thread slices).
    pub use_worker_threads: bool,
    /// All active fallbacks chosen for optional features.
    pub fallbacks: Vec<FallbackChoice>,
}

/// Validates `caps` against `req`, selecting named fallbacks for optional features or
/// returning a descriptive [`InfraError::MissingCapability`] before loading the world.
pub fn negotiate_capabilities(
    caps: &PlatformCapabilities,
    req: &ProfileRequirements,
) -> Result<CapabilityReport, InfraError> {
    let target = caps.target.label().to_string();
    if req.require_gpu && !caps.has_gpu {
        return Err(InfraError::MissingCapability {
            capability: "gpu".into(),
            target,
            remedy: "select headless profile or run on a device with Vulkan/DX12/WebGPU".into(),
        });
    }
    if req.require_window && !caps.has_window {
        return Err(InfraError::MissingCapability {
            capability: "window".into(),
            target,
            remedy: "attach a native window, Android surface, or browser canvas".into(),
        });
    }
    if req.require_audio_output && !caps.has_audio_output {
        return Err(InfraError::MissingCapability {
            capability: "audio_output".into(),
            target,
            remedy: "enable an audio backend or disable mandatory audio output".into(),
        });
    }
    if req.require_secure_origin
        && caps.target == TargetPlatform::BrowserWasm
        && !caps.is_secure_origin
    {
        return Err(InfraError::MissingCapability {
            capability: "secure_origin".into(),
            target,
            remedy: "serve the browser build over HTTPS or localhost".into(),
        });
    }
    if req.require_gpu && caps.max_texture_dim < req.min_texture_dim {
        return Err(InfraError::MissingCapability {
            capability: format!("max_texture_dim>={}", req.min_texture_dim),
            target,
            remedy: format!(
                "device supports {} px textures; lower the minimum profile or upgrade driver",
                caps.max_texture_dim
            ),
        });
    }
    if caps.memory_budget_bytes < req.min_memory_bytes {
        return Err(InfraError::MissingCapability {
            capability: format!("memory_budget>={}", req.min_memory_bytes),
            target,
            remedy: "select a lower device profile budget".into(),
        });
    }
    if caps.storage_quota_bytes < req.min_storage_bytes {
        return Err(InfraError::MissingCapability {
            capability: format!("storage_quota>={}", req.min_storage_bytes),
            target,
            remedy: "free replaceable cache or reduce selected offline chapters".into(),
        });
    }

    let mut fallbacks = Vec::new();
    let use_gyro = if req.prefer_gyro {
        match caps.permission(PermissionKind::Gyroscope) {
            PermissionState::Granted => true,
            PermissionState::Denied | PermissionState::Prompt => {
                fallbacks.push(FallbackChoice {
                    feature: "gyroscope",
                    fallback: "touch_controls",
                    reason: "optional gyro permission not granted",
                });
                false
            }
        }
    } else {
        false
    };

    let use_clustered_lighting = if req.prefer_clustered_lighting && caps.has_gpu {
        if caps.supports_clustered_lighting {
            true
        } else {
            fallbacks.push(FallbackChoice {
                feature: "clustered_lighting",
                fallback: "per_object_lighting",
                reason: "adapter lacks clustered lighting capability",
            });
            false
        }
    } else {
        false
    };

    let use_worker_threads = if caps.supports_multithreading {
        true
    } else {
        fallbacks.push(FallbackChoice {
            feature: "multithreading",
            fallback: "single_thread_sliced_jobs",
            reason: "environment lacks worker thread support",
        });
        false
    };

    if !caps.has_audio_output {
        fallbacks.push(FallbackChoice {
            feature: "audio_output",
            fallback: "silent_captions_and_headless_hearing",
            reason: "no audio output hardware present",
        });
    }

    Ok(CapabilityReport {
        target: caps.target,
        use_gyro,
        use_clustered_lighting,
        use_worker_threads,
        fallbacks,
    })
}

/// A module node in a launch profile dependency graph (`docs/logic/00.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchModule {
    /// Stable module identifier.
    pub id: String,
    /// Version tag frozen for the run.
    pub version: u32,
    /// Whether this module is enabled by the author.
    pub enabled: bool,
    /// Required dependencies (must exist and be enabled).
    pub required_deps: Vec<String>,
    /// Optional dependencies with a declared absent behavior.
    pub optional_deps: Vec<(String, String)>,
}

/// Frozen launch closure sorted in deterministic topological startup order (`docs/logic/00.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedLaunchProfile {
    /// Startup order (dependencies before dependents).
    pub startup_order: Vec<String>,
    /// Frozen module versions.
    pub versions: BTreeMap<String, u32>,
    /// Absent optional dependencies and their declared fallback behavior.
    pub absent_optional: Vec<(String, String, String)>,
}

/// Resolves a launch profile via deterministic DFS with visiting/complete marks (`docs/logic/00.1`).
///
/// Reports the exact cycle chain, missing required dependency, or disabled required dependency chain.
pub fn resolve_launch_profile(
    roots: &[&str],
    modules: &[LaunchModule],
) -> Result<ResolvedLaunchProfile, InfraError> {
    let mut map: BTreeMap<&str, &LaunchModule> = BTreeMap::new();
    for m in modules {
        if map.insert(m.id.as_str(), m).is_some() {
            return Err(InfraError::Invalid("duplicate launch module ID"));
        }
    }

    let mut sorted_roots: Vec<&str> = roots.to_vec();
    sorted_roots.sort_unstable();
    sorted_roots.dedup();

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mark {
        Visiting,
        Complete,
    }

    let mut marks: BTreeMap<&str, Mark> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    let mut versions: BTreeMap<String, u32> = BTreeMap::new();
    let mut absent_optional: Vec<(String, String, String)> = Vec::new();

    #[allow(clippy::too_many_arguments)]
    fn visit<'a>(
        id: &'a str,
        chain: &mut Vec<String>,
        map: &BTreeMap<&'a str, &'a LaunchModule>,
        marks: &mut BTreeMap<&'a str, Mark>,
        order: &mut Vec<String>,
        versions: &mut BTreeMap<String, u32>,
        absent_optional: &mut Vec<(String, String, String)>,
    ) -> Result<(), InfraError> {
        if let Some(&mark) = marks.get(id) {
            if mark == Mark::Complete {
                return Ok(());
            }
            let pos = chain.iter().position(|s| s == id).unwrap_or(0);
            let mut cycle = chain[pos..].to_vec();
            cycle.push(id.to_string());
            return Err(InfraError::Cycle(cycle.join(" -> ")));
        }

        let Some(module) = map.get(id).copied() else {
            let mut req_chain = chain.clone();
            req_chain.push(id.to_string());
            return Err(InfraError::Missing(req_chain.join(" -> ")));
        };
        if !module.enabled {
            let mut req_chain = chain.clone();
            req_chain.push(format!("{id} (disabled)"));
            return Err(InfraError::Missing(req_chain.join(" -> ")));
        }

        marks.insert(id, Mark::Visiting);
        chain.push(id.to_string());

        let mut req_deps: Vec<&str> = module.required_deps.iter().map(String::as_str).collect();
        req_deps.sort_unstable();
        for dep in req_deps {
            visit(dep, chain, map, marks, order, versions, absent_optional)?;
        }

        let mut opt_deps: Vec<(&str, &str)> = module
            .optional_deps
            .iter()
            .map(|(d, b)| (d.as_str(), b.as_str()))
            .collect();
        opt_deps.sort_unstable_by_key(|(d, _)| *d);
        for (dep, absent_behavior) in opt_deps {
            match map.get(dep).copied() {
                Some(m) if m.enabled => {
                    visit(dep, chain, map, marks, order, versions, absent_optional)?;
                }
                _ => {
                    absent_optional.push((
                        id.to_string(),
                        dep.to_string(),
                        absent_behavior.to_string(),
                    ));
                }
            }
        }

        chain.pop();
        marks.insert(id, Mark::Complete);
        versions.insert(id.to_string(), module.version);
        order.push(id.to_string());
        Ok(())
    }

    for root in sorted_roots {
        visit(
            root,
            &mut stack,
            &map,
            &mut marks,
            &mut order,
            &mut versions,
            &mut absent_optional,
        )?;
    }

    Ok(ResolvedLaunchProfile {
        startup_order: order,
        versions,
        absent_optional,
    })
}

/// Tracks initialized services and unwinds them strictly in reverse dependency order on failure (`12.1`).
#[derive(Debug, Default)]
pub struct StartupGuard {
    initialized: Vec<String>,
}

impl StartupGuard {
    /// Records that `service` completed initialization.
    pub fn mark_initialized(&mut self, service: impl Into<String>) {
        self.initialized.push(service.into());
    }

    /// Returns the list of currently initialized services in startup order.
    pub fn initialized(&self) -> &[String] {
        &self.initialized
    }

    /// Unwinds only initialized services in reverse order, passing each name to `shutdown`.
    pub fn unwind_reverse(&mut self, mut shutdown: impl FnMut(&str)) -> Vec<String> {
        let mut order = Vec::with_capacity(self.initialized.len());
        while let Some(name) = self.initialized.pop() {
            shutdown(&name);
            order.push(name);
        }
        order
    }
}

/// Window surface dimensions, pixel density, safe area, and coalesced resize state (`12.1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSurfaceState {
    /// Physical width in pixels.
    pub width_px: u32,
    /// Physical height in pixels.
    pub height_px: u32,
    /// Display scale factor (physical pixels per logical unit).
    pub pixel_density: f32,
    /// Orientation in degrees (0, 90, 180, 270).
    pub orientation_deg: u16,
    /// Safe-area insets in logical units `(left, top, right, bottom)`.
    pub safe_insets_logical: [f32; 4],
    /// Whether drawing is suspended due to zero-size or lost surface.
    pub suspended: bool,
    /// Number of coalesced resize updates pending rebuild.
    pub pending_resizes: u32,
}

impl WindowSurfaceState {
    /// Constructs surface state and auto-suspends if dimensions are zero.
    pub fn new(width_px: u32, height_px: u32, pixel_density: f32, orientation_deg: u16) -> Self {
        let density = if pixel_density.is_finite() && pixel_density > 0.0 {
            pixel_density
        } else {
            1.0
        };
        Self {
            width_px,
            height_px,
            pixel_density: density,
            orientation_deg: orientation_deg % 360,
            safe_insets_logical: [0.0; 4],
            suspended: width_px == 0 || height_px == 0,
            pending_resizes: 0,
        }
    }

    /// Coalesces a resize notification; zero size suspends rendering immediately.
    pub fn queue_resize(&mut self, width_px: u32, height_px: u32) {
        self.width_px = width_px;
        self.height_px = height_px;
        self.suspended = width_px == 0 || height_px == 0;
        self.pending_resizes = self.pending_resizes.saturating_add(1);
    }

    /// Marks size-dependent render targets rebuilt for the latest coalesced dimensions.
    pub fn acknowledge_resize(&mut self) -> (u32, u32) {
        self.pending_resizes = 0;
        (self.width_px, self.height_px)
    }

    /// Converts a logical coordinate to physical pixels using current density.
    pub fn logical_to_physical(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.pixel_density, y * self.pixel_density)
    }

    /// Converts a physical coordinate to logical units using current density.
    pub fn physical_to_logical(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.pixel_density, y / self.pixel_density)
    }
}

/// Host lifecycle state machine enforcing generation bumps, personal-vs-shared pause rules,
/// and GPU/audio recovery flags (`docs/logic/12.5`, `01.5`, `03.4`, `04.1`).
#[derive(Debug, Clone)]
pub struct HostLifecycleController {
    /// Whether this host runs a shared multiplayer world (personal suspension never pauses it).
    pub is_shared_world: bool,
    /// Whether the app is currently suspended.
    pub suspended: bool,
    /// Whether the window has input focus.
    pub focused: bool,
    /// Whether a GPU device loss requires recreating device resources from pinned descriptions.
    pub needs_gpu_rebuild: bool,
    /// Whether audio output needs route/anchor recovery.
    pub needs_audio_rebuild: bool,
    /// Whether browser/mobile audio awaits a user unlock gesture.
    pub awaiting_user_gesture: bool,
    /// Whether pointer lock is permitted (only after explicit gesture while focused).
    pub pointer_lock_allowed: bool,
    /// Whether held inputs must be synthetically canceled at the next intent phase.
    pub cancel_pending_inputs: bool,
    /// Monotonic input capture generation bumped on focus loss, suspend, or surface loss.
    pub capture_gen: u64,
    /// Monotonic audio playback generation bumped on audio route loss/restore or checkpoint restore.
    pub playback_gen: u64,
    /// Current window surface state.
    pub surface: WindowSurfaceState,
    /// Services marked for cleanup on exit.
    active_scopes: BTreeSet<String>,
}

impl HostLifecycleController {
    /// Creates a lifecycle controller for local (`is_shared_world = false`) or shared worlds.
    pub fn new(is_shared_world: bool, surface: WindowSurfaceState, needs_gesture: bool) -> Self {
        Self {
            is_shared_world,
            suspended: surface.suspended,
            focused: true,
            needs_gpu_rebuild: false,
            needs_audio_rebuild: false,
            awaiting_user_gesture: needs_gesture,
            pointer_lock_allowed: false,
            cancel_pending_inputs: false,
            capture_gen: 1,
            playback_gen: 1,
            surface,
            active_scopes: BTreeSet::new(),
        }
    }

    /// Registers an active scoped subsystem for deterministic shutdown auditing.
    pub fn register_scope(&mut self, name: impl Into<String>) {
        self.active_scopes.insert(name.into());
    }

    /// Returns `true` if personal simulation should pause (always `false` for shared worlds).
    pub const fn should_pause_simulation(&self) -> bool {
        !self.is_shared_world && self.suspended
    }

    /// Applies one [`PlatformLifecycleEvent`].
    pub fn handle_event(&mut self, event: PlatformLifecycleEvent) {
        match event {
            PlatformLifecycleEvent::Suspend => {
                self.suspended = true;
                self.focused = false;
                self.pointer_lock_allowed = false;
                self.cancel_pending_inputs = true;
                self.capture_gen = self.capture_gen.wrapping_add(1);
                self.surface.suspended = true;
            }
            PlatformLifecycleEvent::Resume => {
                self.suspended = false;
                self.surface.suspended = self.needs_gpu_rebuild
                    || self.surface.width_px == 0
                    || self.surface.height_px == 0;
                self.capture_gen = self.capture_gen.wrapping_add(1);
            }
            PlatformLifecycleEvent::FocusLost => {
                self.focused = false;
                self.pointer_lock_allowed = false;
                self.cancel_pending_inputs = true;
                self.capture_gen = self.capture_gen.wrapping_add(1);
            }
            PlatformLifecycleEvent::FocusGained => {
                self.focused = true;
            }
            PlatformLifecycleEvent::Resize { width, height } => {
                self.surface.queue_resize(width, height);
                if self.needs_gpu_rebuild {
                    self.surface.suspended = true;
                }
                if width == 0 || height == 0 {
                    self.pointer_lock_allowed = false;
                    self.cancel_pending_inputs = true;
                }
            }
            PlatformLifecycleEvent::DeviceLost => {
                self.needs_gpu_rebuild = true;
                self.surface.suspended = true;
                self.pointer_lock_allowed = false;
                self.cancel_pending_inputs = true;
                self.capture_gen = self.capture_gen.wrapping_add(1);
            }
            PlatformLifecycleEvent::AudioOutputLost => {
                self.needs_audio_rebuild = true;
                self.playback_gen = self.playback_gen.wrapping_add(1);
            }
            PlatformLifecycleEvent::AudioOutputRestored => {
                self.needs_audio_rebuild = false;
                self.playback_gen = self.playback_gen.wrapping_add(1);
            }
            PlatformLifecycleEvent::UserGestureUnlocked => {
                self.awaiting_user_gesture = false;
                if self.focused && !self.suspended {
                    self.pointer_lock_allowed = true;
                }
            }
        }
    }

    /// Clears the pending cancellation flag after the input owner drains synthetic cancels.
    pub fn take_cancel_inputs_flag(&mut self) -> bool {
        let flag = self.cancel_pending_inputs;
        self.cancel_pending_inputs = false;
        flag
    }

    /// Marks GPU recovery complete from pinned resource descriptions.
    pub fn acknowledge_gpu_rebuilt(&mut self) {
        self.needs_gpu_rebuild = false;
        self.surface.suspended = self.surface.width_px == 0 || self.surface.height_px == 0;
    }

    /// Bumps playback generation after checkpoint restore (`docs/logic/03.4`).
    pub fn bump_playback_gen_on_restore(&mut self) {
        self.playback_gen = self.playback_gen.wrapping_add(1);
    }

    /// Drains all registered scopes during shutdown.
    pub fn shutdown_scopes(&mut self) -> Vec<String> {
        let scopes: Vec<String> = self.active_scopes.iter().rev().cloned().collect();
        self.active_scopes.clear();
        scopes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_profile_detects_cycles_missing_and_disabled_chains() {
        let mods = vec![
            LaunchModule {
                id: "entry".into(),
                version: 1,
                enabled: true,
                required_deps: vec!["a".into()],
                optional_deps: vec![("opt".into(), "skip_optional".into())],
            },
            LaunchModule {
                id: "a".into(),
                version: 2,
                enabled: true,
                required_deps: vec!["b".into()],
                optional_deps: vec![],
            },
            LaunchModule {
                id: "b".into(),
                version: 3,
                enabled: true,
                required_deps: vec!["a".into()],
                optional_deps: vec![],
            },
        ];
        let err = resolve_launch_profile(&["entry"], &mods).unwrap_err();
        assert!(
            matches!(err, InfraError::Cycle(ref s) if s == "a -> b -> a"),
            "{err:?}"
        );

        let mut fixed = mods;
        fixed[2].required_deps.clear();
        let resolved = resolve_launch_profile(&["entry"], &fixed).unwrap();
        assert_eq!(resolved.startup_order, vec!["b", "a", "entry"]);
        assert_eq!(resolved.absent_optional.len(), 1);

        fixed[2].enabled = false;
        let disabled = resolve_launch_profile(&["entry"], &fixed).unwrap_err();
        assert!(matches!(disabled, InfraError::Missing(ref s) if s.contains("b (disabled)")));
    }

    #[test]
    fn lifecycle_and_capabilities_handle_fallbacks_and_shared_world_pause() {
        let mut caps = PlatformCapabilities::headless_linux(512 * 1024 * 1024, 1024 * 1024 * 1024);
        caps.permissions
            .insert(PermissionKind::Gyroscope, PermissionState::Denied);
        let req = ProfileRequirements::headless(256 * 1024 * 1024, 64 * 1024 * 1024);
        let report = negotiate_capabilities(&caps, &req).unwrap();
        assert!(!report.use_gyro);
        assert!(
            report
                .fallbacks
                .iter()
                .any(|f| f.fallback == "silent_captions_and_headless_hearing")
        );

        let client_req = ProfileRequirements::client(1024, 128, 128);
        assert!(matches!(
            negotiate_capabilities(&caps, &client_req),
            Err(InfraError::MissingCapability { capability, .. }) if capability == "gpu"
        ));

        let mut shared =
            HostLifecycleController::new(true, WindowSurfaceState::new(1280, 720, 1.0, 0), true);
        shared.handle_event(PlatformLifecycleEvent::Suspend);
        assert!(!shared.should_pause_simulation());
        assert!(shared.take_cancel_inputs_flag());
        assert_eq!(shared.capture_gen, 2);

        shared.handle_event(PlatformLifecycleEvent::Resize {
            width: 0,
            height: 720,
        });
        assert!(shared.surface.suspended);
        shared.handle_event(PlatformLifecycleEvent::DeviceLost);
        assert!(shared.needs_gpu_rebuild);
    }
}
