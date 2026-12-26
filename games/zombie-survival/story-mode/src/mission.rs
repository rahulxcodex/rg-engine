//! Data-driven mission format layered directly over `rg-story::campaign`.
//!
//! Missions, beats, objectives, choices, checkpoints, and failure recovery rules
//! are validated without panics or unwraps so phase agents can author data files
//! safely in JSON.

use crate::registry::{DecisionBranch, DecisionFlag, MissionId};
use rg_story::campaign::{MissionRecord, MissionState, ObjectiveJoin, ObjectiveProgress};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Validation or deserialization error for mission data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MissionError {
    /// JSON could not be parsed.
    Parse(String),
    /// Structural invariant violated.
    Validation(String),
}

impl std::fmt::Display for MissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(msg) => write!(f, "invalid mission JSON: {msg}"),
            Self::Validation(msg) => write!(f, "invalid mission definition: {msg}"),
        }
    }
}

impl std::error::Error for MissionError {}

/// Authored definition of one campaign mission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionDef {
    /// Stable mission identifier (`M01`–`M40`).
    pub id: MissionId,
    /// Display title matching `Second-Bell-Campaign.md`.
    pub title: String,
    /// Route anchor labels (e.g. `["I1", "I2"]`).
    pub route: Vec<String>,
    /// Target playtime in minutes.
    pub target_minutes: u16,
    /// Ordered mission beats (`A`, `B`, `C`, `D`, ...).
    pub beats: Vec<BeatDef>,
    /// Optional explicit choices offered during this mission.
    #[serde(default)]
    pub choices: Vec<ChoiceDef>,
    /// Named recovery checkpoints inside the mission.
    #[serde(default)]
    pub checkpoints: Vec<CheckpointDef>,
    /// Failure recovery rules for this mission.
    #[serde(default)]
    pub failure_recovery: Vec<FailureRecoveryDef>,
    /// Optional prerequisite missions.
    #[serde(default)]
    pub prerequisites: Vec<MissionId>,
    /// Optional one-time reward ID forwarded to `rg_story::campaign::MissionRecord`.
    #[serde(default)]
    pub reward_id: Option<String>,
}

/// One authored beat inside a [`MissionDef`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeatDef {
    /// Beat identifier (e.g. `"M01A"`).
    pub id: String,
    /// Target minutes for this beat.
    pub target_minutes: u16,
    /// Objective summary (source-faithful).
    pub summary: String,
    /// Objectives required to complete this beat.
    pub objectives: Vec<ObjectiveDef>,
    /// How objectives combine (`All`, `Any`, or `Threshold`).
    #[serde(default)]
    pub join: JoinPolicy,
}

/// Serializable mirror of [`rg_story::campaign::ObjectiveJoin`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum JoinPolicy {
    /// Every objective must complete.
    #[default]
    All,
    /// Any single objective completes the beat.
    Any,
    /// At least `n` objectives must complete.
    Threshold(usize),
}

impl From<JoinPolicy> for ObjectiveJoin {
    fn from(value: JoinPolicy) -> Self {
        match value {
            JoinPolicy::All => Self::All,
            JoinPolicy::Any => Self::Any,
            JoinPolicy::Threshold(n) => Self::Threshold(n),
        }
    }
}

/// One trackable objective inside a [`BeatDef`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectiveDef {
    /// Stable objective ID unique within the beat.
    pub id: String,
    /// Matching fact tag class for `rg_story::campaign::CampaignState::advance_phase5`.
    pub fact_class: u16,
    /// Target count (must be `>= 1`).
    pub threshold: u32,
    /// Human-readable HUD prompt.
    pub label: String,
}

/// Explicit player choice offered during a mission.
///
/// Choices never time out or pick a default automatically.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceDef {
    /// Stable choice ID.
    pub id: String,
    /// Beat during which the choice is offered.
    pub beat_id: String,
    /// Optional persistent campaign decision flag updated by this choice.
    #[serde(default)]
    pub flag: Option<DecisionFlag>,
    /// Prompt shown to the player.
    pub prompt: String,
    /// Available options (at least two).
    pub options: Vec<ChoiceOptionDef>,
}

/// One option inside a [`ChoiceDef`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceOptionDef {
    /// Stable option ID.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Optional decision branch (`A` or `B`) mapped to `ChoiceDef::flag`.
    #[serde(default)]
    pub branch: Option<DecisionBranch>,
    /// Preview of the exact consequence before the player commits.
    pub consequence_preview: String,
}

/// Named checkpoint inside a mission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointDef {
    /// Stable checkpoint ID (e.g. `"M01_CP1"`).
    pub id: String,
    /// Beat ID where this checkpoint restores.
    pub beat_id: String,
    /// Anchor label where the player respawns.
    pub anchor: String,
    /// Whether this checkpoint preserves lever/prop state explicitly.
    #[serde(default)]
    pub preserve_props: bool,
}

/// Failure recovery rule preventing softlocks or full-district restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailureRecoveryDef {
    /// Trigger condition ID (e.g. `"roof_fall"`, `"tunnel_fill"`, `"glass_break"`).
    pub trigger_id: String,
    /// Fallback route or checkpoint ID.
    pub fallback_target: String,
    /// Description of how play continues without repeating completed climbs/beats.
    pub description: String,
}

impl MissionDef {
    /// Parses and validates a mission definition from JSON without panicking.
    pub fn from_json(json: &str) -> Result<Self, MissionError> {
        let def: Self =
            serde_json::from_str(json).map_err(|e| MissionError::Parse(e.to_string()))?;
        def.validate()?;
        Ok(def)
    }

    /// Validates all structural invariants of this mission definition.
    pub fn validate(&self) -> Result<(), MissionError> {
        if self.title.trim().is_empty() {
            return Err(MissionError::Validation("empty mission title".into()));
        }
        if self.beats.is_empty() {
            return Err(MissionError::Validation(format!(
                "{} has no beats",
                self.id.code()
            )));
        }
        let mut beat_ids = BTreeSet::new();
        for beat in &self.beats {
            if beat.id.trim().is_empty() {
                return Err(MissionError::Validation("empty beat id".into()));
            }
            if !beat_ids.insert(beat.id.as_str()) {
                return Err(MissionError::Validation(format!(
                    "duplicate beat id '{}'",
                    beat.id
                )));
            }
            if beat.objectives.is_empty() {
                return Err(MissionError::Validation(format!(
                    "beat '{}' has no objectives",
                    beat.id
                )));
            }
            let mut obj_ids = BTreeSet::new();
            for obj in &beat.objectives {
                if obj.id.trim().is_empty() {
                    return Err(MissionError::Validation(format!(
                        "beat '{}' has empty objective id",
                        beat.id
                    )));
                }
                if !obj_ids.insert(obj.id.as_str()) {
                    return Err(MissionError::Validation(format!(
                        "duplicate objective id '{}' in beat '{}'",
                        obj.id, beat.id
                    )));
                }
                if obj.threshold == 0 {
                    return Err(MissionError::Validation(format!(
                        "objective '{}' must have threshold >= 1",
                        obj.id
                    )));
                }
            }
            if let JoinPolicy::Threshold(n) = beat.join
                && (n == 0 || n > beat.objectives.len())
            {
                return Err(MissionError::Validation(format!(
                    "beat '{}' has invalid threshold {n}",
                    beat.id
                )));
            }
        }
        let mut cp_ids = BTreeSet::new();
        for cp in &self.checkpoints {
            if cp.id.trim().is_empty() || !cp_ids.insert(cp.id.as_str()) {
                return Err(MissionError::Validation(format!(
                    "invalid or duplicate checkpoint id '{}'",
                    cp.id
                )));
            }
            if !beat_ids.contains(cp.beat_id.as_str()) {
                return Err(MissionError::Validation(format!(
                    "checkpoint '{}' references unknown beat '{}'",
                    cp.id, cp.beat_id
                )));
            }
        }
        let mut choice_ids = BTreeSet::new();
        for choice in &self.choices {
            if choice.id.trim().is_empty() || !choice_ids.insert(choice.id.as_str()) {
                return Err(MissionError::Validation(format!(
                    "invalid or duplicate choice id '{}'",
                    choice.id
                )));
            }
            if !beat_ids.contains(choice.beat_id.as_str()) {
                return Err(MissionError::Validation(format!(
                    "choice '{}' references unknown beat '{}'",
                    choice.id, choice.beat_id
                )));
            }
            if choice.options.len() < 2 {
                return Err(MissionError::Validation(format!(
                    "choice '{}' needs at least two options",
                    choice.id
                )));
            }
        }
        Ok(())
    }

    /// Converts this definition into an `rg_story::campaign::MissionRecord` for engine reuse.
    pub fn to_rg_story_record(&self, state: MissionState) -> MissionRecord {
        let objectives = self
            .beats
            .iter()
            .flat_map(|b| b.objectives.iter())
            .map(|o| ObjectiveProgress {
                id: o.id.clone(),
                fact_class: o.fact_class,
                count: 0,
                threshold: o.threshold,
            })
            .collect();
        MissionRecord {
            id: self.id.code(),
            state,
            prerequisites: self.prerequisites.iter().map(|p| p.code()).collect(),
            objectives,
            join: ObjectiveJoin::All,
            cancel_branches_on_complete: Vec::new(),
            reward_id: self.reward_id.clone(),
            reward_repeatable: false,
        }
    }
}

/// Serializable runtime progress for one active mission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveMissionState {
    /// Active mission ID.
    pub mission_id: MissionId,
    /// Current beat index inside `MissionDef::beats`.
    pub beat_index: usize,
    /// Completed beat IDs.
    pub completed_beats: BTreeSet<String>,
    /// Current objective counts keyed by objective ID.
    pub objective_counts: BTreeMap<String, u32>,
    /// Choices committed inside this mission (`choice_id -> option_id`).
    pub choices_made: BTreeMap<String, String>,
    /// Last reached checkpoint ID.
    pub last_checkpoint: Option<String>,
    /// Number of times failure recovery triggered in this run.
    pub recovery_count: u32,
}

impl ActiveMissionState {
    /// Initializes runtime state at beat 0 for `def`.
    pub fn new(def: &MissionDef) -> Self {
        Self {
            mission_id: def.id,
            beat_index: 0,
            completed_beats: BTreeSet::new(),
            objective_counts: BTreeMap::new(),
            choices_made: BTreeMap::new(),
            last_checkpoint: def.checkpoints.first().map(|c| c.id.clone()),
            recovery_count: 0,
        }
    }
}
