//! Content-addressed `RGPK` pack partitioning, deduplication, bounded RLE compression,
//! release manifests, and signature verification (`docs/logic/10.2`, `10.4`).

use crate::AssetError;
use crate::graph::CookedOutput;
use crate::id::{AssetId, AssetMeta, CompatibilityVersions, RevisionClass};
use rg_core::LocaleId;
use rg_infra::hash::{Sha256, Sha256Digest, constant_time_eq, crc32, hmac_sha256, sha256};
use rg_infra::vfs::ArchiveBounds;
use std::collections::BTreeMap;

/// Logical pack partition bucket (`docs/logic/10.2`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PackPartition {
    /// Gameplay-critical shared assets (collision, rules, rigs, Watchdog candidate groups).
    SharedGameplay,
    /// Per-map chunk assets.
    MapChunk(String),
    /// Per-locale text/voice pack.
    Locale(LocaleId),
    /// Shared audio effects/streams.
    Audio,
    /// Optional visual quality tier pack (`0` = minimum, `1+` = higher tiers).
    Quality(u8),
    /// Headless server sensing/collision metadata pack.
    ServerMetadata,
}

impl PackPartition {
    /// Stable filename stem for pack emission.
    pub fn filename(&self) -> String {
        match self {
            Self::SharedGameplay => "shared_gameplay.rgpk".into(),
            Self::MapChunk(name) => format!("map_{name}.rgpk"),
            Self::Locale(loc) => format!("locale_{}.rgpk", loc.as_str()),
            Self::Audio => "audio.rgpk".into(),
            Self::Quality(tier) => format!("quality_{tier}.rgpk"),
            Self::ServerMetadata => "server_meta.rgpk".into(),
        }
    }
}

/// Pack compression method (pure Rust, zero external codecs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PackCompression {
    /// Uncompressed raw bytes.
    None = 0,
    /// Byte-run RLE (`(count: u8, value: u8)` pairs where `count >= 1`).
    Rle = 1,
}

impl PackCompression {
    fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::None),
            1 => Some(Self::Rle),
            _ => None,
        }
    }
}

fn rle_encode(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let val = input[i];
        let mut run = 1u8;
        while i + usize::from(run) < input.len() && input[i + usize::from(run)] == val && run < 255
        {
            run += 1;
        }
        out.push(run);
        out.push(val);
        i += usize::from(run);
    }
    out
}

fn rle_decode_bounded(
    input: &[u8],
    expected_len: u64,
    max_bytes: u64,
) -> Result<Vec<u8>, AssetError> {
    if expected_len > max_bytes {
        return Err(AssetError::Budget(
            "decoded pack entry exceeds max_entry_bytes".into(),
        ));
    }
    if !input.len().is_multiple_of(2) {
        return Err(AssetError::Verification(
            "malformed RLE stream length".into(),
        ));
    }
    let mut out = Vec::with_capacity(expected_len.min(1024 * 1024) as usize);
    let mut i = 0;
    while i < input.len() {
        let count = usize::from(input[i]);
        let val = input[i + 1];
        if count == 0 {
            return Err(AssetError::Verification("zero-length RLE run".into()));
        }
        if (out.len() as u64).saturating_add(count as u64) > expected_len {
            return Err(AssetError::Verification(
                "RLE decode exceeds declared length".into(),
            ));
        }
        out.resize(out.len() + count, val);
        i += 2;
    }
    if out.len() as u64 != expected_len {
        return Err(AssetError::Verification(
            "RLE decoded length mismatch".into(),
        ));
    }
    Ok(out)
}

/// Metadata index entry for one logical asset inside a [`ContentPack`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackEntry {
    /// Logical asset ID.
    pub asset_id: AssetId,
    /// SHA-256 of decoded payload bytes (deduplicated blob key).
    pub content_hash: Sha256Digest,
    /// Byte offset inside the pack's blob section.
    pub blob_offset: u64,
    /// Stored byte length in the blob section.
    pub stored_len: u64,
    /// Decoded byte length after decompression.
    pub decoded_len: u64,
    /// Compression tag.
    pub compression: PackCompression,
    /// Gameplay vs cosmetic classification.
    pub revision_class: RevisionClass,
    /// Whether this entry belongs to a Watchdog candidate group requiring uniform preloading.
    pub is_watchdog_candidate: bool,
}

/// Content-addressed immutable binary pack (`RGPK` v1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentPack {
    /// Partition name.
    pub partition: PackPartition,
    /// Sorted entries by `AssetId`.
    pub entries: Vec<PackEntry>,
    /// Deduplicated compressed blob arena.
    pub blob_data: Vec<u8>,
    /// Total decoded bytes if all unique blobs are inflated.
    pub unique_decoded_bytes: u64,
    /// Total stored bytes in `blob_data`.
    pub stored_bytes: u64,
}

const RGPK_MAGIC: &[u8; 4] = b"RGPK";
const RGPK_VERSION: u16 = 1;

impl ContentPack {
    /// Builds a deduplicated pack from cooked outputs and metadata.
    pub fn build(
        partition: PackPartition,
        items: &[(AssetMeta, CookedOutput)],
    ) -> Result<Self, AssetError> {
        let mut sorted: Vec<&(AssetMeta, CookedOutput)> = items.iter().collect();
        sorted.sort_by_key(|(m, _)| m.id);
        if sorted.windows(2).any(|w| w[0].0.id == w[1].0.id) {
            return Err(AssetError::Invalid(
                "duplicate AssetId in ContentPack::build".into(),
            ));
        }
        let mut dedup: BTreeMap<Sha256Digest, (u64, u64, u64, PackCompression)> = BTreeMap::new();
        let mut blob_data = Vec::new();
        let mut entries = Vec::with_capacity(sorted.len());
        let mut unique_decoded_bytes = 0u64;

        for (meta, out) in sorted {
            let (blob_offset, stored_len, decoded_len, compression) =
                if let Some(&loc) = dedup.get(&out.content_hash) {
                    loc
                } else {
                    let rle = rle_encode(&out.bytes);
                    let (comp, payload) = if rle.len() < out.bytes.len() {
                        (PackCompression::Rle, rle)
                    } else {
                        (PackCompression::None, out.bytes.clone())
                    };
                    let off = blob_data.len() as u64;
                    let slen = payload.len() as u64;
                    let dlen = out.bytes.len() as u64;
                    blob_data.extend_from_slice(&payload);
                    unique_decoded_bytes = unique_decoded_bytes.saturating_add(dlen);
                    let loc = (off, slen, dlen, comp);
                    dedup.insert(out.content_hash, loc);
                    loc
                };
            entries.push(PackEntry {
                asset_id: meta.id,
                content_hash: out.content_hash,
                blob_offset,
                stored_len,
                decoded_len,
                compression,
                revision_class: out.revision_class,
                is_watchdog_candidate: meta.is_watchdog_candidate,
            });
        }

        let stored_bytes = blob_data.len() as u64;
        Ok(Self {
            partition,
            entries,
            blob_data,
            unique_decoded_bytes,
            stored_bytes,
        })
    }

    /// Serializes the pack into its immutable wire/disk representation with trailing CRC-32.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(RGPK_MAGIC);
        out.extend_from_slice(&RGPK_VERSION.to_le_bytes());
        out.extend_from_slice(&(self.entries.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.unique_decoded_bytes.to_le_bytes());
        out.extend_from_slice(&(self.blob_data.len() as u64).to_le_bytes());
        for e in &self.entries {
            out.extend_from_slice(&e.asset_id.0.to_le_bytes());
            out.extend_from_slice(e.content_hash.as_bytes());
            out.extend_from_slice(&e.blob_offset.to_le_bytes());
            out.extend_from_slice(&e.stored_len.to_le_bytes());
            out.extend_from_slice(&e.decoded_len.to_le_bytes());
            out.push(e.compression as u8);
            out.push(e.revision_class as u8);
            out.push(u8::from(e.is_watchdog_candidate));
            out.push(0); // reserved
        }
        out.extend_from_slice(&self.blob_data);
        let crc = crc32(&out);
        out.extend_from_slice(&crc.to_le_bytes());
        out
    }

    /// Decodes and validates a pack against CRC-32 and [`ArchiveBounds`].
    pub fn decode(
        partition: PackPartition,
        raw: &[u8],
        bounds: ArchiveBounds,
    ) -> Result<Self, AssetError> {
        const HEADER: usize = 4 + 2 + 4 + 8 + 8;
        const ENTRY: usize = 16 + 32 + 8 + 8 + 8 + 4;
        if raw.len() < HEADER + 4 || &raw[..4] != RGPK_MAGIC {
            return Err(AssetError::Verification(
                "invalid RGPK magic or truncated header".into(),
            ));
        }
        let body = &raw[..raw.len() - 4];
        let expected_crc = u32::from_le_bytes(raw[raw.len() - 4..].try_into().unwrap());
        if crc32(body) != expected_crc {
            return Err(AssetError::Verification(
                "RGPK CRC-32 checksum mismatch".into(),
            ));
        }
        let version = u16::from_le_bytes(body[4..6].try_into().unwrap());
        if version != RGPK_VERSION {
            return Err(AssetError::IncompatibleVersion(format!(
                "unsupported RGPK version {version}"
            )));
        }
        let entry_count = u32::from_le_bytes(body[6..10].try_into().unwrap()) as usize;
        if entry_count > bounds.max_entries {
            return Err(AssetError::Budget("RGPK exceeds max_entries bound".into()));
        }
        let unique_decoded_bytes = u64::from_le_bytes(body[10..18].try_into().unwrap());
        let blob_len = u64::from_le_bytes(body[18..26].try_into().unwrap());
        if unique_decoded_bytes > bounds.max_total_bytes {
            return Err(AssetError::Budget(
                "RGPK exceeds max_total_bytes bound".into(),
            ));
        }
        let table_end = HEADER
            .checked_add(
                entry_count
                    .checked_mul(ENTRY)
                    .ok_or_else(|| AssetError::Verification("entry table overflow".into()))?,
            )
            .ok_or_else(|| AssetError::Verification("table offset overflow".into()))?;
        if body.len() < table_end || (body.len() - table_end) as u64 != blob_len {
            return Err(AssetError::Verification("RGPK blob length mismatch".into()));
        }

        let mut entries = Vec::with_capacity(entry_count);
        let mut cursor = HEADER;
        for _ in 0..entry_count {
            let asset_id = AssetId(u128::from_le_bytes(
                body[cursor..cursor + 16].try_into().unwrap(),
            ));
            let mut h = [0u8; 32];
            h.copy_from_slice(&body[cursor + 16..cursor + 48]);
            let blob_offset =
                u64::from_le_bytes(body[cursor + 48..cursor + 56].try_into().unwrap());
            let stored_len = u64::from_le_bytes(body[cursor + 56..cursor + 64].try_into().unwrap());
            let decoded_len =
                u64::from_le_bytes(body[cursor + 64..cursor + 72].try_into().unwrap());
            let comp = PackCompression::from_u8(body[cursor + 72])
                .ok_or_else(|| AssetError::Verification("invalid compression tag".into()))?;
            let rev = RevisionClass::from_u8(body[cursor + 73])
                .ok_or_else(|| AssetError::Verification("invalid revision class".into()))?;
            let is_watchdog = match body[cursor + 74] {
                0 => false,
                1 => true,
                _ => return Err(AssetError::Verification("invalid watchdog flag".into())),
            };
            if body[cursor + 75] != 0 {
                return Err(AssetError::Verification(
                    "nonzero reserved byte in RGPK entry".into(),
                ));
            }
            if blob_offset
                .checked_add(stored_len)
                .is_none_or(|end| end > blob_len)
            {
                return Err(AssetError::Verification(
                    "RGPK blob slice out of range".into(),
                ));
            }
            if decoded_len > bounds.max_entry_bytes {
                return Err(AssetError::Budget(
                    "RGPK entry exceeds max_entry_bytes".into(),
                ));
            }
            if (stored_len == 0 && decoded_len > 0)
                || (stored_len > 0
                    && decoded_len
                        > stored_len.saturating_mul(u64::from(bounds.max_expansion_ratio)))
            {
                return Err(AssetError::Budget(
                    "RGPK entry exceeds max expansion ratio".into(),
                ));
            }
            entries.push(PackEntry {
                asset_id,
                content_hash: Sha256Digest(h),
                blob_offset,
                stored_len,
                decoded_len,
                compression: comp,
                revision_class: rev,
                is_watchdog_candidate: is_watchdog,
            });
            cursor += ENTRY;
        }
        if entries.windows(2).any(|w| w[0].asset_id >= w[1].asset_id) {
            return Err(AssetError::Verification(
                "RGPK entries must be strictly sorted with unique AssetIds".into(),
            ));
        }
        // Verify deduplicated blob aliases agree on metadata and match header unique_decoded_bytes.
        let mut seen_blobs: BTreeMap<u64, (Sha256Digest, u64, u64, PackCompression)> =
            BTreeMap::new();
        let mut computed_unique_decoded = 0u64;
        for e in &entries {
            if let Some(prev) = seen_blobs.get(&e.blob_offset) {
                if *prev != (e.content_hash, e.stored_len, e.decoded_len, e.compression) {
                    return Err(AssetError::Verification(
                        "RGPK aliased blob offset has mismatched metadata".into(),
                    ));
                }
            } else {
                seen_blobs.insert(
                    e.blob_offset,
                    (e.content_hash, e.stored_len, e.decoded_len, e.compression),
                );
                computed_unique_decoded = computed_unique_decoded
                    .checked_add(e.decoded_len)
                    .ok_or_else(|| AssetError::Budget("RGPK decoded size overflow".into()))?;
            }
        }
        if computed_unique_decoded != unique_decoded_bytes
            || computed_unique_decoded > bounds.max_total_bytes
        {
            return Err(AssetError::Budget(
                "RGPK header unique_decoded_bytes mismatch or exceeds max_total_bytes".into(),
            ));
        }
        Ok(Self {
            partition,
            entries,
            blob_data: body[table_end..].to_vec(),
            unique_decoded_bytes,
            stored_bytes: blob_len,
        })
    }

    /// Extracts and SHA-256-verifies one asset payload from this pack under `bounds`.
    pub fn read_asset(&self, id: AssetId, bounds: ArchiveBounds) -> Result<Vec<u8>, AssetError> {
        let entry = self
            .entries
            .binary_search_by_key(&id, |e| e.asset_id)
            .ok()
            .map(|i| &self.entries[i])
            .ok_or_else(|| AssetError::Missing(id.to_hex()))?;
        let start = usize::try_from(entry.blob_offset)
            .map_err(|_| AssetError::Verification("blob offset overflow".into()))?;
        let len = usize::try_from(entry.stored_len)
            .map_err(|_| AssetError::Verification("blob len overflow".into()))?;
        let slice = self
            .blob_data
            .get(start..start.saturating_add(len))
            .ok_or_else(|| AssetError::Verification("truncated blob slice".into()))?;
        let decoded = match entry.compression {
            PackCompression::None => {
                if slice.len() as u64 != entry.decoded_len
                    || entry.decoded_len > bounds.max_entry_bytes
                {
                    return Err(AssetError::Verification(
                        "uncompressed length mismatch".into(),
                    ));
                }
                slice.to_vec()
            }
            PackCompression::Rle => {
                rle_decode_bounded(slice, entry.decoded_len, bounds.max_entry_bytes)?
            }
        };
        if sha256(&decoded) != entry.content_hash {
            return Err(AssetError::Verification(format!(
                "SHA-256 mismatch reading asset {}",
                id.to_hex()
            )));
        }
        Ok(decoded)
    }
}

/// Summary descriptor for one pack listed inside a [`ReleaseManifest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackManifestEntry {
    /// Pack filename.
    pub filename: String,
    /// Pack partition tag.
    pub partition: PackPartition,
    /// SHA-256 digest of the encoded `.rgpk` file.
    pub pack_sha256: Sha256Digest,
    /// Encoded compressed byte size.
    pub stored_bytes: u64,
    /// Total unique decoded byte size.
    pub decoded_bytes: u64,
    /// Sorted asset IDs contained in this pack.
    pub asset_ids: Vec<AssetId>,
}

/// Immutable signed release manifest (`docs/logic/10.2`, `10.4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseManifest {
    /// Four independent compatibility versions.
    pub versions: CompatibilityVersions,
    /// Cross-target ordered gameplay hash.
    pub gameplay_hash: Sha256Digest,
    /// Cosmetic hash for this variant.
    pub cosmetic_hash: Sha256Digest,
    /// Sorted pack descriptors.
    pub packs: Vec<PackManifestEntry>,
    /// Third-party / license notices bundled with the release.
    pub notices: Vec<String>,
    /// Manifest signature (produced via external signer in production; HMAC-SHA256 in staging/tests).
    pub signature: Vec<u8>,
}

impl ReleaseManifest {
    /// Computes the canonical signing payload digest covering versions, hashes, and sorted packs.
    pub fn canonical_digest(&self) -> Sha256Digest {
        let mut h = Sha256::new();
        let e = &self.versions.engine;
        h.update(&e.engine_major.to_le_bytes());
        h.update(&e.engine_minor.to_le_bytes());
        h.update(&e.engine_patch.to_le_bytes());
        h.update(&e.project_schema.to_le_bytes());
        h.update(&e.protocol.to_le_bytes());
        h.update(&self.versions.required_capabilities.to_le_bytes());
        h.update(&self.versions.content_manifest_version.to_le_bytes());
        h.update(&self.versions.min_save_schema.to_le_bytes());
        h.update(self.gameplay_hash.as_bytes());
        h.update(self.cosmetic_hash.as_bytes());
        let mut sorted_packs = self.packs.clone();
        sorted_packs.sort_by(|a, b| a.filename.cmp(&b.filename));
        h.update(&(sorted_packs.len() as u32).to_le_bytes());
        for p in sorted_packs {
            h.update_len_prefixed(p.filename.as_bytes());
            h.update_len_prefixed(p.partition.filename().as_bytes());
            h.update(p.pack_sha256.as_bytes());
            h.update(&p.stored_bytes.to_le_bytes());
            h.update(&p.decoded_bytes.to_le_bytes());
            h.update(&(p.asset_ids.len() as u32).to_le_bytes());
            for id in p.asset_ids {
                h.update(&id.0.to_le_bytes());
            }
        }
        let mut sorted_notices = self.notices.clone();
        sorted_notices.sort();
        h.update(&(sorted_notices.len() as u32).to_le_bytes());
        for n in sorted_notices {
            h.update_len_prefixed(n.as_bytes());
        }
        h.finish()
    }
}

/// Pluggable signature verifier (production builds plug in Ed25519/release HSM verification).
pub trait SignatureVerifier {
    /// Verifies `signature` over `digest`.
    fn verify(&self, digest: &Sha256Digest, signature: &[u8]) -> bool;
}

/// Keyed HMAC-SHA256 staging/test verifier using constant-time equality.
#[derive(Debug, Clone)]
pub struct HmacStagingVerifier {
    secret: Vec<u8>,
}

impl HmacStagingVerifier {
    /// Creates a staging verifier with `secret`.
    pub fn new(secret: impl Into<Vec<u8>>) -> Self {
        Self {
            secret: secret.into(),
        }
    }

    /// Signs a release manifest in place (for test/staging harnesses only).
    pub fn sign(&self, manifest: &mut ReleaseManifest) {
        let digest = manifest.canonical_digest();
        manifest.signature = hmac_sha256(&self.secret, digest.as_bytes()).0.to_vec();
    }
}

impl SignatureVerifier for HmacStagingVerifier {
    fn verify(&self, digest: &Sha256Digest, signature: &[u8]) -> bool {
        let expected = hmac_sha256(&self.secret, digest.as_bytes());
        constant_time_eq(expected.as_bytes(), signature)
    }
}

/// Partitions cooked outputs into deduplicated packs (grouping Watchdog candidates uniformly
/// into `SharedGameplay` so no fetch leaks a selected socket).
pub fn pack_project(
    items: &[(AssetMeta, CookedOutput)],
    partition_of: impl Fn(&AssetMeta) -> PackPartition,
    versions: CompatibilityVersions,
    gameplay_hash: Sha256Digest,
    cosmetic_hash: Sha256Digest,
) -> Result<(Vec<ContentPack>, ReleaseManifest), AssetError> {
    let mut grouped: BTreeMap<PackPartition, Vec<(AssetMeta, CookedOutput)>> = BTreeMap::new();
    let mut notices_set = std::collections::BTreeSet::new();
    for (meta, out) in items {
        if !meta.license_notice.is_empty() {
            notices_set.insert(meta.license_notice.clone());
        }
        // Force Watchdog candidates into uniform SharedGameplay pack so fetches never leak selection.
        let part = if meta.is_watchdog_candidate {
            PackPartition::SharedGameplay
        } else {
            partition_of(meta)
        };
        grouped
            .entry(part)
            .or_default()
            .push((meta.clone(), out.clone()));
    }

    let mut packs = Vec::with_capacity(grouped.len());
    let mut manifest_entries = Vec::with_capacity(grouped.len());
    for (part, group_items) in grouped {
        let pack = ContentPack::build(part.clone(), &group_items)?;
        let encoded = pack.encode();
        let pack_sha256 = sha256(&encoded);
        let asset_ids = pack.entries.iter().map(|e| e.asset_id).collect();
        manifest_entries.push(PackManifestEntry {
            filename: part.filename(),
            partition: part,
            pack_sha256,
            stored_bytes: encoded.len() as u64,
            decoded_bytes: pack.unique_decoded_bytes,
            asset_ids,
        });
        packs.push(pack);
    }

    let manifest = ReleaseManifest {
        versions,
        gameplay_hash,
        cosmetic_hash,
        packs: manifest_entries,
        notices: notices_set.into_iter().collect(),
        signature: Vec::new(),
    };
    Ok((packs, manifest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::{AssetKind, BuildKey};

    #[test]
    fn content_pack_deduplicates_compresses_verifies_and_rejects_corruption() {
        let shared = vec![0x42u8; 4096];
        let hash = sha256(&shared);
        let m1 = AssetMeta {
            id: AssetId(1),
            logical_path: "a".into(),
            kind: AssetKind::Model,
            revision_class: RevisionClass::Gameplay,
            source_hash: hash,
            importer_version: 1,
            schema_version: 1,
            provenance: "test".into(),
            license_notice: "MIT".into(),
            is_mandatory_cover: true,
            is_watchdog_candidate: false,
        };
        let m2 = AssetMeta {
            id: AssetId(2),
            logical_path: "b".into(),
            ..m1.clone()
        };
        let o1 = CookedOutput {
            id: AssetId(1),
            build_key: BuildKey(hash),
            content_hash: hash,
            revision_class: RevisionClass::Gameplay,
            bytes: shared.clone(),
        };
        let o2 = CookedOutput {
            id: AssetId(2),
            ..o1.clone()
        };

        let pack =
            ContentPack::build(PackPartition::SharedGameplay, &[(m1, o1), (m2, o2)]).unwrap();
        // Deduplicated + RLE compressed dramatically smaller than 8192 bytes!
        assert!(pack.stored_bytes < 100);
        let encoded = pack.encode();
        let bounds = ArchiveBounds {
            max_expansion_ratio: 200,
            ..ArchiveBounds::default()
        };
        let decoded = ContentPack::decode(PackPartition::SharedGameplay, &encoded, bounds).unwrap();
        assert_eq!(decoded.read_asset(AssetId(1), bounds).unwrap(), shared);
        assert_eq!(decoded.read_asset(AssetId(2), bounds).unwrap(), shared);

        // Expansion ratio bomb guard rejects tiny RLE expanding 200x under default limit 16.
        assert!(
            ContentPack::decode(
                PackPartition::SharedGameplay,
                &encoded,
                ArchiveBounds::default()
            )
            .is_err()
        );

        // Single-bit flip detected by CRC-32.
        let mut corrupt = encoded;
        corrupt[10] ^= 1;
        assert!(ContentPack::decode(PackPartition::SharedGameplay, &corrupt, bounds).is_err());
    }
}
