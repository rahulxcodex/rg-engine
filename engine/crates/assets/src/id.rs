//! Stable asset identities, revision classes, four-version compatibility metadata,
//! and platform variant tags (`docs/logic/10.1`, `10.4`, `RG-Engine §20`).

use rg_core::EngineVersions;
use rg_infra::hash::Sha256Digest;

/// Stable logical asset identifier that survives file rename and reparent (`docs/logic/10.1`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetId(pub u128);

impl AssetId {
    /// Formats the ID as a 32-character lowercase hexadecimal string.
    pub fn to_hex(self) -> String {
        format!("{:032x}", self.0)
    }
}

/// Content-addressed build key produced from source hash, importer/schema versions,
/// normalized settings, dependency revisions, and target options (`docs/logic/10.1`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BuildKey(pub Sha256Digest);

/// Category of authored or derived asset (`docs/logic/10.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum AssetKind {
    /// 3D model mesh, LODs, sockets, and collision proxy.
    Model = 1,
    /// Texture / KTX2 image asset.
    Texture = 2,
    /// Short decoded sound effect.
    AudioSfx = 3,
    /// Seekable streamed music or ambience.
    AudioStream = 4,
    /// Localized voice line (optional missing voice retains subtitle text).
    VoiceLine = 5,
    /// Skeleton rig and inverse-bind matrices.
    Rig = 6,
    /// Animation clip with curves and gameplay markers.
    AnimationClip = 7,
    /// Font face and shaping metadata.
    Font = 8,
    /// Typed PBR material definition.
    Material = 9,
    /// Validated WGSL shader graph / variant set.
    Shader = 10,
    /// Visual script graph definition.
    ScriptGraph = 11,
    /// Authored scene document.
    Scene = 12,
    /// Reusable prefab template.
    Prefab = 13,
    /// Tiled navigation mesh.
    NavMesh = 14,
    /// Irradiance / reflection lighting probes.
    LightingProbe = 15,
    /// Baked lightmap.
    Lightmap = 16,
    /// Acoustic portals and room transmission metadata.
    PortalSet = 17,
    /// Narrative campaign / mission / dialogue graph.
    StoryCampaign = 18,
    /// Optional equipment record (weapons/items).
    EquipmentDef = 19,
    /// Game mode rule definition.
    ModeDef = 20,
    /// Watchdog candidate socket catalog (kept separate from live selections).
    WatchdogSocketCatalog = 21,
    /// Localized text / subtitle table.
    LocalizationTable = 22,
    /// Opaque raw metadata.
    RawData = 23,
}

impl AssetKind {
    /// Returns `true` for purely visual/output presentation assets that a dedicated
    /// headless Linux server may strip while keeping collision and sensing metadata (`10.2`).
    pub const fn is_presentation_only(self) -> bool {
        matches!(
            self,
            Self::Texture
                | Self::AudioSfx
                | Self::AudioStream
                | Self::VoiceLine
                | Self::Font
                | Self::Material
                | Self::Shader
                | Self::LightingProbe
                | Self::Lightmap
                | Self::LocalizationTable
        )
    }

    /// Decodes an `AssetKind` from its stable wire byte.
    pub const fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            1 => Self::Model,
            2 => Self::Texture,
            3 => Self::AudioSfx,
            4 => Self::AudioStream,
            5 => Self::VoiceLine,
            6 => Self::Rig,
            7 => Self::AnimationClip,
            8 => Self::Font,
            9 => Self::Material,
            10 => Self::Shader,
            11 => Self::ScriptGraph,
            12 => Self::Scene,
            13 => Self::Prefab,
            14 => Self::NavMesh,
            15 => Self::LightingProbe,
            16 => Self::Lightmap,
            17 => Self::PortalSet,
            18 => Self::StoryCampaign,
            19 => Self::EquipmentDef,
            20 => Self::ModeDef,
            21 => Self::WatchdogSocketCatalog,
            22 => Self::LocalizationTable,
            23 => Self::RawData,
            _ => return None,
        })
    }
}

/// Separates gameplay-affecting revisions from cosmetic revisions (`docs/logic/10.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum RevisionClass {
    /// Collision, rules, rig proxies, sockets, timings, nav, portals, Watchdog geometry.
    Gameplay = 1,
    /// Textures, shading, optional audio tweaks, cosmetic particles.
    Cosmetic = 2,
}

impl RevisionClass {
    /// Decodes from wire byte.
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Gameplay),
            2 => Some(Self::Cosmetic),
            _ => None,
        }
    }
}

/// Target platform format variant (`docs/logic/10.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlatformVariantTag {
    /// Universal target-independent bytes.
    Universal,
    /// Desktop BCn compressed textures.
    DesktopBc,
    /// Mobile ASTC compressed textures.
    MobileAstc,
    /// Mobile ETC2 compressed textures.
    MobileEtc2,
    /// Browser WebGPU / Basis transcode variant.
    WebBasis,
    /// Headless server stripped variant (sensing/collision preserved).
    ServerHeadless,
}

/// Four independent compatibility versions tracked per release (`docs/logic/10.4`, `RG-Engine §20`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CompatibilityVersions {
    /// Runtime engine capability versions (`engine_major/minor/patch`, `project_schema`, `protocol`).
    pub engine: EngineVersions,
    /// Simulation primitive capability bitset required by this content.
    pub required_capabilities: u64,
    /// Exact immutable content manifest version number.
    pub content_manifest_version: u64,
    /// Minimum compatible save schema version for project/story slots.
    pub min_save_schema: u32,
}

impl CompatibilityVersions {
    /// Default initial v0.1 / schema 1 / protocol 1 / manifest 1 compatibility tuple.
    pub const fn initial() -> Self {
        Self {
            engine: EngineVersions {
                engine_major: 0,
                engine_minor: 1,
                engine_patch: 0,
                project_schema: 1,
                protocol: 1,
            },
            required_capabilities: 0,
            content_manifest_version: 1,
            min_save_schema: 1,
        }
    }

    /// Checks whether a running engine with `runtime` versions and `supported_capabilities`
    /// can safely activate content built for `self`.
    pub fn check_compatible_with(
        &self,
        runtime: &EngineVersions,
        supported_capabilities: u64,
    ) -> Result<(), String> {
        if self.engine.engine_major != runtime.engine_major
            || self.engine.engine_minor > runtime.engine_minor
        {
            return Err(format!(
                "content requires engine {}.{}.x, runtime is {}.{}.{}",
                self.engine.engine_major,
                self.engine.engine_minor,
                runtime.engine_major,
                runtime.engine_minor,
                runtime.engine_patch
            ));
        }
        if self.engine.protocol != runtime.protocol {
            return Err(format!(
                "protocol mismatch: content v{}, runtime v{}",
                self.engine.protocol, runtime.protocol
            ));
        }
        if self.engine.project_schema > runtime.project_schema {
            return Err(format!(
                "project schema v{} exceeds runtime supported v{}",
                self.engine.project_schema, runtime.project_schema
            ));
        }
        let missing_caps = self.required_capabilities & !supported_capabilities;
        if missing_caps != 0 {
            return Err(format!(
                "content requires unsupported simulation capability bits 0x{missing_caps:x}"
            ));
        }
        Ok(())
    }
}

/// Source provenance and authoring metadata bound to an [`AssetId`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMeta {
    /// Logical stable ID (preserved across rename).
    pub id: AssetId,
    /// Human-readable logical path (changing this does NOT change `id`).
    pub logical_path: String,
    /// Asset category.
    pub kind: AssetKind,
    /// Gameplay vs cosmetic revision impact class.
    pub revision_class: RevisionClass,
    /// SHA-256 of raw source bytes.
    pub source_hash: Sha256Digest,
    /// Importer version tag.
    pub importer_version: u32,
    /// Schema version tag.
    pub schema_version: u32,
    /// Author / provenance note.
    pub provenance: String,
    /// Third-party or original license notice.
    pub license_notice: String,
    /// Marks mandatory geometry/cover that cannot be dropped by quality tiers.
    pub is_mandatory_cover: bool,
    /// Marks Watchdog candidate assets that must be preloaded uniformly (`10.2`, `17.3`).
    pub is_watchdog_candidate: bool,
}
