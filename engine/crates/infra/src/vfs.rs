//! Virtual filesystem mounts, traversal rejection, archive safety bounds,
//! quota-checked storage, co-op exclusive write leases, atomic generation-swap saves,
//! and idempotent outbox/reward ledgers (`docs/logic/09.5`, `12.4`, `13.2`, `13.5`, `13.6`).

use crate::InfraError;
use crate::hash::{Sha256Digest, crc32, sha256};
use std::collections::{BTreeMap, BTreeSet};

/// Strictly separated logical mount domains (`docs/logic/12.4`, `13.5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MountKind {
    /// Immutable verified content packs (read-only).
    ReadOnlyPacks,
    /// Editable creator project workspaces and autosave journals.
    EditableProjects,
    /// Durable campaign saves and terminal outboxes (never inside replaceable cache).
    Saves,
    /// Replaceable download/decode caches (safe to evict under pressure).
    ReplaceableCache,
    /// Consent-gated diagnostic reports and crash logs.
    Diagnostics,
    /// Local device/input/accessibility settings independent of campaign saves.
    LocalSettings,
}

impl MountKind {
    /// Returns `true` if writes are forbidden on this mount.
    pub const fn is_read_only(self) -> bool {
        matches!(self, Self::ReadOnlyPacks)
    }

    /// Human-readable mount label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ReadOnlyPacks => "packs",
            Self::EditableProjects => "projects",
            Self::Saves => "saves",
            Self::ReplaceableCache => "cache",
            Self::Diagnostics => "diagnostics",
            Self::LocalSettings => "settings",
        }
    }
}

/// Bounds enforced when reading archives or resolving paths (`docs/logic/10.3`, `12.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveBounds {
    /// Maximum number of entries in an archive.
    pub max_entries: usize,
    /// Maximum path segment depth.
    pub max_depth: usize,
    /// Maximum decoded size of a single entry in bytes.
    pub max_entry_bytes: u64,
    /// Maximum total decoded bytes across an archive.
    pub max_total_bytes: u64,
    /// Maximum allowed decoded/compressed expansion ratio.
    pub max_expansion_ratio: u32,
}

impl Default for ArchiveBounds {
    fn default() -> Self {
        Self {
            max_entries: 16_384,
            max_depth: 16,
            max_entry_bytes: 64 * 1024 * 1024,
            max_total_bytes: 512 * 1024 * 1024,
            max_expansion_ratio: 16,
        }
    }
}

/// Canonical validated logical path strictly confined inside one [`MountKind`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MountPath {
    mount: MountKind,
    relative: String,
}

impl MountPath {
    /// Parses and validates `relative` inside `mount`, rejecting traversal (`..`, `.`),
    /// absolute roots, backslashes, null bytes, empty segments, and excessive depth.
    pub fn new(mount: MountKind, relative: &str, max_depth: usize) -> Result<Self, InfraError> {
        if relative.is_empty()
            || relative.starts_with('/')
            || relative.ends_with('/')
            || relative.contains('\\')
            || relative.contains('\0')
            || relative.contains(':')
        {
            return Err(InfraError::PathViolation(format!(
                "invalid path '{relative}' in mount '{}'",
                mount.label()
            )));
        }
        let mut segments = Vec::new();
        for seg in relative.split('/') {
            if seg.is_empty()
                || seg == "."
                || seg == ".."
                || seg.starts_with(".rg_tmp_")
                || seg.ends_with(' ')
                || seg.ends_with('.')
                || seg.chars().any(char::is_control)
            {
                return Err(InfraError::PathViolation(format!(
                    "disallowed segment '{seg}' in '{relative}'"
                )));
            }
            let stem = seg.split('.').next().unwrap_or(seg);
            if matches!(
                stem.to_ascii_uppercase().as_str(),
                "CON"
                    | "PRN"
                    | "AUX"
                    | "NUL"
                    | "COM1"
                    | "COM2"
                    | "COM3"
                    | "COM4"
                    | "COM5"
                    | "COM6"
                    | "COM7"
                    | "COM8"
                    | "COM9"
                    | "LPT1"
                    | "LPT2"
                    | "LPT3"
                    | "LPT4"
                    | "LPT5"
                    | "LPT6"
                    | "LPT7"
                    | "LPT8"
                    | "LPT9"
            ) {
                return Err(InfraError::PathViolation(format!(
                    "reserved device name '{seg}' in '{relative}'"
                )));
            }
            segments.push(seg);
        }
        if segments.len() > max_depth {
            return Err(InfraError::PathViolation(format!(
                "path '{relative}' exceeds max depth {max_depth}"
            )));
        }
        Ok(Self {
            mount,
            relative: segments.join("/"),
        })
    }

    /// Returns the owning mount.
    pub const fn mount(&self) -> MountKind {
        self.mount
    }

    /// Returns the validated relative path.
    pub fn relative(&self) -> &str {
        &self.relative
    }

    /// Lowercase key for rejecting case-colliding ambiguous archive entries across OSes.
    pub fn canonical_fold_key(&self) -> String {
        format!("{}:{}", self.mount.label(), self.relative.to_lowercase())
    }
}

/// Validates a set of archive paths for duplicates and cross-OS case collisions.
pub fn validate_unique_paths(paths: &[MountPath], bounds: ArchiveBounds) -> Result<(), InfraError> {
    if paths.len() > bounds.max_entries {
        return Err(InfraError::PathViolation(
            "archive exceeds max entry count".into(),
        ));
    }
    let mut seen = BTreeSet::new();
    for p in paths {
        if !seen.insert(p.canonical_fold_key()) {
            return Err(InfraError::PathViolation(format!(
                "ambiguous or duplicate archive entry '{}'",
                p.relative()
            )));
        }
    }
    Ok(())
}

/// Storage backend abstraction supporting quota checks, read/write, and fault injection.
pub trait StorageBackend {
    /// Reads all bytes at `path`.
    fn read(&self, path: &MountPath) -> Result<Vec<u8>, InfraError>;
    /// Writes bytes at `path`, replacing any prior contents.
    fn write(&mut self, path: &MountPath, bytes: &[u8]) -> Result<(), InfraError>;
    /// Removes `path` if present, returning whether it existed.
    fn remove(&mut self, path: &MountPath) -> Result<bool, InfraError>;
    /// Returns `true` if `path` exists.
    fn exists(&self, path: &MountPath) -> bool;
    /// Lists all keys inside `mount` in deterministic order.
    fn list(&self, mount: MountKind) -> Vec<MountPath>;
    /// Returns remaining writable quota bytes for `mount`.
    fn free_bytes(&self, mount: MountKind) -> u64;
    /// Appends `bytes` to `path` (creating it if absent). Defaults to read-modify-write.
    fn append(&mut self, path: &MountPath, bytes: &[u8]) -> Result<(), InfraError> {
        let mut existing = if self.exists(path) {
            self.read(path)?
        } else {
            Vec::new()
        };
        existing.extend_from_slice(bytes);
        self.write(path, &existing)
    }
    /// Flushes durable storage state for `mount`. Defaults to no-op for in-memory backends.
    fn sync(&mut self, _mount: MountKind) -> Result<(), InfraError> {
        Ok(())
    }
    /// Atomically replaces `dst` with `src` within the same mount. Defaults to write + remove.
    fn atomic_rename(&mut self, src: &MountPath, dst: &MountPath) -> Result<(), InfraError> {
        if src.mount != dst.mount {
            return Err(InfraError::PathViolation(
                "cross-mount atomic rename is not allowed".into(),
            ));
        }
        if src.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(src.mount.label()));
        }
        let data = self.read(src)?;
        self.write(dst, &data)?;
        let _ = self.remove(src)?;
        Ok(())
    }
}

/// In-memory storage backend with per-mount quotas and deterministic fault injection for tests.
#[derive(Debug, Default, Clone)]
pub struct MemoryStorageBackend {
    files: BTreeMap<MountPath, Vec<u8>>,
    quotas: BTreeMap<MountKind, u64>,
    /// Optional truncated write limit for simulating torn/interrupted writes.
    pub inject_torn_write_bytes: Option<usize>,
    /// When `true`, writes fail with a simulated I/O error.
    pub inject_write_failure: bool,
}

impl MemoryStorageBackend {
    /// Creates an empty backend with generous default quotas per mount.
    pub fn new(default_quota_bytes: u64) -> Self {
        let mut quotas = BTreeMap::new();
        for mount in [
            MountKind::ReadOnlyPacks,
            MountKind::EditableProjects,
            MountKind::Saves,
            MountKind::ReplaceableCache,
            MountKind::Diagnostics,
            MountKind::LocalSettings,
        ] {
            quotas.insert(mount, default_quota_bytes);
        }
        Self {
            files: BTreeMap::new(),
            quotas,
            inject_torn_write_bytes: None,
            inject_write_failure: false,
        }
    }

    /// Sets the quota in bytes for one mount.
    pub fn set_quota(&mut self, mount: MountKind, quota_bytes: u64) {
        self.quotas.insert(mount, quota_bytes);
    }

    /// Seeds an immutable pack file (bypasses read-only check strictly for test/host mounting).
    pub fn seed_readonly(&mut self, path: MountPath, bytes: Vec<u8>) {
        self.files.insert(path, bytes);
    }

    /// Corrupts one byte at `offset` in `path` for failure-recovery tests.
    pub fn corrupt_byte(&mut self, path: &MountPath, offset: usize) -> bool {
        if let Some(buf) = self.files.get_mut(path)
            && let Some(b) = buf.get_mut(offset)
        {
            *b ^= 0xff;
            return true;
        }
        false
    }

    fn used_bytes(&self, mount: MountKind) -> u64 {
        self.files
            .iter()
            .filter(|(p, _)| p.mount == mount)
            .map(|(_, data)| data.len() as u64)
            .sum()
    }
}

impl StorageBackend for MemoryStorageBackend {
    fn read(&self, path: &MountPath) -> Result<Vec<u8>, InfraError> {
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| InfraError::Missing(format!("{}:{}", path.mount.label(), path.relative)))
    }

    fn write(&mut self, path: &MountPath, bytes: &[u8]) -> Result<(), InfraError> {
        if path.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(path.mount.label()));
        }
        if self.inject_write_failure {
            return Err(InfraError::Storage("injected write failure".into()));
        }
        let existing_len = self.files.get(path).map_or(0u64, |b| b.len() as u64);
        let used = self.used_bytes(path.mount).saturating_sub(existing_len);
        let quota = self.quotas.get(&path.mount).copied().unwrap_or(0);
        let new_len = bytes.len() as u64;
        if used.saturating_add(new_len) > quota {
            return Err(InfraError::BudgetExhausted {
                pool: path.mount.label().into(),
                requested: new_len,
                available: quota.saturating_sub(used),
            });
        }
        let payload = if let Some(limit) = self.inject_torn_write_bytes.take() {
            bytes[..bytes.len().min(limit)].to_vec()
        } else {
            bytes.to_vec()
        };
        self.files.insert(path.clone(), payload);
        Ok(())
    }

    fn remove(&mut self, path: &MountPath) -> Result<bool, InfraError> {
        if path.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(path.mount.label()));
        }
        Ok(self.files.remove(path).is_some())
    }

    fn exists(&self, path: &MountPath) -> bool {
        self.files.contains_key(path)
    }

    fn list(&self, mount: MountKind) -> Vec<MountPath> {
        self.files
            .keys()
            .filter(|p| p.mount == mount)
            .cloned()
            .collect()
    }

    fn free_bytes(&self, mount: MountKind) -> u64 {
        let quota = self.quotas.get(&mount).copied().unwrap_or(0);
        quota.saturating_sub(self.used_bytes(mount))
    }
}

/// Filesystem-backed storage confined strictly inside a root directory (`docs/logic/12.4`).
///
/// Rejects path traversal, absolute escapes, symlink components, and writes to read-only mounts;
/// enforces per-mount quota accounting; and commits writes via temp file + `sync_all()` + atomic rename.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct FsStorageBackend {
    root: std::path::PathBuf,
    quotas: BTreeMap<MountKind, u64>,
    max_depth: usize,
    temp_counter: u64,
    dirty_files: BTreeMap<MountKind, BTreeSet<std::path::PathBuf>>,
    dirty_dirs: BTreeMap<MountKind, BTreeSet<std::path::PathBuf>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl FsStorageBackend {
    /// Creates a confined filesystem backend rooted at `root` (created if missing).
    pub fn new(
        root: impl Into<std::path::PathBuf>,
        default_quota_bytes: u64,
    ) -> Result<Self, InfraError> {
        let root_raw = root.into();
        std::fs::create_dir_all(&root_raw)
            .map_err(|e| InfraError::Storage(format!("failed to create storage root: {e}")))?;
        let canonical = std::fs::canonicalize(&root_raw).map_err(|e| {
            InfraError::Storage(format!("failed to canonicalize storage root: {e}"))
        })?;
        let mut quotas = BTreeMap::new();
        for mount in [
            MountKind::ReadOnlyPacks,
            MountKind::EditableProjects,
            MountKind::Saves,
            MountKind::ReplaceableCache,
            MountKind::Diagnostics,
            MountKind::LocalSettings,
        ] {
            quotas.insert(mount, default_quota_bytes);
        }
        Ok(Self {
            root: canonical,
            quotas,
            max_depth: ArchiveBounds::default().max_depth,
            temp_counter: 0,
            dirty_files: BTreeMap::new(),
            dirty_dirs: BTreeMap::new(),
        })
    }

    /// Sets the quota in bytes for one mount.
    pub fn set_quota(&mut self, mount: MountKind, quota_bytes: u64) {
        self.quotas.insert(mount, quota_bytes);
    }

    /// Returns the canonicalized root directory of this backend.
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    fn ensure_confined_parent(
        &self,
        mount: MountKind,
        target: &std::path::Path,
    ) -> Result<std::path::PathBuf, InfraError> {
        let parent = target
            .parent()
            .ok_or_else(|| InfraError::PathViolation("target has no parent directory".into()))?;
        std::fs::create_dir_all(parent)
            .map_err(|e| InfraError::Storage(format!("failed to create parent directory: {e}")))?;
        let canon_parent = std::fs::canonicalize(parent)
            .map_err(|e| InfraError::Storage(format!("failed to canonicalize parent: {e}")))?;
        if !canon_parent.starts_with(self.root.join(mount.label())) {
            return Err(InfraError::PathViolation(
                "parent escaped mount directory".into(),
            ));
        }
        Ok(canon_parent)
    }

    // Windows does not support Unix-style directory fsync through File::open.
    // Flush file contents on writable handles, and verify the parent still exists.
    // This does not guarantee directory metadata persistence after a power loss.
    #[cfg(windows)]
    fn sync_dir(dir: &std::path::Path) -> Result<(), InfraError> {
        let metadata = std::fs::metadata(dir)
            .map_err(|e| InfraError::Storage(format!("failed to inspect directory: {e}")))?;
        if !metadata.is_dir() {
            return Err(InfraError::Storage("sync target is not a directory".into()));
        }
        Ok(())
    }

    #[cfg(not(windows))]
    fn sync_dir(dir: &std::path::Path) -> Result<(), InfraError> {
        let handle = std::fs::File::open(dir)
            .map_err(|e| InfraError::Storage(format!("failed to open directory for sync: {e}")))?;
        handle
            .sync_all()
            .map_err(|e| InfraError::Storage(format!("failed to sync directory: {e}")))
    }

    /// Validates `path` against traversal and symlink escapes strictly inside `self.root`.
    fn resolve_confined(
        &self,
        path: &MountPath,
        expect_file: bool,
    ) -> Result<std::path::PathBuf, InfraError> {
        let validated = MountPath::new(path.mount(), path.relative(), self.max_depth)?;
        let mount_dir = self.root.join(validated.mount().label());
        if let Ok(meta) = std::fs::symlink_metadata(&mount_dir) {
            if meta.file_type().is_symlink() {
                return Err(InfraError::PathViolation(format!(
                    "symlink disallowed in mount root '{}'",
                    validated.mount().label()
                )));
            }
            if !meta.is_dir() {
                return Err(InfraError::PathViolation(format!(
                    "mount root '{}' is not a directory",
                    validated.mount().label()
                )));
            }
            let canon_mount = std::fs::canonicalize(&mount_dir).map_err(|e| {
                InfraError::Storage(format!("failed to canonicalize mount root: {e}"))
            })?;
            if !canon_mount.starts_with(&self.root) {
                return Err(InfraError::PathViolation(
                    "mount root escaped confinement".into(),
                ));
            }
        }

        let segments: Vec<&str> = validated.relative().split('/').collect();
        let mut current = mount_dir;
        for (idx, seg) in segments.iter().enumerate() {
            let is_leaf = idx + 1 == segments.len();
            current.push(seg);
            match std::fs::symlink_metadata(&current) {
                Ok(meta) => {
                    if meta.file_type().is_symlink() {
                        return Err(InfraError::PathViolation(format!(
                            "symlink escape rejected for '{}'",
                            validated.relative()
                        )));
                    }
                    if is_leaf {
                        if meta.is_dir() {
                            return Err(InfraError::PathViolation(format!(
                                "target '{}' is a directory",
                                validated.relative()
                            )));
                        }
                        let canon = std::fs::canonicalize(&current).map_err(|e| {
                            InfraError::Storage(format!("failed to canonicalize target: {e}"))
                        })?;
                        if !canon.starts_with(&self.root) {
                            return Err(InfraError::PathViolation(format!(
                                "path '{}' escaped storage root",
                                validated.relative()
                            )));
                        }
                    } else {
                        if !meta.is_dir() {
                            return Err(InfraError::PathViolation(format!(
                                "non-directory intermediate in '{}'",
                                validated.relative()
                            )));
                        }
                        let canon = std::fs::canonicalize(&current).map_err(|e| {
                            InfraError::Storage(format!("failed to canonicalize directory: {e}"))
                        })?;
                        if !canon.starts_with(&self.root) {
                            return Err(InfraError::PathViolation(format!(
                                "directory '{}' escaped storage root",
                                validated.relative()
                            )));
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if expect_file {
                        return Err(InfraError::Missing(format!(
                            "{}:{}",
                            validated.mount().label(),
                            validated.relative()
                        )));
                    }
                    // Append remaining validated segments without touching disk.
                    for rest in &segments[idx + 1..] {
                        current.push(rest);
                    }
                    break;
                }
                Err(e) => {
                    return Err(InfraError::Storage(format!(
                        "metadata error for '{}': {e}",
                        validated.relative()
                    )));
                }
            }
        }
        Ok(current)
    }

    fn walk_regular_files(&self, mount: MountKind) -> Vec<(MountPath, u64)> {
        let mount_dir = self.root.join(mount.label());
        let Ok(root_meta) = std::fs::symlink_metadata(&mount_dir) else {
            return Vec::new();
        };
        if root_meta.file_type().is_symlink() || !root_meta.is_dir() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut stack = vec![mount_dir.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(meta) = std::fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.file_type().is_symlink() {
                    continue;
                }
                if meta.is_dir() {
                    stack.push(path);
                } else if meta.is_file() {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or_default();
                    if name.starts_with(".rg_tmp_") {
                        continue;
                    }
                    if let Ok(rel) = path.strip_prefix(&mount_dir) {
                        let rel_str = rel
                            .components()
                            .filter_map(|c| c.as_os_str().to_str())
                            .collect::<Vec<_>>()
                            .join("/");
                        if let Ok(mp) = MountPath::new(mount, &rel_str, self.max_depth) {
                            out.push((mp, meta.len()));
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    fn used_bytes(&self, mount: MountKind) -> u64 {
        self.walk_regular_files(mount)
            .into_iter()
            .map(|(_, len)| len)
            .sum()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl StorageBackend for FsStorageBackend {
    fn read(&self, path: &MountPath) -> Result<Vec<u8>, InfraError> {
        let target = self.resolve_confined(path, true)?;
        std::fs::read(&target).map_err(|e| InfraError::Storage(format!("read failed: {e}")))
    }

    fn write(&mut self, path: &MountPath, bytes: &[u8]) -> Result<(), InfraError> {
        use std::io::Write;

        if path.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(path.mount.label()));
        }
        let target = self.resolve_confined(path, false)?;
        let existing_len = std::fs::symlink_metadata(&target).map_or(0u64, |m| m.len());
        let used = self.used_bytes(path.mount).saturating_sub(existing_len);
        let quota = self.quotas.get(&path.mount).copied().unwrap_or(0);
        let new_len = bytes.len() as u64;
        if used.saturating_add(new_len) > quota {
            return Err(InfraError::BudgetExhausted {
                pool: path.mount.label().into(),
                requested: new_len,
                available: quota.saturating_sub(used),
            });
        }
        let canon_parent = self.ensure_confined_parent(path.mount, &target)?;

        let pid = std::process::id();
        let (tmp_path, mut tmp_file) = loop {
            self.temp_counter = self.temp_counter.wrapping_add(1);
            let candidate = canon_parent.join(format!(".rg_tmp_{pid}_{}", self.temp_counter));
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate)
            {
                Ok(file) => break (candidate, file),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => {
                    return Err(InfraError::Storage(format!(
                        "failed to create temp file: {e}"
                    )));
                }
            }
        };

        let write_res = tmp_file.write_all(bytes).and_then(|()| tmp_file.sync_all());
        drop(tmp_file);
        if let Err(e) = write_res {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(InfraError::Storage(format!("temp write/sync failed: {e}")));
        }
        if let Err(e) = std::fs::rename(&tmp_path, &target) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(InfraError::Storage(format!("atomic rename failed: {e}")));
        }
        Self::sync_dir(&canon_parent)
    }

    fn append(&mut self, path: &MountPath, bytes: &[u8]) -> Result<(), InfraError> {
        use std::io::Write;

        if path.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(path.mount.label()));
        }
        let target = self.resolve_confined(path, false)?;
        let used = self.used_bytes(path.mount);
        let quota = self.quotas.get(&path.mount).copied().unwrap_or(0);
        let add_len = bytes.len() as u64;
        if used.saturating_add(add_len) > quota {
            return Err(InfraError::BudgetExhausted {
                pool: path.mount.label().into(),
                requested: add_len,
                available: quota.saturating_sub(used),
            });
        }
        let canon_parent = self.ensure_confined_parent(path.mount, &target)?;
        let file_name = target
            .file_name()
            .ok_or_else(|| InfraError::PathViolation("target has no file name".into()))?;
        let confined_target = canon_parent.join(file_name);
        let existed = confined_target.exists();
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&confined_target)
            .map_err(|e| InfraError::Storage(format!("open append failed: {e}")))?;
        f.write_all(bytes)
            .map_err(|e| InfraError::Storage(format!("append failed: {e}")))?;
        self.dirty_files
            .entry(path.mount)
            .or_default()
            .insert(confined_target);
        if !existed {
            self.dirty_dirs
                .entry(path.mount)
                .or_default()
                .insert(canon_parent);
        }
        Ok(())
    }

    fn sync(&mut self, mount: MountKind) -> Result<(), InfraError> {
        if let Some(files) = self.dirty_files.get_mut(&mount) {
            let pending: Vec<std::path::PathBuf> = files.iter().cloned().collect();
            for path in pending {
                #[cfg(windows)]
                let handle = std::fs::OpenOptions::new().write(true).open(&path);
                #[cfg(not(windows))]
                let handle = std::fs::File::open(&path);
                match handle {
                    Ok(f) => {
                        f.sync_all().map_err(|e| {
                            InfraError::Storage(format!(
                                "file sync failed for '{}': {e}",
                                path.display()
                            ))
                        })?;
                        files.remove(&path);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        files.remove(&path);
                    }
                    Err(e) => {
                        return Err(InfraError::Storage(format!(
                            "open file for sync failed for '{}': {e}",
                            path.display()
                        )));
                    }
                }
            }
        }
        if let Some(dirs) = self.dirty_dirs.get_mut(&mount) {
            let pending: Vec<std::path::PathBuf> = dirs.iter().cloned().collect();
            for dir in pending {
                match Self::sync_dir(&dir) {
                    Ok(()) => {
                        dirs.remove(&dir);
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        let mount_dir = self.root.join(mount.label());
        if mount_dir.exists() {
            Self::sync_dir(&mount_dir)?;
        }
        Ok(())
    }

    fn atomic_rename(&mut self, src: &MountPath, dst: &MountPath) -> Result<(), InfraError> {
        if src.mount != dst.mount {
            return Err(InfraError::PathViolation(
                "cross-mount atomic rename is not allowed".into(),
            ));
        }
        if src.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(src.mount.label()));
        }
        let src_full = self.resolve_confined(src, true)?;
        let dst_full = self.resolve_confined(dst, false)?;
        let src_parent = self.ensure_confined_parent(src.mount, &src_full)?;
        let dst_parent = self.ensure_confined_parent(dst.mount, &dst_full)?;
        let src_name = src_full
            .file_name()
            .ok_or_else(|| InfraError::PathViolation("source has no file name".into()))?;
        let dst_name = dst_full
            .file_name()
            .ok_or_else(|| InfraError::PathViolation("destination has no file name".into()))?;
        let src_canon = src_parent.join(src_name);
        let dst_canon = dst_parent.join(dst_name);
        std::fs::rename(&src_canon, &dst_canon)
            .map_err(|e| InfraError::Storage(format!("atomic rename failed: {e}")))?;
        if let Some(files) = self.dirty_files.get_mut(&src.mount)
            && files.remove(&src_canon)
        {
            files.insert(dst_canon);
        }
        Self::sync_dir(&dst_parent)?;
        if src_parent != dst_parent {
            Self::sync_dir(&src_parent)?;
        }
        Ok(())
    }

    fn remove(&mut self, path: &MountPath) -> Result<bool, InfraError> {
        if path.mount.is_read_only() {
            return Err(InfraError::ReadOnlyMount(path.mount.label()));
        }
        match self.resolve_confined(path, true) {
            Ok(target) => {
                std::fs::remove_file(&target)
                    .map_err(|e| InfraError::Storage(format!("remove failed: {e}")))?;
                if let Some(files) = self.dirty_files.get_mut(&path.mount) {
                    files.remove(&target);
                }
                if let Some(parent) = target.parent() {
                    self.dirty_dirs
                        .entry(path.mount)
                        .or_default()
                        .insert(parent.to_path_buf());
                }
                Ok(true)
            }
            Err(InfraError::Missing(_)) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn exists(&self, path: &MountPath) -> bool {
        self.resolve_confined(path, true)
            .is_ok_and(|p| std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file()))
    }

    fn list(&self, mount: MountKind) -> Vec<MountPath> {
        self.walk_regular_files(mount)
            .into_iter()
            .map(|(mp, _)| mp)
            .collect()
    }

    fn free_bytes(&self, mount: MountKind) -> u64 {
        let quota = self.quotas.get(&mount).copied().unwrap_or(0);
        quota.saturating_sub(self.used_bytes(mount))
    }
}

/// Exclusive co-op write lease enforcing monotonically increasing ownership token and
/// expected slot generation (`docs/logic/13.6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteLease {
    /// Monotonic lease owner token.
    pub owner_token: u64,
    /// Expected slot generation before commit.
    pub expected_generation: u64,
}

/// Verified header stored alongside each generation-swapped save slot (`docs/logic/13.5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotCommitInfo {
    /// Monotonic slot generation.
    pub generation: u64,
    /// Owner lease token that committed this generation.
    pub owner_token: u64,
    /// SHA-256 hash of the payload bytes.
    pub sha256: Sha256Digest,
    /// Payload length in bytes.
    pub payload_len: u64,
}

const SLOT_MAGIC: &[u8; 4] = b"RGSG";

fn encode_slot_blob(slot_gen: u64, owner_token: u64, payload: &[u8]) -> Vec<u8> {
    let digest = sha256(payload);
    let mut out = Vec::with_capacity(4 + 8 + 8 + 32 + 8 + 4 + payload.len());
    out.extend_from_slice(SLOT_MAGIC);
    out.extend_from_slice(&slot_gen.to_le_bytes());
    out.extend_from_slice(&owner_token.to_le_bytes());
    out.extend_from_slice(digest.as_bytes());
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&crc32(payload).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

fn decode_slot_blob(raw: &[u8]) -> Result<(SlotCommitInfo, Vec<u8>), InfraError> {
    const HEADER: usize = 4 + 8 + 8 + 32 + 8 + 4;
    if raw.len() < HEADER || &raw[..4] != SLOT_MAGIC {
        return Err(InfraError::Integrity("invalid slot header or magic".into()));
    }
    let generation = u64::from_le_bytes(raw[4..12].try_into().unwrap());
    let owner_token = u64::from_le_bytes(raw[12..20].try_into().unwrap());
    let mut hash_bytes = [0u8; 32];
    hash_bytes.copy_from_slice(&raw[20..52]);
    let expected_hash = Sha256Digest(hash_bytes);
    let payload_len = u64::from_le_bytes(raw[52..60].try_into().unwrap());
    let expected_crc = u32::from_le_bytes(raw[60..64].try_into().unwrap());
    let payload = &raw[HEADER..];
    if payload.len() as u64 != payload_len {
        return Err(InfraError::Integrity("truncated slot payload".into()));
    }
    if crc32(payload) != expected_crc || sha256(payload) != expected_hash {
        return Err(InfraError::Integrity("slot checksum mismatch".into()));
    }
    Ok((
        SlotCommitInfo {
            generation,
            owner_token,
            sha256: expected_hash,
            payload_len,
        },
        payload.to_vec(),
    ))
}

/// Atomic generation-swap slot store: stage -> quota check -> write -> verify -> atomic pointer swap,
/// preserving the previous known-good generation on any failure (`docs/logic/13.5`, `13.6`).
#[derive(Debug, Clone)]
pub struct AtomicSlotStore {
    slot_name: String,
    active_token: u64,
    current_gen: u64,
    previous_gen: Option<u64>,
}

impl AtomicSlotStore {
    /// Creates state for a new slot under `MountKind::Saves`. Use [Self::open] for an existing slot.
    pub fn new(slot_name: impl Into<String>) -> Result<Self, InfraError> {
        let name = slot_name.into();
        let _ = MountPath::new(MountKind::Saves, &format!("{name}/active.ptr"), 4)?;
        Ok(Self {
            slot_name: name,
            active_token: 0,
            current_gen: 0,
            previous_gen: None,
        })
    }

    /// Opens an existing slot at its last verified generation.
    pub fn open<S: StorageBackend>(
        slot_name: impl Into<String>,
        storage: &S,
    ) -> Result<Self, InfraError> {
        let mut store = Self::new(slot_name)?;
        let (info, _, _) = store.load_verified(storage)?;
        store.current_gen = info.generation;
        store.active_token = info.owner_token;
        store.previous_gen = store
            .disk_generations(storage)
            .into_iter()
            .find(|&generation| generation < info.generation);
        Ok(store)
    }

    fn disk_generations<S: StorageBackend>(&self, storage: &S) -> Vec<u64> {
        let prefix = format!("{}/gen_", self.slot_name);
        let mut generations: Vec<u64> = storage
            .list(MountKind::Saves)
            .into_iter()
            .filter_map(|path| {
                let name = path.relative().strip_prefix(&prefix)?;
                let generation = name.strip_suffix(".bin")?.parse().ok()?;
                (self.gen_path(generation) == path).then_some(generation)
            })
            .collect();
        generations.sort_unstable_by(|a, b| b.cmp(a));
        generations
    }

    fn gen_path(&self, slot_gen: u64) -> MountPath {
        MountPath::new(
            MountKind::Saves,
            &format!("{}/gen_{slot_gen}.bin", self.slot_name),
            4,
        )
        .unwrap()
    }

    fn ptr_path(&self) -> MountPath {
        MountPath::new(
            MountKind::Saves,
            &format!("{}/active.ptr", self.slot_name),
            4,
        )
        .unwrap()
    }

    /// Acquires a strictly newer exclusive write lease (invalidating older writers).
    pub fn acquire_lease(&mut self) -> WriteLease {
        self.active_token = self.active_token.saturating_add(1);
        WriteLease {
            owner_token: self.active_token,
            expected_generation: self.current_gen,
        }
    }

    /// Commits `payload` atomically if `lease` matches `(active_token, current_gen)`.
    /// Retains the previous good generation on corruption, quota exhaustion, or torn writes.
    pub fn commit<S: StorageBackend>(
        &mut self,
        storage: &mut S,
        lease: WriteLease,
        payload: &[u8],
    ) -> Result<SlotCommitInfo, InfraError> {
        if lease.owner_token != self.active_token || lease.expected_generation != self.current_gen {
            return Err(InfraError::LeaseConflict {
                expected_token: self.active_token,
                expected_gen: self.current_gen,
                got_token: lease.owner_token,
                got_gen: lease.expected_generation,
            });
        }
        let generations = self.disk_generations(storage);
        let pointer = self.ptr_path();
        let previous_pointer = match storage.read(&pointer) {
            Ok(bytes) => Some(bytes),
            Err(InfraError::Missing(_)) => None,
            Err(error) => return Err(error),
        };
        let disk_gen = if previous_pointer.is_some() || !generations.is_empty() {
            self.load_verified(storage)?.0.generation
        } else {
            0
        };
        if disk_gen != self.current_gen {
            return Err(InfraError::LeaseConflict {
                expected_token: self.active_token,
                expected_gen: disk_gen,
                got_token: lease.owner_token,
                got_gen: lease.expected_generation,
            });
        }
        let next_gen = self
            .current_gen
            .max(generations.first().copied().unwrap_or_default())
            .checked_add(1)
            .ok_or(InfraError::Invalid("slot generation exhausted"))?;
        let blob = encode_slot_blob(next_gen, lease.owner_token, payload);
        let ptr_bytes = next_gen.to_le_bytes();
        let needed = (blob.len() as u64).saturating_add(ptr_bytes.len() as u64);
        let free = storage.free_bytes(MountKind::Saves);
        if needed > free {
            return Err(InfraError::BudgetExhausted {
                pool: MountKind::Saves.label().into(),
                requested: needed,
                available: free,
            });
        }
        let stage_path = self.gen_path(next_gen);
        let stage = storage.write(&stage_path, &blob).and_then(|()| {
            let read_back = storage.read(&stage_path)?;
            if read_back != blob {
                return Err(InfraError::Integrity(
                    "slot stage did not survive read-back".into(),
                ));
            }
            decode_slot_blob(&read_back).map(|(info, _)| info)
        });
        let info = match stage {
            Ok(info) => info,
            Err(error) => {
                let _ = storage.remove(&stage_path);
                return Err(error);
            }
        };
        let published = storage.write(&pointer, &ptr_bytes).and_then(|()| {
            if storage.read(&pointer)? != ptr_bytes {
                return Err(InfraError::Integrity(
                    "slot pointer did not survive read-back".into(),
                ));
            }
            Ok(())
        });
        if let Err(error) = published {
            let _ = storage.remove(&stage_path);
            match previous_pointer {
                Some(bytes) => {
                    let _ = storage.write(&pointer, &bytes);
                }
                None => {
                    let _ = storage.remove(&pointer);
                }
            }
            return Err(error);
        }
        let obsolete = self.previous_gen.replace(self.current_gen);
        self.current_gen = next_gen;
        if let Some(old_gen) = obsolete
            && old_gen > 0
        {
            let _ = storage.remove(&self.gen_path(old_gen));
        }
        Ok(info)
    }

    /// Loads the active verified generation, falling back to the previous good generation if corrupt.
    pub fn load_verified<S: StorageBackend>(
        &self,
        storage: &S,
    ) -> Result<(SlotCommitInfo, Vec<u8>, bool), InfraError> {
        let pointed = storage
            .read(&self.ptr_path())
            .ok()
            .and_then(|bytes| bytes.try_into().ok())
            .map(u64::from_le_bytes);
        let mut try_gens: Vec<_> = pointed.into_iter().collect();
        if self.current_gen > 0 && pointed != Some(self.current_gen) {
            try_gens.push(self.current_gen);
        }
        if let Some(prev) = self.previous_gen
            && prev > 0
            && !try_gens.contains(&prev)
        {
            try_gens.push(prev);
        }
        // Also discover surviving generations on disk if reopening a fresh AtomicSlotStore after restart.
        for g in self.disk_generations(storage) {
            if !try_gens.contains(&g) {
                try_gens.push(g);
            }
        }
        for slot_gen in try_gens {
            if let Ok(raw) = storage.read(&self.gen_path(slot_gen))
                && let Ok((info, payload)) = decode_slot_blob(&raw)
                && info.generation == slot_gen
            {
                return Ok((info, payload, pointed != Some(slot_gen)));
            }
        }
        Err(InfraError::Integrity(
            "no valid save generation found".into(),
        ))
    }

    /// Returns current committed generation number.
    pub const fn current_generation(&self) -> u64 {
        self.current_gen
    }
}

/// Durable idempotency key for match terminal results (`docs/logic/09.5`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MatchResultKey {
    /// Unique match identifier.
    pub match_id: String,
    /// Outcome revision.
    pub outcome_revision: u32,
}

/// Durable one-time reward grant key (`docs/logic/13.2`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RewardGrantKey {
    /// Durable campaign slot ID.
    pub slot_id: String,
    /// Mission ID.
    pub mission_id: String,
    /// Reward identifier.
    pub reward_id: String,
    /// Recipient player/profile ID.
    pub beneficiary: String,
    /// Mission iteration (`0` for non-repeatable one-time grants).
    pub iteration: u32,
}

/// Idempotent outbox and reward grant ledger preventing duplicate result delivery or grants.
#[derive(Debug, Default, Clone)]
pub struct IdempotentOutbox {
    results: BTreeMap<MatchResultKey, Sha256Digest>,
    grants: BTreeSet<RewardGrantKey>,
}

impl IdempotentOutbox {
    /// Records a terminal result if not already committed. Returns `true` if newly inserted.
    pub fn record_match_result(
        &mut self,
        key: MatchResultKey,
        payload: &[u8],
    ) -> Result<bool, InfraError> {
        let digest = sha256(payload);
        if let Some(existing) = self.results.get(&key) {
            if *existing == digest {
                return Ok(false);
            }
            return Err(InfraError::Integrity(
                "conflicting payload for existing match result key".into(),
            ));
        }
        self.results.insert(key, digest);
        Ok(true)
    }

    /// Claims a reward grant once. Returns `true` on first grant, `false` on duplicate retry.
    pub fn claim_reward(&mut self, key: RewardGrantKey) -> bool {
        self.grants.insert(key)
    }

    /// Returns `true` if `key` has already been granted.
    pub fn has_reward(&self, key: &RewardGrantKey) -> bool {
        self.grants.contains(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_path_rejects_traversal_and_case_collisions() {
        assert!(MountPath::new(MountKind::EditableProjects, "../escape", 8).is_err());
        assert!(MountPath::new(MountKind::EditableProjects, "/abs/path", 8).is_err());
        assert!(MountPath::new(MountKind::EditableProjects, "a\\b", 8).is_err());
        assert!(MountPath::new(MountKind::EditableProjects, "a/b/c", 2).is_err());
        let p1 = MountPath::new(MountKind::EditableProjects, "Rooms/Door.bin", 8).unwrap();
        let p2 = MountPath::new(MountKind::EditableProjects, "rooms/door.bin", 8).unwrap();
        assert!(validate_unique_paths(&[p1, p2], ArchiveBounds::default()).is_err());
    }

    #[test]
    fn atomic_slot_store_enforces_lease_and_recovers_on_corruption() {
        let mut storage = MemoryStorageBackend::new(1024);
        let mut store = AtomicSlotStore::new("campaign_1").unwrap();
        let lease1 = store.acquire_lease();
        let info1 = store.commit(&mut storage, lease1, b"save-v1").unwrap();
        assert_eq!(info1.generation, 1);

        // Torn write must fail and keep v1 intact.
        storage.inject_torn_write_bytes = Some(10);
        let lease2 = store.acquire_lease();
        assert!(store.commit(&mut storage, lease2, b"save-v2").is_err());
        assert_eq!(store.current_generation(), 1);
        // Old lease1 is now invalid after lease2 acquisition.
        assert!(matches!(
            store.commit(&mut storage, lease1, b"stale"),
            Err(InfraError::LeaseConflict { .. })
        ));

        // Succeed with lease2, then corrupt gen 2 and confirm fallback to gen 1.
        let lease3 = store.acquire_lease();
        let info2 = store.commit(&mut storage, lease3, b"save-v2-ok").unwrap();
        assert_eq!(info2.generation, 2);
        let p2 = MountPath::new(MountKind::Saves, "campaign_1/gen_2.bin", 4).unwrap();
        assert!(storage.corrupt_byte(&p2, 66));
        let (loaded, bytes, used_fallback) = store.load_verified(&storage).unwrap();
        assert!(used_fallback);
        assert_eq!(loaded.generation, 1);
        assert_eq!(bytes, b"save-v1");
    }

    #[test]
    fn outbox_deduplicates_results_and_rejects_conflicting_payload() {
        let mut outbox = IdempotentOutbox::default();
        let key = MatchResultKey {
            match_id: "m-1".into(),
            outcome_revision: 1,
        };
        assert!(
            outbox
                .record_match_result(key.clone(), b"winner=team1")
                .unwrap()
        );
        assert!(
            !outbox
                .record_match_result(key.clone(), b"winner=team1")
                .unwrap()
        );
        assert!(outbox.record_match_result(key, b"winner=team2").is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn fs_storage_backend_atomic_write_append_and_quota() {
        let dir = std::env::temp_dir().join(format!("rg_vfs_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut fs = FsStorageBackend::new(&dir, 64).unwrap();
        let p = MountPath::new(MountKind::Saves, "slot/state.bin", 4).unwrap();
        fs.write(&p, b"hello").unwrap();
        fs.append(&p, b" world").unwrap();
        fs.sync(MountKind::Saves).unwrap();
        assert_eq!(fs.read(&p).unwrap(), b"hello world");
        assert!(fs.write(&p, &[0u8; 128]).is_err());
        let p2 = MountPath::new(MountKind::Saves, "slot/moved.bin", 4).unwrap();
        fs.atomic_rename(&p, &p2).unwrap();
        assert!(!fs.exists(&p));
        assert_eq!(fs.read(&p2).unwrap(), b"hello world");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn fs_storage_backend_rejects_reserved_prefix_symlinks_and_temp_collisions() {
        assert!(MountPath::new(MountKind::Saves, ".rg_tmp_evil", 4).is_err());
        assert!(MountPath::new(MountKind::Saves, "dir/.rg_tmp_file", 4).is_err());

        let base = std::env::temp_dir().join(format!("rg_vfs_sec_{}", std::process::id()));
        let outside = std::env::temp_dir().join(format!("rg_vfs_out_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&outside).unwrap();

        let mut fs = FsStorageBackend::new(&base, 256).unwrap();
        // Existing unrelated file matching old predictable temp pattern must remain intact.
        let decoy = MountPath::new(MountKind::Saves, "state.rg_tmp_1", 4).unwrap();
        fs.write(&decoy, b"keep-me").unwrap();
        let state = MountPath::new(MountKind::Saves, "state.bin", 4).unwrap();
        fs.write(&state, b"new-data").unwrap();
        assert_eq!(fs.read(&decoy).unwrap(), b"keep-me");
        assert_eq!(fs.read(&state).unwrap(), b"new-data");

        // Symlink ancestor directory pointing outside mount must be rejected before creating target.
        #[cfg(unix)]
        {
            let link_path = base.join("saves").join("escape_link");
            std::os::unix::fs::symlink(&outside, &link_path).unwrap();
            let escaped = MountPath::new(MountKind::Saves, "escape_link/new.bin", 4).unwrap();
            assert!(fs.write(&escaped, b"x").is_err());
            assert!(fs.append(&escaped, b"x").is_err());
            assert!(fs.atomic_rename(&state, &escaped).is_err());
            assert!(!outside.join("new.bin").exists());
        }

        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&outside);
    }
}
