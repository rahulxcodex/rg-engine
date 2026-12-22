//! Party versioning, intact-party matchmaking backtracking, admission verification,
//! chunked baseline transfer, and 30-second seat reservation (`docs/logic/09.1`, `09.2`, `09.5`).

use crate::NetError;
use rg_core::{ConnectionGen, EngineVersions, SeatId};
use rg_infra::hash::{Sha256Digest, sha256};
use std::collections::{BTreeMap, BTreeSet};

/// Party record evaluated atomically by intact-party matchmaking (`09.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Party {
    /// Stable party identifier.
    pub id: u64,
    /// Member IDs in join order (earliest eligible inherits leadership).
    pub members: Vec<u64>,
    /// Queue wait age in seconds (older favored on tie).
    pub wait_sec: u32,
    /// Average party skill rating.
    pub skill: i32,
    /// Acceptable region IDs.
    pub regions: BTreeSet<String>,
    /// Exact protocol version.
    pub protocol: u32,
    /// Exact content manifest version.
    pub manifest_version: u64,
    /// Whether all members are ready (any roster/settings edit clears readiness).
    pub ready: bool,
}

impl Party {
    /// Removes a departing member, clears readiness, and transfers leadership to the earliest
    /// joined remaining member (`09.1`).
    pub fn remove_member(&mut self, member_id: u64) -> Option<u64> {
        self.members.retain(|&m| m != member_id);
        self.ready = false;
        self.members.first().copied()
    }
}

/// Matched two-team assignment containing intact parties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchAssignment {
    /// Party IDs on team A.
    pub team_a: Vec<u64>,
    /// Party IDs on team B.
    pub team_b: Vec<u64>,
    /// Absolute skill gap between teams.
    pub skill_gap: u32,
}

/// Finds an intact-party match of `team_size` vs `team_size` including `parties[0]` (the oldest
/// eligible party), minimizing team skill gap while pruning overflows and symmetric swaps (`09.1`).
///
/// Verifies: 3+1 vs 2+2 succeeds; 3+3+2 cannot fill two teams of 4 intact.
pub fn matchmake_intact_parties(
    parties: &[Party],
    team_size: usize,
    max_skill_gap: u32,
) -> Option<MatchAssignment> {
    if parties.is_empty() || team_size == 0 {
        return None;
    }
    let anchor = &parties[0];
    if !anchor.ready || anchor.members.is_empty() || anchor.members.len() > team_size {
        return None;
    }
    let mut compat: Vec<&Party> = parties
        .iter()
        .filter(|p| {
            p.ready
                && p.protocol == anchor.protocol
                && p.manifest_version == anchor.manifest_version
                && !p.members.is_empty()
                && p.members.len() <= team_size
                && !p.regions.is_disjoint(&anchor.regions)
        })
        .collect();
    if compat.is_empty() || compat[0].id != anchor.id {
        return None;
    }
    // Place anchor first; sort remaining largest-first for pruning.
    let first = compat.remove(0);
    compat.sort_by(|a, b| b.members.len().cmp(&a.members.len()).then(a.id.cmp(&b.id)));
    compat.insert(0, first);

    let mut party_ids = BTreeSet::new();
    let mut member_ids = BTreeSet::new();
    if compat.iter().any(|party| {
        !party_ids.insert(party.id) || party.members.iter().any(|id| !member_ids.insert(*id))
    }) {
        return None;
    }

    const MAX_SEARCH_NODES: usize = 50_000;
    let mut nodes_visited = 0usize;
    let mut best_wait: u64 = 0;

    #[allow(clippy::too_many_arguments)]
    fn backtrack(
        idx: usize,
        compat: &[&Party],
        suffix_seats: &[usize],
        team_size: usize,
        max_skill_gap: u32,
        sa: usize,
        sb: usize,
        sk_a: i128,
        sk_b: i128,
        wait_sum: u64,
        ta: &mut Vec<u64>,
        tb: &mut Vec<u64>,
        best: &mut Option<MatchAssignment>,
        best_wait: &mut u64,
        nodes_visited: &mut usize,
    ) {
        if *nodes_visited >= MAX_SEARCH_NODES {
            return;
        }
        *nodes_visited += 1;
        let rem_needed = (team_size - sa).saturating_add(team_size - sb);
        if rem_needed == 0 {
            if let Ok(gap) = u32::try_from(sk_a.abs_diff(sk_b))
                && gap <= max_skill_gap
                && best
                    .as_ref()
                    .is_none_or(|b| gap < b.skill_gap || (gap == b.skill_gap && wait_sum > *best_wait))
            {
                *best_wait = wait_sum;
                *best = Some(MatchAssignment {
                    team_a: ta.clone(),
                    team_b: tb.clone(),
                    skill_gap: gap,
                });
            }
            return;
        }
        if idx >= compat.len() || suffix_seats[idx] < rem_needed {
            return;
        }
        let p = compat[idx];
        let n = p.members.len();
        let next_wait = wait_sum.saturating_add(u64::from(p.wait_sec));
        if n <= team_size - sa {
            ta.push(p.id);
            backtrack(
                idx + 1,
                compat,
                suffix_seats,
                team_size,
                max_skill_gap,
                sa + n,
                sb,
                sk_a + i128::from(p.skill) * n as i128,
                sk_b,
                next_wait,
                ta,
                tb,
                best,
                best_wait,
                nodes_visited,
            );
            ta.pop();
        }
        if n <= team_size - sb {
            tb.push(p.id);
            backtrack(
                idx + 1,
                compat,
                suffix_seats,
                team_size,
                max_skill_gap,
                sa,
                sb + n,
                sk_a,
                sk_b + i128::from(p.skill) * n as i128,
                next_wait,
                ta,
                tb,
                best,
                best_wait,
                nodes_visited,
            );
            tb.pop();
        }
        // Option to skip party.
        backtrack(
            idx + 1,
            compat,
            suffix_seats,
            team_size,
            max_skill_gap,
            sa,
            sb,
            sk_a,
            sk_b,
            wait_sum,
            ta,
            tb,
            best,
            best_wait,
            nodes_visited,
        );
    }

    let mut best = None;
    let sa = first.members.len();
    let sk_a = i128::from(first.skill) * sa as i128;
    let base_wait = u64::from(first.wait_sec);
    for region in &anchor.regions {
        let regional: Vec<_> = compat
            .iter()
            .copied()
            .filter(|p| p.regions.contains(region))
            .collect();
        let mut suffix_seats = vec![0usize; regional.len() + 1];
        for i in (0..regional.len()).rev() {
            suffix_seats[i] = suffix_seats[i + 1].saturating_add(regional[i].members.len());
        }
        backtrack(
            1,
            &regional,
            &suffix_seats,
            team_size,
            max_skill_gap,
            sa,
            0,
            sk_a,
            0,
            base_wait,
            &mut vec![first.id],
            &mut Vec::new(),
            &mut best,
            &mut best_wait,
            &mut nodes_visited,
        );
        if best.as_ref().is_some_and(|result| result.skill_gap == 0) {
            break;
        }
    }
    best
}

/// Short-lived admission ticket checked before entering a match host (`09.2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionTicket {
    /// Intended server ID.
    pub server_id: String,
    /// Assigned seat.
    pub seat: SeatId,
    /// Expiration timestamp in seconds.
    pub expires_at_sec: u64,
    /// Protocol version.
    pub protocol: u32,
    /// Gameplay hash pinned for this session.
    pub gameplay_hash: Sha256Digest,
    /// Content manifest version.
    pub manifest_version: u64,
    /// Client connection generation.
    pub connection_gen: ConnectionGen,
}

/// Validates an admission ticket against host expectations (`09.2`).
pub fn validate_admission_ticket(
    ticket: &AdmissionTicket,
    server_id: &str,
    now_sec: u64,
    versions: &EngineVersions,
    gameplay_hash: Sha256Digest,
    manifest_version: u64,
) -> Result<(), NetError> {
    if ticket.server_id != server_id {
        return Err(NetError::AdmissionRejected(
            "ticket issued for a different server".into(),
        ));
    }
    if now_sec >= ticket.expires_at_sec {
        return Err(NetError::AdmissionRejected("ticket expired".into()));
    }
    if ticket.protocol != versions.protocol {
        return Err(NetError::AdmissionRejected(
            "protocol version mismatch".into(),
        ));
    }
    if ticket.gameplay_hash != gameplay_hash {
        return Err(NetError::AdmissionRejected("gameplay hash mismatch".into()));
    }
    if ticket.manifest_version != manifest_version {
        return Err(NetError::AdmissionRejected(
            "content manifest mismatch".into(),
        ));
    }
    Ok(())
}

/// Validates an [`AdmissionTicket`] together with a constant-time HMAC-SHA256 signature tag (`09.2`).
#[allow(clippy::too_many_arguments)]
pub fn verify_admission_ticket_hmac(
    ticket: &AdmissionTicket,
    signature: &[u8],
    secret: &[u8],
    server_id: &str,
    now_sec: u64,
    versions: &EngineVersions,
    gameplay_hash: Sha256Digest,
    manifest_version: u64,
) -> Result<(), NetError> {
    let mut payload = Vec::with_capacity(64 + ticket.server_id.len());
    payload.extend_from_slice(&(ticket.server_id.len() as u32).to_le_bytes());
    payload.extend_from_slice(ticket.server_id.as_bytes());
    payload.extend_from_slice(&ticket.seat.0.to_le_bytes());
    payload.extend_from_slice(&ticket.expires_at_sec.to_le_bytes());
    payload.extend_from_slice(&ticket.protocol.to_le_bytes());
    payload.extend_from_slice(ticket.gameplay_hash.as_bytes());
    payload.extend_from_slice(&ticket.manifest_version.to_le_bytes());
    payload.extend_from_slice(&ticket.connection_gen.0.to_le_bytes());
    let expected = rg_infra::hash::hmac_sha256(secret, &payload);
    if !rg_infra::hash::constant_time_eq(expected.as_bytes(), signature) {
        return Err(NetError::AdmissionRejected(
            "invalid admission ticket signature".into(),
        ));
    }
    validate_admission_ticket(
        ticket,
        server_id,
        now_sec,
        versions,
        gameplay_hash,
        manifest_version,
    )
}

/// Reliable chunk of a filtered initial baseline (`09.2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineChunk {
    /// Unique baseline ID.
    pub baseline_id: u64,
    /// Session epoch.
    pub epoch: u64,
    /// Snapshot tick.
    pub tick: u64,
    /// Zero-based chunk index.
    pub index: u16,
    /// Total chunk count.
    pub total: u16,
    /// Expected SHA-256 over the full reassembled payload.
    pub full_sha256: Sha256Digest,
    /// Chunk bytes.
    pub bytes: Vec<u8>,
}

/// Splits a filtered baseline payload into bounded reliable chunks (`09.2`).
pub fn split_baseline(
    baseline_id: u64,
    epoch: u64,
    tick: u64,
    payload: &[u8],
    max_chunk_bytes: usize,
) -> Result<Vec<BaselineChunk>, NetError> {
    if max_chunk_bytes == 0 {
        return Err(NetError::Invalid("baseline chunk size must be positive"));
    }
    let chunk_size = max_chunk_bytes;
    let total = u16::try_from(payload.len().div_ceil(chunk_size).max(1))
        .map_err(|_| NetError::Invalid("baseline exceeds chunk count limit"))?;
    let full_sha256 = sha256(payload);
    let chunks: Vec<&[u8]> = if payload.is_empty() {
        vec![&[]]
    } else {
        payload.chunks(chunk_size).collect()
    };
    Ok(chunks
        .into_iter()
        .enumerate()
        .map(|(i, bytes)| BaselineChunk {
            baseline_id,
            epoch,
            tick,
            index: i as u16,
            total,
            full_sha256,
            bytes: bytes.to_vec(),
        })
        .collect())
}

/// Default per-chunk ceiling for untrusted baseline assembly (64 KiB).
pub const DEFAULT_MAX_BASELINE_CHUNK_BYTES: usize = 64 * 1024;
/// Default total reassembled baseline ceiling (16 MiB).
pub const DEFAULT_MAX_BASELINE_TOTAL_BYTES: usize = 16 * 1024 * 1024;

/// Side-buffer assembler that installs a baseline atomically only when complete and verified (`09.2`).
#[derive(Debug, Default)]
pub struct BaselineAssembler {
    active_id: Option<u64>,
    epoch: u64,
    tick: u64,
    total: u16,
    complete: bool,
    full_sha256: Sha256Digest,
    chunks: BTreeMap<u16, Vec<u8>>,
    buffered_bytes: usize,
}

impl BaselineAssembler {
    /// Accepts one chunk; discards incomplete previous baselines on supersession.
    /// Returns `Some(verified_bytes)` once all chunks arrive and match SHA-256.
    pub fn push(&mut self, chunk: BaselineChunk) -> Result<Option<Vec<u8>>, NetError> {
        self.push_bounded(
            chunk,
            DEFAULT_MAX_BASELINE_CHUNK_BYTES,
            DEFAULT_MAX_BASELINE_TOTAL_BYTES,
        )
    }

    /// Accepts one chunk enforcing explicit `max_chunk_bytes` and `max_total_bytes` ceilings.
    pub fn push_bounded(
        &mut self,
        chunk: BaselineChunk,
        max_chunk_bytes: usize,
        max_total_bytes: usize,
    ) -> Result<Option<Vec<u8>>, NetError> {
        if chunk.total == 0 || chunk.index >= chunk.total {
            return Err(NetError::Invalid("baseline chunk index out of bounds"));
        }
        if chunk.bytes.len() > max_chunk_bytes {
            return Err(NetError::Invalid("baseline chunk exceeds max_chunk_bytes"));
        }
        if self.active_id.is_some() && chunk.epoch < self.epoch {
            return Err(NetError::Stale("baseline chunk from older epoch"));
        }
        if self
            .active_id
            .is_some_and(|cur| chunk.baseline_id < cur && chunk.epoch == self.epoch)
        {
            return Err(NetError::Stale("superseded baseline chunk"));
        }
        if self.active_id != Some(chunk.baseline_id) || chunk.epoch > self.epoch {
            self.active_id = Some(chunk.baseline_id);
            self.epoch = chunk.epoch;
            self.tick = chunk.tick;
            self.total = chunk.total;
            self.complete = false;
            self.full_sha256 = chunk.full_sha256;
            self.chunks.clear();
            self.buffered_bytes = 0;
        } else if chunk.epoch != self.epoch
            || chunk.tick != self.tick
            || chunk.total != self.total
            || chunk.full_sha256 != self.full_sha256
        {
            return Err(NetError::Invalid("baseline chunk header mismatch"));
        }
        if self.complete {
            return Ok(None);
        }
        match self.chunks.entry(chunk.index) {
            std::collections::btree_map::Entry::Vacant(slot) => {
                let next_total = self
                    .buffered_bytes
                    .checked_add(chunk.bytes.len())
                    .ok_or(NetError::Invalid("baseline size overflow"))?;
                if next_total > max_total_bytes {
                    self.chunks.clear();
                    self.buffered_bytes = 0;
                    return Err(NetError::Invalid("baseline exceeds max_total_bytes"));
                }
                self.buffered_bytes = next_total;
                slot.insert(chunk.bytes);
            }
            std::collections::btree_map::Entry::Occupied(slot) if slot.get() != &chunk.bytes => {
                return Err(NetError::Invalid("conflicting duplicate baseline chunk"));
            }
            std::collections::btree_map::Entry::Occupied(_) => return Ok(None),
        }
        if self.chunks.len() == usize::from(self.total) {
            let mut full = Vec::with_capacity(self.buffered_bytes);
            for i in 0..self.total {
                full.extend_from_slice(&self.chunks[&i]);
            }
            let got_hash = sha256(&full);
            self.chunks.clear();
            self.buffered_bytes = 0;
            if got_hash != self.full_sha256 {
                return Err(NetError::AdmissionRejected(
                    "baseline SHA-256 mismatch".into(),
                ));
            }
            self.complete = true;
            return Ok(Some(full));
        }
        Ok(None)
    }
}

/// Seat reservation table with 30-second reconnect window (`09.5`).
#[derive(Debug, Default)]
pub struct SeatReservationTable {
    reserve_window_ticks: u64,
    active_gen: BTreeMap<SeatId, ConnectionGen>,
    disconnected_deadline: BTreeMap<SeatId, u64>,
}

impl SeatReservationTable {
    /// Creates a reservation table (e.g. `1_800` ticks = `30 s` at `60 Hz`).
    pub const fn new(reserve_window_ticks: u64) -> Self {
        Self {
            reserve_window_ticks,
            active_gen: BTreeMap::new(),
            disconnected_deadline: BTreeMap::new(),
        }
    }

    /// Registers initial seat ownership.
    pub fn assign(&mut self, seat: SeatId, conn_gen: ConnectionGen) {
        self.active_gen.insert(seat, conn_gen);
        self.disconnected_deadline.remove(&seat);
    }

    /// Marks `seat` disconnected, reserving it until `now_tick + reserve_window_ticks`.
    pub fn mark_disconnected(
        &mut self,
        seat: SeatId,
        connection_gen: ConnectionGen,
        now_tick: u64,
    ) {
        if self.is_current(seat, connection_gen) {
            self.disconnected_deadline
                .insert(seat, now_tick.saturating_add(self.reserve_window_ticks));
        }
    }

    /// Sweeps all expired disconnected seat reservations at `now_tick` and returns evicted seats.
    pub fn expire_at(&mut self, now_tick: u64) -> Vec<SeatId> {
        let expired: Vec<SeatId> = self
            .disconnected_deadline
            .iter()
            .filter_map(|(&seat, &deadline)| (now_tick >= deadline).then_some(seat))
            .collect();
        for seat in &expired {
            self.disconnected_deadline.remove(seat);
            self.active_gen.remove(seat);
        }
        expired
    }

    /// Reauthenticates a disconnected seat iff still within the reservation window,
    /// bumping `ConnectionGen` to invalidate the old connection immediately (`09.5`).
    pub fn reconnect(&mut self, seat: SeatId, now_tick: u64) -> Result<ConnectionGen, NetError> {
        let Some(&deadline) = self.disconnected_deadline.get(&seat) else {
            return Err(NetError::AdmissionRejected(
                "seat not reserved for reconnect".into(),
            ));
        };
        if now_tick >= deadline {
            self.disconnected_deadline.remove(&seat);
            self.active_gen.remove(&seat);
            return Err(NetError::AdmissionRejected(
                "seat reservation expired".into(),
            ));
        }
        let next_gen = ConnectionGen(
            self.active_gen[&seat]
                .0
                .checked_add(1)
                .ok_or(NetError::Invalid("connection generation exhausted"))?,
        );
        self.active_gen.insert(seat, next_gen);
        self.disconnected_deadline.remove(&seat);
        Ok(next_gen)
    }

    /// Checks whether a packet's `(seat, connection_gen)` matches the active connection.
    pub fn is_current(&self, seat: SeatId, conn_gen: ConnectionGen) -> bool {
        self.active_gen.get(&seat) == Some(&conn_gen)
            && !self.disconnected_deadline.contains_key(&seat)
    }

    /// Releases all reservations whose deadline has expired at or before `now_tick` (`logic/09.5`).
    pub fn release_expired(&mut self, now_tick: u64) -> Vec<SeatId> {
        let expired: Vec<SeatId> = self
            .disconnected_deadline
            .iter()
            .filter_map(|(&seat, &deadline)| (now_tick >= deadline).then_some(seat))
            .collect();
        for &seat in &expired {
            self.disconnected_deadline.remove(&seat);
            self.active_gen.remove(&seat);
        }
        expired
    }
}
