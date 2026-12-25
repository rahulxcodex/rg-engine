//! Solo survival mode. All durations use the engine's 60 Hz simulation clock.

/// Pickup and inventory ordering shared with the browser adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Item {
    /// Primary ammunition.
    Ammo,
    /// Restores health.
    Medkit,
    /// Replenishes shield.
    Plate,
    /// Restores stamina and temporarily enables unlimited sprint.
    Boost,
    /// Fragmentation grenade.
    Frag,
    /// Obscures the player.
    Smoke,
    /// Stops attackers.
    Stun,
    /// Expands stack limits.
    Pack,
    /// Unlocks the other primary and provides ammunition.
    Weapon,
}
use Item::*;

/// Item codes in the browser interface.
pub const ITEMS: [Item; 9] = [Ammo, Medkit, Plate, Boost, Frag, Smoke, Stun, Pack, Weapon];
/// Rifle, shotgun and sidearm.
pub const MAG: [u32; 3] = [30, 8, 15];

/// State of one run. The host owns positions, visibility, hits and spawn points.
pub struct Run {
    /// Elapsed ticks.
    pub ticks: u32,
    /// Current horde, starting at one.
    pub wave: u32,
    /// Units from this wave still to spawn.
    pub pending: u32,
    /// Live enemies.
    pub live: u32,
    /// Total eliminations.
    pub kills: u32,
    /// Current health.
    pub health: u32,
    /// Armor absorbs up to 75% of a hit.
    pub shield: u32,
    /// Sprint budget in ticks.
    pub stamina: u32,
    /// Boost duration left.
    pub boost: u32,
    /// Inventory stack sizes (weapon bitmask in final slot).
    pub bag: [u32; 9],
    /// Selected weapon.
    pub gun: usize,
    /// Rounds in each magazine.
    pub rounds: [u32; 3],
    /// Ticks before reload completes.
    pub reload: u32,
    /// Recovery after firing or swapping.
    pub cooldown: u32,
    /// Time until the next wave or spawn.
    pub delay: u32,
    /// Continuous time spent in the evacuation zone.
    pub hold: u32,
}

impl Run {
    /// Start with either primary, a fallback sidearm, and basic supplies.
    pub fn new(primary: usize) -> Self {
        let gun = primary.min(1);
        Self {
            ticks: 0,
            wave: 1,
            pending: 6,
            live: 0,
            kills: 0,
            health: 100,
            shield: 25,
            stamina: 360,
            boost: 0,
            bag: [90, 2, 1, 1, 2, 1, 1, 0, 4 | (1 << gun)],
            gun,
            rounds: MAG,
            reload: 0,
            cooldown: 0,
            delay: 0,
            hold: 0,
        }
    }
    /// Evacuation unlocks after clearing five hordes. Staying starts more waves.
    pub fn evac(&self) -> bool {
        self.wave > 5 || (self.wave == 5 && self.pending + self.live == 0)
    }
    /// A finished run stays frozen until reset.
    pub fn over(&self) -> bool {
        self.health == 0 || self.hold >= 300
    }
    /// Advance one step. Returns whether sprint was applied.
    pub fn tick(&mut self, sprint: bool, in_zone: bool) -> bool {
        if self.over() {
            return false;
        }
        self.ticks += 1;
        self.delay = self.delay.saturating_sub(1);
        if self.live + self.pending == 0 && self.delay == 0 {
            self.wave += 1;
            self.pending = (3 + 3 * self.wave).min(60);
        }
        self.hold = if self.evac() && in_zone {
            self.hold + 1
        } else {
            0
        };
        self.cooldown = self.cooldown.saturating_sub(1);
        if self.reload > 0 {
            self.reload -= 1;
            if self.reload == 0 {
                let mut add = MAG[self.gun] - self.rounds[self.gun];
                if self.gun != 2 {
                    add = add.min(self.bag[0]);
                    self.bag[0] -= add;
                }
                self.rounds[self.gun] += add;
            }
        }
        let run = sprint && (self.stamina > 0 || self.boost > 0);
        if run && self.boost == 0 {
            self.stamina -= 1;
        } else if !sprint || self.boost > 0 {
            self.stamina = (self.stamina + 2).min(360);
        }
        self.boost = self.boost.saturating_sub(1);
        run
    }
    /// Call with a valid location available. Returns true once per new enemy.
    pub fn spawn(&mut self) -> bool {
        if self.over() || self.delay != 0 || self.pending == 0 || self.live >= 18 {
            return false;
        }
        self.pending -= 1;
        self.live += 1;
        self.delay = 100u32.saturating_sub(self.wave * 9).max(20);
        true
    }
    /// Register one confirmed elimination.
    pub fn kill(&mut self) {
        if self.over() || self.live == 0 {
            return;
        }
        self.live -= 1;
        self.kills += 1;
        if self.live + self.pending == 0 {
            self.delay = 720;
        }
    }
    /// Apply incoming damage.
    pub fn hit(&mut self, amount: u32) {
        if self.over() {
            return;
        }
        let absorb = self.shield.min(amount.saturating_mul(3) / 4);
        self.shield -= absorb;
        self.health = self.health.saturating_sub(amount - absorb);
    }
    /// Pick up loot, leaving unused items in the world.
    pub fn take(&mut self, item: Item) -> bool {
        if self.over() {
            return false;
        }
        let i = item as usize;
        let cap = [150, 3, 3, 2, 3, 2, 2, 1, 7][i] * if i < 7 { 1 + self.bag[7] } else { 1 };
        let mut changed = false;
        if item == Weapon {
            changed = self.bag[i] != 7;
            self.bag[i] = 7;
            return self.take(Ammo) || changed;
        }
        if self.bag[i] < cap {
            self.bag[i] = (self.bag[i] + if item == Ammo { 30 } else { 1 }).min(cap);
            changed = true;
        }
        changed
    }
    /// Use an item only if its effect is applicable.
    pub fn consume(&mut self, item: Item) -> bool {
        if self.over() || self.bag[item as usize] == 0 {
            return false;
        }
        match item {
            Medkit if self.health < 100 => self.health = (self.health + 60).min(100),
            Plate if self.shield < 100 => self.shield = (self.shield + 50).min(100),
            Boost if self.boost == 0 => {
                self.boost = 900;
                self.stamina = 360;
            }
            Frag | Smoke | Stun => (),
            _ => return false,
        }
        self.bag[item as usize] -= 1;
        true
    }
    /// Change weapons, interrupting any reload.
    pub fn select(&mut self, gun: usize) -> bool {
        if self.over() || gun >= 3 || gun == self.gun || self.bag[8] & (1 << gun) == 0 {
            return false;
        }
        self.gun = gun;
        self.reload = 0;
        self.cooldown = 15;
        true
    }
    /// Start a magazine transfer. The sidearm has unlimited spare ammo.
    pub fn start_reload(&mut self) -> bool {
        if self.over()
            || self.reload > 0
            || self.rounds[self.gun] == MAG[self.gun]
            || (self.gun != 2 && self.bag[0] == 0)
        {
            return false;
        }
        self.reload = [87, 114, 65][self.gun];
        true
    }
    /// Fire a round if the weapon is ready.
    pub fn fire(&mut self) -> bool {
        if self.over() || self.reload + self.cooldown > 0 || self.rounds[self.gun] == 0 {
            return false;
        }
        self.rounds[self.gun] -= 1;
        self.cooldown = [6, 44, 13][self.gun];
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_five_waves_then_hold() {
        let mut r = Run::new(0);
        while !r.evac() {
            assert!(r.ticks < 18000);
            if r.spawn() {
                r.kill();
            }
            r.tick(false, false);
        }
        assert_eq!((r.wave, r.kills), (5, 60));
        for _ in 0..299 {
            r.tick(false, true);
        }
        assert!(!r.over());
        r.tick(false, false);
        assert_eq!(r.hold, 0);
        for _ in 0..300 {
            r.tick(false, true);
        }
        r.hit(999);
        assert!(r.over());
        assert_eq!(r.health, 100);
    }
    #[test]
    fn inventory_and_death() {
        let mut r = Run::new(0);
        assert!(!r.consume(Medkit));
        r.hit(40);
        assert_eq!((r.health, r.shield), (85, 0));
        assert!(r.consume(Medkit));
        assert!(r.consume(Plate));
        assert!(r.take(Medkit));
        assert!(r.take(Medkit));
        assert!(!r.take(Medkit));
        assert!(r.take(Pack));
        assert!(r.take(Medkit));
        r.hit(200);
        assert!(r.over());
        assert!(!r.consume(Medkit));
        assert!(!r.fire());
    }
    #[test]
    fn weapon_swap_cancels_transfer() {
        let mut r = Run::new(0);
        assert!(r.fire());
        assert!(!r.fire());
        assert!(r.start_reload());
        assert!(!r.select(1));
        assert!(r.take(Weapon));
        assert!(r.select(1));
        for _ in 0..120 {
            r.tick(false, false);
        }
        assert_eq!(r.rounds[0], 29);
        assert_eq!(r.bag[0], 120);
        assert!(r.select(0));
        assert!(r.start_reload());
        for _ in 0..87 {
            r.tick(false, false);
        }
        assert_eq!(r.rounds[0], 30);
        assert_eq!(r.bag[0], 119);
    }

    #[test]
    fn magazine_changes_only_on_the_final_tick() {
        for (gun, duration) in [87, 114, 65].into_iter().enumerate() {
            let mut r = Run::new(gun);
            if gun == 2 {
                assert!(r.select(2));
                for _ in 0..15 {
                    r.tick(false, false);
                }
            }
            assert!(r.fire());
            assert!(r.start_reload());
            for elapsed in 1..duration {
                r.tick(false, false);
                assert_eq!(r.reload, duration - elapsed);
                assert_eq!(r.rounds[gun], MAG[gun] - 1);
                assert_eq!(r.bag[0], 90);
                assert!(!r.fire());
            }
            r.tick(false, false);
            assert_eq!(r.rounds[gun], MAG[gun]);
            assert_eq!(r.bag[0], if gun == 2 { 90 } else { 89 });
        }
    }

    #[test]
    fn staying_after_wave_five_keeps_evac_open_and_caps_the_crowd() {
        let mut r = Run::new(0);
        while r.wave < 6 {
            assert!(r.ticks < 20000);
            if r.spawn() {
                r.kill();
            }
            r.tick(false, false);
        }
        assert!(r.evac());
        for _ in 0..2000 {
            r.spawn();
            r.tick(false, false);
        }
        assert_eq!((r.live, r.pending), (18, 3));
        assert!(!r.spawn());
        for _ in 0..300 {
            r.tick(false, true);
        }
        assert!(r.over());
        let ticks = r.ticks;
        r.tick(true, false);
        assert_eq!(r.ticks, ticks);
    }
}
