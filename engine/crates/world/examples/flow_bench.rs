//! Compare 64 independent routes with constructing and sampling one field.
use glam::Vec3;
use rg_world::ai::{Link, Navigation, WaypointId as W};
use std::{hint::black_box, num::NonZeroU32, time::Instant};
fn main() {
    let mut links = vec![];
    for id in 0..1024 {
        for n in [id + 1, id + 32] {
            if n >= 1024 || (n == id + 1 && n % 32 == 0) {
                continue;
            }
            for (from, to) in [(id, n), (n, id)] {
                links.push(Link {
                    from: W(from),
                    to: W(to),
                    open: true,
                    cost: NonZeroU32::MIN,
                });
            }
        }
    }
    let mut nav = Navigation::new(
        (0..1024).map(|i| (W(i), Vec3::new((i % 32) as f32, 0., (i / 32) as f32))),
        links,
    )
    .unwrap();
    for i in 0..6 {
        let goal = W(1023 - i % 2);
        let now = Instant::now();
        let mut sum = 0;
        for a in 0..64 {
            sum += black_box(nav.route(W(a * 13), goal, 1024).unwrap().unwrap()).len() - 1;
        }
        let separate = now.elapsed();
        let now = Instant::now();
        let field = nav.flow_field(goal, 1024).unwrap();
        let mut costs = 0;
        for a in 0..64 {
            black_box(field.next_step(W(a * 13)));
            costs += field.cost(W(a * 13)).unwrap();
        }
        let shared = now.elapsed();
        assert_eq!(sum as u64, costs);
        println!("64 routes {separate:?}, field and 64 lookups {shared:?}");
    }
}
