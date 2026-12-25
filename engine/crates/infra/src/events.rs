//! Scoped event bus with frozen dispatch snapshots, coalescing queue, critical reserved queue,
//! retry deduplicator, deferred barrier, and generational slot registry
//! (`docs/logic/00.2`, `06.2`, `07.2`, `12.4`).

use crate::InfraError;
use rg_core::{EntityId, SeatId, TeamId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Scope filter for event subscriptions (`docs/logic/12.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FactScope {
    /// Whole world scope.
    World,
    /// Scoped to a scene generation.
    Scene(u64),
    /// Scoped to a team.
    Team(TeamId),
    /// Scoped to a player seat.
    Seat(SeatId),
    /// Scoped to a specific entity owner.
    Owner(EntityId),
}

/// Stable subscription handle.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubscriptionId(pub u64);

#[derive(Debug, Clone)]
enum PendingSubOp {
    Add {
        id: SubscriptionId,
        class: u16,
        scope: FactScope,
    },
    Remove {
        id: SubscriptionId,
    },
    RemoveScope {
        scope: FactScope,
    },
}

/// Scoped event bus that freezes subscriber snapshots during dispatch and defers
/// subscribe/unsubscribe changes to the flush boundary (`docs/logic/12.4`).
#[derive(Debug)]
pub struct EventBus<E> {
    next_sub_id: u64,
    subscribers: BTreeMap<(u16, FactScope), BTreeSet<SubscriptionId>>,
    sub_meta: BTreeMap<SubscriptionId, (u16, FactScope)>,
    pending_ops: Vec<PendingSubOp>,
    inbox: BTreeMap<SubscriptionId, VecDeque<E>>,
    dispatching: bool,
    max_per_sub: usize,
    /// Total events dropped because a subscriber inbox was already at `max_per_sub`.
    pub dropped_count: u64,
}

impl<E: Clone> EventBus<E> {
    /// Creates an event bus capping queued unread events per subscriber.
    pub fn new(max_per_sub: usize) -> Self {
        Self {
            next_sub_id: 1,
            subscribers: BTreeMap::new(),
            sub_meta: BTreeMap::new(),
            pending_ops: Vec::new(),
            inbox: BTreeMap::new(),
            dispatching: false,
            max_per_sub: max_per_sub.max(1),
            dropped_count: 0,
        }
    }

    /// Registers a subscription. When called during dispatch, takes effect at the next boundary flush.
    pub fn subscribe(&mut self, class: u16, scope: FactScope) -> SubscriptionId {
        let id = SubscriptionId(self.next_sub_id);
        self.next_sub_id = self.next_sub_id.wrapping_add(1).max(1);
        if self.dispatching {
            self.pending_ops
                .push(PendingSubOp::Add { id, class, scope });
        } else {
            self.apply_add(id, class, scope);
        }
        id
    }

    /// Removes one subscription (deferred when dispatching).
    pub fn unsubscribe(&mut self, id: SubscriptionId) {
        if self.dispatching {
            self.pending_ops.push(PendingSubOp::Remove { id });
        } else {
            self.apply_remove(id);
        }
    }

    /// Removes all subscriptions tied to `scope` (e.g., on scene deactivation).
    pub fn unsubscribe_scope(&mut self, scope: FactScope) {
        if self.dispatching {
            self.pending_ops.push(PendingSubOp::RemoveScope { scope });
        } else {
            self.apply_remove_scope(scope);
        }
    }

    /// Dispatches `event` to the frozen subscriber snapshot matching `(class, scope)`.
    /// Returns the number of subscribers that received the event.
    pub fn dispatch(&mut self, class: u16, scope: FactScope, event: E) -> usize {
        self.dispatching = true;
        let snapshot: Vec<SubscriptionId> = self
            .subscribers
            .get(&(class, scope))
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        let mut delivered = 0usize;
        for id in snapshot {
            if let Some(q) = self.inbox.get_mut(&id) {
                if q.len() < self.max_per_sub {
                    q.push_back(event.clone());
                    delivered += 1;
                } else {
                    self.dropped_count = self.dropped_count.saturating_add(1);
                }
            }
        }
        self.dispatching = false;
        self.flush_boundary();
        delivered
    }

    /// Drains queued events delivered to `id`.
    pub fn drain_for(&mut self, id: SubscriptionId) -> Vec<E> {
        self.inbox
            .get_mut(&id)
            .map(|q| q.drain(..).collect())
            .unwrap_or_default()
    }

    /// Applies deferred subscription changes.
    pub fn flush_boundary(&mut self) {
        let ops = std::mem::take(&mut self.pending_ops);
        for op in ops {
            match op {
                PendingSubOp::Add { id, class, scope } => self.apply_add(id, class, scope),
                PendingSubOp::Remove { id } => self.apply_remove(id),
                PendingSubOp::RemoveScope { scope } => self.apply_remove_scope(scope),
            }
        }
    }

    fn apply_add(&mut self, id: SubscriptionId, class: u16, scope: FactScope) {
        self.subscribers
            .entry((class, scope))
            .or_default()
            .insert(id);
        self.sub_meta.insert(id, (class, scope));
        self.inbox.entry(id).or_default();
    }

    fn apply_remove(&mut self, id: SubscriptionId) {
        if let Some((class, scope)) = self.sub_meta.remove(&id) {
            if let Some(set) = self.subscribers.get_mut(&(class, scope)) {
                set.remove(&id);
                if set.is_empty() {
                    self.subscribers.remove(&(class, scope));
                }
            }
            self.inbox.remove(&id);
        }
    }

    fn apply_remove_scope(&mut self, scope: FactScope) {
        let ids: Vec<SubscriptionId> = self
            .sub_meta
            .iter()
            .filter_map(|(&id, &(_, sc))| (sc == scope).then_some(id))
            .collect();
        for id in ids {
            self.apply_remove(id);
        }
    }
}

/// Coalesces replaceable previews/snapshots so obsolete updates never pile up (`12.4`).
#[derive(Debug, Default)]
pub struct CoalescingQueue<K, V> {
    map: BTreeMap<K, V>,
    /// Count of superseded updates folded away.
    pub coalesced_count: u64,
}

impl<K: Ord, V> CoalescingQueue<K, V> {
    /// Inserts or replaces the value for `key`.
    pub fn push(&mut self, key: K, value: V) {
        if self.map.insert(key, value).is_some() {
            self.coalesced_count = self.coalesced_count.saturating_add(1);
        }
    }

    /// Drains all latest values in deterministic key order.
    pub fn drain(&mut self) -> Vec<(K, V)> {
        std::mem::take(&mut self.map).into_iter().collect()
    }
}

/// Bounded queue that reserves capacity explicitly before a critical transaction (`12.4`).
/// Never discards critical items silently.
#[derive(Debug)]
pub struct CriticalQueue<T> {
    items: VecDeque<T>,
    capacity: usize,
    reserved: Arc<AtomicUsize>,
}

/// Slot reservation token returned by [`CriticalQueue::reserve`].
///
/// Automatically returns its reserved slot to the originating queue if dropped without being
/// passed to [`CriticalQueue::commit`] or [`CriticalQueue::release`].
#[must_use = "commit or release QueueReservation promptly to return reserved capacity"]
#[derive(Debug)]
pub struct QueueReservation {
    reserved: Arc<AtomicUsize>,
    active: bool,
}

impl Drop for QueueReservation {
    fn drop(&mut self) {
        if self.active {
            self.reserved.fetch_sub(1, Ordering::Relaxed);
            self.active = false;
        }
    }
}

impl<T> CriticalQueue<T> {
    /// Creates a critical queue holding up to `capacity` entries (including reserved slots).
    pub fn new(capacity: usize) -> Self {
        Self {
            items: VecDeque::new(),
            capacity: capacity.max(1),
            reserved: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Current number of active uncommitted reservations.
    pub fn reserved_count(&self) -> usize {
        self.reserved.load(Ordering::Relaxed)
    }

    /// Reserves one slot before mutating state. Returns [`InfraError::QueueFull`] if full.
    pub fn reserve(&mut self) -> Result<QueueReservation, InfraError> {
        let reserved = self.reserved.load(Ordering::Relaxed);
        if self.items.len().saturating_add(reserved) >= self.capacity {
            return Err(InfraError::QueueFull);
        }
        self.reserved.fetch_add(1, Ordering::Relaxed);
        Ok(QueueReservation {
            reserved: Arc::clone(&self.reserved),
            active: true,
        })
    }

    /// Commits an item into a previously reserved slot.
    pub fn commit(&mut self, mut reservation: QueueReservation, item: T) -> Result<(), InfraError> {
        if !Arc::ptr_eq(&self.reserved, &reservation.reserved) {
            return Err(InfraError::Invalid(
                "reservation belongs to a different queue",
            ));
        }
        if reservation.active {
            reservation.active = false;
            self.reserved.fetch_sub(1, Ordering::Relaxed);
        }
        self.items.push_back(item);
        Ok(())
    }

    /// Cancels an unused reservation, returning the slot to capacity.
    pub fn release(&mut self, mut reservation: QueueReservation) {
        if reservation.active && Arc::ptr_eq(&self.reserved, &reservation.reserved) {
            reservation.active = false;
            self.reserved.fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// Pops the oldest critical item in FIFO order.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }
}

/// Bounded deduplication ledger rejecting duplicate retries by record identity (`00.2`, `12.4`).
#[derive(Debug)]
pub struct RetryDeduplicator<K> {
    order: VecDeque<K>,
    seen: BTreeSet<K>,
    capacity: usize,
}

impl<K: Ord + Clone> RetryDeduplicator<K> {
    /// Creates a deduplicator retaining the last `capacity` unique keys.
    pub fn new(capacity: usize) -> Self {
        Self {
            order: VecDeque::new(),
            seen: BTreeSet::new(),
            capacity: capacity.max(1),
        }
    }

    /// Returns `true` if `key` is new and accepted, `false` if duplicate.
    pub fn accept(&mut self, key: K) -> bool {
        if self.seen.contains(&key) {
            return false;
        }
        if self.order.len() == self.capacity
            && let Some(oldest) = self.order.pop_front()
        {
            self.seen.remove(&oldest);
        }
        self.order.push_back(key.clone());
        self.seen.insert(key);
        true
    }
}

/// Generational runtime entity handle scoped by `(world_epoch, slot, generation)` (`00.2`, `06.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiveHandle {
    /// World epoch owning this slot table.
    pub world_epoch: u64,
    /// Slot index inside the registry.
    pub slot: u32,
    /// Generation of that slot (bumped before reuse; retired before wrap).
    pub generation: u32,
}

#[derive(Debug)]
struct SlotRecord<T> {
    generation: u32,
    value: Option<T>,
    retired_permanent: bool,
}

/// Generational slot registry preventing stale callbacks from hitting reused slots (`06.2`).
#[derive(Debug)]
pub struct SlotRegistry<T> {
    world_epoch: u64,
    slots: Vec<SlotRecord<T>>,
    free_list: VecDeque<u32>,
}

impl<T> SlotRegistry<T> {
    /// Creates an empty registry scoped to `world_epoch`.
    pub fn new(world_epoch: u64) -> Self {
        Self {
            world_epoch,
            slots: Vec::new(),
            free_list: VecDeque::new(),
        }
    }

    /// Allocates a slot and stores `value`, returning its generational handle.
    pub fn insert(&mut self, value: T) -> LiveHandle {
        if let Some(slot_idx) = self.free_list.pop_front() {
            let rec = &mut self.slots[slot_idx as usize];
            rec.value = Some(value);
            return LiveHandle {
                world_epoch: self.world_epoch,
                slot: slot_idx,
                generation: rec.generation,
            };
        }
        let slot_idx = self.slots.len() as u32;
        self.slots.push(SlotRecord {
            generation: 1,
            value: Some(value),
            retired_permanent: false,
        });
        LiveHandle {
            world_epoch: self.world_epoch,
            slot: slot_idx,
            generation: 1,
        }
    }

    /// Looks up a live value iff `(world_epoch, slot, generation)` matches exactly.
    pub fn get(&self, handle: LiveHandle) -> Option<&T> {
        if handle.world_epoch != self.world_epoch {
            return None;
        }
        let rec = self.slots.get(handle.slot as usize)?;
        (rec.generation == handle.generation && !rec.retired_permanent)
            .then_some(rec.value.as_ref())
            .flatten()
    }

    /// Mutably accesses a live value iff the handle is current.
    pub fn get_mut(&mut self, handle: LiveHandle) -> Option<&mut T> {
        if handle.world_epoch != self.world_epoch {
            return None;
        }
        let rec = self.slots.get_mut(handle.slot as usize)?;
        (rec.generation == handle.generation && !rec.retired_permanent)
            .then_some(rec.value.as_mut())
            .flatten()
    }

    /// Removes the entry and increments its generation before returning the slot to the free list.
    /// Permanently retires the slot if generation would wrap (`u32::MAX`).
    pub fn remove(&mut self, handle: LiveHandle) -> Option<T> {
        if handle.world_epoch != self.world_epoch {
            return None;
        }
        let rec = self.slots.get_mut(handle.slot as usize)?;
        if rec.generation != handle.generation || rec.retired_permanent {
            return None;
        }
        let val = rec.value.take()?;
        if rec.generation == u32::MAX {
            rec.retired_permanent = true;
        } else {
            rec.generation += 1;
            self.free_list.push_back(handle.slot);
        }
        Some(val)
    }
}

/// Defers structural world edits until the barrier phase, tagging each with its expected handle (`06.2`).
#[derive(Debug, Default)]
pub struct DeferredBarrier<T> {
    queued: Vec<(LiveHandle, T)>,
}

impl<T> DeferredBarrier<T> {
    /// Queues a structural edit to execute at the next barrier.
    pub fn enqueue(&mut self, expected: LiveHandle, op: T) {
        self.queued.push((expected, op));
    }

    /// Drains all queued edits in deterministic admission order.
    pub fn drain(&mut self) -> Vec<(LiveHandle, T)> {
        std::mem::take(&mut self.queued)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_registry_rejects_stale_handles_after_reuse() {
        let mut reg = SlotRegistry::new(7);
        let h1 = reg.insert("door_a");
        assert_eq!(reg.remove(h1), Some("door_a"));
        let h2 = reg.insert("door_b");
        assert_eq!(h1.slot, h2.slot);
        assert_ne!(h1.generation, h2.generation);
        assert_eq!(reg.get(h1), None);
        assert_eq!(reg.get(h2), Some(&"door_b"));
    }

    #[test]
    fn critical_queue_reserves_capacity_and_event_bus_isolates_scopes() {
        let mut q = CriticalQueue::new(1);
        let r = q.reserve().unwrap();
        assert!(matches!(q.reserve(), Err(InfraError::QueueFull)));
        q.commit(r, 42u32).unwrap();
        assert_eq!(q.pop(), Some(42));

        let mut bus = EventBus::new(4);
        let s1 = bus.subscribe(1, FactScope::Scene(10));
        let s2 = bus.subscribe(1, FactScope::Scene(20));
        assert_eq!(bus.dispatch(1, FactScope::Scene(10), "open"), 1);
        assert_eq!(bus.drain_for(s1), vec!["open"]);
        assert!(bus.drain_for(s2).is_empty());
        bus.unsubscribe_scope(FactScope::Scene(10));
        assert_eq!(bus.dispatch(1, FactScope::Scene(10), "close"), 0);
    }
}
