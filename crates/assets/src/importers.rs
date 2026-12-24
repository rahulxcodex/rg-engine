//! Source content importers, converters, and validators (`docs/logic/10.2`, `01`, `02`, `03`,
//! `05`, `08`, `14`, `17`).
//!
//! Pure-Rust parsers and validators with zero GPU, audio-device, or `rg-audio` dependencies so
//! headless cookers, Android/desktop editors, and browser pipelines share identical rules.

use crate::AssetError;
use crate::id::PlatformVariantTag;
use glam::{Mat4, Vec2, Vec3, Vec4};
use rg_core::{Aabb, LocaleId};
use std::collections::{BTreeMap, BTreeSet};

// ============================================================================
// 1. glTF 2.0 / GLB Geometry Importer
// ============================================================================

/// Parsed GLB (glTF 2.0 binary) container header and chunks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlbContainer {
    /// GLB format version (must be `2`).
    pub version: u32,
    /// JSON chunk UTF-8 bytes.
    pub json_chunk: Vec<u8>,
    /// Optional BIN chunk bytes.
    pub bin_chunk: Option<Vec<u8>>,
}

/// Parses and validates a GLB v2 binary header (`magic = "glTF"`, `version = 2`).
pub fn parse_glb(raw: &[u8]) -> Result<GlbContainer, AssetError> {
    if raw.len() < 12 || &raw[0..4] != b"glTF" {
        return Err(AssetError::Invalid("invalid GLB magic".into()));
    }
    let version = u32::from_le_bytes(raw[4..8].try_into().unwrap());
    if version != 2 {
        return Err(AssetError::IncompatibleVersion(format!(
            "unsupported glTF/GLB version {version} (expected 2)"
        )));
    }
    let total_len = u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
    if total_len != raw.len() {
        return Err(AssetError::Invalid("GLB length header mismatch".into()));
    }
    let mut cursor = 12usize;
    let mut chunk_index = 0usize;
    let mut json_chunk = None;
    let mut bin_chunk = None;
    while cursor < raw.len() {
        if raw.len() - cursor < 8 {
            return Err(AssetError::Invalid("truncated GLB chunk header".into()));
        }
        let chunk_len = u32::from_le_bytes(raw[cursor..cursor + 4].try_into().unwrap()) as usize;
        if !chunk_len.is_multiple_of(4) {
            return Err(AssetError::Invalid(
                "GLB chunk length is not 4-byte aligned".into(),
            ));
        }
        let chunk_type = u32::from_le_bytes(raw[cursor + 4..cursor + 8].try_into().unwrap());
        if chunk_index == 0 && chunk_type != 0x4E4F_534A {
            return Err(AssetError::Invalid("GLB first chunk must be JSON".into()));
        }
        cursor += 8;
        let end = cursor
            .checked_add(chunk_len)
            .ok_or_else(|| AssetError::Invalid("GLB chunk length overflow".into()))?;
        if end > raw.len() {
            return Err(AssetError::Invalid("truncated GLB chunk payload".into()));
        }
        match chunk_type {
            0x4E4F_534A => {
                // "JSON"
                if json_chunk.is_some() {
                    return Err(AssetError::Invalid("duplicate GLB JSON chunk".into()));
                }
                let slice = &raw[cursor..end];
                if std::str::from_utf8(slice).is_err() {
                    return Err(AssetError::Invalid(
                        "GLB JSON chunk is not valid UTF-8".into(),
                    ));
                }
                json_chunk = Some(slice.to_vec());
            }
            0x004E_4942 => {
                // "BIN\0"
                if bin_chunk.is_some() {
                    return Err(AssetError::Invalid("duplicate GLB BIN chunk".into()));
                }
                bin_chunk = Some(raw[cursor..end].to_vec());
            }
            _ => {}
        }
        cursor = end;
        chunk_index += 1;
    }
    Ok(GlbContainer {
        version,
        json_chunk: json_chunk
            .ok_or_else(|| AssetError::Invalid("GLB missing JSON chunk".into()))?,
        bin_chunk,
    })
}

/// Source vertex compatible with `rg_render::Vertex` layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImportedVertex {
    /// Position in meters (right-handed, Y-up).
    pub position: Vec3,
    /// Unit normal.
    pub normal: Vec3,
    /// Texture coordinates.
    pub uv: Vec2,
    /// Orthonormal tangent `(xyz)` and bitangent handedness `w` (`+1` or `-1`).
    pub tangent: Vec4,
}

/// Simplified collision proxy baked independently of visual LODs (`10.2`).
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionProxySummary {
    /// Conservative local-space AABB.
    pub bounds: Aabb,
    /// Triangle count.
    pub triangle_count: usize,
    /// Whether this mesh is flagged as mandatory gameplay cover (blocks silhouette loss).
    pub is_mandatory_cover: bool,
}

/// Cooked mesh asset ready for handoff to `rg-render` and `rg-physics`.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedMesh {
    /// Vertices with repaired winding and validated tangent basis.
    pub vertices: Vec<ImportedVertex>,
    /// Triangle indices (multiple of 3).
    pub indices: Vec<u32>,
    /// Conservative bounds.
    pub bounds: Aabb,
    /// Named sockets (e.g. `"muzzle"`, `"grip_r"`).
    pub sockets: BTreeMap<String, Vec3>,
    /// Independent collision proxy descriptor.
    pub collision_proxy: CollisionProxySummary,
}

/// Imports and validates a mesh: applies axis/unit transform once, repairs winding after
/// negative-determinant reflection, generates orthonormal tangents, rejects degenerate triangles,
/// and enforces required sockets (`docs/logic/10.2`).
#[allow(clippy::too_many_arguments)]
pub fn prepare_mesh(
    mut positions: Vec<Vec3>,
    mut normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    mut indices: Vec<u32>,
    axis_unit_transform: Mat4,
    sockets: BTreeMap<String, Vec3>,
    required_sockets: &[&str],
    is_mandatory_cover: bool,
) -> Result<PreparedMesh, AssetError> {
    if positions.len() < 3
        || normals.len() != positions.len()
        || uvs.len() != positions.len()
        || indices.is_empty()
        || !indices.len().is_multiple_of(3)
        || indices.iter().any(|&i| i as usize >= positions.len())
    {
        return Err(AssetError::Invalid(
            "invalid mesh buffers or indices".into(),
        ));
    }
    if !axis_unit_transform.is_finite() {
        return Err(AssetError::Invalid(
            "non-finite mesh import transform".into(),
        ));
    }
    for &req in required_sockets {
        if !sockets.contains_key(req) {
            return Err(AssetError::Missing(format!("required mesh socket '{req}'")));
        }
    }

    let linear = glam::Mat3::from_mat4(axis_unit_transform);
    let det = linear.determinant();
    if !det.is_finite() || det.abs() < 1e-9 {
        return Err(AssetError::Invalid("singular mesh import transform".into()));
    }
    let normal_mat = linear.inverse().transpose();
    let reflected = det < 0.0;

    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for i in 0..positions.len() {
        let p = axis_unit_transform.transform_point3(positions[i]);
        let n = (normal_mat * normals[i]).try_normalize().ok_or_else(|| {
            AssetError::Invalid("degenerate normal after import transform".into())
        })?;
        if !p.is_finite() || !uvs[i].is_finite() {
            return Err(AssetError::Invalid("non-finite vertex attribute".into()));
        }
        positions[i] = p;
        normals[i] = n;
        min = min.min(p);
        max = max.max(p);
    }

    // Repair triangle winding when import transform performs a reflection.
    if reflected {
        for tri in indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }

    // Reject degenerate triangles and accumulate tangents/bitangents.
    let mut tan1 = vec![Vec3::ZERO; positions.len()];
    let mut tan2 = vec![Vec3::ZERO; positions.len()];
    for tri in indices.as_chunks::<3>().0 {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let e1 = positions[b] - positions[a];
        let e2 = positions[c] - positions[a];
        let area_sq = e1.cross(e2).length_squared();
        if !area_sq.is_finite() || area_sq <= 1e-16 {
            return Err(AssetError::Invalid("degenerate zero-area triangle".into()));
        }
        let du1 = uvs[b].x - uvs[a].x;
        let dv1 = uvs[b].y - uvs[a].y;
        let du2 = uvs[c].x - uvs[a].x;
        let dv2 = uvs[c].y - uvs[a].y;
        let denom = du1 * dv2 - du2 * dv1;
        if denom.abs() > 1e-12 {
            let r = 1.0 / denom;
            let sdir = (e1 * dv2 - e2 * dv1) * r;
            let tdir = (e2 * du1 - e1 * du2) * r;
            for idx in [a, b, c] {
                tan1[idx] += sdir;
                tan2[idx] += tdir;
            }
        }
    }

    let mut vertices = Vec::with_capacity(positions.len());
    for i in 0..positions.len() {
        let n = normals[i];
        let raw_t = tan1[i] - n * n.dot(tan1[i]);
        let t = raw_t.try_normalize().unwrap_or_else(|| {
            let fallback = if n.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
            (fallback - n * n.dot(fallback)).normalize()
        });
        let handedness = if n.cross(t).dot(tan2[i]) < 0.0 {
            -1.0
        } else {
            1.0
        };
        vertices.push(ImportedVertex {
            position: positions[i],
            normal: n,
            uv: uvs[i],
            tangent: t.extend(handedness),
        });
    }

    let bounds =
        Aabb::new(min, max).ok_or_else(|| AssetError::Invalid("invalid mesh AABB".into()))?;
    let transformed_sockets: BTreeMap<String, Vec3> = sockets
        .into_iter()
        .map(|(k, v)| (k, axis_unit_transform.transform_point3(v)))
        .collect();
    let tri_count = indices.len() / 3;
    Ok(PreparedMesh {
        vertices,
        indices,
        bounds,
        sockets: transformed_sockets,
        collision_proxy: CollisionProxySummary {
            bounds,
            triangle_count: tri_count,
            is_mandatory_cover,
        },
    })
}

/// Generates a simplified LOD by deterministic grid clustering while protecting mandatory cover
/// silhouette bounds (`max_silhouette_shrink_m`).
pub fn generate_lod_mesh(
    source: &PreparedMesh,
    cell_size_m: f32,
    max_silhouette_shrink_m: f32,
) -> Result<PreparedMesh, AssetError> {
    if !cell_size_m.is_finite() || cell_size_m <= 0.0 {
        return Err(AssetError::Invalid(
            "LOD cell_size_m must be positive".into(),
        ));
    }
    let mut clusters: BTreeMap<[i32; 3], (Vec3, Vec3, Vec2, u32)> = BTreeMap::new();
    let mut remap: BTreeMap<[i32; 3], u32> = BTreeMap::new();
    let mut v_cluster = Vec::with_capacity(source.vertices.len());
    for v in &source.vertices {
        let key = [
            (v.position.x / cell_size_m).round() as i32,
            (v.position.y / cell_size_m).round() as i32,
            (v.position.z / cell_size_m).round() as i32,
        ];
        let entry = clusters
            .entry(key)
            .or_insert((Vec3::ZERO, Vec3::ZERO, Vec2::ZERO, 0));
        entry.0 += v.position;
        entry.1 += v.normal;
        entry.2 += v.uv;
        entry.3 += 1;
        v_cluster.push(key);
    }

    let mut positions = Vec::with_capacity(clusters.len());
    let mut normals = Vec::with_capacity(clusters.len());
    let mut uvs = Vec::with_capacity(clusters.len());
    for (idx, (&key, &(sum_p, sum_n, sum_uv, count))) in clusters.iter().enumerate() {
        remap.insert(key, idx as u32);
        positions.push(sum_p / count as f32);
        normals.push(sum_n.try_normalize().unwrap_or(Vec3::Y));
        uvs.push(sum_uv / count as f32);
    }

    let mut new_indices = Vec::new();
    for tri in source.indices.as_chunks::<3>().0 {
        let a = remap[&v_cluster[tri[0] as usize]];
        let b = remap[&v_cluster[tri[1] as usize]];
        let c = remap[&v_cluster[tri[2] as usize]];
        if a != b && b != c && a != c {
            let area_sq = (positions[b as usize] - positions[a as usize])
                .cross(positions[c as usize] - positions[a as usize])
                .length_squared();
            if area_sq > 1e-12 {
                new_indices.extend_from_slice(&[a, b, c]);
            }
        }
    }
    if new_indices.is_empty() {
        return Err(AssetError::Invalid(
            "LOD collapse removed all triangles".into(),
        ));
    }
    let lod = prepare_mesh(
        positions,
        normals,
        uvs,
        new_indices,
        Mat4::IDENTITY,
        source.sockets.clone(),
        &[],
        source.collision_proxy.is_mandatory_cover,
    )?;

    if source.collision_proxy.is_mandatory_cover {
        let shrink_min = (lod.bounds.min() - source.bounds.min()).max_element();
        let shrink_max = (source.bounds.max() - lod.bounds.max()).max_element();
        if shrink_min > max_silhouette_shrink_m || shrink_max > max_silhouette_shrink_m {
            return Err(AssetError::Invalid(
                "LOD simplification altered mandatory cover silhouette beyond tolerance".into(),
            ));
        }
    }
    Ok(lod)
}

// ============================================================================
// 2. Texture & KTX2 Importer
// ============================================================================

/// KTX2 container magic identifier (12 bytes).
pub const KTX2_MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

/// Validated KTX2 header summary (`docs/logic/10.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ktx2Header {
    /// Vulkan format enum ID.
    pub vk_format: u32,
    /// Texture width in pixels.
    pub pixel_width: u32,
    /// Texture height in pixels.
    pub pixel_height: u32,
    /// Number of mip levels (`>= 1`).
    pub level_count: u32,
    /// Supercompression scheme (`0` = none, `1` = BasisLZ, `2` = Zstd).
    pub supercompression_scheme: u32,
}

/// Parses and validates the 80-byte KTX2 header.
pub fn parse_ktx2_header(raw: &[u8]) -> Result<Ktx2Header, AssetError> {
    if raw.len() < 80 || raw[0..12] != KTX2_MAGIC {
        return Err(AssetError::Invalid(
            "invalid KTX2 magic or truncated header".into(),
        ));
    }
    let vk_format = u32::from_le_bytes(raw[12..16].try_into().unwrap());
    let pixel_width = u32::from_le_bytes(raw[20..24].try_into().unwrap());
    let pixel_height = u32::from_le_bytes(raw[24..28].try_into().unwrap());
    let level_count = u32::from_le_bytes(raw[40..44].try_into().unwrap()).max(1);
    let supercompression_scheme = u32::from_le_bytes(raw[44..48].try_into().unwrap());
    if pixel_width == 0 || pixel_height == 0 {
        return Err(AssetError::Invalid("KTX2 zero dimension".into()));
    }
    Ok(Ktx2Header {
        vk_format,
        pixel_width,
        pixel_height,
        level_count,
        supercompression_scheme,
    })
}

/// Texture semantic color-space / filtering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureSemantic {
    /// sRGB base color (mip filtering happens in linear light).
    BaseColorSrgb,
    /// Linear tangent-space normal map (renormalized per mip).
    NormalLinear,
    /// Cutout alpha mask preserving coverage threshold across mips.
    CutoutAlpha {
        /// Coverage cutoff threshold in `[0.0, 1.0]`.
        cutoff: u8,
    },
    /// Linear packed ORM mask `(R = AO, G = roughness, B = metallic)`.
    OrmLinear,
}

/// One generated mip level in RGBA8 format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MipLevel {
    /// Mip width in pixels.
    pub width: u32,
    /// Mip height in pixels.
    pub height: u32,
    /// RGBA8 pixel bytes (`width * height * 4`).
    pub rgba8: Vec<u8>,
}

fn srgb_to_linear(v: u8) -> f32 {
    let s = f32::from(v) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(l: f32) -> u8 {
    let c = l.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

// For an odd extent 2n+1 the destination footprint starts at 2i+i/n
// and ends at 2i+2+(i+1)/n. Integer weights avoid rounding the boundaries.
fn mip_taps(extent: u32, i: u32) -> impl Iterator<Item = (usize, f32)> {
    let n = extent / 2;
    let (weights, len) = if extent == 1 {
        ([1, 0, 0], 1)
    } else if extent.is_multiple_of(2) {
        ([1, 1, 0], 2)
    } else {
        ([n - i, n, i + 1], 3)
    };
    weights
        .into_iter()
        .take(len)
        .enumerate()
        .map(move |(offset, weight)| ((2 * i) as usize + offset, weight as f32))
}

/// Generates a full mip chain filtered in linear light, renormalizing normal maps and
/// preserving alpha cutout coverage across mip levels (`docs/logic/10.2`).
pub fn generate_mip_chain(
    width: u32,
    height: u32,
    rgba8: &[u8],
    semantic: TextureSemantic,
    max_dim: u32,
) -> Result<Vec<MipLevel>, AssetError> {
    let expected = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|a| a.checked_mul(4))
        .ok_or_else(|| AssetError::Invalid("texture dimension overflow".into()))?;
    if width == 0 || height == 0 || expected != rgba8.len() as u64 {
        return Err(AssetError::Invalid(
            "texture dimensions do not match RGBA8 length".into(),
        ));
    }
    if width > max_dim || height > max_dim {
        return Err(AssetError::Budget(format!(
            "texture {width}x{height} exceeds target limit {max_dim}"
        )));
    }

    let base_coverage = if let TextureSemantic::CutoutAlpha { cutoff } = semantic {
        let pass = rgba8
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] >= cutoff)
            .count();
        Some(pass as f32 / (u64::from(width) * u64::from(height)) as f32)
    } else {
        None
    };

    let mut levels = vec![MipLevel {
        width,
        height,
        rgba8: rgba8.to_vec(),
    }];

    while levels.last().unwrap().width > 1 || levels.last().unwrap().height > 1 {
        let prev = levels.last().unwrap();
        let nw = (prev.width / 2).max(1);
        let nh = (prev.height / 2).max(1);
        let mut next = vec![0u8; nw as usize * nh as usize * 4];
        for y in 0..nh {
            for x in 0..nw {
                let mut acc = [0.0f32; 4];
                let mut n_acc = Vec3::ZERO;
                let mut count = 0.0f32;
                for (sy, wy) in mip_taps(prev.height, y) {
                    for (sx, wx) in mip_taps(prev.width, x) {
                        let weight = wx * wy;
                        let i = (sy * prev.width as usize + sx) * 4;
                        match semantic {
                            TextureSemantic::BaseColorSrgb => {
                                acc[0] += weight * srgb_to_linear(prev.rgba8[i]);
                                acc[1] += weight * srgb_to_linear(prev.rgba8[i + 1]);
                                acc[2] += weight * srgb_to_linear(prev.rgba8[i + 2]);
                                acc[3] += weight * f32::from(prev.rgba8[i + 3]) / 255.0;
                            }
                            TextureSemantic::NormalLinear => {
                                let nx = f32::from(prev.rgba8[i]) / 127.5 - 1.0;
                                let ny = f32::from(prev.rgba8[i + 1]) / 127.5 - 1.0;
                                let nz = f32::from(prev.rgba8[i + 2]) / 127.5 - 1.0;
                                n_acc += weight * Vec3::new(nx, ny, nz);
                                acc[3] += weight * f32::from(prev.rgba8[i + 3]) / 255.0;
                            }
                            TextureSemantic::CutoutAlpha { .. } | TextureSemantic::OrmLinear => {
                                for c in 0..4 {
                                    acc[c] += weight * f32::from(prev.rgba8[i + c]) / 255.0;
                                }
                            }
                        }
                        count += weight;
                    }
                }
                let oi = (y as usize * nw as usize + x as usize) * 4;
                match semantic {
                    TextureSemantic::BaseColorSrgb => {
                        next[oi] = linear_to_srgb(acc[0] / count);
                        next[oi + 1] = linear_to_srgb(acc[1] / count);
                        next[oi + 2] = linear_to_srgb(acc[2] / count);
                        next[oi + 3] = ((acc[3] / count) * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                    TextureSemantic::NormalLinear => {
                        let unit = n_acc.try_normalize().unwrap_or(Vec3::Z);
                        next[oi] = ((unit.x * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
                        next[oi + 1] =
                            ((unit.y * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
                        next[oi + 2] =
                            ((unit.z * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
                        next[oi + 3] = ((acc[3] / count) * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                    TextureSemantic::CutoutAlpha { .. } | TextureSemantic::OrmLinear => {
                        for c in 0..4 {
                            next[oi + c] =
                                ((acc[c] / count) * 255.0).round().clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            }
        }

        // Preserve cutout coverage by scaling mip alpha so pass ratio matches level 0.
        if let (TextureSemantic::CutoutAlpha { cutoff }, Some(target_cov)) =
            (semantic, base_coverage)
            && target_cov > 0.0
        {
            let mut alphas: Vec<u8> = next.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
            alphas.sort_unstable_by(|a, b| b.cmp(a));
            let k = ((alphas.len() as f32) * target_cov).round() as usize;
            if k > 0 && k <= alphas.len() {
                let threshold_alpha = alphas[k - 1].max(1);
                let scale = f32::from(cutoff) / f32::from(threshold_alpha);
                for p in next.as_chunks_mut::<4>().0 {
                    p[3] = (f32::from(p[3]) * scale).round().clamp(0.0, 255.0) as u8;
                }
            }
        }

        levels.push(MipLevel {
            width: nw,
            height: nh,
            rgba8: next,
        });
    }
    Ok(levels)
}

/// Calculates total decoded RGBA8 residency bytes including the entire mip chain.
pub fn decoded_mip_chain_bytes(width: u32, height: u32) -> u64 {
    if width == 0 || height == 0 {
        return 0;
    }
    let mut total = 0u64;
    let (mut w, mut h) = (width, height);
    loop {
        total = total.saturating_add((u64::from(w) * u64::from(h)).saturating_mul(4));
        if w == 1 && h == 1 {
            break;
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    total
}

/// Selects the preferred KTX2/compressed texture variant for a target (`docs/logic/10.2`).
pub const fn select_texture_variant(
    supports_bc: bool,
    supports_astc: bool,
    supports_etc2: bool,
    is_web: bool,
) -> PlatformVariantTag {
    if is_web {
        PlatformVariantTag::WebBasis
    } else if supports_astc {
        PlatformVariantTag::MobileAstc
    } else if supports_etc2 {
        PlatformVariantTag::MobileEtc2
    } else if supports_bc {
        PlatformVariantTag::DesktopBc
    } else {
        PlatformVariantTag::Universal
    }
}

/// Packs separate AO, roughness, and metallic grayscale channels into one typed ORM texture.
pub fn pack_orm_mask(ao: &[u8], roughness: &[u8], metallic: &[u8]) -> Result<Vec<u8>, AssetError> {
    if ao.len() != roughness.len() || ao.len() != metallic.len() {
        return Err(AssetError::Invalid("ORM channel lengths differ".into()));
    }
    let mut out = Vec::with_capacity(ao.len() * 4);
    for i in 0..ao.len() {
        out.extend_from_slice(&[ao[i], roughness[i], metallic[i], 255]);
    }
    Ok(out)
}

// ============================================================================
// 3. Audio / WAV Importer (standalone, zero coupling to rg-audio)
// ============================================================================

/// Delivery classification decided by duration threshold (`10.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDeliveryKind {
    /// Short decoded resident sound effect.
    ShortEffect,
    /// Longer seekable stream (music, ambience, long dialogue).
    SeekableStream,
}

/// Validated WAV asset metadata and measurements.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedAudioInfo {
    /// Channel count (`1` or `2`).
    pub channels: u16,
    /// Source sample rate in Hz.
    pub sample_rate: u32,
    /// Total frame count.
    pub frames: usize,
    /// Measured peak sample amplitude in `[0.0, 1.0+]`.
    pub peak_linear: f32,
    /// Duration in seconds.
    pub duration_sec: f32,
    /// Recommended storage delivery class.
    pub delivery: AudioDeliveryKind,
}

/// Inspects a PCM16 or Float32 RIFF/WAVE asset with checked arithmetic and classifies short SFX vs stream.
pub fn inspect_wav_asset(
    raw: &[u8],
    stream_threshold_sec: f32,
    loop_range: Option<(usize, usize)>,
) -> Result<PreparedAudioInfo, AssetError> {
    if raw.len() < 44 || &raw[0..4] != b"RIFF" || &raw[8..12] != b"WAVE" {
        return Err(AssetError::Invalid("invalid RIFF/WAVE header".into()));
    }
    let mut cursor = 12usize;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data_slice: Option<&[u8]> = None;
    while cursor + 8 <= raw.len() {
        let id = &raw[cursor..cursor + 4];
        let size = u32::from_le_bytes(raw[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
        cursor += 8;
        let end = cursor
            .checked_add(size)
            .ok_or_else(|| AssetError::Invalid("WAV chunk length overflow".into()))?;
        if end > raw.len() {
            return Err(AssetError::Invalid("truncated WAV chunk".into()));
        }
        if id == b"fmt " && size >= 16 {
            let tag = u16::from_le_bytes(raw[cursor..cursor + 2].try_into().unwrap());
            let ch = u16::from_le_bytes(raw[cursor + 2..cursor + 4].try_into().unwrap());
            let sr = u32::from_le_bytes(raw[cursor + 4..cursor + 8].try_into().unwrap());
            let bits = u16::from_le_bytes(raw[cursor + 14..cursor + 16].try_into().unwrap());
            if tag != 1 && tag != 3 {
                return Err(AssetError::Invalid(format!(
                    "unsupported WAV format tag {tag}"
                )));
            }
            if ch == 0 || ch > 2 || sr == 0 {
                return Err(AssetError::Invalid(
                    "invalid WAV channel count or sample rate".into(),
                ));
            }
            fmt = Some((tag, ch, sr, bits));
        } else if id == b"data" {
            data_slice = Some(&raw[cursor..end]);
        }
        cursor = end.saturating_add(size & 1);
    }

    let (tag, channels, sample_rate, bits) =
        fmt.ok_or_else(|| AssetError::Invalid("WAV missing fmt chunk".into()))?;
    let data = data_slice.ok_or_else(|| AssetError::Invalid("WAV missing data chunk".into()))?;
    let bytes_per_sample = usize::from(bits / 8);
    if bytes_per_sample == 0 || (tag == 1 && bits != 16) || (tag == 3 && bits != 32) {
        return Err(AssetError::Invalid("unsupported WAV bit depth".into()));
    }
    let frame_bytes = bytes_per_sample
        .checked_mul(usize::from(channels))
        .ok_or_else(|| AssetError::Invalid("WAV frame size overflow".into()))?;
    if !data.len().is_multiple_of(frame_bytes) {
        return Err(AssetError::Invalid("unaligned WAV data chunk".into()));
    }
    let frames = data.len() / frame_bytes;
    if let Some((start, end)) = loop_range
        && (start >= end || end > frames)
    {
        return Err(AssetError::Invalid("invalid WAV loop range".into()));
    }

    let mut peak = 0.0f32;
    if tag == 1 {
        for s in data.as_chunks::<2>().0 {
            let v = i16::from_le_bytes([s[0], s[1]]);
            peak = peak.max((f32::from(v) / 32768.0).abs());
        }
    } else {
        for s in data.as_chunks::<4>().0 {
            let v = f32::from_le_bytes(*s);
            if !v.is_finite() {
                return Err(AssetError::Invalid("non-finite float32 WAV sample".into()));
            }
            peak = peak.max(v.abs());
        }
    }
    let duration_sec = frames as f32 / sample_rate as f32;
    let delivery = if duration_sec >= stream_threshold_sec {
        AudioDeliveryKind::SeekableStream
    } else {
        AudioDeliveryKind::ShortEffect
    };
    Ok(PreparedAudioInfo {
        channels,
        sample_rate,
        frames,
        peak_linear: peak,
        duration_sec,
        delivery,
    })
}

/// Resolves localized voice asset with deterministic fallback chain while keeping subtitle text
/// available when optional voice lines are absent (`docs/logic/10.2`).
pub fn resolve_locale_fallback<'a>(
    requested: LocaleId,
    fallbacks: &[LocaleId],
    available: &'a BTreeMap<LocaleId, Vec<u8>>,
    subtitle_key: &str,
) -> (Option<&'a [u8]>, Option<LocaleId>, bool) {
    if let Some(bytes) = available.get(&requested) {
        return (Some(bytes.as_slice()), Some(requested), true);
    }
    for &fb in fallbacks {
        if let Some(bytes) = available.get(&fb) {
            return (Some(bytes.as_slice()), Some(fb), true);
        }
    }
    // Optional voice missing: retain subtitle text for accessibility.
    let _ = subtitle_key;
    (None, None, true)
}

// ============================================================================
// 4. Rig & Animation Clip Validators
// ============================================================================

/// One bone in an imported skeleton.
#[derive(Debug, Clone, PartialEq)]
pub struct RigBone {
    /// Semantic bone name.
    pub name: String,
    /// Optional parent bone index (validated for parent-first topological order & no cycles).
    pub parent: Option<usize>,
    /// Inverse bind matrix (must be finite and invertible).
    pub inverse_bind: Mat4,
}

/// Validates a skeleton rig: checks cycles, parent-first order, non-singular inverse binds,
/// required sockets, and device skin-weight limits (`docs/logic/10.2`, `05.1`).
pub fn validate_rig(
    bones: &[RigBone],
    sockets: &BTreeSet<String>,
    required_sockets: &[&str],
    vertex_weights: &[[f32; 4]],
    max_influences_per_vertex: usize,
) -> Result<(), AssetError> {
    if bones.is_empty() {
        return Err(AssetError::Invalid("rig has zero bones".into()));
    }
    for (i, bone) in bones.iter().enumerate() {
        if let Some(p) = bone.parent
            && (p >= bones.len() || p >= i)
        {
            return Err(AssetError::Cycle(format!(
                "bone '{}' parent {p} violates parent-first topological order (index {i})",
                bone.name
            )));
        }
        let det = bone.inverse_bind.determinant();
        if !bone.inverse_bind.is_finite() || det.abs() < 1e-8 {
            return Err(AssetError::Invalid(format!(
                "singular inverse bind matrix on bone '{}'",
                bone.name
            )));
        }
    }
    for &req in required_sockets {
        if !sockets.contains(req) {
            return Err(AssetError::Missing(format!("required rig socket '{req}'")));
        }
    }
    for weights in vertex_weights {
        let active = weights.iter().filter(|&&w| w > 0.0).count();
        if active > max_influences_per_vertex {
            return Err(AssetError::Budget(
                "vertex exceeds max skin weight influences".into(),
            ));
        }
        if weights.iter().any(|w| !w.is_finite() || *w < 0.0) {
            return Err(AssetError::Invalid(
                "invalid negative or non-finite skin weight".into(),
            ));
        }
        let sum: f32 = weights.iter().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(AssetError::Invalid("skin weights must sum to 1.0".into()));
        }
    }
    Ok(())
}

/// Keyframe sample for animation key reduction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimKeyframe {
    /// Strictly increasing timestamp in seconds.
    pub time_sec: f32,
    /// Local position in meters.
    pub position: Vec3,
    /// Unit rotation quaternion.
    pub rotation: glam::Quat,
    /// Optional gameplay marker that must be preserved verbatim during reduction.
    pub marker_id: Option<u32>,
}

/// Validates strictly increasing times and reduces redundant interior keys within tolerances,
/// ALWAYS preserving exact gameplay markers and endpoints (`docs/logic/10.2`).
pub fn reduce_clip_keys(
    keys: &[AnimKeyframe],
    pos_tol_m: f32,
    angle_tol_rad: f32,
) -> Result<Vec<AnimKeyframe>, AssetError> {
    if keys.is_empty() {
        return Err(AssetError::Invalid(
            "animation clip has zero keyframes".into(),
        ));
    }
    for k in keys {
        if !k.position.is_finite()
            || !k.rotation.is_finite()
            || k.rotation.length_squared() <= 1e-12
        {
            return Err(AssetError::Invalid(
                "animation keyframe contains non-finite or zero rotation".into(),
            ));
        }
    }
    for w in keys.windows(2) {
        if !w[0].time_sec.is_finite()
            || !w[1].time_sec.is_finite()
            || w[1].time_sec <= w[0].time_sec
        {
            return Err(AssetError::Invalid(
                "animation keyframe times must strictly increase".into(),
            ));
        }
    }
    if keys.len() <= 2 {
        return Ok(keys.to_vec());
    }
    let mut kept = vec![keys[0]];
    let mut last_kept_idx = 0usize;
    for i in 1..keys.len() - 1 {
        let cur = keys[i];
        if cur.marker_id.is_some() {
            kept.push(cur);
            last_kept_idx = i;
            continue;
        }
        // Check EVERY interior sample in (last_kept_idx, i] against the proposed chord [last_kept, i + 1].
        let prev = keys[last_kept_idx];
        let next = keys[i + 1];
        let span = next.time_sec - prev.time_sec;
        let mut exceeds = false;
        for sample in &keys[last_kept_idx + 1..=i] {
            let t = ((sample.time_sec - prev.time_sec) / span).clamp(0.0, 1.0);
            let interp_p = prev.position.lerp(next.position, t);
            let interp_r = prev.rotation.slerp(next.rotation, t).normalize();
            let p_err = (sample.position - interp_p).length();
            let dot = sample
                .rotation
                .normalize()
                .dot(interp_r)
                .abs()
                .clamp(0.0, 1.0);
            let a_err = 2.0 * dot.acos();
            if !p_err.is_finite()
                || !a_err.is_finite()
                || p_err > pos_tol_m
                || a_err > angle_tol_rad
            {
                exceeds = true;
                break;
            }
        }
        if exceeds {
            kept.push(cur);
            last_kept_idx = i;
        }
    }
    kept.push(*keys.last().unwrap());
    Ok(kept)
}

// ============================================================================
// 5. Font & Grapheme-Safe Text Segmentation Validator
// ============================================================================

/// Returns `true` if `ch` is a Unicode combining mark (simplified common ranges).
const fn is_combining_mark(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0300..=0x036F | 0x0591..=0x05BD | 0x064B..=0x065F | 0x0900..=0x0903 | 0x093E..=0x094F | 0xFE20..=0xFE2F
    )
}

/// Returns `true` for common RTL script characters (Hebrew/Arabic).
const fn is_rtl_char(ch: char) -> bool {
    let cp = ch as u32;
    matches!(cp, 0x0590..=0x05FF | 0x0600..=0x06FF | 0x0750..=0x077F)
}

/// Splits UTF-8 text into grapheme-safe clusters (never splitting a base char from combining marks)
/// and reports missing glyphs and whether RTL direction runs are present (`docs/logic/10.2`).
pub fn analyze_font_text(
    text: &str,
    supported_glyphs: &BTreeSet<char>,
    license_present: bool,
) -> Result<(Vec<String>, Vec<char>, bool), AssetError> {
    if !license_present {
        return Err(AssetError::Invalid(
            "font missing required license notice".into(),
        ));
    }
    let mut clusters: Vec<String> = Vec::new();
    let mut missing = Vec::new();
    let mut has_rtl = false;

    for ch in text.chars() {
        if is_rtl_char(ch) {
            has_rtl = true;
        }
        if !supported_glyphs.contains(&ch) && !ch.is_whitespace() && !missing.contains(&ch) {
            missing.push(ch);
        }
        if is_combining_mark(ch)
            && let Some(last) = clusters.last_mut()
        {
            last.push(ch);
        } else {
            clusters.push(ch.to_string());
        }
    }
    Ok((clusters, missing, has_rtl))
}

// ============================================================================
// 6. Material & WGSL Shader Graph Validator
// ============================================================================

/// Target shader binding limits (`docs/logic/10.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderTargetLimits {
    /// Maximum bind groups allowed.
    pub max_bind_groups: u32,
    /// Maximum sampled textures per stage.
    pub max_sampled_textures: u32,
    /// Maximum uniform buffer size in bytes.
    pub max_uniform_bytes: u64,
}

impl Default for ShaderTargetLimits {
    fn default() -> Self {
        Self {
            max_bind_groups: 4,
            max_sampled_textures: 16,
            max_uniform_bytes: 65_536,
        }
    }
}

/// Shader binding descriptor validated against [`ShaderTargetLimits`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderVariantSpec {
    /// Material/shader name.
    pub name: String,
    /// Reachable feature flags enabled in this variant.
    pub features: BTreeSet<String>,
    /// Bind group indices referenced.
    pub bind_groups: u32,
    /// Sampled texture slots used.
    pub sampled_textures: u32,
    /// Largest uniform buffer byte size.
    pub max_uniform_bytes: u64,
    /// WGSL source code.
    pub wgsl_source: String,
    /// Optional approved fallback variant name for non-mandatory effects.
    pub approved_fallback: Option<String>,
}

/// Validates a WGSL shader variant structurally and against target limits (`docs/logic/10.2`).
/// Full Naga compilation runs when the host integrates `wgpu`/Naga.
pub fn validate_shader_variant(
    spec: &ShaderVariantSpec,
    limits: ShaderTargetLimits,
) -> Result<(), AssetError> {
    if spec.wgsl_source.trim().is_empty() {
        return Err(AssetError::Invalid(format!(
            "shader '{}' has empty WGSL",
            spec.name
        )));
    }
    let mut depth = 0i32;
    for ch in spec.wgsl_source.chars() {
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth -= 1;
            if depth < 0 {
                return Err(AssetError::Invalid(format!(
                    "shader '{}' has unmatched closing brace",
                    spec.name
                )));
            }
        }
    }
    if depth != 0 {
        return Err(AssetError::Invalid(format!(
            "shader '{}' has unclosed brace",
            spec.name
        )));
    }
    if spec.bind_groups > limits.max_bind_groups
        || spec.sampled_textures > limits.max_sampled_textures
        || spec.max_uniform_bytes > limits.max_uniform_bytes
    {
        return Err(AssetError::Budget(format!(
            "shader '{}' exceeds target binding limits",
            spec.name
        )));
    }
    Ok(())
}

/// Verifies Watchdog candidate catalog metadata is strictly separate from live selections (`10.2`, `17.1`).
pub fn validate_watchdog_candidate_catalog(
    team_a_zones: &BTreeMap<String, usize>,
    team_b_zones: &BTreeMap<String, usize>,
    contains_live_selection: bool,
) -> Result<(), AssetError> {
    if contains_live_selection {
        return Err(AssetError::Invalid(
            "Watchdog candidate catalog must never embed live objective selection".into(),
        ));
    }
    for (team, zones) in [("A", team_a_zones), ("B", team_b_zones)] {
        let total: usize = zones.values().sum();
        if total < 6 {
            return Err(AssetError::Invalid(format!(
                "team {team} has {total} Watchdog sockets (minimum 6 required)"
            )));
        }
        for (zone, &count) in zones {
            if count < 2 {
                return Err(AssetError::Invalid(format!(
                    "team {team} hint zone '{zone}' has {count} sockets (minimum 2 required)"
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflection_mesh_repairs_winding_and_checks_required_sockets() {
        let pos = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let norm = vec![Vec3::Z; 3];
        let uv = vec![Vec2::ZERO, Vec2::X, Vec2::Y];
        let idx = vec![0, 1, 2];
        let mut sockets = BTreeMap::new();
        sockets.insert("muzzle".into(), Vec3::new(0.5, 0.5, 0.0));
        let reflect = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let mesh = prepare_mesh(
            pos.clone(),
            norm.clone(),
            uv.clone(),
            idx.clone(),
            reflect,
            sockets,
            &["muzzle"],
            true,
        )
        .unwrap();
        assert_eq!(mesh.indices, vec![0, 2, 1]);
        assert!(
            prepare_mesh(
                pos,
                norm,
                uv,
                idx,
                Mat4::IDENTITY,
                BTreeMap::new(),
                &["muzzle"],
                false
            )
            .is_err()
        );
    }

    #[test]
    fn odd_mips_keep_border_texels_and_share_center_coverage() {
        for (w, h) in [(5, 1), (1, 5)] {
            let pixels = [0u8, 0, 100, 0, 200].map(|value| [value; 4]).concat();
            let levels = generate_mip_chain(w, h, &pixels, TextureSemantic::OrmLinear, 8).unwrap();
            assert_eq!(levels[1].rgba8, [[20; 4], [100; 4]].concat());
            assert_eq!(levels[2].rgba8, [60; 4]);
        }
        let mut pixels = [0; 36];
        pixels[32..].fill(255);
        let levels = generate_mip_chain(3, 3, &pixels, TextureSemantic::OrmLinear, 8).unwrap();
        assert_eq!(levels[1].rgba8, [28; 4]);
        assert_eq!(decoded_mip_chain_bytes(u32::MAX, u32::MAX), u64::MAX);
        assert_eq!(decoded_mip_chain_bytes(0, 64), 0);
    }

    #[test]
    fn mip_chain_renormalizes_normals_and_preserves_cutout() {
        let normal_px = [200u8, 128, 255, 255].repeat(16); // 4x4
        let mips = generate_mip_chain(4, 4, &normal_px, TextureSemantic::NormalLinear, 64).unwrap();
        assert_eq!(mips.len(), 3); // 4x4, 2x2, 1x1
        let last = &mips[2].rgba8;
        let v = Vec3::new(
            f32::from(last[0]) / 127.5 - 1.0,
            f32::from(last[1]) / 127.5 - 1.0,
            f32::from(last[2]) / 127.5 - 1.0,
        );
        assert!((v.length() - 1.0).abs() < 0.03);
        assert_eq!(decoded_mip_chain_bytes(4, 4), (16 + 4 + 1) * 4);
    }

    #[test]
    fn grapheme_clustering_never_splits_combining_marks() {
        let text = "e\u{0301}x";
        let mut glyphs = BTreeSet::new();
        glyphs.insert('e');
        glyphs.insert('\u{0301}');
        glyphs.insert('x');
        let (clusters, missing, rtl) = analyze_font_text(text, &glyphs, true).unwrap();
        assert_eq!(clusters, vec!["e\u{0301}", "x"]);
        assert!(missing.is_empty());
        assert!(!rtl);
    }

    #[test]
    fn reduce_clip_keys_keeps_gameplay_markers() {
        let k = |t, x, marker| AnimKeyframe {
            time_sec: t,
            position: Vec3::new(x, 0.0, 0.0),
            rotation: glam::Quat::IDENTITY,
            marker_id: marker,
        };
        let input = vec![k(0.0, 0.0, None), k(0.5, 0.5, Some(99)), k(1.0, 1.0, None)];
        let out = reduce_clip_keys(&input, 0.01, 0.01).unwrap();
        assert_eq!(out.len(), 3);
        assert_eq!(out[1].marker_id, Some(99));
    }
}
