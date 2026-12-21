//! Pre-filtered replication, public occurrence allocation after filtering, quantized
//! cell-offset deltas, reliable tombstones, and bandwidth budget accounting (`docs/logic/09.2`, `09.3`).

use crate::NetError;
use rg_core::{
    AudiencePolicy, DisclosureLevel, DisclosureOracle, EntityId, GrantRevision, SeatId, TeamId,
};
use rg_infra::math::QuantizedCellPos;
use std::collections::BTreeMap;

/// Default client upload payload budget (`8 KiB/s` ≈ `273 B/packet` at `30 Hz`).
pub const DEFAULT_UP_BYTES_PER_SEC: u64 = 8 * 1024;
/// Default client download payload budget (`25 KiB/s` ≈ `1,280 B/snapshot` at `20 Hz`).
pub const DEFAULT_DOWN_BYTES_PER_SEC: u64 = 25 * 1024;

/// Authoritative entity record prior to recipient authorization.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplicatedSource {
    /// Network entity ID.
    pub id: EntityId,
    /// Owning team, if any.
    pub team: Option<TeamId>,
    /// Owning seat, if any.
    pub owner_seat: Option<SeatId>,
    /// Explicit audience restriction.
    pub audience: AudiencePolicy,
    /// Authoritative world position in meters.
    pub position: glam::Vec3,
    /// Discontinuous teleport / spawn revision.
    pub spawn_gen: u32,
}

/// Authorized quantized entity record placed into a recipient snapshot (`09.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedEntityState {
    /// Entity ID.
    pub id: EntityId,
    /// Spawn generation.
    pub spawn_gen: u32,
    /// Quantized cell + local millimeter offset.
    pub pos: QuantizedCellPos,
    /// Disclosure grant revision authorizing this record.
    pub grant_revision: GrantRevision,
}

/// Reliable or snapshot delta message tagged with revision and public occurrence (`09.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplicationOp {
    /// Create or update an authorized entity.
    Upsert(AuthorizedEntityState),
    /// Reliable tombstone that cannot be superseded by older updates or revocations.
    Tombstone {
        /// Revoked/removed entity ID.
        id: EntityId,
        /// Grant revision of the revocation.
        grant_revision: GrantRevision,
    },
}

/// One recipient-filtered delta batch with post-filter public occurrence numbering (`09.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredDelta {
    /// Session epoch.
    pub epoch: u64,
    /// Snapshot tick.
    pub tick: u64,
    /// Public occurrence counter incremented strictly AFTER authorization (zero secret-gap leak!).
    pub public_occurrence: u64,
    /// Filtered replication operations.
    pub ops: Vec<ReplicationOp>,
}

/// Per-recipient replication state enforcing pre-filtering, tombstones, and public occurrence counters.
#[derive(Debug, Default)]
pub struct RecipientReplicator {
    epoch: u64,
    recipient_seat: SeatId,
    recipient_team: Option<TeamId>,
    public_occurrence: u64,
    last_sent: BTreeMap<EntityId, AuthorizedEntityState>,
    tombstones: BTreeMap<EntityId, GrantRevision>,
}

impl RecipientReplicator {
    /// Initializes a replicator scoped to one recipient `(epoch, seat, team)`.
    pub fn new(epoch: u64, recipient_seat: SeatId, recipient_team: Option<TeamId>) -> Self {
        Self {
            epoch,
            recipient_seat,
            recipient_team,
            public_occurrence: 0,
            last_sent: BTreeMap::new(),
            tombstones: BTreeMap::new(),
        }
    }

    /// Clears history on epoch or audience change (`09.3`).
    pub fn reset_for_epoch(&mut self, epoch: u64, team: Option<TeamId>) {
        if self.epoch != epoch {
            self.public_occurrence = 0;
        }
        self.epoch = epoch;
        self.recipient_team = team;
        self.last_sent.clear();
        self.tombstones.clear();
    }

    /// Explicitly revokes an entity even if the client never acknowledged its creation (`09.3`).
    pub fn revoke(&mut self, id: EntityId, revision: GrantRevision) -> ReplicationOp {
        let cur = self.tombstones.entry(id).or_insert(revision);
        if revision.0 > cur.0 {
            *cur = revision;
        }
        if self
            .last_sent
            .get(&id)
            .is_some_and(|entry| entry.grant_revision <= *cur)
        {
            self.last_sent.remove(&id);
        }
        ReplicationOp::Tombstone {
            id,
            grant_revision: *cur,
        }
    }

    /// Builds a recipient-filtered delta **before** differencing or numbering (`09.3`).
    /// Hidden changes produce ZERO ops and do NOT bump `public_occurrence`.
    pub fn build_delta<O: DisclosureOracle>(
        &mut self,
        tick: u64,
        sources: &[ReplicatedSource],
        oracle: &O,
    ) -> Result<Option<FilteredDelta>, NetError> {
        let mut authorized: BTreeMap<EntityId, AuthorizedEntityState> = BTreeMap::new();
        let mut revoked_revisions = BTreeMap::new();
        for src in sources {
            let dec = oracle.authorize(
                src.team,
                src.owner_seat,
                src.audience,
                src.position,
                None,
                self.recipient_seat,
                self.recipient_team,
            );
            if let DisclosureLevel::Exact { position } = dec.level {
                // Respect tombstones: older or equal grant revisions cannot resurrect a revoked item!
                if self
                    .tombstones
                    .get(&src.id)
                    .is_some_and(|&rev| dec.grant_revision.0 <= rev.0)
                {
                    continue;
                }
                let qpos = QuantizedCellPos::from_meters(
                    position,
                    QuantizedCellPos::DEFAULT_CELL_SIZE_MM,
                )?;
                authorized.insert(
                    src.id,
                    AuthorizedEntityState {
                        id: src.id,
                        spawn_gen: src.spawn_gen,
                        pos: qpos,
                        grant_revision: dec.grant_revision,
                    },
                );
            } else if self.last_sent.contains_key(&src.id) {
                revoked_revisions.insert(src.id, dec.grant_revision);
            }
        }

        let mut ops = Vec::new();
        // Removals for previously sent items no longer authorized.
        let removed: Vec<EntityId> = self
            .last_sent
            .keys()
            .filter(|id| !authorized.contains_key(id))
            .copied()
            .collect();
        for id in removed {
            let next_revision =
                GrantRevision(self.last_sent[&id].grant_revision.0.saturating_add(1));
            let rev = revoked_revisions
                .get(&id)
                .copied()
                .unwrap_or(next_revision)
                .max(next_revision);
            ops.push(self.revoke(id, rev));
        }

        // Creations and changed quantized fields.
        for (&id, state) in &authorized {
            if self.last_sent.get(&id) != Some(state) {
                ops.push(ReplicationOp::Upsert(state.clone()));
            }
        }

        self.last_sent = authorized;
        if ops.is_empty() {
            return Ok(None);
        }
        self.public_occurrence = self.public_occurrence.saturating_add(1);
        Ok(Some(FilteredDelta {
            epoch: self.epoch,
            tick,
            public_occurrence: self.public_occurrence,
            ops,
        }))
    }
}

/// Checks whether a client-side update is legal against tombstones (`09.3`, `09.5`).
pub fn apply_op_with_tombstones(
    state: &mut BTreeMap<EntityId, AuthorizedEntityState>,
    tombstones: &mut BTreeMap<EntityId, GrantRevision>,
    op: ReplicationOp,
) -> bool {
    match op {
        ReplicationOp::Tombstone { id, grant_revision } => {
            if state
                .get(&id)
                .is_some_and(|entity| entity.grant_revision > grant_revision)
            {
                return false;
            }
            let prev = tombstones.entry(id).or_insert(grant_revision);
            if grant_revision.0 >= prev.0 {
                *prev = grant_revision;
                state.remove(&id);
                return true;
            }
            false
        }
        ReplicationOp::Upsert(entity) => {
            if tombstones
                .get(&entity.id)
                .is_some_and(|&rev| entity.grant_revision.0 <= rev.0)
                || state.get(&entity.id).is_some_and(|prior| {
                    entity.grant_revision < prior.grant_revision
                        || entity.spawn_gen < prior.spawn_gen
                })
            {
                return false; // Reordered reveal behind revoke ignored!
            }
            state.insert(entity.id, entity);
            true
        }
    }
}

/// Per-client token-bucket bandwidth accounting (`09.2`).
#[derive(Debug, Clone)]
pub struct BandwidthBudget {
    /// Allowed average bytes per second.
    pub bytes_per_sec: u64,
    /// Bytes sent inside the current 1-second window.
    pub window_bytes: u64,
}

impl BandwidthBudget {
    /// Creates a budgeter enforcing `bytes_per_sec` (`8 KiB/s` up, `25 KiB/s` down).
    pub const fn new(bytes_per_sec: u64) -> Self {
        Self {
            bytes_per_sec,
            window_bytes: 0,
        }
    }

    /// Charges `bytes`, returning `Err` if exceeding budget (shed optional deltas first).
    pub fn try_send(&mut self, bytes: u64) -> Result<(), NetError> {
        if self.window_bytes.saturating_add(bytes) > self.bytes_per_sec {
            return Err(NetError::BudgetExceeded);
        }
        self.window_bytes += bytes;
        Ok(())
    }

    /// Resets window counter at second boundary.
    pub fn reset_window(&mut self) {
        self.window_bytes = 0;
    }
}
