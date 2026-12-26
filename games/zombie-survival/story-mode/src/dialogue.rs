//! Data-driven dialogue format with exact line fidelity, once-only gating,
//! interrupt-and-resume during danger, and subtitle formatting guaranteed free
//! of acting notes.

use crate::registry::{BossId, FragmentId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};

/// Channel through which a spoken cue or note is delivered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeliveryChannel {
    /// Spoken face-to-face in world space.
    #[default]
    InPerson,
    /// Handheld radio or pocket receiver.
    Radio,
    /// Wired field telephone.
    Telephone,
    /// Public address speaker network.
    Pa,
    /// Written note or posted slip.
    Note,
}

impl DeliveryChannel {
    /// Optional subtitle prefix tag.
    pub const fn tag(self) -> Option<&'static str> {
        match self {
            Self::InPerson => None,
            Self::Radio => Some("radio"),
            Self::Telephone => Some("telephone"),
            Self::Pa => Some("PA"),
            Self::Note => Some("note"),
        }
    }
}

/// Condition that triggers a dialogue line or sequence.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DialogueTrigger {
    /// Entering a mission beat.
    OnBeatStart(String),
    /// Interacting with a named prop or contact.
    OnInteract(String),
    /// Discovering a meteorite fragment (`R01`–`R09`).
    OnFragment(FragmentId),
    /// Committing a named choice option.
    OnChoice(String),
    /// Entering a boss phase.
    OnBossPhase {
        /// Boss ID (`B01`–`B10`).
        boss: BossId,
        /// Phase number (1-indexed).
        phase: u8,
    },
    /// Explicit script/host trigger.
    OnManual(String),
}

/// One authored line of dialogue.
///
/// Acting notes live in `acting_note` (or after commas in raw speaker labels)
/// and are stripped from every [`SubtitleCue`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueLine {
    /// Stable line ID (used for once-only persistence).
    pub id: String,
    /// Speaker label (may include acting notes, which are stripped for subtitles).
    pub speaker: String,
    /// Exact canonical spoken line from `Second-Bell-Campaign.md`.
    pub text: String,
    /// Optional explicit subtitle text (still sanitized of bracketed acting notes).
    #[serde(default)]
    pub subtitle: Option<String>,
    /// Trigger condition.
    pub trigger: DialogueTrigger,
    /// If true, perform this line at most once per campaign save.
    #[serde(default = "default_true")]
    pub once_only: bool,
    /// Delivery channel.
    #[serde(default)]
    pub channel: DeliveryChannel,
    /// Optional location label shown in subtitles.
    #[serde(default)]
    pub location: Option<String>,
    /// Acting or blocking direction (never emitted to subtitles).
    #[serde(default)]
    pub acting_note: Option<String>,
}

const fn default_true() -> bool {
    true
}

/// Subtitle payload safe to display in HUD or transcripts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleCue {
    /// Line ID.
    pub line_id: String,
    /// Clean speaker name with acting notes removed.
    pub speaker: String,
    /// Delivery channel tag (radio, telephone, PA, note).
    pub channel: DeliveryChannel,
    /// Optional location label.
    pub location: Option<String>,
    /// Exact spoken text with no acting notes.
    pub text: String,
}

/// Splits a raw speaker label from `Second-Bell-Campaign.md` into the clean
/// speaker name, detected delivery channel, and optional acting note.
///
/// Examples:
/// - `"Lev, shadowing, low"` -> `("Lev", InPerson, Some("shadowing, low"))`
/// - `"Nara, radio"` -> `("Nara", Radio, None)`
/// - `"Inez, telephone"` -> `("Inez", Telephone, None)`
/// - `"PA, Lev"` -> `("Lev", Pa, None)`
pub fn parse_speaker_label(raw: &str) -> (String, DeliveryChannel, Option<String>) {
    let parts: Vec<&str> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return (String::new(), DeliveryChannel::InPerson, None);
    }
    let mut channel = DeliveryChannel::InPerson;
    let mut notes = Vec::new();
    let mut speaker = parts[0];
    let rest_start = if parts[0].eq_ignore_ascii_case("PA") && parts.len() > 1 {
        channel = DeliveryChannel::Pa;
        speaker = parts[1];
        2
    } else {
        1
    };
    for part in &parts[rest_start..] {
        if part.eq_ignore_ascii_case("radio") {
            channel = DeliveryChannel::Radio;
        } else if part.eq_ignore_ascii_case("telephone") {
            channel = DeliveryChannel::Telephone;
        } else if part.eq_ignore_ascii_case("pa") {
            channel = DeliveryChannel::Pa;
        } else if part.eq_ignore_ascii_case("note") {
            channel = DeliveryChannel::Note;
        } else {
            notes.push(*part);
        }
    }
    let acting_note = if notes.is_empty() {
        None
    } else {
        Some(notes.join(", "))
    };
    (speaker.to_owned(), channel, acting_note)
}

/// Removes bracketed `[note]` and parenthesized `(note)` stage directions from text.
pub fn strip_stage_notes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut bracket_depth: u32 = 0;
    let mut paren_depth: u32 = 0;
    for ch in input.chars() {
        match ch {
            '[' => bracket_depth += 1,
            ']' if bracket_depth > 0 => bracket_depth -= 1,
            '(' => paren_depth += 1,
            ')' if paren_depth > 0 => paren_depth -= 1,
            _ if bracket_depth == 0 && paren_depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl DialogueLine {
    /// Builds a [`SubtitleCue`] guaranteed free of acting notes.
    pub fn to_subtitle(&self) -> SubtitleCue {
        let (parsed_speaker, parsed_channel, _) = parse_speaker_label(&self.speaker);
        let channel = if self.channel != DeliveryChannel::InPerson {
            self.channel
        } else {
            parsed_channel
        };
        let raw_text = self.subtitle.as_deref().unwrap_or(self.text.as_str());
        SubtitleCue {
            line_id: self.id.clone(),
            speaker: parsed_speaker,
            channel,
            location: self.location.clone(),
            text: strip_stage_notes(raw_text),
        }
    }
}

/// Serializable dialogue playback & persistence state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueState {
    /// Line IDs already performed (for `once_only` enforcement).
    pub spoken_once: BTreeSet<String>,
    /// Line currently paused due to danger, ready to resume at the next safe beat.
    pub interrupted: Option<DialogueLine>,
    /// Currently active line being displayed.
    pub active: Option<DialogueLine>,
    /// Queued lines waiting to play in order.
    #[serde(default)]
    pub pending: VecDeque<DialogueLine>,
}

impl DialogueState {
    /// Attempts to trigger `line`. Returns `Some(SubtitleCue)` if it begins playing,
    /// or `None` if suppressed by `once_only` or danger.
    pub fn enqueue(&mut self, line: DialogueLine, in_danger: bool) -> Option<SubtitleCue> {
        if line.once_only && self.spoken_once.contains(&line.id) {
            return None;
        }
        if line.once_only {
            self.spoken_once.insert(line.id.clone());
        }
        if in_danger {
            if self.interrupted.is_none() {
                self.interrupted = Some(line);
            } else {
                self.pending.push_back(line);
            }
            return None;
        }
        if self.active.is_none() {
            let cue = line.to_subtitle();
            self.active = Some(line);
            Some(cue)
        } else {
            self.pending.push_back(line);
            None
        }
    }

    /// Pauses the active line on danger so it resumes at the next safe beat.
    pub fn interrupt_for_danger(&mut self) -> bool {
        if let Some(current) = self.active.take() {
            if let Some(prev) = self.interrupted.replace(current) {
                self.pending.push_front(prev);
            }
            true
        } else {
            false
        }
    }

    /// Resumes an interrupted or queued line once danger has passed.
    pub fn resume_if_safe(&mut self, in_danger: bool) -> Option<SubtitleCue> {
        if in_danger || self.active.is_some() {
            return None;
        }
        let next = self
            .interrupted
            .take()
            .or_else(|| self.pending.pop_front())?;
        let cue = next.to_subtitle();
        self.active = Some(next);
        Some(cue)
    }

    /// Finishes the current active line and advances to the next queued line if safe.
    pub fn finish_active(&mut self, in_danger: bool) -> Option<SubtitleCue> {
        self.active = None;
        self.resume_if_safe(in_danger)
    }
}
