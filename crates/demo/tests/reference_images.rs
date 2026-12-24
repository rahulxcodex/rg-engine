#![cfg(all(feature = "graphics", not(target_arch = "wasm32")))]

use rg_demo::{
    Input, Room,
    presentation::{ViewOptions, room_assets, room_view},
};
use rg_render::{
    LightingMode, ReadbackTarget, RenderSettings, Renderer, graphics_instance, request_device,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

/// Per-channel rounding tolerance (out of 255) before a pixel counts as mismatched.
const CHANNEL_TOLERANCE: u8 = 4;
/// Maximum fraction of pixels allowed to exceed `CHANNEL_TOLERANCE`.
const MAX_MISMATCH_FRACTION: f64 = 0.005;
/// Maximum mean absolute RGB channel error (out of 255).
const MAX_MEAN_ABS_ERROR: f64 = 0.75;

#[derive(Debug)]
struct ImageDiff {
    mean_abs_error: f64,
    max_channel_diff: u8,
    mismatch_pixels: usize,
    total_pixels: usize,
}

impl ImageDiff {
    fn mismatch_fraction(&self) -> f64 {
        self.mismatch_pixels as f64 / self.total_pixels.max(1) as f64
    }

    fn within_tolerance(&self) -> bool {
        self.mean_abs_error <= MAX_MEAN_ABS_ERROR
            && self.mismatch_fraction() <= MAX_MISMATCH_FRACTION
    }
}

fn reference_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("references")
}

fn diff_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("reference_diffs")
}

fn encode_ppm_rgb(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let header = format!("P6\n{width} {height}\n255\n");
    let mut out = Vec::with_capacity(header.len() + rgb.len());
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(rgb);
    out
}

fn decode_ppm_rgb(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut idx = 0usize;
    let mut next_token = || -> Result<String, String> {
        loop {
            while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b'#' {
                while idx < bytes.len() && bytes[idx] != b'\n' {
                    idx += 1;
                }
                continue;
            }
            break;
        }
        let start = idx;
        while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if start == idx {
            return Err("unexpected EOF in PPM header".into());
        }
        std::str::from_utf8(&bytes[start..idx])
            .map(|s| s.to_string())
            .map_err(|e| format!("invalid UTF-8 in PPM header: {e}"))
    };

    let magic = next_token()?;
    if magic != "P6" {
        return Err(format!("expected PPM P6 magic, got {magic:?}"));
    }
    let width: u32 = next_token()?
        .parse()
        .map_err(|e| format!("invalid PPM width: {e}"))?;
    let height: u32 = next_token()?
        .parse()
        .map_err(|e| format!("invalid PPM height: {e}"))?;
    let maxval: u32 = next_token()?
        .parse()
        .map_err(|e| format!("invalid PPM maxval: {e}"))?;
    if maxval != 255 {
        return Err(format!("expected PPM maxval 255, got {maxval}"));
    }
    if idx >= bytes.len() || !bytes[idx].is_ascii_whitespace() {
        return Err("missing whitespace separator after PPM header".into());
    }
    idx += 1;
    let expected = (width as usize) * (height as usize) * 3;
    let data = &bytes[idx..];
    if data.len() != expected {
        return Err(format!(
            "PPM payload length mismatch: expected {expected}, got {}",
            data.len()
        ));
    }
    Ok((width, height, data.to_vec()))
}

fn compare_rgb(expected: &[u8], actual: &[u8]) -> ImageDiff {
    assert_eq!(expected.len(), actual.len(), "image byte length mismatch");
    let total_pixels = expected.len() / 3;
    let mut abs_sum = 0u64;
    let mut max_channel_diff = 0u8;
    let mut mismatch_pixels = 0usize;

    for (ep, ap) in expected
        .as_chunks::<3>()
        .0
        .iter()
        .zip(actual.as_chunks::<3>().0.iter())
    {
        let mut pixel_exceeds = false;
        for c in 0..3 {
            let d = ep[c].abs_diff(ap[c]);
            abs_sum += u64::from(d);
            max_channel_diff = max_channel_diff.max(d);
            if d > CHANNEL_TOLERANCE {
                pixel_exceeds = true;
            }
        }
        if pixel_exceeds {
            mismatch_pixels += 1;
        }
    }

    ImageDiff {
        mean_abs_error: abs_sum as f64 / expected.len().max(1) as f64,
        max_channel_diff,
        mismatch_pixels,
        total_pixels,
    }
}

fn render_scenario_rgb(scenario: &str) -> Vec<u8> {
    let mut room = Room::new().expect("create room");
    if scenario != "closed" {
        for frame in 0..62 {
            room.tick(Input {
                toggle_door: frame == 0,
                ..Default::default()
            })
            .expect("tick room");
        }
    }

    let instance = graphics_instance();
    let (_adapter, device, queue) =
        pollster::block_on(request_device(&instance, None, true)).expect("software Vulkan device");

    let mut settings = RenderSettings::default();
    if scenario == "cluster" {
        settings.lighting = LightingMode::Clustered;
        settings.shadow_cascades = 2;
    }

    let mut renderer = pollster::block_on(Renderer::new(
        device,
        queue,
        ReadbackTarget::FORMAT,
        Arc::new(room_assets().expect("room assets")),
        settings,
    ))
    .expect("create renderer");

    let device = renderer.device().clone();
    let target = ReadbackTarget::new(&device, WIDTH, HEIGHT).expect("readback target");
    let frame = room_view(
        room.frames().1,
        WIDTH,
        HEIGHT,
        ViewOptions {
            smoke: scenario == "smoke",
            ..Default::default()
        },
    )
    .expect("room view");

    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    renderer
        .render(target.output(), None, &frame, 1.0)
        .expect("render frame");

    let (tx, rx) = mpsc::channel();
    target.read(&device, renderer.queue(), move |pixels| {
        let _ = tx.send(pixels);
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll device");
    if let Some(err) = pollster::block_on(validation.pop()) {
        panic!("wgpu validation error during '{scenario}': {err}");
    }

    let rgba = rx
        .recv()
        .expect("readback channel")
        .expect("readback buffer");
    let mut rgb = Vec::with_capacity((WIDTH * HEIGHT * 3) as usize);
    for px in rgba.as_chunks::<4>().0 {
        rgb.extend_from_slice(&px[..3]);
    }
    rgb
}

fn check_reference(scenario: &str) {
    // Concurrent software D3D12 device creation crashed on our Windows host.
    // Serialize only this test binary's GPU work. Keep all pixel checks intact.
    #[cfg(windows)]
    static CAPTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[cfg(windows)]
    let guard = CAPTURE.lock().unwrap_or_else(|e| e.into_inner());
    let actual_rgb = render_scenario_rgb(scenario);
    #[cfg(windows)]
    drop(guard);
    let ref_path = reference_dir().join(format!("{scenario}.ppm"));
    if std::env::var_os("RG_UPDATE_REFERENCES").is_some() {
        std::fs::create_dir_all(reference_dir()).expect("create reference dir");
        std::fs::write(&ref_path, encode_ppm_rgb(WIDTH, HEIGHT, &actual_rgb))
            .expect("write reference ppm");
        return;
    }

    let bytes = std::fs::read(&ref_path).unwrap_or_else(|e| {
        panic!(
            "missing reference image {}: {e} (run with RG_UPDATE_REFERENCES=1 to generate)",
            ref_path.display()
        )
    });
    let (w, h, expected_rgb) = decode_ppm_rgb(&bytes).expect("decode reference ppm");
    assert_eq!((w, h), (WIDTH, HEIGHT), "reference dimensions mismatch");

    let diff = compare_rgb(&expected_rgb, &actual_rgb);
    if !diff.within_tolerance() {
        let out_dir = diff_dir();
        std::fs::create_dir_all(&out_dir).expect("create diff dir");
        let actual_path = out_dir.join(format!("{scenario}.actual.ppm"));
        std::fs::write(&actual_path, encode_ppm_rgb(WIDTH, HEIGHT, &actual_rgb))
            .expect("write actual ppm");
        panic!(
            "reference image mismatch for '{scenario}': \
             mean_abs_error={:.4} (limit {MAX_MEAN_ABS_ERROR}), \
             mismatch_pixels={}/{} ({:.4}%, limit {:.4}%), \
             max_channel_diff={} (per-channel tol {CHANNEL_TOLERANCE}). \
             Actual saved to {}",
            diff.mean_abs_error,
            diff.mismatch_pixels,
            diff.total_pixels,
            diff.mismatch_fraction() * 100.0,
            MAX_MISMATCH_FRACTION * 100.0,
            diff.max_channel_diff,
            actual_path.display(),
        );
    }
}

#[test]
fn reference_room_closed() {
    check_reference("closed");
}

#[test]
fn reference_room_open() {
    check_reference("open");
}

#[test]
fn reference_room_cluster() {
    check_reference("cluster");
}

#[test]
fn reference_room_smoke() {
    check_reference("smoke");
}
