//! Small, scalar-only WebAssembly interface to the survival state machine.
use rg_modes::survival::{ITEMS, Run};
use std::cell::RefCell;

thread_local! {static RUN:RefCell<Run>=RefCell::new(Run::new(0));}

macro_rules! export {
    ($name:ident($($arg:ident : $ty:ty),*) -> $ret:ty, $r:ident, $body:expr) => {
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
