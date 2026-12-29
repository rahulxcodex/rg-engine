//! Small, scalar-only WebAssembly interface to the survival state machine.
use rg_modes::survival::{ITEMS, Run};
use std::cell::RefCell;

thread_local! {static RUN:RefCell<Run>=RefCell::new(Run::new(0));}

macro_rules! export {
    ($name:ident($($arg:ident : $ty:ty),* $(,)?) -> $ret:ty, $r:ident, $body:expr) => {
        #[doc = concat!("Browser binding for ", stringify!($name), ".")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg:$ty),*) -> $ret {
            RUN.with_borrow_mut(|$r| $body)
        }
    }
}
export!(reset(gun: usize) -> (), r, *r = Run::new(gun));
export!(
    step(sprint: bool, inside: bool) -> bool,
    r,
    r.tick(sprint, inside)
);
export!(
    take(id: usize) -> bool,
    r,
    ITEMS.get(id).is_some_and(|&i| r.take(i))
);
export!(
    consume(id: usize) -> bool,
    r,
    ITEMS.get(id).is_some_and(|&i| r.consume(i))
);
export!(select(id: usize) -> bool, r, r.select(id));
export!(hit(amount: u32) -> (), r, r.hit(amount));
export!(spawn()->bool,r,r.spawn());
export!(kill()->(),r,r.kill());
export!(fire()->bool,r,r.fire());
export!(reload()->bool,r,r.start_reload());
export!(evac()->bool,r,r.evac());
export!(
    bag(id: usize) -> u32,
    r,
    r.bag.get(id).copied().unwrap_or_default()
);
export!(ammo()->u32,r,r.rounds[r.gun]);
export!(gun()->usize,r,r.gun);
export!(reloading()->u32,r,r.reload);
macro_rules! getters { ($($name:ident),*)=>{$(export!($name()->u32,r,r.$name);)*}; }
getters!(
    health, shield, kills, wave, pending, live, delay, stamina, ticks, boost, hold
);

// Free roam has a finite population. Keep both magazines across weapon swaps.
export!(
    magazine(id: usize) -> u32,
    r,
    r.rounds.get(id).copied().unwrap_or_default()
);
export!(cooldown()->u32,r,r.cooldown);
export!(
    restore_roam(
        hp: u32,
        shield: u32,
        stamina: u32,
        rifle: u32,
        pistol: u32,
        reserve: u32,
        kits: u32,
        gun: usize,
        reload: u32,
        cooldown: u32,
        live: u32,
    ) -> bool,
    r,
    {
        if !(1..=100).contains(&hp)
            || shield > 100
            || stamina > 360
            || rifle > 30
            || pistol > 15
            || reserve > 150
            || kits > 3
            || !matches!(gun, 0 | 2)
            || reload > 87
            || cooldown > 15
            || live > 10000
        {
            return false;
        }
        *r = Run::new(0);
        r.health = hp;
        r.shield = shield;
        r.stamina = stamina;
        r.rounds[0] = rifle;
        r.rounds[2] = pistol;
        r.bag[0] = reserve;
        r.bag[1] = kits;
        r.gun = gun;
        r.reload = reload;
        r.cooldown = cooldown;
        r.pending = 1; // suppress wave advancement even after the last encounter
        r.live = live;
        true
    }
);
