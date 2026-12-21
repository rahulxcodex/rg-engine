//! Atomic checkpoints, schema migrations on a copy, solo-to-shared conversion,
//! and epoch-bumped restore (`docs/logic/13.5`, `13.6`).

use crate::StoryError;
use rg_infra::vfs::{AtomicSlotStore, StorageBackend, WriteLease};
use std::collections::BTreeMap;

/// Serializable durable checkpoint payload (`docs/logic/13.5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryCheckpoint {
    /// Save schema version.
    pub schema_version: u32,
    /// Active world epoch (restoring bumps epoch strictly upward!).
    pub epoch: u64,
    /// Active chapter ID.
    pub chapter_id: String,
    /// Completed mission IDs.
    pub completed_missions: Vec<String>,
    /// Durable reward grant keys.
    pub granted_rewards: Vec<String>,
    /// Simulation RNG state.
    pub rng_state: u64,
    /// Arbitrary key-value durable story facts.
    pub facts: BTreeMap<String, String>,
}

/// Ordered copy-based migration rule renaming nodes/items/grants (`13.5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaMigration {
    /// Source schema version.
    pub from_version: u32,
    /// Target schema version.
    pub to_version: u32,
    /// Explicit mission rename map.
    pub mission_renames: BTreeMap<String, String>,
    /// Explicit grant rename map.
    pub grant_renames: BTreeMap<String, String>,
}

/// Applies ordered migrations strictly on a copy; rejects missing target version jump (`13.5`).
pub fn migrate_checkpoint_copy(
    source: &StoryCheckpoint,
    target_version: u32,
    migrations: &[SchemaMigration],
) -> Result<StoryCheckpoint, StoryError> {
    if source.schema_version > target_version {
        return Err(StoryError::Invalid("cannot downgrade checkpoint schema"));
    }
    let mut copy = source.clone();
    while copy.schema_version < target_version {
        let Some(step) = migrations.iter().find(|m| m.from_version == copy.schema_version) else {
            return Err(StoryError::MissingMigration(format!(
                "v{} -> v{target_version}",
                copy.schema_version
            )));
        };
        copy.completed_missions = copy
            .completed_missions
            .into_iter()
            .map(|id| step.mission_renames.get(&id).cloned().unwrap_or(id))
            .collect();
        copy.granted_rewards = copy
            .granted_rewards
            .into_iter()
            .map(|g| step.grant_renames.get(&g).cloned().unwrap_or(g))
            .collect();
        copy.schema_version = step.to_version;
    }
    Ok(copy)
}

/// Commits a checkpoint payload through `rg_infra::vfs::AtomicSlotStore` enforcing exclusive
/// co-op write lease `(owner_token, expected_generation)` (`13.5`, `13.6`).
pub fn commit_checkpoint_atomic<S: StorageBackend>(
    store: &mut AtomicSlotStore,
    storage: &mut S,
    lease: WriteLease,
    encoded_checkpoint: &[u8],
) -> Result<u64, StoryError> {
    let info = store.commit(storage, lease, encoded_checkpoint)?;
    Ok(info.generation)
}

/// Converts a solo checkpoint into a fresh shared slot without mutating the solo slot (`13.6`).
pub fn convert_solo_to_shared<S: StorageBackend>(
    solo_snapshot: &StoryCheckpoint,
    shared_store: &mut AtomicSlotStore,
    storage: &mut S,
) -> Result<(WriteLease, u64), StoryError> {
    let lease = shared_store.acquire_lease();
    let mut completed = solo_snapshot.completed_missions.clone();
    completed.sort();
    let mut rewards = solo_snapshot.granted_rewards.clone();
    rewards.sort();
    let facts: Vec<String> = solo_snapshot
        .facts
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    let payload = format!(
        "v={};epoch={};ch={};rng={};completed={};rewards={};facts={}",
        solo_snapshot.schema_version,
        solo_snapshot.epoch,
        solo_snapshot.chapter_id,
        solo_snapshot.rng_state,
        completed.join(","),
        rewards.join(","),
        facts.join(","),
    );
    let gen_id = commit_checkpoint_atomic(shared_store, storage, lease, payload.as_bytes())?;
    Ok((lease, gen_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{
        CampaignState, DialogueOption, MissionRecord, MissionState, ObjectiveJoin,
        ObjectiveProgress, SequenceMarker, resolve_dialogue_text, skip_sequence,
    };
    use crate::coop::{PauseControlChannel, SharedDecisionVote, SharedVotePolicy};
    use rg_core::{EventId, LocaleId, SeatId, SystemId};
    use rg_infra::vfs::MemoryStorageBackend;
    use std::collections::BTreeSet;

    #[test]
    fn coop_majority_13_4_worked_example() {
        let seats = BTreeSet::from([SeatId(1), SeatId(2), SeatId(3), SeatId(4)]);
        let mut vote = SharedDecisionVote::open(
            1,
            seats,
            vec!["North".into(), "South".into()],
            "Default",
            SharedVotePolicy::Majority { leader: SeatId(3) },
            100,
        );
        vote.cast_ballot(SeatId(1), 1, "North");
        vote.cast_ballot(SeatId(2), 1, "North");
        // Late joiner outside frozen seats cannot vote!
        assert!(!vote.cast_ballot(SeatId(99), 1, "North"));
        // 2 votes < 3 required early.
        assert_eq!(vote.evaluate(50), None);
        vote.cast_ballot(SeatId(3), 1, "South"); // leader
        vote.cast_ballot(SeatId(4), 1, "South");
        // At timeout: 2-2 tie resolved by leader (South).
        assert_eq!(vote.evaluate(100), Some("South".into()));

        // Pause-independent resume channel.
        let mut ch = PauseControlChannel::default();
        ch.request_pause();
        let active = BTreeSet::from([SeatId(1), SeatId(2)]);
        assert!(!ch.vote_resume(SeatId(1), &active));
        assert!(ch.vote_resume(SeatId(2), &active));
        assert!(!ch.shared_paused);
    }

    #[test]
    fn campaign_retry_preserves_one_time_grant_and_skip_stops_at_decision() {
        let mut c = CampaignState::new("slot_1", "ch1");
        c.missions.insert(
            "m1".into(),
            MissionRecord {
                id: "m1".into(),
                state: MissionState::Available,
                prerequisites: vec![],
                objectives: vec![ObjectiveProgress { id: "o1".into(), fact_class: 7, count: 0, threshold: 1 }],
                join: ObjectiveJoin::All,
                cancel_branches_on_complete: vec![],
                reward_id: Some("relic".into()),
                reward_repeatable: false,
            },
        );
        assert_eq!(c.start_mission("m1"), Some(1));
        let ev1 = EventId { epoch: 1, tick: 5, system: SystemId::Story, order: 0 };
        assert_eq!(c.advance_phase5(&[(ev1, 7)], "p1"), vec!["m1"]);
        // Retry uses iteration 2 while durable one-time reward remains claimed once!
        assert_eq!(c.start_mission("m1"), Some(2));
        let ev2 = EventId { epoch: 1, tick: 9, system: SystemId::Story, order: 0 };
        assert_eq!(c.advance_phase5(&[(ev2, 7)], "p1"), vec!["m1"]);
        assert!(c.reward_ledger.has_reward(&rg_infra::vfs::RewardGrantKey {
            slot_id: "slot_1".into(),
            mission_id: "m1".into(),
            reward_id: "relic".into(),
            beneficiary: "p1".into(),
            iteration: 0,
        }));

        let mut seen = BTreeSet::new();
        let markers = [
            SequenceMarker { id: 1, tick_offset: 10, is_decision_point: false, required_fact: Some("door_open".into()) },
            SequenceMarker { id: 2, tick_offset: 20, is_decision_point: true, required_fact: None },
            SequenceMarker { id: 3, tick_offset: 30, is_decision_point: false, required_fact: Some("after".into()) },
        ];
        let (facts, stop) = skip_sequence(1, &markers, &mut seen);
        assert_eq!(facts, vec!["door_open"]);
        assert_eq!(stop, Some(2));

        let dlg = DialogueOption { id: "yes".into(), text: BTreeMap::from([(LocaleId::EN, "Yes".into())]), condition_met: true };
        assert_eq!(resolve_dialogue_text(&dlg, LocaleId::try_from_tag("ja").unwrap(), LocaleId::EN), Some("Yes"));
    }

    #[test]
    fn migration_runs_on_copy_and_solo_converts_without_touching_solo() {
        let src = StoryCheckpoint {
            schema_version: 1,
            epoch: 2,
            chapter_id: "ch1".into(),
            completed_missions: vec!["old_m".into()],
            granted_rewards: vec!["old_r".into()],
            rng_state: 77,
            facts: BTreeMap::new(),
        };
        let mig = [SchemaMigration {
            from_version: 1,
            to_version: 2,
            mission_renames: BTreeMap::from([("old_m".into(), "new_m".into())]),
            grant_renames: BTreeMap::from([("old_r".into(), "new_r".into())]),
        }];
        let dst = migrate_checkpoint_copy(&src, 2, &mig).unwrap();
        assert_eq!(src.completed_missions, vec!["old_m"]);
        assert_eq!(dst.completed_missions, vec!["new_m"]);
        assert_eq!(dst.granted_rewards, vec!["new_r"]);

        let mut storage = MemoryStorageBackend::new(4096);
        let mut shared = AtomicSlotStore::new("shared_1").unwrap();
        let mut dst_with_facts = dst;
        dst_with_facts.facts.insert("gate".into(), "open".into());
        let (_lease, g) = convert_solo_to_shared(&dst_with_facts, &mut shared, &mut storage).unwrap();
        assert_eq!(g, 1);
        let (_info, bytes, _recovered) = shared.load_verified(&storage).unwrap();
        let saved = String::from_utf8(bytes).unwrap();
        assert!(saved.contains("completed=new_m") && saved.contains("rewards=new_r") && saved.contains("facts=gate=open"));
    }
}
