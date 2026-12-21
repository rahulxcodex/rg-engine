fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runs = [30, 60, 120].map(rg_demo::replay);
    let mut results = runs.into_iter();
    let baseline = results.next().unwrap()?;
    for result in results {
        if result? != baseline {
            return Err("room replay diverged across frame rates".into());
        }
    }
    if !baseline.checkpoint {
        return Err("room replay did not reach the checkpoint".into());
    }
    println!(
        "{} ticks | foot position {:.4?} m | grounded travel {:.4} m | checkpoint crossed | 30/60/120 fps identical",
        baseline.tick, baseline.feet, baseline.walking_distance
    );
    Ok(())
}
