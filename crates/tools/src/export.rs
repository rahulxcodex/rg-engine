//! Credential-free portable project archive and multi-target build pipeline emitting
//! verified packs, cross-target gameplay hash parity checks, and build reports (`docs/logic/11.4`).

use crate::ToolError;
use crate::editors::{Diagnostic, DiagnosticSeverity, validate_project_editors};
use crate::project::{FieldValue, ProjectDocument};
use rg_assets::graph::{AssetGraph, CookSettings, IncrementalCooker};
use rg_assets::id::{AssetId, AssetKind, PlatformVariantTag};
use rg_assets::pack::{PackPartition, ReleaseManifest, pack_project};
use rg_infra::hash::Sha256Digest;
use rg_infra::platform::TargetPlatform;
use std::collections::BTreeMap;

/// Rejects common credential/secret key patterns before exporting portable archives (`11.4`).
fn contains_credential_leak(key: &str, value: &FieldValue) -> bool {
    let lower = key.to_lowercase();
    let suspicious_key = [
        "api_key",
        "secret",
        "password",
        "private_key",
        "signing_key",
        "token",
    ]
    .iter()
    .any(|needle| lower.contains(needle));
    if suspicious_key {
        return match value {
            FieldValue::Text(s) => !s.is_empty(),
            _ => true,
        };
    }
    if let FieldValue::Text(s) = value {
        let lower_val = s.to_lowercase();
        return s.contains("AKIA")
            || s.contains("ghp_")
            || s.contains("-----BEGIN ")
            || lower_val.contains("password=")
            || lower_val.contains("bearer ");
    }
    false
}

/// Portable project archive suitable for Android document-picker export and desktop import (`11.4`).
#[derive(Debug, Clone, PartialEq)]
pub struct PortableProjectArchive {
    /// Frozen project revision.
    pub revision: u64,
    /// Verified `RGPR` encoded bytes.
    pub project_bytes: Vec<u8>,
    /// Deterministic gameplay hash recorded at export time.
    pub gameplay_hash: Sha256Digest,
    /// Optional kit references required to reopen offline.
    pub required_kits: Vec<String>,
    /// Attribution / license notices.
    pub notices: Vec<String>,
}

impl PortableProjectArchive {
    /// Exports `doc` into a credential-free portable archive.
    pub fn export(doc: &ProjectDocument, notices: Vec<String>) -> Result<Self, ToolError> {
        for (k, v) in &doc.settings {
            if contains_credential_leak(k, v) {
                return Err(ToolError::CredentialBlocked(format!(
                    "project setting '{k}' appears to contain a secret/credential"
                )));
            }
        }
        for obj in doc.objects.values() {
            for fields in obj.components.values() {
                for (fk, fv) in fields {
                    if contains_credential_leak(fk, fv) {
                        return Err(ToolError::CredentialBlocked(format!(
                            "object '{}' field '{fk}' appears to contain a secret/credential",
                            obj.name
                        )));
                    }
                }
            }
        }
        let mut required_kits: Vec<String> = doc.installed_modules.iter().cloned().collect();
        required_kits.sort();
        Ok(Self {
            revision: doc.revision,
            project_bytes: doc.encode(),
            gameplay_hash: doc.gameplay_hash(),
            required_kits,
            notices,
        })
    }

    /// Reopens and integrity-verifies the exported project (verifying exact gameplay hash parity).
    pub fn import_verified(&self) -> Result<ProjectDocument, ToolError> {
        let doc = ProjectDocument::decode(&self.project_bytes)?;
        if doc.gameplay_hash() != self.gameplay_hash {
            return Err(ToolError::Invalid(
                "portable archive gameplay hash mismatch on reopen".into(),
            ));
        }
        Ok(doc)
    }
}

/// Signing status attached to every build report (`11.4`: signing runs in release environment).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseSigningStatus {
    /// Unsigned locally; pending external release signing environment.
    UnsignedPendingReleaseEnv,
}

/// One packaged target artifact entry inside [`BuildReport`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetBuildArtifact {
    /// Target platform.
    pub target: TargetPlatform,
    /// Ordered gameplay hash for this target (must match every other target!).
    pub gameplay_hash: Sha256Digest,
    /// Cosmetic hash for this target.
    pub cosmetic_hash: Sha256Digest,
    /// Total compressed pack bytes shipped.
    pub compressed_bytes: u64,
    /// Estimated transfer duration in seconds at 20 Mbit/s (`18.2`).
    pub est_transfer_sec_20mbps: u32,
    /// Generated manifest.
    pub manifest: ReleaseManifest,
}

/// Full multi-target build report emitted by [`run_build_pipeline`] (`docs/logic/11.4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildReport {
    /// Frozen source project revision.
    pub project_revision: u64,
    /// Diagnostics collected (zero Error entries when build succeeded).
    pub diagnostics: Vec<Diagnostic>,
    /// Per-target packaged outputs.
    pub targets: Vec<TargetBuildArtifact>,
    /// External release signing status.
    pub signing: ReleaseSigningStatus,
}

/// Freezes `doc`, runs static validation, cooks reachable assets per target, enforces
/// cross-target gameplay hash parity, strips presentation assets for `HeadlessLinux`,
/// and emits a structured [`BuildReport`] (`docs/logic/11.4`).
pub fn run_build_pipeline(
    doc: &ProjectDocument,
    graph: &AssetGraph,
    roots: &[AssetId],
    targets: &[TargetPlatform],
    mut cook_asset: impl FnMut(
        &rg_assets::id::AssetMeta,
        &CookSettings,
    ) -> Result<Vec<u8>, rg_assets::AssetError>,
) -> Result<BuildReport, ToolError> {
    let diagnostics = validate_project_editors(doc);
    let error_count = diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Error)
        .count();
    if error_count > 0 {
        return Err(ToolError::ValidationBlocked(error_count));
    }

    let mut cooker = IncrementalCooker::default();
    let mut artifacts = Vec::with_capacity(targets.len());
    let mut reference_gp_hash: Option<Sha256Digest> = None;

    for &target in targets {
        let (variant, server_strip) = match target {
            TargetPlatform::AndroidArm64 => (PlatformVariantTag::MobileAstc, false),
            TargetPlatform::BrowserWasm => (PlatformVariantTag::WebBasis, false),
            TargetPlatform::WindowsDx12 | TargetPlatform::LinuxVulkan => {
                (PlatformVariantTag::DesktopBc, false)
            }
            TargetPlatform::HeadlessLinux => (PlatformVariantTag::ServerHeadless, true),
        };
        let settings = CookSettings {
            variant,
            params: BTreeMap::new(),
        };
        let (outputs, cook_report) =
            cooker.cook_reachable(graph, roots, &settings, server_strip, &mut cook_asset)?;
        if let Some(ref_hash) = reference_gp_hash {
            if cook_report.gameplay_hash != ref_hash {
                return Err(ToolError::Invalid(format!(
                    "cross-target gameplay hash mismatch on {}",
                    target.label()
                )));
            }
        } else {
            reference_gp_hash = Some(cook_report.gameplay_hash);
        }

        let items: Vec<_> = outputs
            .into_iter()
            .map(|o| (graph.get(o.id).unwrap().clone(), o))
            .collect();
        let (_packs, manifest) = pack_project(
            &items,
            |m| match m.kind {
                AssetKind::Texture | AssetKind::Shader | AssetKind::Material => {
                    PackPartition::Quality(0)
                }
                AssetKind::AudioSfx | AssetKind::AudioStream | AssetKind::VoiceLine => {
                    PackPartition::Audio
                }
                _ => {
                    if server_strip {
                        PackPartition::ServerMetadata
                    } else {
                        PackPartition::SharedGameplay
                    }
                }
            },
            doc.versions,
            cook_report.gameplay_hash,
            cook_report.cosmetic_hash,
        )?;
        let compressed_bytes: u64 = manifest
            .packs
            .iter()
            .map(|p| p.stored_bytes)
            .fold(0u64, u64::saturating_add);
        // 20 Mbit/s = 2_500_000 bytes/s.
        let est_transfer_sec_20mbps = ((compressed_bytes as f64) / 2_500_000.0).ceil() as u32;

        artifacts.push(TargetBuildArtifact {
            target,
            gameplay_hash: cook_report.gameplay_hash,
            cosmetic_hash: cook_report.cosmetic_hash,
            compressed_bytes,
            est_transfer_sec_20mbps,
            manifest,
        });
    }

    Ok(BuildReport {
        project_revision: doc.revision,
        diagnostics,
        targets: artifacts,
        signing: ReleaseSigningStatus::UnsignedPendingReleaseEnv,
    })
}
