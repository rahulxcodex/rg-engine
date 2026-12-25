//! Undoable transactions, revision validation, and crash-safe `RGJN` autosave journaling
//! with verified snapshot compaction and torn-tail recovery (`docs/logic/11.1`, `11.3`).

use crate::ToolError;
use crate::project::{ComponentKind, FieldValue, ObjectId, ProjectDocument, ProjectObject};
use rg_infra::InfraError;
use rg_infra::hash::crc32;
use rg_infra::vfs::{MountKind, MountPath, StorageBackend};
use std::collections::BTreeSet;

/// Atomic reversible edit operation inside a [`Transaction`].
#[derive(Debug, Clone, PartialEq)]
pub enum EditOp {
    /// Insert or replace an object (inverse restores prior or removes).
    UpsertObject {
        /// Object ID.
        id: ObjectId,
        /// Object snapshot.
        object: ProjectObject,
    },
    /// Remove an object by ID.
    DeleteObject {
        /// Object ID.
        id: ObjectId,
    },
    /// Set a single component field.
    SetField {
        /// Target object ID.
        id: ObjectId,
        /// Target component.
        component: ComponentKind,
        /// Field name.
        field: String,
        /// Value to store.
        value: FieldValue,
    },
    /// Update a project-level setting (e.g. `"score_limit"`).
    SetSetting {
        /// Setting key.
        key: String,
        /// Setting value.
        value: FieldValue,
    },
    /// Remove a project-level setting (exact inverse when undoing a newly added setting).
    RemoveSetting {
        /// Setting key.
        key: String,
    },
}

impl EditOp {
    fn apply(&self, doc: &mut ProjectDocument) -> Result<(), ToolError> {
        match self {
            Self::UpsertObject { id, object } => {
                doc.objects.insert(*id, object.clone());
            }
            Self::DeleteObject { id } => {
                doc.objects.remove(id);
            }
            Self::SetField {
                id,
                component,
                field,
                value,
            } => {
                let obj = doc
                    .objects
                    .get_mut(id)
                    .ok_or_else(|| ToolError::Missing(format!("object {}", id.0)))?;
                obj.set_field(*component, field.clone(), value.clone());
            }
            Self::SetSetting { key, value } => {
                doc.settings.insert(key.clone(), value.clone());
            }
            Self::RemoveSetting { key } => {
                doc.settings.remove(key);
            }
        }
        Ok(())
    }

    fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::UpsertObject { id, object } => {
                out.push(1);
                out.extend_from_slice(&id.0.to_le_bytes());
                let mut tmp =
                    ProjectDocument::new("", "", rg_infra::platform::TargetPlatform::HeadlessLinux);
                tmp.objects.insert(*id, object.clone());
                let bytes = tmp.encode();
                out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                out.extend_from_slice(&bytes);
            }
            Self::DeleteObject { id } => {
                out.push(2);
                out.extend_from_slice(&id.0.to_le_bytes());
            }
            Self::SetField {
                id,
                component,
                field,
                value,
            } => {
                out.push(3);
                out.extend_from_slice(&id.0.to_le_bytes());
                out.push(*component as u8);
                out.extend_from_slice(&(field.len() as u32).to_le_bytes());
                out.extend_from_slice(field.as_bytes());
                value.encode(out);
            }
            Self::SetSetting { key, value } => {
                out.push(4);
                out.extend_from_slice(&(key.len() as u32).to_le_bytes());
                out.extend_from_slice(key.as_bytes());
                value.encode(out);
            }
            Self::RemoveSetting { key } => {
                out.push(5);
                out.extend_from_slice(&(key.len() as u32).to_le_bytes());
                out.extend_from_slice(key.as_bytes());
            }
        }
    }

    fn decode(raw: &[u8], c: &mut usize) -> Result<Self, ToolError> {
        let tag = *raw
            .get(*c)
            .ok_or_else(|| ToolError::Invalid("truncated edit op".into()))?;
        *c += 1;
        match tag {
            1 => {
                let id = ObjectId(u64::from_le_bytes(
                    raw.get(*c..*c + 8)
                        .ok_or_else(|| ToolError::Invalid("trunc id".into()))?
                        .try_into()
                        .unwrap(),
                ));
                *c += 8;
                let len = u32::from_le_bytes(
                    raw.get(*c..*c + 4)
                        .ok_or_else(|| ToolError::Invalid("trunc len".into()))?
                        .try_into()
                        .unwrap(),
                ) as usize;
                *c += 4;
                let end = c
                    .checked_add(len)
                    .ok_or_else(|| ToolError::Invalid("len overflow".into()))?;
                let bytes = raw
                    .get(*c..end)
                    .ok_or_else(|| ToolError::Invalid("trunc obj".into()))?;
                *c = end;
                let tmp = ProjectDocument::decode(bytes)?;
                let object = tmp
                    .objects
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| ToolError::Invalid("missing upsert obj".into()))?;
                Ok(Self::UpsertObject { id, object })
            }
            2 => {
                let id = ObjectId(u64::from_le_bytes(
                    raw.get(*c..*c + 8)
                        .ok_or_else(|| ToolError::Invalid("trunc id".into()))?
                        .try_into()
                        .unwrap(),
                ));
                *c += 8;
                Ok(Self::DeleteObject { id })
            }
            3 => {
                let id = ObjectId(u64::from_le_bytes(
                    raw.get(*c..*c + 8)
                        .ok_or_else(|| ToolError::Invalid("trunc id".into()))?
                        .try_into()
                        .unwrap(),
                ));
                *c += 8;
                let comp = ComponentKind::from_u8(
                    *raw.get(*c)
                        .ok_or_else(|| ToolError::Invalid("trunc comp".into()))?,
                )
                .ok_or_else(|| ToolError::Invalid("bad comp".into()))?;
                *c += 1;
                let flen = u32::from_le_bytes(
                    raw.get(*c..*c + 4)
                        .ok_or_else(|| ToolError::Invalid("trunc flen".into()))?
                        .try_into()
                        .unwrap(),
                ) as usize;
                *c += 4;
                let fend = c
                    .checked_add(flen)
                    .ok_or_else(|| ToolError::Invalid("flen ovf".into()))?;
                let field = std::str::from_utf8(
                    raw.get(*c..fend)
                        .ok_or_else(|| ToolError::Invalid("trunc f".into()))?,
                )
                .map_err(|_| ToolError::Invalid("bad utf8".into()))?
                .to_string();
                *c = fend;
                let value = FieldValue::decode(raw, c)?;
                Ok(Self::SetField {
                    id,
                    component: comp,
                    field,
                    value,
                })
            }
            4 => {
                let klen = u32::from_le_bytes(
                    raw.get(*c..*c + 4)
                        .ok_or_else(|| ToolError::Invalid("trunc klen".into()))?
                        .try_into()
                        .unwrap(),
                ) as usize;
                *c += 4;
                let kend = c
                    .checked_add(klen)
                    .ok_or_else(|| ToolError::Invalid("klen ovf".into()))?;
                let key = std::str::from_utf8(
                    raw.get(*c..kend)
                        .ok_or_else(|| ToolError::Invalid("trunc k".into()))?,
                )
                .map_err(|_| ToolError::Invalid("bad utf8".into()))?
                .to_string();
                *c = kend;
                let value = FieldValue::decode(raw, c)?;
                Ok(Self::SetSetting { key, value })
            }
            5 => {
                let klen = u32::from_le_bytes(
                    raw.get(*c..*c + 4)
                        .ok_or_else(|| ToolError::Invalid("trunc klen".into()))?
                        .try_into()
                        .unwrap(),
                ) as usize;
                *c += 4;
                let kend = c
                    .checked_add(klen)
                    .ok_or_else(|| ToolError::Invalid("klen ovf".into()))?;
                let key = std::str::from_utf8(
                    raw.get(*c..kend)
                        .ok_or_else(|| ToolError::Invalid("trunc k".into()))?,
                )
                .map_err(|_| ToolError::Invalid("bad utf8".into()))?
                .to_string();
                *c = kend;
                Ok(Self::RemoveSetting { key })
            }
            _ => Err(ToolError::Invalid(format!("unknown EditOp tag {tag}"))),
        }
    }
}

/// Complete reversible transaction carrying forward ops, inverse ops, and affected IDs (`11.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    /// Unique monotonic transaction ID.
    pub tx_id: u64,
    /// Document revision required before applying.
    pub base_revision: u64,
    /// Document revision after applying.
    pub result_revision: u64,
    /// Human-readable edit label.
    pub label: String,
    /// Forward operations applied in order.
    pub ops: Vec<EditOp>,
    /// Inverse operations restoring `base_revision`.
    pub inverse_ops: Vec<EditOp>,
    /// Stable object IDs touched by this transaction.
    pub affected_ids: BTreeSet<ObjectId>,
}

/// Undo/Redo history stack validating expected base revisions (`docs/logic/11.1`).
#[derive(Debug, Default, Clone)]
pub struct TransactionStack {
    undo_stack: Vec<Transaction>,
    redo_stack: Vec<Transaction>,
    next_tx_id: u64,
}

impl TransactionStack {
    /// Applies `ops` against `doc`, snapshots exact inverse ops, bumps `doc.revision`,
    /// and clears the redo branch on divergent edit.
    pub fn apply(
        &mut self,
        doc: &mut ProjectDocument,
        expected_base: u64,
        label: impl Into<String>,
        ops: Vec<EditOp>,
    ) -> Result<Transaction, ToolError> {
        if doc.revision != expected_base {
            return Err(ToolError::RevisionConflict {
                expected: expected_base,
                actual: doc.revision,
            });
        }
        // Snapshot inverse ops before applying (in reverse order).
        let mut temp = doc.clone();
        let mut inverse_ops = Vec::with_capacity(ops.len());
        let mut affected_ids = BTreeSet::new();
        for op in &ops {
            match op {
                EditOp::UpsertObject { id, .. } => {
                    affected_ids.insert(*id);
                    if let Some(prev) = temp.objects.get(id) {
                        inverse_ops.push(EditOp::UpsertObject {
                            id: *id,
                            object: prev.clone(),
                        });
                    } else {
                        inverse_ops.push(EditOp::DeleteObject { id: *id });
                    }
                }
                EditOp::DeleteObject { id } => {
                    affected_ids.insert(*id);
                    if let Some(prev) = temp.objects.get(id) {
                        inverse_ops.push(EditOp::UpsertObject {
                            id: *id,
                            object: prev.clone(),
                        });
                    }
                }
                EditOp::SetField {
                    id,
                    component,
                    field,
                    ..
                } => {
                    affected_ids.insert(*id);
                    if let Some(obj) = temp.objects.get(id) {
                        if let Some(prev_val) = obj.field(*component, field) {
                            inverse_ops.push(EditOp::SetField {
                                id: *id,
                                component: *component,
                                field: field.clone(),
                                value: prev_val.clone(),
                            });
                        } else {
                            inverse_ops.push(EditOp::UpsertObject {
                                id: *id,
                                object: obj.clone(),
                            });
                        }
                    }
                }
                EditOp::SetSetting { key, .. } => {
                    if let Some(prev) = temp.settings.get(key) {
                        inverse_ops.push(EditOp::SetSetting {
                            key: key.clone(),
                            value: prev.clone(),
                        });
                    } else {
                        inverse_ops.push(EditOp::RemoveSetting { key: key.clone() });
                    }
                }
                EditOp::RemoveSetting { key } => {
                    if let Some(prev) = temp.settings.get(key) {
                        inverse_ops.push(EditOp::SetSetting {
                            key: key.clone(),
                            value: prev.clone(),
                        });
                    }
                }
            }
            op.apply(&mut temp)?;
        }
        inverse_ops.reverse();
        temp.revision = doc.revision.saturating_add(1);
        *doc = temp;

        self.next_tx_id = self.next_tx_id.saturating_add(1);
        let tx = Transaction {
            tx_id: self.next_tx_id,
            base_revision: expected_base,
            result_revision: doc.revision,
            label: label.into(),
            ops,
            inverse_ops,
            affected_ids,
        };
        self.redo_stack.clear();
        self.undo_stack.push(tx.clone());
        Ok(tx)
    }

    /// Undoes the most recent transaction by applying its inverse.
    pub fn undo(&mut self, doc: &mut ProjectDocument) -> Result<Option<Transaction>, ToolError> {
        let Some(tx) = self.undo_stack.pop() else {
            return Ok(None);
        };
        if doc.revision != tx.result_revision {
            self.undo_stack.push(tx.clone());
            return Err(ToolError::RevisionConflict {
                expected: tx.result_revision,
                actual: doc.revision,
            });
        }
        for op in &tx.inverse_ops {
            op.apply(doc)?;
        }
        doc.revision = tx.base_revision;
        self.redo_stack.push(tx.clone());
        Ok(Some(tx))
    }

    /// Redoes the most recently undone transaction after checking its expected base revision.
    pub fn redo(&mut self, doc: &mut ProjectDocument) -> Result<Option<Transaction>, ToolError> {
        let Some(tx) = self.redo_stack.pop() else {
            return Ok(None);
        };
        if doc.revision != tx.base_revision {
            self.redo_stack.push(tx.clone());
            return Err(ToolError::RevisionConflict {
                expected: tx.base_revision,
                actual: doc.revision,
            });
        }
        for op in &tx.ops {
            op.apply(doc)?;
        }
        doc.revision = tx.result_revision;
        self.undo_stack.push(tx.clone());
        Ok(Some(tx))
    }

    /// Number of undoable transactions.
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    /// Number of redoable transactions.
    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }
}

const JOURNAL_MAGIC: &[u8; 4] = b"RGJN";

/// Crash-safe append-only autosave journal (`docs/logic/11.3`).
///
/// Tracks `unsaved` state when storage quota fails, compacts into verified snapshots before
/// retiring old entries, and replays only contiguous CRC-valid entries on recovery.
#[derive(Debug, Clone)]
pub struct AutosaveJournal {
    project_key: String,
    journal_buf: Vec<u8>,
    entries_since_snapshot: usize,
    compact_every: usize,
    /// `true` when recent edits live only in memory (e.g., quota exhausted).
    pub unsaved: bool,
    /// Number of confirmed durable transactions.
    pub durable_tx_count: u64,
}

impl AutosaveJournal {
    /// Creates an autosave journal under `MountKind::EditableProjects`.
    pub fn new(project_key: impl Into<String>, compact_every: usize) -> Result<Self, ToolError> {
        let key = project_key.into();
        let _ = MountPath::new(
            MountKind::EditableProjects,
            &format!("{key}/snapshot.rgpr"),
            4,
        )?;
        Ok(Self {
            project_key: key,
            journal_buf: Vec::new(),
            entries_since_snapshot: 0,
            compact_every: compact_every.max(1),
            unsaved: false,
            durable_tx_count: 0,
        })
    }

    fn snapshot_path(&self) -> MountPath {
        MountPath::new(
            MountKind::EditableProjects,
            &format!("{}/snapshot.rgpr", self.project_key),
            4,
        )
        .unwrap()
    }

    fn snapshot_backup_path(&self) -> MountPath {
        MountPath::new(
            MountKind::EditableProjects,
            &format!("{}/snapshot.backup.rgpr", self.project_key),
            4,
        )
        .unwrap()
    }

    fn journal_path(&self) -> MountPath {
        MountPath::new(
            MountKind::EditableProjects,
            &format!("{}/journal.rgjn", self.project_key),
            4,
        )
        .unwrap()
    }

    /// Persists a verified snapshot, retaining the previous snapshot during compaction.
    pub fn write_snapshot<S: StorageBackend>(
        &mut self,
        storage: &mut S,
        doc: &ProjectDocument,
    ) -> Result<(), ToolError> {
        let snapshot = self.snapshot_path();
        let encoded = doc.encode();
        let _ = ProjectDocument::decode(&encoded)?;

        match storage.read(&snapshot) {
            Ok(previous) if ProjectDocument::decode(&previous).is_ok() => {
                Self::write_verified(storage, &self.snapshot_backup_path(), &previous)?;
            }
            Ok(_) | Err(InfraError::Missing(_)) => {}
            Err(error) => return Err(error.into()),
        }
        Self::write_verified(storage, &snapshot, &encoded)?;

        self.journal_buf.clear();
        self.entries_since_snapshot = 0;
        self.unsaved = false;
        storage.write(&self.journal_path(), &[])?;
        let _ = storage.remove(&self.snapshot_backup_path());
        Ok(())
    }

    fn write_verified<S: StorageBackend>(
        storage: &mut S,
        path: &MountPath,
        bytes: &[u8],
    ) -> Result<(), ToolError> {
        storage.write(path, bytes)?;
        if storage.read(path)? != bytes {
            return Err(
                InfraError::Integrity("autosave write did not survive read-back".into()).into(),
            );
        }
        Ok(())
    }

    /// Appends one length-checked, CRC-32-protected journal entry.
    /// Acknowledges durability ONLY after `storage.write` succeeds; otherwise marks `unsaved = true`.
    pub fn append_tx<S: StorageBackend>(
        &mut self,
        storage: &mut S,
        tx: &Transaction,
        current_doc: &ProjectDocument,
    ) -> Result<(), ToolError> {
        let mut payload = Vec::new();
        payload.extend_from_slice(&tx.tx_id.to_le_bytes());
        payload.extend_from_slice(&tx.base_revision.to_le_bytes());
        payload.extend_from_slice(&tx.result_revision.to_le_bytes());
        payload.extend_from_slice(&(tx.ops.len() as u32).to_le_bytes());
        for op in &tx.ops {
            op.encode(&mut payload);
        }
        let mut record = Vec::with_capacity(4 + 4 + 4 + payload.len());
        record.extend_from_slice(JOURNAL_MAGIC);
        record.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        record.extend_from_slice(&crc32(&payload).to_le_bytes());
        record.extend_from_slice(&payload);

        // A retry after failed compaction must not append the durable transaction twice.
        if !self.journal_buf.ends_with(&record) {
            let mut candidate = self.journal_buf.clone();
            candidate.extend_from_slice(&record);
            if let Err(error) = Self::write_verified(storage, &self.journal_path(), &candidate) {
                self.unsaved = true;
                return Err(error);
            }
            self.journal_buf = candidate;
            self.entries_since_snapshot += 1;
            self.durable_tx_count += 1;
            self.unsaved = false;
        }

        if self.entries_since_snapshot >= self.compact_every {
            self.write_snapshot(storage, current_doc)?;
        }
        Ok(())
    }

    /// Recovers after process death: loads last valid snapshot, replays contiguous CRC-valid
    /// entries matching expected revision, stops at the first torn/corrupt entry, and preserves
    /// the original journal untouched (`docs/logic/11.3`).
    pub fn recover<S: StorageBackend>(
        &mut self,
        storage: &S,
    ) -> Result<(ProjectDocument, usize, bool), ToolError> {
        let read_snapshot = |path: MountPath| -> Result<ProjectDocument, ToolError> {
            ProjectDocument::decode(&storage.read(&path)?)
        };
        let mut doc = read_snapshot(self.snapshot_path()).or_else(|primary_error| {
            read_snapshot(self.snapshot_backup_path()).map_err(|_| primary_error)
        })?;
        let journal = storage.read(&self.journal_path()).unwrap_or_default();

        let mut cursor = 0usize;
        let mut replayed = 0usize;
        let mut had_torn_tail = false;

        while cursor < journal.len() {
            if journal.len() - cursor < 12 || &journal[cursor..cursor + 4] != JOURNAL_MAGIC {
                had_torn_tail = true;
                break;
            }
            let len =
                u32::from_le_bytes(journal[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
            let expected_crc =
                u32::from_le_bytes(journal[cursor + 8..cursor + 12].try_into().unwrap());
            let Some(end) = cursor.checked_add(12).and_then(|s| s.checked_add(len)) else {
                had_torn_tail = true;
                break;
            };
            if end > journal.len() {
                had_torn_tail = true;
                break;
            }
            let payload = &journal[cursor + 12..end];
            if crc32(payload) != expected_crc {
                had_torn_tail = true;
                break;
            }
            let mut pc = 0usize;
            if payload.len() < 28 {
                had_torn_tail = true;
                break;
            }
            let _tx_id = u64::from_le_bytes(payload[pc..pc + 8].try_into().unwrap());
            pc += 8;
            let base_rev = u64::from_le_bytes(payload[pc..pc + 8].try_into().unwrap());
            pc += 8;
            let res_rev = u64::from_le_bytes(payload[pc..pc + 8].try_into().unwrap());
            pc += 8;
            let op_count = u32::from_le_bytes(payload[pc..pc + 4].try_into().unwrap()) as usize;
            pc += 4;
            if base_rev != doc.revision {
                had_torn_tail = true;
                break;
            }
            let mut parsed_ops = Vec::with_capacity(op_count);
            let mut ok = true;
            for _ in 0..op_count {
                match EditOp::decode(payload, &mut pc) {
                    Ok(op) => parsed_ops.push(op),
                    Err(_) => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok || pc != payload.len() {
                had_torn_tail = true;
                break;
            }
            let mut next_doc = doc.clone();
            if parsed_ops.iter().any(|op| op.apply(&mut next_doc).is_err()) {
                had_torn_tail = true;
                break;
            }
            next_doc.revision = res_rev;
            doc = next_doc;
            replayed += 1;
            cursor = end;
        }

        self.journal_buf = journal[..cursor].to_vec();
        self.entries_since_snapshot = replayed;
        self.unsaved = false;
        Ok((doc, replayed, had_torn_tail))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use rg_infra::platform::TargetPlatform;
    use rg_infra::vfs::MemoryStorageBackend;

    #[test]
    fn undo_redo_divergent_clear_and_torn_journal_recovery() {
        let mut storage = MemoryStorageBackend::new(64 * 1024);
        let mut doc = ProjectDocument::new("p", "entry", TargetPlatform::AndroidArm64);
        let mut stack = TransactionStack::default();
        let mut journal = AutosaveJournal::new("proj1", 10).unwrap();
        journal.write_snapshot(&mut storage, &doc).unwrap();

        let tx1 = stack
            .apply(
                &mut doc,
                0,
                "add wall",
                vec![EditOp::UpsertObject {
                    id: ObjectId(1),
                    object: ProjectObject::new(ObjectId(1), "wall", Vec3::ZERO),
                }],
            )
            .unwrap();
        journal.append_tx(&mut storage, &tx1, &doc).unwrap();

        let tx2 = stack
            .apply(
                &mut doc,
                1,
                "set score",
                vec![EditOp::SetSetting {
                    key: "score_limit".into(),
                    value: FieldValue::Int(20),
                }],
            )
            .unwrap();
        journal.append_tx(&mut storage, &tx2, &doc).unwrap();

        // Simulate torn extra bytes written during process death!
        let jp = MountPath::new(MountKind::EditableProjects, "proj1/journal.rgjn", 4).unwrap();
        let mut raw = storage.read(&jp).unwrap();
        raw.extend_from_slice(b"RGJN\x20\x00\x00\x00truncated");
        storage.write(&jp, &raw).unwrap();

        let (recovered, replayed, had_torn) = journal.recover(&storage).unwrap();
        assert!(had_torn);
        assert_eq!(replayed, 2);
        assert_eq!(recovered.revision, 2);
        assert_eq!(recovered.gameplay_hash(), doc.gameplay_hash());

        // Undo -> Redo -> Divergent edit clears redo.
        stack.undo(&mut doc).unwrap();
        assert_eq!(stack.redo_len(), 1);
        stack
            .apply(
                &mut doc,
                1,
                "diverge",
                vec![EditOp::SetSetting {
                    key: "k".into(),
                    value: FieldValue::Bool(true),
                }],
            )
            .unwrap();
        assert_eq!(stack.redo_len(), 0);
    }
}
