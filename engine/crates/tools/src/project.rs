//! Unified versioned project model, prefab override upgrades, checked reparenting,
//! canonical serialization, and 3-way merge (`docs/logic/06.1`, `06.3`, `11.1`, `11.4`).

use crate::ToolError;
use glam::{Quat, Vec3};
use rg_assets::id::CompatibilityVersions;
use rg_infra::hash::{Sha256, Sha256Digest, crc32};
use rg_infra::math::{CanonicalTransform, reparent_keep_world};
use rg_infra::platform::TargetPlatform;
use std::collections::{BTreeMap, BTreeSet};

/// Stable project-scoped authored object identifier surviving save, rename, reparent, and import.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(pub u64);

/// Component classification stored on a [`ProjectObject`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ComponentKind {
    /// Local transform (`translation`, `rotation`, `scale`).
    Transform = 1,
    /// Collision box/shape bounds (`half_extents`, `solid`, `is_moving`).
    Collider = 2,
    /// Visual mesh/material binding.
    MeshRenderer = 3,
    /// Light emitter.
    Light = 4,
    /// Interactive doorway fixture.
    Door = 5,
    /// Player spawn anchor.
    Spawn = 6,
    /// Story or room checkpoint volume.
    Checkpoint = 7,
    /// Watchdog candidate objective socket.
    ObjectiveSocket = 8,
    /// Bot spawner / profile reference.
    BotSpawner = 9,
    /// Equipment/weapon tuning override.
    WeaponDef = 10,
    /// Role definition.
    RoleDef = 11,
    /// Mode rule definition.
    ModeDef = 12,
    /// Terrain tile data.
    TerrainTile = 13,
    /// Particle emitter.
    ParticleEmitter = 14,
    /// UI layout widget.
    UiWidget = 15,
    /// Visual script graph reference.
    ScriptGraphRef = 16,
    /// Story node reference.
    StoryNodeRef = 17,
    /// Acoustic portal descriptor.
    AcousticPortal = 18,
}

impl ComponentKind {
    /// Decodes a component tag byte.
    pub const fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            1 => Self::Transform,
            2 => Self::Collider,
            3 => Self::MeshRenderer,
            4 => Self::Light,
            5 => Self::Door,
            6 => Self::Spawn,
            7 => Self::Checkpoint,
            8 => Self::ObjectiveSocket,
            9 => Self::BotSpawner,
            10 => Self::WeaponDef,
            11 => Self::RoleDef,
            12 => Self::ModeDef,
            13 => Self::TerrainTile,
            14 => Self::ParticleEmitter,
            15 => Self::UiWidget,
            16 => Self::ScriptGraphRef,
            17 => Self::StoryNodeRef,
            18 => Self::AcousticPortal,
            _ => return None,
        })
    }
}

/// Typed authored field value shared across phone bottom-sheets, desktop inspectors, and merges.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    /// Boolean flag.
    Bool(bool),
    /// Signed 64-bit integer.
    Int(i64),
    /// 64-bit float.
    Float(f64),
    /// 3D vector in meters.
    Vec3([f32; 3]),
    /// Quaternion `(x, y, z, w)`.
    Quat([f32; 4]),
    /// UTF-8 string value.
    Text(String),
    /// Reference to another stable [`ObjectId`].
    ObjRef(ObjectId),
    /// RGBA linear color.
    Color([f32; 4]),
}

impl FieldValue {
    /// Returns a tag matching the variant (for prefab override type-compatibility checks).
    pub const fn type_tag(&self) -> u8 {
        match self {
            Self::Bool(_) => 1,
            Self::Int(_) => 2,
            Self::Float(_) => 3,
            Self::Vec3(_) => 4,
            Self::Quat(_) => 5,
            Self::Text(_) => 6,
            Self::ObjRef(_) => 7,
            Self::Color(_) => 8,
        }
    }

    /// Writes canonical little-endian bytes for deterministic hashing and serialization.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.push(self.type_tag());
        match self {
            Self::Bool(b) => out.push(u8::from(*b)),
            Self::Int(v) => out.extend_from_slice(&v.to_le_bytes()),
            Self::Float(v) => out.extend_from_slice(&v.to_bits().to_le_bytes()),
            Self::Vec3(v) => {
                for f in v {
                    out.extend_from_slice(&f.to_bits().to_le_bytes());
                }
            }
            Self::Quat(q) => {
                for f in q {
                    out.extend_from_slice(&f.to_bits().to_le_bytes());
                }
            }
            Self::Text(s) => {
                out.extend_from_slice(&(s.len() as u32).to_le_bytes());
                out.extend_from_slice(s.as_bytes());
            }
            Self::ObjRef(id) => out.extend_from_slice(&id.0.to_le_bytes()),
            Self::Color(c) => {
                for f in c {
                    out.extend_from_slice(&f.to_bits().to_le_bytes());
                }
            }
        }
    }

    /// Decodes a canonical [`FieldValue`] from `raw[*cursor..]`.
    pub fn decode(raw: &[u8], cursor: &mut usize) -> Result<Self, ToolError> {
        let tag = *raw
            .get(*cursor)
            .ok_or_else(|| ToolError::Invalid("truncated field value tag".into()))?;
        *cursor += 1;
        let read_bytes = |c: &mut usize, n: usize| -> Result<&[u8], ToolError> {
            let end = c
                .checked_add(n)
                .ok_or_else(|| ToolError::Invalid("field offset overflow".into()))?;
            let slice = raw
                .get(*c..end)
                .ok_or_else(|| ToolError::Invalid("truncated field value payload".into()))?;
            *c = end;
            Ok(slice)
        };
        Ok(match tag {
            1 => Self::Bool(read_bytes(cursor, 1)?[0] != 0),
            2 => Self::Int(i64::from_le_bytes(
                read_bytes(cursor, 8)?.try_into().unwrap(),
            )),
            3 => Self::Float(f64::from_bits(u64::from_le_bytes(
                read_bytes(cursor, 8)?.try_into().unwrap(),
            ))),
            4 => {
                let b = read_bytes(cursor, 12)?;
                Self::Vec3([
                    f32::from_bits(u32::from_le_bytes(b[0..4].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[4..8].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[8..12].try_into().unwrap())),
                ])
            }
            5 => {
                let b = read_bytes(cursor, 16)?;
                Self::Quat([
                    f32::from_bits(u32::from_le_bytes(b[0..4].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[4..8].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[8..12].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[12..16].try_into().unwrap())),
                ])
            }
            6 => {
                let len = u32::from_le_bytes(read_bytes(cursor, 4)?.try_into().unwrap()) as usize;
                let s = std::str::from_utf8(read_bytes(cursor, len)?)
                    .map_err(|_| ToolError::Invalid("invalid UTF-8 in field value".into()))?;
                Self::Text(s.to_string())
            }
            7 => Self::ObjRef(ObjectId(u64::from_le_bytes(
                read_bytes(cursor, 8)?.try_into().unwrap(),
            ))),
            8 => {
                let b = read_bytes(cursor, 16)?;
                Self::Color([
                    f32::from_bits(u32::from_le_bytes(b[0..4].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[4..8].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[8..12].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[12..16].try_into().unwrap())),
                ])
            }
            _ => return Err(ToolError::Invalid(format!("unknown field tag {tag}"))),
        })
    }

    /// Compares two field values deterministically (using IEEE bits for floats).
    pub fn same_bits(&self, other: &Self) -> bool {
        let mut a = Vec::new();
        let mut b = Vec::new();
        self.encode(&mut a);
        other.encode(&mut b);
        a == b
    }
}

/// Authored object inside a [`ProjectDocument`].
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectObject {
    /// Stable object ID.
    pub id: ObjectId,
    /// Creator-visible label.
    pub name: String,
    /// Optional parent object ID in the scene hierarchy.
    pub parent: Option<ObjectId>,
    /// Local transform relative to parent.
    pub local_transform: CanonicalTransform,
    /// Local enable flag (effective enablement combines parent chain).
    pub local_enabled: bool,
    /// Optional prefab template ID.
    pub prefab_template: Option<u64>,
    /// Authored component fields keyed deterministically.
    pub components: BTreeMap<ComponentKind, BTreeMap<String, FieldValue>>,
    /// Explicit prefab field overrides (tracked separately from inherited values).
    pub prefab_overrides: BTreeSet<(ComponentKind, String)>,
}

impl ProjectObject {
    /// Creates an empty object at `position`.
    pub fn new(id: ObjectId, name: impl Into<String>, position: Vec3) -> Self {
        Self {
            id,
            name: name.into(),
            parent: None,
            local_transform: CanonicalTransform::new(position, Quat::IDENTITY, Vec3::ONE)
                .unwrap_or(CanonicalTransform::IDENTITY),
            local_enabled: true,
            prefab_template: None,
            components: BTreeMap::new(),
            prefab_overrides: BTreeSet::new(),
        }
    }

    /// Reads an authored field value.
    pub fn field(&self, kind: ComponentKind, key: &str) -> Option<&FieldValue> {
        self.components.get(&kind)?.get(key)
    }

    /// Sets an authored field value and records it as overridden when bound to a prefab.
    pub fn set_field(&mut self, kind: ComponentKind, key: impl Into<String>, value: FieldValue) {
        let key_s = key.into();
        if self.prefab_template.is_some() {
            self.prefab_overrides.insert((kind, key_s.clone()));
        }
        self.components
            .entry(kind)
            .or_default()
            .insert(key_s, value);
    }

    /// Returns conservative world-space AABB approximation centered at `local_transform.translation`
    /// using `Collider::half_extents` if present, else `0.5 m` cube.
    pub fn local_half_extents(&self) -> Vec3 {
        match self.field(ComponentKind::Collider, "half_extents") {
            Some(FieldValue::Vec3(h)) => Vec3::from_array(*h).max(Vec3::splat(0.01)),
            _ => Vec3::splat(0.5),
        }
    }
}

/// Unified versioned project document shared by phone editor, desktop editor, preview, and builds.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectDocument {
    /// Stable project name.
    pub name: String,
    /// Monotonic document revision.
    pub revision: u64,
    /// Four independent compatibility versions.
    pub versions: CompatibilityVersions,
    /// Minimum target device profile chosen by creator.
    pub min_target: TargetPlatform,
    /// Entry scene object/root identifier.
    pub entry_scene: String,
    /// Installed kit/module IDs.
    pub installed_modules: BTreeSet<String>,
    /// Project-level typed rule settings (e.g., `"score_limit"`).
    pub settings: BTreeMap<String, FieldValue>,
    /// All authored objects sorted by stable [`ObjectId`].
    pub objects: BTreeMap<ObjectId, ProjectObject>,
}

impl ProjectDocument {
    /// Creates a new project at revision `0`.
    pub fn new(
        name: impl Into<String>,
        entry_scene: impl Into<String>,
        min_target: TargetPlatform,
    ) -> Self {
        Self {
            name: name.into(),
            revision: 0,
            versions: CompatibilityVersions::initial(),
            min_target,
            entry_scene: entry_scene.into(),
            installed_modules: BTreeSet::new(),
            settings: BTreeMap::new(),
            objects: BTreeMap::new(),
        }
    }

    /// Computes world transform matrix for `id`, rejecting parent cycles.
    pub fn world_matrix(&self, id: ObjectId) -> Result<glam::Mat4, ToolError> {
        let mut visited = BTreeSet::new();
        let mut chain = Vec::new();
        let mut cur = Some(id);
        while let Some(cid) = cur {
            if !visited.insert(cid) {
                return Err(ToolError::Invalid(
                    "parent cycle detected in scene hierarchy".into(),
                ));
            }
            let obj = self
                .objects
                .get(&cid)
                .ok_or_else(|| ToolError::Missing(format!("object {}", cid.0)))?;
            chain.push(obj.local_transform.to_matrix());
            cur = obj.parent;
        }
        let mut mat = glam::Mat4::IDENTITY;
        for m in chain.into_iter().rev() {
            mat *= m;
        }
        Ok(mat)
    }

    /// Checks whether `potential_parent` is `child` or a descendant of `child`.
    pub fn is_self_or_descendant(&self, child: ObjectId, potential_parent: ObjectId) -> bool {
        let mut cur = Some(potential_parent);
        let mut guard = BTreeSet::new();
        while let Some(id) = cur {
            if id == child {
                return true;
            }
            if !guard.insert(id) {
                return true;
            }
            cur = self.objects.get(&id).and_then(|o| o.parent);
        }
        false
    }

    /// Reparents `child` under `new_parent`, rejecting cycles and (when `keep_world`)
    /// singular parent matrices or shear without mutating either hierarchy (`docs/logic/06.3`).
    pub fn reparent(
        &mut self,
        child: ObjectId,
        new_parent: Option<ObjectId>,
        keep_world: bool,
    ) -> Result<(), ToolError> {
        if !self.objects.contains_key(&child) {
            return Err(ToolError::Missing(format!("child {}", child.0)));
        }
        if let Some(pid) = new_parent {
            if !self.objects.contains_key(&pid) {
                return Err(ToolError::Missing(format!("parent {}", pid.0)));
            }
            if self.is_self_or_descendant(child, pid) {
                return Err(ToolError::Invalid(
                    "cannot reparent object under itself or descendant".into(),
                ));
            }
        }
        let new_local = if keep_world {
            let child_world = self.world_matrix(child)?;
            let parent_world = match new_parent {
                Some(pid) => self.world_matrix(pid)?,
                None => glam::Mat4::IDENTITY,
            };
            Some(reparent_keep_world(child_world, parent_world, 1e-4, 1e-4)?)
        } else {
            None
        };
        let obj = self.objects.get_mut(&child).unwrap();
        obj.parent = new_parent;
        if let Some(local) = new_local {
            obj.local_transform = local;
        }
        Ok(())
    }

    /// Computes a deterministic gameplay hash across stable IDs, transforms, settings, and gameplay components.
    /// Excludes purely cosmetic fields (`MeshRenderer`, `UiWidget`, `Light`, `ParticleEmitter`).
    pub fn gameplay_hash(&self) -> Sha256Digest {
        let mut h = Sha256::new();
        h.update_len_prefixed(self.entry_scene.as_bytes());
        for (k, v) in &self.settings {
            h.update_len_prefixed(k.as_bytes());
            let mut buf = Vec::new();
            v.encode(&mut buf);
            h.update_len_prefixed(&buf);
        }
        for (id, obj) in &self.objects {
            h.update(&id.0.to_le_bytes());
            h.update(&[u8::from(obj.local_enabled)]);
            match obj.parent {
                Some(p) => {
                    h.update(&[1]);
                    h.update(&p.0.to_le_bytes());
                }
                None => h.update(&[0]),
            }
            for f in obj.local_transform.translation.to_array() {
                h.update(&f.to_bits().to_le_bytes());
            }
            for f in obj.local_transform.rotation.to_array() {
                h.update(&f.to_bits().to_le_bytes());
            }
            for f in obj.local_transform.scale.to_array() {
                h.update(&f.to_bits().to_le_bytes());
            }
            match &obj.prefab_template {
                Some(t) => {
                    h.update(&[1]);
                    h.update(&t.to_le_bytes());
                }
                None => h.update(&[0]),
            }
            for (&comp, fields) in &obj.components {
                let is_authoritative_emitter = comp == ComponentKind::ParticleEmitter
                    && matches!(fields.get("authoritative"), Some(FieldValue::Bool(true)));
                if !is_authoritative_emitter
                    && matches!(
                        comp,
                        ComponentKind::MeshRenderer
                            | ComponentKind::Light
                            | ComponentKind::UiWidget
                            | ComponentKind::ParticleEmitter
                    )
                {
                    continue;
                }
                h.update(&[comp as u8]);
                for (fk, fv) in fields {
                    h.update_len_prefixed(fk.as_bytes());
                    let mut buf = Vec::new();
                    fv.encode(&mut buf);
                    h.update_len_prefixed(&buf);
                }
            }
        }
        h.finish()
    }

    /// Serializes the full document into deterministic binary format (`RGPR` v1 + CRC-32).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"RGPR");
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&self.revision.to_le_bytes());
        out.extend_from_slice(&self.versions.engine.project_schema.to_le_bytes());
        out.extend_from_slice(&self.versions.content_manifest_version.to_le_bytes());
        out.extend_from_slice(&(self.min_target as u8).to_le_bytes());
        write_str(&mut out, &self.name);
        write_str(&mut out, &self.entry_scene);
        out.extend_from_slice(&(self.installed_modules.len() as u32).to_le_bytes());
        for m in &self.installed_modules {
            write_str(&mut out, m);
        }
        out.extend_from_slice(&(self.settings.len() as u32).to_le_bytes());
        for (k, v) in &self.settings {
            write_str(&mut out, k);
            v.encode(&mut out);
        }
        out.extend_from_slice(&(self.objects.len() as u32).to_le_bytes());
        for (id, obj) in &self.objects {
            out.extend_from_slice(&id.0.to_le_bytes());
            write_str(&mut out, &obj.name);
            match obj.parent {
                Some(p) => {
                    out.push(1);
                    out.extend_from_slice(&p.0.to_le_bytes());
                }
                None => out.push(0),
            }
            for f in obj.local_transform.translation.to_array() {
                out.extend_from_slice(&f.to_bits().to_le_bytes());
            }
            for f in obj.local_transform.rotation.to_array() {
                out.extend_from_slice(&f.to_bits().to_le_bytes());
            }
            for f in obj.local_transform.scale.to_array() {
                out.extend_from_slice(&f.to_bits().to_le_bytes());
            }
            out.push(u8::from(obj.local_enabled));
            match obj.prefab_template {
                Some(t) => {
                    out.push(1);
                    out.extend_from_slice(&t.to_le_bytes());
                }
                None => out.push(0),
            }
            out.extend_from_slice(&(obj.components.len() as u32).to_le_bytes());
            for (&comp, fields) in &obj.components {
                out.push(comp as u8);
                out.extend_from_slice(&(fields.len() as u32).to_le_bytes());
                for (fk, fv) in fields {
                    write_str(&mut out, fk);
                    fv.encode(&mut out);
                }
            }
            out.extend_from_slice(&(obj.prefab_overrides.len() as u32).to_le_bytes());
            for (comp, fk) in &obj.prefab_overrides {
                out.push(*comp as u8);
                write_str(&mut out, fk);
            }
        }
        let crc = crc32(&out);
        out.extend_from_slice(&crc.to_le_bytes());
        out
    }

    /// Decodes a verified `RGPR` v1 project document.
    pub fn decode(raw: &[u8]) -> Result<Self, ToolError> {
        if raw.len() < 10 || &raw[..4] != b"RGPR" {
            return Err(ToolError::Invalid("invalid RGPR project magic".into()));
        }
        let body = &raw[..raw.len() - 4];
        let expected_crc = u32::from_le_bytes(raw[raw.len() - 4..].try_into().unwrap());
        if crc32(body) != expected_crc {
            return Err(ToolError::Invalid("RGPR project CRC-32 mismatch".into()));
        }
        let mut c = 4usize;
        let ver = read_u16(body, &mut c)?;
        if ver != 1 {
            return Err(ToolError::Invalid(format!(
                "unsupported RGPR version {ver}"
            )));
        }
        let revision = read_u64(body, &mut c)?;
        let schema = read_u32(body, &mut c)?;
        let manifest_ver = read_u64(body, &mut c)?;
        let target_byte = read_u8(body, &mut c)?;
        let min_target = match target_byte {
            0 => TargetPlatform::AndroidArm64,
            1 => TargetPlatform::BrowserWasm,
            2 => TargetPlatform::WindowsDx12,
            3 => TargetPlatform::LinuxVulkan,
            4 => TargetPlatform::HeadlessLinux,
            other => {
                return Err(ToolError::Invalid(format!(
                    "unknown TargetPlatform byte {other}"
                )));
            }
        };
        let name = read_str(body, &mut c)?;
        let entry_scene = read_str(body, &mut c)?;
        let mod_count = read_u32(body, &mut c)? as usize;
        let mut installed_modules = BTreeSet::new();
        for _ in 0..mod_count {
            installed_modules.insert(read_str(body, &mut c)?);
        }
        let set_count = read_u32(body, &mut c)? as usize;
        let mut settings = BTreeMap::new();
        for _ in 0..set_count {
            let k = read_str(body, &mut c)?;
            let v = FieldValue::decode(body, &mut c)?;
            settings.insert(k, v);
        }
        let obj_count = read_u32(body, &mut c)? as usize;
        let mut objects = BTreeMap::new();
        for _ in 0..obj_count {
            let id = ObjectId(read_u64(body, &mut c)?);
            let oname = read_str(body, &mut c)?;
            let parent = if read_u8(body, &mut c)? != 0 {
                Some(ObjectId(read_u64(body, &mut c)?))
            } else {
                None
            };
            let t = Vec3::new(
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
            );
            let r = Quat::from_xyzw(
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
            );
            let s = Vec3::new(
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
                read_f32(body, &mut c)?,
            );
            let local_transform = CanonicalTransform::new(t, r, s)?;
            let local_enabled = read_u8(body, &mut c)? != 0;
            let prefab_template = if read_u8(body, &mut c)? != 0 {
                Some(read_u64(body, &mut c)?)
            } else {
                None
            };
            let comp_count = read_u32(body, &mut c)? as usize;
            let mut components = BTreeMap::new();
            for _ in 0..comp_count {
                let comp = ComponentKind::from_u8(read_u8(body, &mut c)?)
                    .ok_or_else(|| ToolError::Invalid("unknown ComponentKind".into()))?;
                let fc = read_u32(body, &mut c)? as usize;
                let mut fields = BTreeMap::new();
                for _ in 0..fc {
                    let fk = read_str(body, &mut c)?;
                    let fv = FieldValue::decode(body, &mut c)?;
                    fields.insert(fk, fv);
                }
                components.insert(comp, fields);
            }
            let ov_count = read_u32(body, &mut c)? as usize;
            let mut prefab_overrides = BTreeSet::new();
            for _ in 0..ov_count {
                let comp = ComponentKind::from_u8(read_u8(body, &mut c)?)
                    .ok_or_else(|| ToolError::Invalid("unknown override ComponentKind".into()))?;
                let fk = read_str(body, &mut c)?;
                prefab_overrides.insert((comp, fk));
            }
            objects.insert(
                id,
                ProjectObject {
                    id,
                    name: oname,
                    parent,
                    local_transform,
                    local_enabled,
                    prefab_template,
                    components,
                    prefab_overrides,
                },
            );
        }
        if c != body.len() {
            return Err(ToolError::Invalid(
                "trailing bytes in RGPR project document".into(),
            ));
        }
        let mut versions = CompatibilityVersions::initial();
        versions.engine.project_schema = schema;
        versions.content_manifest_version = manifest_ver;
        Ok(Self {
            name,
            revision,
            versions,
            min_target,
            entry_scene,
            installed_modules,
            settings,
            objects,
        })
    }
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}
fn read_u8(buf: &[u8], c: &mut usize) -> Result<u8, ToolError> {
    let v = *buf
        .get(*c)
        .ok_or_else(|| ToolError::Invalid("truncated u8".into()))?;
    *c += 1;
    Ok(v)
}
fn read_u16(buf: &[u8], c: &mut usize) -> Result<u16, ToolError> {
    let s = buf
        .get(*c..*c + 2)
        .ok_or_else(|| ToolError::Invalid("truncated u16".into()))?;
    *c += 2;
    Ok(u16::from_le_bytes(s.try_into().unwrap()))
}
fn read_u32(buf: &[u8], c: &mut usize) -> Result<u32, ToolError> {
    let s = buf
        .get(*c..*c + 4)
        .ok_or_else(|| ToolError::Invalid("truncated u32".into()))?;
    *c += 4;
    Ok(u32::from_le_bytes(s.try_into().unwrap()))
}
fn read_u64(buf: &[u8], c: &mut usize) -> Result<u64, ToolError> {
    let s = buf
        .get(*c..*c + 8)
        .ok_or_else(|| ToolError::Invalid("truncated u64".into()))?;
    *c += 8;
    Ok(u64::from_le_bytes(s.try_into().unwrap()))
}
fn read_f32(buf: &[u8], c: &mut usize) -> Result<f32, ToolError> {
    Ok(f32::from_bits(read_u32(buf, c)?))
}
fn read_str(buf: &[u8], c: &mut usize) -> Result<String, ToolError> {
    let len = read_u32(buf, c)? as usize;
    let end = c
        .checked_add(len)
        .ok_or_else(|| ToolError::Invalid("string overflow".into()))?;
    let s = buf
        .get(*c..end)
        .ok_or_else(|| ToolError::Invalid("truncated string".into()))?;
    *c = end;
    std::str::from_utf8(s)
        .map(str::to_string)
        .map_err(|_| ToolError::Invalid("invalid UTF-8".into()))
}

/// Conflict flagged during a 3-way project merge (`docs/logic/11.1`).
#[derive(Debug, Clone, PartialEq)]
pub enum MergeConflict {
    /// One side edited an object while the other deleted it.
    EditVsDelete {
        /// Conflicting object ID.
        object_id: ObjectId,
    },
    /// Both sides changed the same component field to different values.
    FieldConflict {
        /// Conflicting object ID.
        object_id: ObjectId,
        /// Component containing the field.
        component: ComponentKind,
        /// Field name.
        field: String,
        /// Local value.
        local: Option<FieldValue>,
        /// Incoming value.
        incoming: Option<FieldValue>,
    },
    /// Both sides changed the same project setting differently.
    SettingConflict {
        /// Setting key.
        key: String,
        /// Local value.
        local: Option<FieldValue>,
        /// Incoming value.
        incoming: Option<FieldValue>,
    },
}

/// Result of merging `local` and `incoming` against a common `base` (`docs/logic/11.1`).
#[derive(Debug, Clone)]
pub struct MergeReport {
    /// Merged document containing all non-conflicting changes (retaining local on conflicts pending review).
    pub merged: ProjectDocument,
    /// Conflicts requiring explicit creator review.
    pub conflicts: Vec<MergeConflict>,
}

/// Performs a stable-ID 3-way merge of independent edits, flagging edit-vs-delete and field conflicts.
pub fn merge_three_way(
    base: &ProjectDocument,
    local: &ProjectDocument,
    incoming: &ProjectDocument,
) -> MergeReport {
    let mut merged = local.clone();
    let mut conflicts = Vec::new();

    // Merge project settings.
    let setting_keys: BTreeSet<&String> = base
        .settings
        .keys()
        .chain(local.settings.keys())
        .chain(incoming.settings.keys())
        .collect();
    for k in setting_keys {
        let bv = base.settings.get(k);
        let lv = local.settings.get(k);
        let iv = incoming.settings.get(k);
        let l_eq_b = opt_field_eq(lv, bv);
        let i_eq_b = opt_field_eq(iv, bv);
        let l_eq_i = opt_field_eq(lv, iv);
        if !i_eq_b && l_eq_b {
            match iv {
                Some(v) => {
                    merged.settings.insert(k.clone(), v.clone());
                }
                None => {
                    merged.settings.remove(k);
                }
            }
        } else if !l_eq_b && !i_eq_b && !l_eq_i {
            conflicts.push(MergeConflict::SettingConflict {
                key: k.clone(),
                local: lv.cloned(),
                incoming: iv.cloned(),
            });
        }
    }

    // Merge objects by stable ObjectId.
    let obj_ids: BTreeSet<ObjectId> = base
        .objects
        .keys()
        .chain(local.objects.keys())
        .chain(incoming.objects.keys())
        .copied()
        .collect();
    for id in obj_ids {
        match (
            base.objects.get(&id),
            local.objects.get(&id),
            incoming.objects.get(&id),
        ) {
            (None, None, Some(inc)) => {
                merged.objects.insert(id, inc.clone());
            }
            (Some(_), Some(loc), None) => {
                if loc == base.objects.get(&id).unwrap() {
                    merged.objects.remove(&id);
                } else {
                    conflicts.push(MergeConflict::EditVsDelete { object_id: id });
                }
            }
            (Some(b), None, Some(inc)) => {
                if inc != b {
                    conflicts.push(MergeConflict::EditVsDelete { object_id: id });
                }
            }
            (Some(b), Some(loc), Some(inc)) => {
                // Merge object-level metadata fields (name, parent, transform, enabled, prefab).
                {
                    let target = merged.objects.get_mut(&id).unwrap();
                    if inc.name != b.name && loc.name == b.name {
                        target.name = inc.name.clone();
                    }
                    if inc.parent != b.parent && loc.parent == b.parent {
                        target.parent = inc.parent;
                    }
                    if inc.local_transform != b.local_transform
                        && loc.local_transform == b.local_transform
                    {
                        target.local_transform = inc.local_transform;
                    }
                    if inc.local_enabled != b.local_enabled && loc.local_enabled == b.local_enabled
                    {
                        target.local_enabled = inc.local_enabled;
                    }
                    if inc.prefab_template != b.prefab_template
                        && loc.prefab_template == b.prefab_template
                    {
                        target.prefab_template = inc.prefab_template;
                    }
                    if inc.prefab_overrides != b.prefab_overrides
                        && loc.prefab_overrides == b.prefab_overrides
                    {
                        target.prefab_overrides = inc.prefab_overrides.clone();
                    }
                }
                let comps: BTreeSet<ComponentKind> = b
                    .components
                    .keys()
                    .chain(loc.components.keys())
                    .chain(inc.components.keys())
                    .copied()
                    .collect();
                for comp in comps {
                    let fkeys: BTreeSet<&String> = b
                        .components
                        .get(&comp)
                        .into_iter()
                        .flat_map(|m| m.keys())
                        .chain(loc.components.get(&comp).into_iter().flat_map(|m| m.keys()))
                        .chain(inc.components.get(&comp).into_iter().flat_map(|m| m.keys()))
                        .collect();
                    for fk in fkeys {
                        let bv = b.components.get(&comp).and_then(|m| m.get(fk));
                        let lv = loc.components.get(&comp).and_then(|m| m.get(fk));
                        let iv = inc.components.get(&comp).and_then(|m| m.get(fk));
                        if !opt_field_eq(iv, bv) && opt_field_eq(lv, bv) {
                            let target = merged.objects.get_mut(&id).unwrap();
                            match iv {
                                Some(v) => {
                                    target
                                        .components
                                        .entry(comp)
                                        .or_default()
                                        .insert(fk.clone(), v.clone());
                                }
                                None => {
                                    if let Some(m) = target.components.get_mut(&comp) {
                                        m.remove(fk);
                                    }
                                }
                            }
                        } else if !opt_field_eq(lv, bv)
                            && !opt_field_eq(iv, bv)
                            && !opt_field_eq(lv, iv)
                        {
                            conflicts.push(MergeConflict::FieldConflict {
                                object_id: id,
                                component: comp,
                                field: fk.clone(),
                                local: lv.cloned(),
                                incoming: iv.cloned(),
                            });
                        }
                    }
                }
            }
            (None, Some(loc), Some(inc)) if loc != inc => {
                conflicts.push(MergeConflict::EditVsDelete { object_id: id });
            }
            _ => {}
        }
    }

    MergeReport { merged, conflicts }
}

fn opt_field_eq(a: Option<&FieldValue>, b: Option<&FieldValue>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.same_bits(y),
        _ => false,
    }
}

/// Upgrades a prefab instance against `old_base -> new_base`, adopting unchanged inherited
/// fields, preserving compatible overrides, and reporting removed or retyped overrides (`06.1`).
pub fn upgrade_prefab_instance(
    old_base: &BTreeMap<(ComponentKind, String), FieldValue>,
    new_base: &BTreeMap<(ComponentKind, String), FieldValue>,
    instance: &mut ProjectObject,
) -> Vec<(ComponentKind, String, String)> {
    let mut warnings = Vec::new();
    let all_keys: BTreeSet<(ComponentKind, String)> = old_base
        .keys()
        .chain(new_base.keys())
        .chain(instance.prefab_overrides.iter())
        .cloned()
        .collect();
    for key in all_keys {
        let is_override = instance.prefab_overrides.contains(&key);
        match (is_override, new_base.get(&key)) {
            (false, Some(nv)) => {
                instance
                    .components
                    .entry(key.0)
                    .or_default()
                    .insert(key.1.clone(), nv.clone());
            }
            (false, None) => {
                if let Some(m) = instance.components.get_mut(&key.0) {
                    m.remove(&key.1);
                }
            }
            (true, Some(nv)) => {
                if let Some(cur) = instance.components.get(&key.0).and_then(|m| m.get(&key.1))
                    && cur.type_tag() != nv.type_tag()
                {
                    warnings.push((
                        key.0,
                        key.1,
                        "override type incompatible with updated template".into(),
                    ));
                }
            }
            (true, None) => {
                warnings.push((
                    key.0,
                    key.1,
                    "overridden field removed in updated template".into(),
                ));
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_round_trips_and_three_way_merge_flags_conflicts() {
        let mut base = ProjectDocument::new("room", "entry", TargetPlatform::AndroidArm64);
        let mut wall = ProjectObject::new(ObjectId(1), "wall", Vec3::new(0.0, 1.0, 0.0));
        wall.set_field(ComponentKind::Door, "speed", FieldValue::Float(1.0));
        wall.set_field(ComponentKind::Door, "key_id", FieldValue::Int(1));
        base.objects.insert(ObjectId(1), wall);
        base.settings
            .insert("score_limit".into(), FieldValue::Int(10));

        let encoded = base.encode();
        let decoded = ProjectDocument::decode(&encoded).unwrap();
        assert_eq!(decoded.gameplay_hash(), base.gameplay_hash());

        let mut local = base.clone();
        local.objects.get_mut(&ObjectId(1)).unwrap().set_field(
            ComponentKind::Door,
            "speed",
            FieldValue::Float(2.0),
        );
        let mut incoming = base.clone();
        incoming.objects.get_mut(&ObjectId(1)).unwrap().set_field(
            ComponentKind::Door,
            "key_id",
            FieldValue::Int(9),
        );
        let ok_merge = merge_three_way(&base, &local, &incoming);
        assert!(ok_merge.conflicts.is_empty());
        assert_eq!(
            ok_merge.merged.objects[&ObjectId(1)].field(ComponentKind::Door, "speed"),
            Some(&FieldValue::Float(2.0))
        );
        assert_eq!(
            ok_merge.merged.objects[&ObjectId(1)].field(ComponentKind::Door, "key_id"),
            Some(&FieldValue::Int(9))
        );

        incoming.objects.get_mut(&ObjectId(1)).unwrap().set_field(
            ComponentKind::Door,
            "speed",
            FieldValue::Float(3.0),
        );
        let bad_merge = merge_three_way(&base, &local, &incoming);
        assert_eq!(bad_merge.conflicts.len(), 1);
    }
}
