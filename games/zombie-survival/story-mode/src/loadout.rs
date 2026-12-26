//! West Road uses the ability clock for hand ownership and the atlas for ammo.
use super::*;
use atlas::Inventory;
use weapons::{AmmoPool, ReloadState, WeaponInstance, find_weapon};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Loadout {
    pub inventory: Inventory,
    // Slots 0 and 1 are long guns. Slot 2 is always the P15.
    pub(super) selected: usize,
    #[serde(default)]
    pub reader: gear::ResonanceReaderState,
}

impl Loadout {
    pub fn new() -> Self {
        Self {
            inventory: Inventory::standard_m01_start(),
            selected: 0,
            reader: Default::default(),
        }
    }

    // The original bench API tracks only kits, stored kits and the pack.
    pub fn apply_bench(&mut self, p: &Progress) {
        self.inventory.olive_pack = p.pack;
        self.inventory.items.insert("IC02".into(), p.kits.into());
        self.inventory.chest.insert("IC02".into(), p.chest.into());
    }

    pub fn valid(&self, p: &Progress) -> bool {
        let inv = &self.inventory;
        let care = p.learned().contains(&53);
        let valid_weapon = |w: &WeaponInstance| {
            let Some(def) = find_weapon(&w.def_id) else {
                return false;
            };
            let fits = |id: &str, slot| {
                gear::FittingId::from_ic_id(id).is_some_and(|part| part.slot() == slot)
            };
            if w.mag > def.mag_capacity
                || (w.resonance_reader_fitted && !def.accepts_resonance_reader)
                || w.sight_fitting
                    .as_deref()
                    .is_some_and(|id| !def.has_sight_socket || !fits(id, gear::FittingSlot::Sight))
                || w.handling_fitting.as_deref().is_some_and(|id| {
                    !def.has_handling_socket
                        || w.resonance_reader_fitted
                        || !fits(id, gear::FittingSlot::Handling)
                })
            {
                return false;
            }
            match w.reload {
                ReloadState::Idle => true,
                ReloadState::InProgress {
                    start_tick,
                    seat_tick,
                    end_tick,
                    previous_mag,
                    committed,
                } => {
                    start_tick.checked_add(def.seat_tick.into()) == Some(seat_tick)
                        && start_tick.checked_add(def.reload_ticks.into()) == Some(end_tick)
                        && previous_mag <= w.mag
                        && (committed || previous_mag == w.mag)
                }
            }
        };
        inv.p15.def_id == "p15"
            && valid_weapon(&inv.p15)
            && inv
                .long_slots
                .iter()
                .flatten()
                .all(|w| valid_weapon(w) && w.def().occupies_long_slot)
            && (self.selected == 2
                || inv
                    .long_slots
                    .get(self.selected)
                    .is_some_and(Option::is_some))
            && inv.olive_pack == p.pack
            && inv.count("IC02") == u16::from(p.kits)
            && inv.chest.get("IC02").copied().unwrap_or(0) == u16::from(p.chest)
            && inv
                .wearables
                .coat
                .is_none_or(|w| w.slot() == gear::WearableSlot::Coat)
            && inv
                .wearables
                .boots
                .is_none_or(|w| w.slot() == gear::WearableSlot::Boots)
            && inv
                .wearables
                .hands
                .is_none_or(|w| w.slot() == gear::WearableSlot::Hands)
            && inv.tool.condition <= 100
            && inv.items.iter().all(|(id, &n)| {
                id != "IC08" && atlas::find_pickup(id).is_some() && n <= inv.cap_for(id, care)
            })
            && inv.chest.keys().all(|id| atlas::find_pickup(id).is_some())
    }

    fn held(&mut self) -> &mut WeaponInstance {
        self.inventory
            .long_slots
            .get_mut(self.selected)
            .and_then(Option::as_mut)
            .unwrap_or(&mut self.inventory.p15)
    }

    pub fn reader_kind(&self) -> Option<gear::ResonanceReaderKind> {
        use gear::ResonanceReaderKind::*;
        let w = self.weapon();
        [RainlineKnock, SnowglassHush, KilnBellRecoil]
            .into_iter()
            .find(|k| w.resonance_reader_fitted && k.weapon_id() == w.def_id)
    }

    pub fn swap(&mut self) {
        self.reader = Default::default();
        self.held().cancel_reload();
        loop {
            self.selected = (self.selected + 1) % 3;
            if self.selected == 2 || self.inventory.long_slots[self.selected].is_some() {
                break;
            }
        }
    }

    pub fn reserve(&self) -> (Option<&'static str>, u32) {
        let key = match self.weapon().def().ammo_pool {
            AmmoPool::SharedReserve => "IC01",
            AmmoPool::Bolts => "IC37",
            AmmoPool::Flares => "IC38",
            AmmoPool::UnlimitedP15 => return (None, u32::MAX),
        };
        (Some(key), self.inventory.count(key).into())
    }

    pub fn weapon(&self) -> &WeaponInstance {
        self.inventory
            .long_slots
            .get(self.selected)
            .and_then(Option::as_ref)
            .unwrap_or(&self.inventory.p15)
    }

    pub fn prepare(&mut self, now: Tick, input: &mut Input) {
        let (key, mut reserve) = self.reserve();
        if self.held().tick_reload(now, &mut reserve)
            && let Some(key) = key
        {
            self.inventory.items.insert(key.into(), reserve as u16);
        }
        let w = self.weapon();
        if input.reload.is_some() {
            input.reload =
                (w.reload == ReloadState::Idle && w.mag < w.def().mag_capacity && reserve > 0)
                    .then_some(w.def().reload_ticks.into());
        }
        if input.fire.is_some() {
            input.fire = (w.reload == ReloadState::Idle && w.mag > 0 && now >= w.ready_at_tick)
                .then_some(w.def().cycle_ticks.into());
        }
    }

    pub fn reload(&mut self, now: Tick) {
        let (_, reserve) = self.reserve();
        self.held().begin_reload(now, reserve);
    }

    pub fn fire(&mut self, now: Tick) -> Option<weapons::ShotOutcome> {
        self.held().fire(now, 1.0)
    }
}

impl Room {
    pub fn loadout(&self) -> &Inventory {
        &self.loadout.inventory
    }

    pub fn reader_state(&self) -> &gear::ResonanceReaderState {
        &self.loadout.reader
    }

    pub fn inspect_metal(&mut self) -> bool {
        if self.loadout.reader_kind() != Some(gear::ResonanceReaderKind::RainlineKnock) {
            return false;
        }
        let w = &self.world;
        let Some(action) = self.catalog.action(KNOCK) else {
            return false;
        };
        let Shape::Surface { meters } = action.shape else {
            return false;
        };
        if !View(w, self.actor.now())
            .query(action.shape, None)
            .iter()
            .any(|hit| hit.meters <= meters)
        {
            return false;
        }
        self.loadout
            .reader
            .mark_knock_surface(self.actor.now(), w.point, true, true);
        true
    }

    pub fn equipped(&self) -> &WeaponInstance {
        self.loadout.weapon()
    }

    /// Commit inventory changes and the bench counters together, or neither.
    pub fn update_loadout<T>(
        &mut self,
        edit: impl FnOnce(&mut Inventory, bool) -> Result<T, atlas::InventoryError>,
    ) -> Result<T, Failure> {
        if self.world.defense.treatment.is_some()
            || self.actor.winding().is_some()
            || self.actor.recovery() > 0
        {
            return Err(Failure::Unsafe);
        }
        let mut next = self.loadout.clone();
        let mut p = self.progress.clone();
        let inv = &mut next.inventory;
        let result = edit(inv, p.learned().contains(&53)).map_err(Failure::Inventory)?;
        p.kits = inv.count("IC02").try_into().map_err(|_| Failure::Invalid)?;
        p.pack = inv.olive_pack;
        p.chest = inv
            .chest
            .get("IC02")
            .copied()
            .unwrap_or(0)
            .try_into()
            .map_err(|_| Failure::Invalid)?;
        if p.chest > p.chest_cap || !next.valid(&p) {
            return Err(Failure::Invalid);
        }
        if self.loadout.reader_kind() != next.reader_kind() {
            next.reader = Default::default();
        }
        self.loadout = next;
        self.progress = p;
        Ok(result)
    }
}
