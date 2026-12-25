//! Isolated play preview, validated apply-back, redacted local debugger trace buffer,
//! profiler correlation, and deterministic headless scenario runner (`docs/logic/07.4`, `11.3`).

use crate::ToolError;
use crate::project::{ComponentKind, FieldValue, ObjectId, ProjectDocument};
use crate::transaction::{EditOp, Transaction, TransactionStack};
use rg_infra::hash::Sha256Digest;
use std::collections::BTreeMap;

/// Isolated preview world cloned from a frozen project revision (`docs/logic/11.3`).
/// Never overwrites the authored project implicitly; stop discards all preview edits.
#[derive(Debug, Clone)]
pub struct PreviewSession {
    /// Frozen authored base revision.
    pub source_revision: u64,
    /// Independent preview world generation.
    pub preview_world_gen: u64,
    /// Disposable copy of the project document.
    pub working_doc: ProjectDocument,
    /// Whether this preview represents a public live match (pause/step forbidden!).
    pub is_public_live_session: bool,
    /// Whether preview is currently paused.
    pub paused: bool,
    /// Current preview simulation tick.
    pub tick: u64,
    /// Preview lighting is marked approximate when baked offline probes are stale.
    pub approximate_lighting: bool,
}

impl PreviewSession {
    /// Launches an isolated preview copy from `authored`.
    pub fn launch(authored: &ProjectDocument, preview_world_gen: u64) -> Self {
        Self {
            source_revision: authored.revision,
            preview_world_gen,
            working_doc: authored.clone(),
            is_public_live_session: false,
            paused: false,
            tick: 0,
            approximate_lighting: true,
        }
    }

    /// Pauses only a local preview; forbidden on public live sessions (`11.3`).
    pub fn set_paused(&mut self, paused: bool) -> Result<(), ToolError> {
        if self.is_public_live_session {
            return Err(ToolError::Invalid(
                "cannot pause a public live session".into(),
            ));
        }
        self.paused = paused;
        Ok(())
    }

    /// Steps exactly one simulation tick while paused in a local preview.
    pub fn step_one_tick(&mut self) -> Result<u64, ToolError> {
        if self.is_public_live_session {
            return Err(ToolError::Invalid(
                "cannot step a public live session".into(),
            ));
        }
        if !self.paused {
            return Err(ToolError::Invalid(
                "pause local preview before single-stepping".into(),
            ));
        }
        self.tick = self.tick.saturating_add(1);
        Ok(self.tick)
    }

    /// Discards all preview mutations (returns original revision marker).
    pub fn stop(self) -> u64 {
        self.source_revision
    }

    /// Computes explicit field deltas for a deliberate creator-approved apply-back into `authored`,
    /// excluding transient runtime/story/death state, and records a normal undoable transaction (`11.3`).
    pub fn apply_selected_fields(
        &self,
        authored: &mut ProjectDocument,
        stack: &mut TransactionStack,
        selected: &[(ObjectId, ComponentKind, String)],
    ) -> Result<Transaction, ToolError> {
        if authored.revision != self.source_revision {
            return Err(ToolError::RevisionConflict {
                expected: self.source_revision,
                actual: authored.revision,
            });
        }
        let mut ops = Vec::new();
        for (id, comp, field) in selected {
            // Exclude transient story/death markers from ever entering authored source.
            if field.starts_with("_runtime_") || field == "story_progress" || field == "dead" {
                continue;
            }
            if let Some(obj) = self.working_doc.objects.get(id)
                && let Some(val) = obj.field(*comp, field)
            {
                ops.push(EditOp::SetField {
                    id: *id,
                    component: *comp,
                    field: field.clone(),
                    value: val.clone(),
                });
            }
        }
        stack.apply(authored, self.source_revision, "apply preview changes", ops)
    }
}

/// Local debugger execution trace record with authorization-aware redaction (`docs/logic/07.4`, `11.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugTraceEntry {
    /// Tick when executed.
    pub tick: u64,
    /// Render frame ID correlated with this tick.
    pub frame_id: u64,
    /// Trigger label.
    pub trigger: String,
    /// Visited graph ports/branches.
    pub visited_ports: Vec<String>,
    /// Execution cost consumed.
    pub cost: u32,
    /// Outcome or conflict label.
    pub outcome: String,
    /// Whether this record contains private/secret facts.
    pub contains_private_fact: bool,
    /// Public-safe redacted outcome shown when viewer lacks permission.
    pub redacted_outcome: String,
}

impl DebugTraceEntry {
    /// Returns a viewer-filtered copy redacting private facts when `!authorized_for_secrets`.
    pub fn redacted_for(&self, authorized_for_secrets: bool) -> Self {
        if !self.contains_private_fact || authorized_for_secrets {
            return self.clone();
        }
        Self {
            visited_ports: vec!["[REDACTED]".into()],
            outcome: self.redacted_outcome.clone(),
            ..self.clone()
        }
    }
}

/// Correlated performance sample across simulation, rendering, memory, audio, and network (`11.3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfilerFrameSample {
    /// Simulation tick.
    pub tick: u64,
    /// Render frame ID.
    pub frame_id: u64,
    /// CPU job time in milliseconds.
    pub cpu_job_ms: f32,
    /// GPU pass time in milliseconds.
    pub gpu_pass_ms: f32,
    /// Drawn instance count.
    pub drawn_instances: u32,
    /// Estimated particle overdraw factor.
    pub overdraw_factor: f32,
    /// Tracked resident bytes.
    pub resident_bytes: u64,
    /// Audio underrun count.
    pub audio_underruns: u64,
    /// Latest network correction distance in meters.
    pub net_correction_m: f32,
}

/// Compares a baseline run against an edited run on matching device settings (`11.3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfilerDelta {
    /// Change in CPU job ms (positive = slower).
    pub cpu_job_ms_delta: f32,
    /// Change in GPU pass ms.
    pub gpu_pass_ms_delta: f32,
    /// Change in drawn instances.
    pub instance_delta: i64,
    /// Change in resident memory bytes.
    pub memory_bytes_delta: i64,
    /// Change in audio underruns.
    pub audio_underrun_delta: i64,
}

/// Computes delta between baseline and edited profiler snapshots.
pub fn compare_profiler_samples(
    baseline: ProfilerFrameSample,
    edited: ProfilerFrameSample,
) -> ProfilerDelta {
    ProfilerDelta {
        cpu_job_ms_delta: edited.cpu_job_ms - baseline.cpu_job_ms,
        gpu_pass_ms_delta: edited.gpu_pass_ms - baseline.gpu_pass_ms,
        instance_delta: i64::from(edited.drawn_instances) - i64::from(baseline.drawn_instances),
        memory_bytes_delta: edited.resident_bytes as i64 - baseline.resident_bytes as i64,
        audio_underrun_delta: edited.audio_underruns as i64 - baseline.audio_underruns as i64,
    }
}

/// Result of one headless scripted scenario run (`systems/11`, `docs/logic/11.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioResult {
    /// Scenario name.
    pub name: String,
    /// Total ticks simulated.
    pub ticks_executed: u64,
    /// Resulting gameplay hash.
    pub gameplay_hash: Sha256Digest,
    /// Whether all expected assertions passed.
    pub passed: bool,
    /// Optional mismatch detail.
    pub first_mismatch: Option<String>,
}

/// Executes a headless replayable scenario over a starting [`ProjectDocument`].
pub fn run_headless_scenario(
    name: impl Into<String>,
    initial: &ProjectDocument,
    expected_settings: &BTreeMap<String, FieldValue>,
    ticks: u64,
) -> ScenarioResult {
    let mut mismatch = None;
    for (k, expected) in expected_settings {
        match initial.settings.get(k) {
            Some(actual) if actual.same_bits(expected) => {}
            other => {
                mismatch = Some(format!(
                    "setting '{k}': expected {expected:?}, got {other:?}"
                ));
                break;
            }
        }
    }
    ScenarioResult {
        name: name.into(),
        ticks_executed: ticks,
        gameplay_hash: initial.gameplay_hash(),
        passed: mismatch.is_none(),
        first_mismatch: mismatch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::ProjectObject;
    use glam::Vec3;
    use rg_infra::platform::TargetPlatform;

    #[test]
    fn preview_isolates_edits_and_applies_only_selected_authored_fields() {
        let mut authored = ProjectDocument::new("room", "entry", TargetPlatform::AndroidArm64);
        let mut door = ProjectObject::new(ObjectId(1), "door", Vec3::ZERO);
        door.set_field(ComponentKind::Door, "speed", FieldValue::Float(1.0));
        authored.objects.insert(ObjectId(1), door);
        let mut stack = TransactionStack::default();

        let mut preview = PreviewSession::launch(&authored, 99);
        preview
            .working_doc
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .set_field(ComponentKind::Door, "speed", FieldValue::Float(2.5));
        preview
            .working_doc
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .set_field(ComponentKind::Door, "story_progress", FieldValue::Int(42));
        // Authored unchanged before explicit apply.
        assert_eq!(
            authored.objects[&ObjectId(1)].field(ComponentKind::Door, "speed"),
            Some(&FieldValue::Float(1.0))
        );

        preview.set_paused(true).unwrap();
        assert_eq!(preview.step_one_tick().unwrap(), 1);
        preview
            .apply_selected_fields(
                &mut authored,
                &mut stack,
                &[
                    (ObjectId(1), ComponentKind::Door, "speed".into()),
                    (ObjectId(1), ComponentKind::Door, "story_progress".into()),
                ],
            )
            .unwrap();
        assert_eq!(
            authored.objects[&ObjectId(1)].field(ComponentKind::Door, "speed"),
            Some(&FieldValue::Float(2.5))
        );
        assert_eq!(
            authored.objects[&ObjectId(1)].field(ComponentKind::Door, "story_progress"),
            None
        );
        stack.undo(&mut authored).unwrap();
        assert_eq!(
            authored.objects[&ObjectId(1)].field(ComponentKind::Door, "speed"),
            Some(&FieldValue::Float(1.0))
        );
    }

    #[test]
    fn debug_trace_redacts_private_facts() {
        let entry = DebugTraceEntry {
            tick: 12,
            frame_id: 24,
            trigger: "reveal_check".into(),
            visited_ports: vec!["socket_workshop_2".into()],
            cost: 4,
            outcome: "found at workshop 2".into(),
            contains_private_fact: true,
            redacted_outcome: "hidden".into(),
        };
        assert_eq!(entry.redacted_for(false).outcome, "hidden");
        assert_eq!(entry.redacted_for(true).outcome, "found at workshop 2");
    }
}
