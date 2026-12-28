//! Exercise practice on the same contracts and serde path as campaign saves.
use second_bell::contracts::{BossContractState, BossPhaseCheckpoint, BossResolution};
use second_bell::registry::BossId;

#[test]
fn practice_retries_every_registered_phase_without_payout() -> serde_json::Result<()> {
    for boss in BossId::all() {
        let objectives: &[&str] = match boss.number() {
            1 => &["baggage stop", "carriage lever", "cage"],
            2 => &["marked plank", "mooring handles", "taut net"],
            3 => &["rail", "live microphone", "stage catches"],
            4 => &["drop", "counterweight", "brake"],
            5 => &["fourth lane", "two valves", "lane dividers"],
            6 => &["cooling grate", "coolant curtain", "outer gate"],
            7 => &["centerline", "mail car", "freight hook"],
            8 => &["live horn", "moving gates", "stop lever"],
            9 => &["hopper lip", "conveyor"],
            10 => &["blank docket", "parcel trolley"],
            _ => unreachable!("registry expanded without a practice fixture"),
        };
        let mut practice = BossContractState::new(boss, true);
        for (index, objective) in objectives.iter().enumerate() {
            let phase = index as u8 + 1;
            let checkpoint = BossPhaseCheckpoint {
                boss,
                phase,
                objective_state: (*objective).to_owned(),
                kit_stock: 12 - u16::from(phase),
                remaining_cache: 3 - u16::from(phase),
                tick: 600,
            };
            practice.checkpoint_phase(checkpoint.clone());
            let bytes = serde_json::to_vec(&practice)?;
            for resolution in [
                BossResolution::Evaded,
                BossResolution::Contained,
                BossResolution::Defeated,
            ] {
                let mut retry: BossContractState = serde_json::from_slice(&bytes)?;
                assert_eq!(retry.phase, phase);
                assert_eq!(retry.record_failure(), Some(&checkpoint));
                assert_eq!(retry.record_failure(), Some(&checkpoint));
                assert!(retry.show_tell_diagram());
                assert_eq!(retry.record_failure(), Some(&checkpoint));
                assert!(retry.offer_slower_telegraphs());
                assert!(!retry.resolve(resolution));
                assert_eq!(retry.resolution, Some(resolution));
            }
        }
    }
    Ok(())
}
