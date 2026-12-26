//! Authored Second Bell IDs, budgets and upgrade curves.
use super::*;
pub const KNOCK: Id = 1;
pub const HUSH: Id = 2;
pub const RECOIL: Id = 3;
pub const DISPATCH: Id = 4;
pub const CARE: Id = 5;
pub const WORKSHOP: Id = 6;
pub const FOOTWORK: Id = 7;
pub const CHARGE: Id = 1;
pub const STEP: Id = 2;
pub const CARGO: u64 = 1;
pub const MARK: Id = 1;
pub const FACET: Id = 2;
pub fn ranks(levels: [u8; 7]) -> Build {
    levels
        .iter()
        .enumerate()
        .flat_map(|(i, &n)| (1..=n).map(move |j| 10 * (i as Id + 1) + Id::from(j)))
        .collect()
}
pub fn tree() -> Tree {
    Tree::new(
        ranks([2, 2, 2, 4, 4, 4, 4])
            .into_iter()
            .map(|id| {
                let power = id / 10 <= RECOIL;
                let rank = id % 10;
                (
                    id,
                    Node {
                        wallet: if power { FACET } else { MARK },
                        price: if power { rank } else { 1 },
                        requires: if rank > 1 {
                            Build::from([id - 1])
                        } else {
                            Build::new()
                        },
                        excludes: Build::new(),
                        entitlement: power.then_some(id / 10),
                        refundable: true,
                    },
                )
            })
            .collect(),
    )
    .expect("static skill tree")
}
fn catalog(b: &Build) -> Catalog {
    let has = |id| b.contains(&id);
    let action = |cue, shape, cost, windup, cooldown, effects| Action {
        cue,
        shape,
        costs: BTreeMap::from([(CHARGE, cost)]),
        windup,
        recovery: 24,
        cooldown,
        group: 1,
        shared: 120,
        required: 0,
        blocked: CARGO,
        effects,
    };
    Catalog::new(
        1,
        BTreeMap::from([(
            CHARGE,
            Pool {
                cap: 100,
                initial: 100,
                delay: 180,
                cadence: Some(30),
            },
        )]),
        BTreeMap::from([
            (
                KNOCK,
                action(
                    1,
                    Shape::Surface {
                        meters: if has(11) { 18. } else { 14. },
                    },
                    20,
                    6,
                    if has(12) { 270 } else { 360 },
                    vec![Effect::Sound(18.)],
                ),
            ),
            (
                HUSH,
                action(
                    2,
                    Shape::Owner,
                    if has(22) { 25 } else { 35 },
                    12,
                    900,
                    vec![Effect::Modifier {
                        attribute: STEP,
                        factor: 0.4,
                        duration: if has(21) { 420 } else { 300 },
                    }],
                ),
            ),
            (
                RECOIL,
                action(
                    3,
                    Shape::Cone {
                        meters: if has(31) { 5. } else { 4. },
                        degrees: 35.,
                        limit: 3,
                    },
                    60,
                    18,
                    1200,
                    vec![
                        Effect::Interrupt {
                            duration: 60,
                            resistance: 300,
                        },
                        Effect::Sound(if has(32) { 25. } else { 35. }),
                    ],
                ),
            ),
        ]),
    )
    .expect("static action tuning")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progress {
    sites: Build,
    missions: Build,
    ledger: Ledger,
    selected: Option<Id>,
    pub(crate) frozen: bool,
    pub kits: u8,
    pub pack: bool,
    pub chest: u8,
    pub chest_cap: u8,
}
#[derive(Debug, PartialEq)]
pub enum Failure {
    Build(progression::Error),
    Chest(u8),
    Inventory(atlas::InventoryError),
    Unsafe,
    Invalid,
    Storage,
}
impl Progress {
    pub fn access(&self) -> Build {
        if !self.sites.contains(&1) {
            return Build::new();
        }
        [1, 2, 4]
            .iter()
            .enumerate()
            .filter_map(|(i, n)| (self.sites.len() >= *n).then_some(i as Id + 1))
            .collect()
    }
    /// Rebuild mission-gated routes from saved completions, including non-linear play.
    pub fn valley_navigation(&self) -> Result<rg_world::ai::Navigation, rg_world::ai::NavError> {
        let mut nav = valley_bridge::build_valley_navigation()?;
        for &mission in &self.missions {
            valley_bridge::unlock_mission_links(&mut nav, mission as u8)?;
        }
        Ok(nav)
    }

    pub fn learned(&self) -> &Build {
        self.ledger.learned()
    }
    pub fn selected(&self) -> Option<Id> {
        self.selected
    }
    /// Returns true if mission `id` (1..=40) is recorded as completed.
    pub fn missions_contains(&self, id: Id) -> bool {
        self.missions.contains(&id)
    }
    pub fn capacity(&self) -> u8 {
        (if self.pack { 6 } else { 3 }) + u8::from(self.learned().contains(&53))
    }
    pub fn balances(&self) -> Result<BTreeMap<Id, u32>, Failure> {
        self.ledger
            .preview(&tree(), self.learned(), &self.access())
            .map_err(Failure::Build)
    }
}
impl Room {
    pub fn new(slot: Id) -> Self {
        let catalog = catalog(&Build::new());
        Self {
            actor: Actor::new(1, &catalog),
            slot,
            catalog,
            loadout: loadout::Loadout::new(),
            progress: Progress {
                sites: Build::new(),
                missions: Build::new(),
                ledger: Ledger::default(),
                selected: None,
                frozen: false,
                kits: 2,
                pack: false,
                chest: 0,
                chest_cap: 8,
            },
            world: World::default(),
            valley: systems::ValleyWorldState::new(),
            skills: Skills::default(),
        }
    }
    pub fn progress(&self) -> &Progress {
        &self.progress
    }
    pub fn inventory(&mut self, kits: u8, pack: bool, chest: u8, cap: u8) -> Result<(), Failure> {
        let mut p = self.progress.clone();
        p.kits = kits;
        p.pack = pack;
        p.chest = chest;
        p.chest_cap = cap;
        if kits > p.capacity() || chest > cap {
            return Err(Failure::Invalid);
        }
        let mut next = self.loadout.clone();
        next.apply_bench(&p);
        if !next.valid(&p) {
            return Err(Failure::Invalid);
        }
        self.loadout = next;
        self.progress = p;
        Ok(())
    }
    /// Phase-five confirmed site fact. Alternate props share the same site ID.
    pub fn discover(&mut self, id: Id) -> bool {
        let p = &mut self.progress;
        if p.frozen
            || !(1..=9).contains(&id)
            || id != 1 && !p.sites.contains(&1)
            || !p.sites.insert(id)
        {
            return false;
        }
        self.valley.fragments.collect(id as u8);
        p.ledger.grant(id, FACET, u32::from(id != 1));
        for key in p.access() {
            self.actor.grant(key, 1);
        }
        p.selected.get_or_insert(KNOCK);
        true
    }
    pub fn complete(&mut self, id: Id) -> bool {
        if !(1..=40).contains(&id) || !self.progress.missions.insert(id) {
            return false;
        }
        let water = &mut self.valley.water_weather;
        match id {
            1 => {
                self.discover(1);
            }
            11 => water.complete_m11_lock(),
            18 => water.complete_m18_pump(),
            24 => {
                water.trigger_m24_spill_warning();
                if self.progress.missions.contains(&39) {
                    water.complete_m39_still_lamps();
                }
            }
            39 => water.complete_m39_still_lamps(),
            _ => {}
        }
        if id <= 24 && id.is_multiple_of(2) {
            self.progress.ledger.grant(100 + id, MARK, 1);
        }
        true
    }
    pub fn select(&mut self, id: Id) -> bool {
        if !self.progress.access().contains(&id) {
            return false;
        }
        self.progress.selected = Some(id);
        true
    }
    pub fn preview(&self, next: Build, rested: bool) -> Result<Progress, Failure> {
        if !rested
            || self.progress.frozen
            || self.world.defense.treatment.is_some()
            || self.actor.winding().is_some()
            || self.actor.recovery() > 0
            || self.actor.active(HUSH) > 0
            || self.skills.pending()
        {
            return Err(Failure::Unsafe);
        }
        let mut p = self.progress.clone();
        p.ledger
            .refit(&tree(), next, &p.access())
            .map_err(Failure::Build)?;
        let excess = p.kits.saturating_sub(p.capacity());
        let free = p.chest_cap - p.chest;
        if excess > free {
            return Err(Failure::Chest(excess - free));
        }
        p.kits -= excess;
        p.chest += excess;
        Ok(p)
    }
    pub fn refit(&mut self, next: Build, rested: bool) -> Result<(), Failure> {
        self.progress = self.preview(next, rested)?;
        self.loadout.apply_bench(&self.progress);
        self.catalog = catalog(self.progress.learned());
        Ok(())
    }
    /// Import a legacy Story mission set into a fresh branch. No wave score input.
    pub fn migrate(slot: Id, missions: Build, learned: Build) -> Result<Self, Failure> {
        let mut r = Self::new(slot);
        if missions.iter().any(|&id| id >= 1) {
            r.discover(1);
        }
        for id in missions {
            if !r.complete(id) {
                return Err(Failure::Invalid);
            }
        }
        r.refit(learned, true)?;
        Ok(r)
    }
    pub(crate) fn rebuild(
        slot: Id,
        p: &Progress,
    ) -> Result<(Catalog, systems::ValleyWorldState), Failure> {
        let mut r = Self::new(slot);
        for &id in &p.sites {
            if !r.discover(id) {
                return Err(Failure::Invalid);
            }
        }
        for &id in &p.missions {
            if !r.complete(id) {
                return Err(Failure::Invalid);
            }
        }
        r.refit(p.learned().clone(), true)?;
        if r.progress.ledger != p.ledger
            || p.selected.is_none() != p.sites.is_empty()
            || p.selected.is_some_and(|id| !p.access().contains(&id))
            || p.chest > p.chest_cap
            || p.kits > p.capacity()
        {
            return Err(Failure::Invalid);
        }
        Ok((r.catalog, r.valley))
    }
}
