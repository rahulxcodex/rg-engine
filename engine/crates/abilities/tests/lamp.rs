use rg_abilities::*;
use std::collections::BTreeMap;
struct Bench;
impl Scene for Bench {
    fn query(&self, _: Shape, _: Option<Contact>) -> Vec<Hit> {
        panic!("lamp needs no query")
    }
}
fn lamp() -> (Catalog, Actor) {
    let battery = Pool {
        cap: 100,
        initial: 55,
        delay: 180,
        cadence: Some(30),
    };
    let lamp = Action {
        shape: Shape::Owner,
        windup: 6,
        recovery: 24,
        cooldown: 360,
        group: 5,
        shared: 120,
        costs: BTreeMap::from([(1, 20)]),
        required: 0,
        blocked: 1,
        effects: vec![Effect::Modifier {
            attribute: 3,
            factor: 2.,
            duration: 30,
        }],
        cue: 10,
    };
    let c = Catalog::new(
        1,
        BTreeMap::from([(1, battery)]),
        BTreeMap::from([(4, lamp)]),
    )
    .unwrap();
    let mut a = Actor::new(17, &c);
    a.grant(4, 8);
    a.grant(4, 9);
    (c, a)
}
#[test]
fn worked_trace() {
    for fps in [30, 60, 120] {
        let (c, mut a) = lamp();
        let mut commits = vec![];
        for frame in 1..=6 * fps {
            while a.now() < frame * 60 / fps {
                let t = a.now();
                let events = a.step(
                    &c,
                    Input {
                        cast: matches!(t, 100 | 101).then_some(4),
                        seq: 1,
                        ..Input::default()
                    },
                    &Bench,
                );
                if matches!(events.as_slice(), [Event::Commit { .. }]) {
                    commits.push(t)
                }
                match t {
                    100 | 101 => assert_eq!(a.pool(1), Some((55, 20, None))),
                    106 => {
                        assert_eq!(a.recovery(), 23);
                        assert_eq!(a.factor(&c, 3), 2.);
                        assert_eq!(a.factor(&c, 4), 1.)
                    }
                    150 => {
                        assert_eq!(a.pool(1), Some((35, 0, Some(165))));
                        assert_eq!(a.cooldown(&c, 4), Some((315, 75)))
                    }
                    315 => assert_eq!(a.pool(1).unwrap().0, 35),
                    316 => assert_eq!(a.pool(1).unwrap().0, 36),
                    _ => {}
                }
            }
        }
        assert_eq!(commits, [106]);
    }
}
#[test]
fn last_source_releases_and_priorities_are_exclusive() {
    let (c, mut a) = lamp();
    a.step(
        &c,
        Input {
            cast: Some(4),
            ..Input::default()
        },
        &Bench,
    );
    a.revoke(4, 8);
    assert!(a.winding().is_some());
    a.revoke(4, 9);
    assert_eq!(a.pool(1), Some((55, 0, None)));
    let input = Input {
        seq: 1,
        cast: Some(4),
        fire: Some(2),
        ..Input::default()
    };
    assert_eq!(
        a.step(&c, input, &Bench),
        [Event::Reject(Reason::Locked), Event::Gear(Gear::Fire)]
    );
    a.step(&c, Input::default(), &Bench);
    assert_eq!(
        a.step(
            &c,
            Input {
                seq: 2,
                reload: Some(3),
                throw: Some(1),
                ..input
            },
            &Bench
        ),
        [Event::Gear(Gear::Reload)]
    );
}
#[test]
fn cycle_and_budget_errors_are_specific() {
    use progression::*;
    let node = |id| Node {
        wallet: 5,
        price: 1,
        requires: Build::from([id]),
        excludes: Build::new(),
        entitlement: None,
        refundable: true,
    };
    assert!(matches!(
        Tree::new(BTreeMap::from([(1, node(2)), (2, node(1))])),
        Err(Error::Cycle(_))
    ));
    let tree = Tree::new(BTreeMap::from([
        (
            1,
            Node {
                requires: Build::new(),
                ..node(1)
            },
        ),
        (2, node(1)),
    ]))
    .unwrap();
    let mut ledger = Ledger::default();
    ledger.grant(7, 5, 1);
    assert_eq!(
        ledger.refit(&tree, Build::from([2]), &Build::new()),
        Err(Error::Missing(2, 1))
    );
    assert_eq!(
        ledger.refit(&tree, Build::from([1, 2]), &Build::new()),
        Err(Error::Funds(5))
    );
    assert!(ledger.learned().is_empty());
}
