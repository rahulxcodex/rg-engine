#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use rg_demo::{
        Input, Room,
        presentation::{ViewOptions, room_assets, room_view},
    };
    use rg_render::{
        ReadbackTarget, RenderError, RenderSettings, Renderer, graphics_instance, request_device,
    };
    use std::{io::Write, sync::Arc};

    let bench = std::env::args().any(|arg| arg == "--bench");
    let software = std::env::args().any(|arg| arg == "--software");
    let mut args = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--software" && arg != "--bench");
    let path = args.next().unwrap_or_else(|| "room.ppm".into());
    let scenario = args.next().unwrap_or_else(|| "closed".into());
    if !matches!(
        scenario.as_str(),
        "closed" | "open" | "smoke" | "optic" | "low" | "cluster" | "restore"
    ) || args.next().is_some()
    {
        return Err(
            "usage: rg-capture [--bench] [--software] [path.ppm] [closed|open|smoke|optic|low|cluster|restore]"
                .into(),
        );
    }
    let mut room = Room::new()?;
    if scenario != "closed" {
        for frame in 0..62 {
            room.tick(Input {
                toggle_door: frame == 0,
                ..Default::default()
            })?;
        }
    }
    let instance = graphics_instance();
    let (adapter, device, queue) = pollster::block_on(request_device(&instance, None, software))?;
    let width = 960;
    let height = 540;
    let format = ReadbackTarget::FORMAT;
    let mut settings = RenderSettings::default();
    if scenario == "cluster" {
        settings.lighting = rg_render::LightingMode::Clustered;
        settings.shadow_cascades = 2;
    }
    if scenario == "low" {
        settings.render_scale = 0.5;
        settings.shadow_size = 512;
        settings.bloom = 0.0;
    }
    let mut renderer = pollster::block_on(Renderer::new(
        device,
        queue,
        format,
        Arc::new(room_assets()?),
        settings,
    ))?;
    if scenario == "restore" {
        let pre_loss = room_view(
            room.frames().0,
            width,
            height,
            ViewOptions {
                smoke: true,
                ..Default::default()
            },
        )?;
        let target = ReadbackTarget::new(renderer.device(), width, height)?;
        renderer.render(target.output(), None, &pre_loss, 1.0)?;
        renderer
            .device()
            .poll(wgpu::PollType::wait_indefinitely())?;
        renderer.device().destroy();
        let _ = renderer.device().poll(wgpu::PollType::wait_indefinitely());
        if !matches!(
            renderer.render(target.output(), None, &pre_loss, 1.0),
            Err(RenderError::DeviceLost)
        ) {
            return Err("device loss did not stop submission".into());
        }
        let (_, device, queue) = pollster::block_on(request_device(&instance, None, software))?;
        renderer = pollster::block_on(renderer.rebuild(device, queue, format))?;
    }
    let device = renderer.device().clone();
    let target = ReadbackTarget::new(&device, width, height)?;
    let frame = room_view(
        room.frames().1,
        width,
        height,
        ViewOptions {
            smoke: scenario == "smoke",
            zoom: scenario == "optic",
            optic: scenario == "optic",
            ..Default::default()
        },
    )?;
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    if bench {
        // Fence each submission. Exclude setup, pipeline warmup and pixel readback.
        let mut samples = Vec::with_capacity(120);
        for i in 0..150 {
            let start = std::time::Instant::now();
            renderer.render(target.output(), None, &frame, 1.0)?;
            device.poll(wgpu::PollType::wait_indefinitely())?;
            if i >= 30 {
                samples.push(start.elapsed().as_secs_f64() * 1000.0);
            }
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "{scenario} {width}x{height} | 120 fenced frames | p50 {:.2} ms | p95 {:.2} ms | max {:.2} ms",
            samples[59], samples[113], samples[119]
        );
    }
    let stats = renderer.render(target.output(), None, &frame, 1.0)?;
    let (sender, receive) = std::sync::mpsc::channel();
    target.read(&device, renderer.queue(), move |pixels| {
        let _ = sender.send(pixels);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    if let Some(error) = pollster::block_on(validation.pop()) {
        return Err(error.into());
    }
    let pixels = receive.recv()??;
    let mut output = std::io::BufWriter::new(std::fs::File::create(&path)?);
    write!(output, "P6\n{width} {height}\n255\n")?;
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for pixel in pixels.as_chunks::<4>().0 {
        rgb.extend_from_slice(&pixel[..3]);
    }
    output.write_all(&rgb)?;
    output.flush()?;
    let info = adapter.get_info();
    println!("{} {:?} | {stats:?} | {path}", info.name, info.backend);
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
