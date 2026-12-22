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
    /// Same-epoch updates preserve active tombstones so prior revocations are never forgotten.
    pub fn reset_for_epoch(&mut self, epoch: u64, team: Option<TeamId>) {
        if self.epoch != epoch {
            self.public_occurrence = 0;
            self.tombstones.clear();
        }
        self.epoch = epoch;
        self.recipient_team = team;
        self.last_sent.clear();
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
            let prior_rev = self.last_sent[&id].grant_revision;
            let rev = revoked_revisions
                .get(&id)
                .copied()
                .filter(|r| r.0 >= prior_rev.0)
                .unwrap_or(prior_rev);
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

/// Bit-level writer for compact quantized delta snapshots (`09.3`).
#[derive(Debug, Default, Clone)]
pub struct BitWriter {
    bytes: Vec<u8>,
    bit_pos: u8,
}

impl BitWriter {
    /// Writes the lowest `bits` (`1..=32`) of `value` LSB-first.
    pub fn write_bits(&mut self, value: u32, bits: u8) {
        let mut remaining = bits.min(32);
        let mut v = value;
        while remaining > 0 {
            if self.bit_pos == 0 {
                self.bytes.push(0);
            }
            let space = 8 - self.bit_pos;
            let take = remaining.min(space);
            let mask = (1u32 << take) - 1;
            let chunk = (v & mask) as u8;
            let last = self.bytes.last_mut().unwrap();
            *last |= chunk << self.bit_pos;
            v >>= take;
            self.bit_pos += take;
            if self.bit_pos == 8 {
                self.bit_pos = 0;
            }
            remaining -= take;
        }
    }

    /// Consumes the writer and returns the packed byte buffer.
    pub fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// Bit-level reader paired with [`BitWriter`].
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    bytes: &'a [u8],
    byte_idx: usize,
    bit_pos: u8,
}

impl<'a> BitReader<'a> {
    /// Wraps a packed byte buffer for LSB-first decoding.
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            byte_idx: 0,
            bit_pos: 0,
        }
    }

    /// Reads `bits` (`1..=32`), returning `None` if truncated.
    pub fn read_bits(&mut self, bits: u8) -> Option<u32> {
        let mut remaining = bits.min(32);
        let mut out = 0u32;
        let mut shift = 0u8;
        while remaining > 0 {
            let byte = *self.bytes.get(self.byte_idx)?;
            let avail = 8 - self.bit_pos;
            let take = remaining.min(avail);
            let mask = ((1u16 << take) - 1) as u8;
            let chunk = (byte >> self.bit_pos) & mask;
            out |= u32::from(chunk) << shift;
            shift += take;
            self.bit_pos += take;
            if self.bit_pos == 8 {
                self.bit_pos = 0;
                self.byte_idx += 1;
            }
            remaining -= take;
        }
        Some(out)
    }
}

/// Packs a unit quaternion into 32 bits using smallest-three encoding
/// (2-bit largest-component index + 3 × 10-bit signed components in `[-1/√2, 1/√2]`).
pub fn pack_smallest_three_quat(q: glam::Quat) -> u32 {
    let n = if q.is_finite() && q.length_squared() > 1e-12 {
        q.normalize()
    } else {
        glam::Quat::IDENTITY
    };
    let comps = [n.x, n.y, n.z, n.w];
    let mut largest = 0usize;
    let mut max_abs = comps[0].abs();
    for (i, &c) in comps.iter().enumerate().skip(1) {
        if c.abs() > max_abs {
            max_abs = c.abs();
            largest = i;
        }
    }
    let sign = if comps[largest] < 0.0 {
        -1.0_f32
    } else {
        1.0_f32
    };
    let inv_max = core::f32::consts::SQRT_2; // 1 / (1/sqrt(2))
    let mut packed = (largest as u32) << 30;
    let mut shift = 20u32;
    for (i, &c) in comps.iter().enumerate() {
        if i == largest {
            continue;
        }
        let norm = (c * sign * inv_max).clamp(-1.0, 1.0);
        let q10 = ((norm * 0.5 + 0.5) * 1023.0).round().clamp(0.0, 1023.0) as u32;
        packed |= q10 << shift;
        shift = shift.saturating_sub(10);
    }
    packed
}

/// Unpacks a 32-bit smallest-three quaternion produced by [`pack_smallest_three_quat`].
pub fn unpack_smallest_three_quat(packed: u32) -> glam::Quat {
    let largest = ((packed >> 30) & 0x3) as usize;
    let mut comps = [0.0_f32; 4];
    let mut sum_sq = 0.0_f32;
    let mut shift = 20u32;
    for (i, slot) in comps.iter_mut().enumerate() {
        if i == largest {
            continue;
        }
        let q10 = ((packed >> shift) & 0x3ff) as f32;
        let v = ((q10 / 1023.0) * 2.0 - 1.0) * core::f32::consts::FRAC_1_SQRT_2;
        *slot = v;
        sum_sq += v * v;
        shift = shift.saturating_sub(10);
    }
    comps[largest] = (1.0 - sum_sq).max(0.0).sqrt();
    glam::Quat::from_array(comps).normalize()
}

/// Unreal Iris-style priority/relevance accumulator scheduler executed strictly
/// **after** disclosure filtering (`09.3`), preventing hidden entities from affecting priority.
#[derive(Debug, Default, Clone)]
pub struct ReplicationScheduler {
    accumulated: BTreeMap<EntityId, f32>,
}

impl ReplicationScheduler {
    /// Accumulates `base_priority * relevance * dt_sec` for already-authorized entities,
    /// pruning entries no longer authorized and returning up to `budget_count` highest-priority
    /// IDs (deterministic tie-break by `EntityId`).
    pub fn select_batch(
        &mut self,
        authorized: &[(EntityId, f32, f32)],
        dt_sec: f32,
        budget_count: usize,
    ) -> Vec<EntityId> {
        let dt = if dt_sec.is_finite() {
            dt_sec.max(0.0)
        } else {
            0.0
        };
        let live: std::collections::BTreeSet<EntityId> =
            authorized.iter().map(|&(id, _, _)| id).collect();
        self.accumulated.retain(|id, _| live.contains(id));

        let mut ranked: Vec<(EntityId, f32)> = Vec::with_capacity(authorized.len());
        for &(id, base_prio, relevance) in authorized {
            let bp = if base_prio.is_finite() {
                base_prio.max(0.0)
            } else {
                0.0
            };
            let rel = if relevance.is_finite() {
                relevance.max(0.0)
            } else {
                0.0
            };
            let gain = bp * rel * dt;
            let acc = self.accumulated.entry(id).or_insert(0.0);
            *acc += gain;
            ranked.push((id, *acc));
        }
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(budget_count);
        for &(id, _) in &ranked {
            self.accumulated.insert(id, 0.0);
        }
        ranked.into_iter().map(|(id, _)| id).collect()
    }
}

/// Continuous token-bucket egress bandwidth pacer preventing bursty replication packets from saturating links.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeakyBucketPacer {
    bytes_per_sec: f64,
    burst_bytes: f64,
    tokens: f64,
}

impl LeakyBucketPacer {
    /// Creates a token bucket with sustained `bytes_per_sec` rate and `burst_bytes` ceiling.
    pub fn new(bytes_per_sec: f64, burst_bytes: f64) -> Self {
        let rate = if bytes_per_sec.is_finite() {
            bytes_per_sec.max(0.0)
        } else {
            0.0
        };
        let burst = if burst_bytes.is_finite() {
            burst_bytes.max(0.0)
        } else {
            0.0
        };
        Self {
            bytes_per_sec: rate,
            burst_bytes: burst,
            tokens: burst,
        }
    }

    /// Refills tokens for elapsed `dt_sec`.
    pub fn refill(&mut self, dt_sec: f64) {
        if dt_sec.is_finite() && dt_sec > 0.0 {
            self.tokens = (self.tokens + self.bytes_per_sec * dt_sec).min(self.burst_bytes);
        }
    }

    /// Consumes `bytes` if available, returning `true` when permitted to send.
    pub fn try_consume(&mut self, bytes: usize) -> bool {
        let cost = bytes as f64;
        if cost <= self.tokens {
            self.tokens -= cost;
            true
        } else {
            false
        }
    }

    /// Current available token budget in bytes.
    pub fn available_bytes(&self) -> f64 {
        self.tokens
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
