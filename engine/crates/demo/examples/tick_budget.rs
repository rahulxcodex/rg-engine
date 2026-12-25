//! Single-actor reference-room timing. Excludes loading, rendering and presentation.
//! Run with cargo run --locked --release -p rg-demo --example tick_budget.
use glam::Vec2;
use rg_demo::{Input, Room};
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut samples = Vec::with_capacity(3_600);
    for run in 0..=10 {
        let mut room = Room::new()?;
        for tick in 0..360 {
            let input = Input {
                movement: Vec2::Y,
                toggle_door: tick == 145,
                ..Default::default()
            };
            let start = Instant::now();
            room.tick(input)?;
            let elapsed = start.elapsed();
            if run != 0 {
                samples.push(elapsed);
            }
        }
        if !room.frames().1.checkpoint {
            return Err("timed route missed the checkpoint".into());
        }
    }
    let missed = samples
        .iter()
        .filter(|duration| duration.as_nanos() * 60 > 1_000_000_000)
        .count();
    samples.sort_unstable();
    let ms = |percentile: usize| {
        let rank = (samples.len() * percentile).div_ceil(100);
        samples[rank - 1].as_secs_f64() * 1000.0
    };
    println!(
        "Room::tick | {} samples | dynamics={} | debug_assertions={} | p50 {:.3} ms | p95 {:.3} ms | p99 {:.3} ms | max {:.3} ms | missed 60 Hz deadlines {missed}",
        samples.len(),
        cfg!(feature = "dynamics"),
        cfg!(debug_assertions),
        ms(50),
        ms(95),
        ms(99),
        ms(100)
    );
    Ok(())
}
