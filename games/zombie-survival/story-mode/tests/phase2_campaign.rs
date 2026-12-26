//! Phase 2 campaign test file (M05–M08, S05–S06, R02, B01).
//! Owned exclusively by the Phase 2 campaign agent.

use second_bell::fixtures::{FixtureOptions, fixture_after_phase};
use second_bell::phase2;

#[test]
fn phase2_stub_loads_after_phase1_fixture() {
    let fx = fixture_after_phase(1, 1, FixtureOptions::default());
    assert_eq!(fx.next_mission().code(), "M05");
    let _missions = phase2::missions();
}
