use rg_demo::Replay;
use rg_physics::PhysicsError;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    verify("Reference room", rg_demo::replay)?;
    verify("Bot investigation", rg_demo::bot_replay)?;
    Ok(())
}

fn verify(
    name: &str,
    replay: fn(u32) -> Result<Replay, PhysicsError>,
) -> Result<(), Box<dyn std::error::Error>> {
    let baseline = replay(60)?;
    for rate in [30, 120] {
        if replay(rate)? != baseline {
            return Err(format!("{name} diverged across frame rates").into());
        }
    }
    if !baseline.checkpoint {
        return Err(format!("{name} did not reach the checkpoint").into());
    }
    println!(
        "{name} | {} ticks | foot position {:.4?} m | grounded travel {:.4} m | checkpoint crossed | 30/60/120 fps identical",
        baseline.tick, baseline.feet, baseline.walking_distance
    );
    Ok(())
}
