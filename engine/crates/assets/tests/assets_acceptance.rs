//! Integration acceptance tests for `rg-assets`.

use glam::{Mat4, Vec2, Vec3};
use rg_assets::graph::{AssetGraph, CookSettings, DependencyKind, IncrementalCooker};
use rg_assets::id::{
    AssetId, AssetKind, AssetMeta, CompatibilityVersions, PlatformVariantTag, RevisionClass,
};
use rg_assets::importers::{
    AudioDeliveryKind, KTX2_MAGIC, RigBone, ShaderTargetLimits, ShaderVariantSpec, TextureSemantic,
    analyze_font_text, decoded_mip_chain_bytes, generate_lod_mesh, generate_mip_chain,
    inspect_wav_asset, pack_orm_mask, parse_glb, parse_ktx2_header, prepare_mesh,
    resolve_locale_fallback, select_texture_variant, validate_rig, validate_shader_variant,
    validate_watchdog_candidate_catalog,
};
use rg_assets::loader::{
    AssetManager, LoadPriority, LoadStagePlan, ResourceFootprint, ResourceKey,
};
use rg_assets::pack::{ContentPack, HmacStagingVerifier, PackPartition, pack_project};
use rg_assets::upgrade::UpgradeManager;
use rg_core::{EngineVersions, LocaleId};
use rg_infra::hash::sha256;
use rg_infra::memory::MemoryBudget;
use rg_infra::vfs::{ArchiveBounds, MemoryStorageBackend, MountKind, MountPath, StorageBackend};
use std::collections::{BTreeMap, BTreeSet};

fn make_meta(id: u128, path: &str, kind: AssetKind, rev: RevisionClass, data: &[u8]) -> AssetMeta {
    AssetMeta {
        id: AssetId(id),
        logical_path: path.into(),
        kind,
        revision_class: rev,
        source_hash: sha256(data),
        importer_version: 1,
        schema_version: 1,
        provenance: "acceptance".into(),
        license_notice: "CC0".into(),
        is_mandatory_cover: false,
        is_watchdog_candidate: false,
    }
}

fn minimal_glb() -> Vec<u8> {
    let mut json = br#"{"asset":{"version":"2.0"}}"#.to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let total = 12 + 8 + json.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
    out.extend_from_slice(&json);
    out
}

fn minimal_wav_pcm16(sample_rate: u32, frames: usize) -> Vec<u8> {
    let data_len = frames * 2;
    let mut out = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for i in 0..frames {
        let s: i16 = if i % 2 == 0 { 16384 } else { -16384 };
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[test]
fn end_to_end_import_cook_pack_verify_upgrade_and_lru() {
    // GLB + Mesh + LOD cover check
    let glb = parse_glb(&minimal_glb()).unwrap();
    assert_eq!(glb.version, 2);
    let pos = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(2.0, 2.0, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
    ];
    let norm = vec![Vec3::Z; 4];
    let uv = vec![Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
    let mesh = prepare_mesh(
        pos,
        norm,
        uv,
        vec![0, 1, 2, 0, 2, 3],
        Mat4::IDENTITY,
        BTreeMap::new(),
        &[],
        true,
    )
    .unwrap();
    let _lod = generate_lod_mesh(&mesh, 0.5, 1.0).unwrap();

    // KTX2 header + ORM + mips
    let mut ktx = vec![0u8; 80];
    ktx[..12].copy_from_slice(&KTX2_MAGIC);
    ktx[20..24].copy_from_slice(&64u32.to_le_bytes());
    ktx[24..28].copy_from_slice(&64u32.to_le_bytes());
    ktx[40..44].copy_from_slice(&7u32.to_le_bytes());
    let hdr = parse_ktx2_header(&ktx).unwrap();
    assert_eq!(
        (hdr.pixel_width, hdr.pixel_height, hdr.level_count),
        (64, 64, 7)
    );
    assert_eq!(
        select_texture_variant(true, false, false, false),
        PlatformVariantTag::DesktopBc
    );
    assert_eq!(
        select_texture_variant(true, true, false, true),
        PlatformVariantTag::WebBasis
    );
    let orm = pack_orm_mask(&[255; 16], &[128; 16], &[0; 16]).unwrap();
    let mips = generate_mip_chain(4, 4, &orm, TextureSemantic::OrmLinear, 128).unwrap();
    assert_eq!(mips.len(), 3);
    assert_eq!(decoded_mip_chain_bytes(4, 4), 84);

    // WAV inspection & locale fallback
    let wav_short = minimal_wav_pcm16(48_000, 4800);
    let info = inspect_wav_asset(&wav_short, 2.0, Some((0, 100))).unwrap();
    assert_eq!(info.delivery, AudioDeliveryKind::ShortEffect);
    assert!((info.peak_linear - 0.5).abs() < 0.01);
    let wav_long = minimal_wav_pcm16(48_000, 48_000 * 3);
    assert_eq!(
        inspect_wav_asset(&wav_long, 2.0, None).unwrap().delivery,
        AudioDeliveryKind::SeekableStream
    );
    let voices = BTreeMap::new();
    let (v, _, keep_sub) = resolve_locale_fallback(
        LocaleId::try_from_tag("ja").unwrap(),
        &[LocaleId::EN],
        &voices,
        "line_1",
    );
    assert!(v.is_none() && keep_sub);

    // Rig, font, shader, Watchdog catalog
    let rig = vec![RigBone {
        name: "root".into(),
        parent: None,
        inverse_bind: Mat4::IDENTITY,
    }];
    let mut sockets = BTreeSet::new();
    sockets.insert("grip_r".into());
    validate_rig(&rig, &sockets, &["grip_r"], &[[1.0, 0.0, 0.0, 0.0]], 4).unwrap();
    let mut glyphs = BTreeSet::new();
    glyphs.insert('A');
    assert!(analyze_font_text("A", &glyphs, false).is_err());
    validate_shader_variant(
        &ShaderVariantSpec {
            name: "pbr".into(),
            features: BTreeSet::new(),
            bind_groups: 2,
            sampled_textures: 4,
            max_uniform_bytes: 1024,
            wgsl_source: "fn fs() -> vec4<f32> { return vec4<f32>(1.0); }".into(),
            approved_fallback: None,
        },
        ShaderTargetLimits::default(),
    )
    .unwrap();
    let zones = BTreeMap::from([
        ("workshop".into(), 2usize),
        ("arcade".into(), 2),
        ("garden".into(), 2),
    ]);
    assert!(validate_watchdog_candidate_catalog(&zones, &zones, false).is_ok());
    assert!(validate_watchdog_candidate_catalog(&zones, &zones, true).is_err());

    // Graph -> Cook -> Pack (forcing Watchdog candidate into SharedGameplay)
    let mut g = AssetGraph::default();
    let mut wd_meta = make_meta(
        3,
        "wd/socket_a",
        AssetKind::WatchdogSocketCatalog,
        RevisionClass::Gameplay,
        b"wd",
    );
    wd_meta.is_watchdog_candidate = true;
    g.upsert_asset(make_meta(
        1,
        "scenes/main",
        AssetKind::Scene,
        RevisionClass::Gameplay,
        b"scn",
    ));
    g.upsert_asset(make_meta(
        2,
        "tex/a",
        AssetKind::Texture,
        RevisionClass::Cosmetic,
        b"tex",
    ));
    g.upsert_asset(wd_meta);
    g.add_dependency(AssetId(1), AssetId(2), DependencyKind::HardRequired, None)
        .unwrap();
    g.add_dependency(AssetId(1), AssetId(3), DependencyKind::HardRequired, None)
        .unwrap();

    let mut cooker = IncrementalCooker::default();
    let settings = CookSettings {
        variant: PlatformVariantTag::DesktopBc,
        params: BTreeMap::new(),
    };
    let (outputs, report) = cooker
        .cook_reachable(&g, &[AssetId(1)], &settings, false, |m, _| {
            Ok(m.source_hash.0.to_vec())
        })
        .unwrap();
    let items: Vec<_> = outputs
        .into_iter()
        .map(|o| (g.get(o.id).unwrap().clone(), o))
        .collect();
    let (packs, mut manifest) = pack_project(
        &items,
        |m| match m.kind {
            AssetKind::Texture => PackPartition::Quality(0),
            _ => PackPartition::SharedGameplay,
        },
        CompatibilityVersions::initial(),
        report.gameplay_hash,
        report.cosmetic_hash,
    )
    .unwrap();
    let shared_pack = packs
        .iter()
        .find(|p| p.partition == PackPartition::SharedGameplay)
        .unwrap();
    assert!(shared_pack.entries.iter().any(|e| e.asset_id == AssetId(3)));
    let encoded = shared_pack.encode();
    let _ = ContentPack::decode(
        PackPartition::SharedGameplay,
        &encoded,
        ArchiveBounds::default(),
    )
    .unwrap();

    // Sign, stage, verify offline chapter, verify save isolation
    let verifier = HmacStagingVerifier::new(b"ci-key");
    verifier.sign(&mut manifest);
    let mut upg = UpgradeManager::new(EngineVersions::default(), 0, None);
    upg.stage_manifest(manifest, &verifier, 1024 * 1024)
        .unwrap();
    assert_eq!(upg.activate_between_sessions().unwrap(), 1);
    assert!(upg.verify_offline_chapter(
        "ch1",
        &[AssetId(1), AssetId(3)],
        &BTreeSet::from([AssetId(1), AssetId(3)])
    ));
    assert!(!upg.verify_offline_chapter(
        "ch2",
        &[AssetId(1), AssetId(99)],
        &BTreeSet::from([AssetId(1)])
    ));
    let storage = MemoryStorageBackend::new(4096);
    UpgradeManager::assert_saves_isolated(&storage).unwrap();
    let mut bad_storage = storage;
    bad_storage
        .write(
            &MountPath::new(MountKind::ReplaceableCache, "saves/s1.bin", 4).unwrap(),
            b"oops",
        )
        .unwrap();
    assert!(UpgradeManager::assert_saves_isolated(&bad_storage).is_err());

    // Runtime AssetManager: corrupt cache retry + never evict required match asset for optional detail
    let mut mgr = AssetManager::new(1, 1);
    let expected = sha256(b"good");
    let mut evicted = false;
    let payload = mgr
        .fetch_verified_with_retry(
            expected,
            2,
            || Some(b"bad!".to_vec()),
            || evicted = true,
            |_| Some(b"good".to_vec()),
        )
        .unwrap();
    assert!(evicted && payload == b"good");
    assert_eq!(mgr.corrupt_evictions, 1);

    let mut budget = MemoryBudget::new(100, 0);
    let rk = ResourceKey {
        asset_id: AssetId(1),
        revision_hash: expected,
        locale: LocaleId::EN,
        variant: PlatformVariantTag::DesktopBc,
        device_gen: 1,
    };
    let (cl, _, _) = mgr.request_claim(rk.clone(), 1);
    mgr.publish_loaded(
        rk,
        1,
        expected,
        b"good".to_vec(),
        ResourceFootprint {
            compressed_bytes: 10,
            decoded_bytes: 10,
            staging_bytes: 10,
            resident_bytes: 40,
        },
        LoadPriority::RequiredGameplay,
        false,
        &mut budget,
    )
    .unwrap();
    mgr.release_claim(cl, Some(1));
    mgr.notify_fence_completed(1);
    // Optional detail cannot evict RequiredGameplay!
    let plan = mgr.plan_load_stages(
        20,
        ResourceFootprint {
            compressed_bytes: 20,
            decoded_bytes: 20,
            staging_bytes: 20,
            resident_bytes: 20,
        },
        LoadPriority::OptionalDetail,
    );
    assert!(matches!(plan, LoadStagePlan::SerializeStages));
    // RequiredGameplay CAN evict after fence completes.
    assert_eq!(mgr.evict_lru(40, &mut budget), 40);
}

#[test]
fn cutout_alpha_coverage_and_unsorted_rgpk_guards() {
    // Half opaque, half transparent 4x4 checkerboard.
    let mut rgba = Vec::with_capacity(16 * 4);
    for y in 0..4 {
        for x in 0..4 {
            let a = if (x + y) % 2 == 0 { 255 } else { 0 };
            rgba.extend_from_slice(&[200, 200, 200, a]);
        }
    }
    let mips = generate_mip_chain(
        4,
        4,
        &rgba,
        TextureSemantic::CutoutAlpha { cutoff: 128 },
        64,
    )
    .unwrap();
    let pass_mip1 = mips[1]
        .rgba8
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] >= 128)
        .count();
    assert!(pass_mip1 >= 2); // Coverage preserved across mip 1!

    // Unsorted / zero-stored-nonzero-decoded RGPK rejected.
    let mut raw = Vec::new();
    raw.extend_from_slice(b"RGPK");
    raw.extend_from_slice(&1u16.to_le_bytes());
    raw.extend_from_slice(&1u32.to_le_bytes()); // 1 entry
    raw.extend_from_slice(&10u64.to_le_bytes()); // unique_decoded_bytes
    raw.extend_from_slice(&0u64.to_le_bytes()); // blob_len = 0
    raw.extend_from_slice(&1u128.to_le_bytes()); // asset_id
    raw.extend_from_slice(&[0u8; 32]); // hash
    raw.extend_from_slice(&0u64.to_le_bytes()); // offset
    raw.extend_from_slice(&0u64.to_le_bytes()); // stored_len = 0
    raw.extend_from_slice(&10u64.to_le_bytes()); // decoded_len = 10
    raw.extend_from_slice(&[0u8, 1u8, 0u8, 0u8]); // none, gameplay, not wd, reserved=0
    let crc = rg_infra::hash::crc32(&raw);
    raw.extend_from_slice(&crc.to_le_bytes());
    assert!(
        ContentPack::decode(
            PackPartition::SharedGameplay,
            &raw,
            ArchiveBounds::default()
        )
        .is_err()
    );
}
