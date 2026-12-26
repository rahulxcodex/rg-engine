//! Phase 3 campaign test file (M09–M12, S07–S08, R03, B02, B10).
//! Owned exclusively by the Phase 3 campaign agent.

use second_bell::fixtures::{FixtureOptions, fixture_after_phase};
use second_bell::phase3;

#[test]
fn phase3_stub_loads_after_phase2_fixture() {
    let fx = fixture_after_phase(1, 2, FixtureOptions::default());
    assert_eq!(fx.next_mission().code(), "M09");
    let _missions = phase3::missions();
}
