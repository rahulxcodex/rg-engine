//! Acceptance tests for scene lifetimes, typed rules, and agent decisions.

use glam::{Quat, Vec3};
use rg_audio::{HearingStimulus, HearingStimulusClass};
use rg_core::{EntityId, EventId, Pose, RegionId, SystemId};
use rg_world::ai::{Goal, Guard, Link, NavError, Navigation, WaypointId};
use rg_world::scene::{Object, ObjectId, Scene, SceneError};
use rg_world::script::{FlagId, Node, Script, ScriptError, ScriptRunner, Trigger};
use std::num::NonZeroU32;

fn object(id: u64, parent: Option<u64>) -> Object {
    Object {
        id: ObjectId(id),
        parent: parent.map(ObjectId),
        local_pose: Pose::IDENTITY,
        enabled: true,
    }
}

#[test]
fn scene_composes_poses_and_retires_owned_children() {
    let mut parent = object(6, None);
    parent.local_pose = Pose::new(
        Vec3::X * 10.0,
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
    )
    .unwrap();
    let mut child = object(2, Some(6));
    child.local_pose = Pose::at(Vec3::X * 2.0).unwrap();
    let mut grandchild = object(1, Some(2));
    grandchild.enabled = false;
    let mut scene = Scene::stage(3, [grandchild, child, parent]).unwrap();
    let parent = scene.resolve(parent.id).unwrap();
    let child = scene.resolve(child.id).unwrap();
    let grandchild = scene.resolve(grandchild.id).unwrap();

    let position = scene.get(child).unwrap().world_pose().position();
    assert!(position.abs_diff_eq(Vec3::new(10.0, 0.0, -2.0), 1e-5));
    scene.set_enabled(parent, false).unwrap();
    assert!(!scene.get(child).unwrap().is_enabled());
    scene.set_enabled(parent, true).unwrap();
    assert!(scene.get(child).unwrap().is_enabled());
    assert!(!scene.get(grandchild).unwrap().is_enabled());

    assert_eq!(scene.retire(parent).unwrap(), [grandchild, child, parent]);
    assert!(scene.get(child).is_none());
}

#[test]
fn bad_scene_replacements_leave_the_live_epoch_intact() {
    let mut scene = Scene::stage(1, [object(1, None)]).unwrap();
    let old = scene.resolve(ObjectId(1)).unwrap();
    assert_eq!(
        scene.replace(2, [object(1, Some(2)), object(2, Some(1))]),
        Err(SceneError::ParentCycle(ObjectId(1)))
    );
    assert!(matches!(
        scene.replace(2, [object(2, Some(9))]),
        Err(SceneError::MissingParent { .. })
    ));
    assert_eq!(
        scene.replace(2, [object(1, None), object(1, None)]),
        Err(SceneError::Duplicate(ObjectId(1)))
    );
    assert_eq!(scene.epoch(), 1);
    assert!(scene.get(old).is_some());
    assert_eq!(scene.replace(1, []), Err(SceneError::StaleEpoch));

    scene.replace(2, [object(1, None)]).unwrap();
    assert!(scene.get(old).is_none());
    assert_eq!(scene.resolve(ObjectId(1)), Some(EntityId::new(2, 1)));
}

fn flag(next: usize) -> Node {
    Node::SetFlag {
        flag: FlagId(1),
        value: true,
        next,
    }
}

fn trigger(owner: EntityId, tick: u64) -> Trigger {
    Trigger {
        owner,
        fact: EventId {
            epoch: owner.epoch,
            tick,
            system: SystemId::Physics,
            order: 0,
        },
    }
}

#[test]
fn script_validates_immediate_cycles_and_waits() {
    assert!(matches!(
        Script::new(0, vec![flag(0)]),
        Err(ScriptError::ImmediateCycle)
    ));
    assert!(matches!(
        Script::new(0, vec![flag(1)]),
        Err(ScriptError::InvalidEdge(0))
    ));
    assert!(matches!(
        Script::new(0, vec![Node::Wait { ticks: 0, next: 0 }]),
        Err(ScriptError::ZeroWait(0))
    ));
    assert!(Script::new(0, vec![flag(1), Node::Wait { ticks: 1, next: 0 }]).is_ok());
}

#[test]
fn duplicate_facts_resume_once_and_stale_waits_are_canceled() {
    let mut scene = Scene::stage(1, [object(7, None), object(4, None)]).unwrap();
    let a = scene.resolve(ObjectId(4)).unwrap();
    let b = scene.resolve(ObjectId(7)).unwrap();
    let script = Script::new(
        0,
        vec![
            Node::IfEnabled {
                object: ObjectId(4),
                yes: 1,
                no: 3,
            },
            Node::Wait { ticks: 2, next: 2 },
            flag(3),
            Node::End,
        ],
    )
    .unwrap();
    let mut runner = ScriptRunner::new(script);
    let a_fact = trigger(a, 4);
    let b_fact = trigger(b, 4);
    assert!(
        runner
            .advance(4, &scene, &[b_fact, a_fact, a_fact])
            .unwrap()
            .requests
            .is_empty()
    );

    scene.set_enabled(b, false).unwrap();
    assert!(runner.advance(5, &scene, &[]).unwrap().requests.is_empty());
    scene.set_enabled(b, true).unwrap();
    let due = runner.advance(6, &scene, &[b_fact]).unwrap();
    assert_eq!(due.requests.len(), 1);
    assert_eq!(due.requests[0].trigger, a_fact);
    assert!(matches!(
        runner.advance(6, &scene, &[]),
        Err(ScriptError::TickOrder)
    ));

    runner.advance(7, &scene, &[trigger(a, 7)]).unwrap();
    scene.replace(2, [object(4, None)]).unwrap();
    let replacement = scene.resolve(ObjectId(4)).unwrap();
    let mut stale_fact = trigger(replacement, 9);
    stale_fact.fact.epoch = 1;
    assert!(
        runner
            .advance(9, &scene, &[stale_fact])
            .unwrap()
            .requests
            .is_empty()
    );
}

#[test]
fn failed_wait_discards_requests_from_its_activation_slice() {
    let scene = Scene::stage(1, [object(4, None)]).unwrap();
    let owner = scene.resolve(ObjectId(4)).unwrap();
    let mut runner =
        ScriptRunner::new(Script::new(0, vec![flag(1), Node::Wait { ticks: 2, next: 0 }]).unwrap());
    let fact = trigger(owner, u64::MAX - 1);
    let output = runner.advance(u64::MAX - 1, &scene, &[fact]).unwrap();
    assert!(output.requests.is_empty());
    assert_eq!(output.rejected, [fact]);
}

fn waypoint(id: u32) -> WaypointId {
    WaypointId(id)
}

fn link(from: u32, to: u32, cost: u32) -> Link {
    Link {
        from: waypoint(from),
        to: waypoint(to),
        cost: NonZeroU32::new(cost).unwrap(),
        open: true,
    }
}

#[test]
fn navigation_uses_cost_and_stable_ties_then_replans_on_link_closure() {
    let points = (1..=4).rev().map(|id| (waypoint(id), Vec3::X * id as f32));
    let mut nav = Navigation::new(
        points,
        [
            link(3, 4, 1),
            link(1, 3, 1),
            link(1, 4, 9),
            link(1, 2, 1),
            link(2, 4, 1),
        ],
    )
    .unwrap();
    assert_eq!(
        nav.route(waypoint(1), waypoint(4), 1),
        Err(NavError::BudgetExhausted)
    );
    assert_eq!(
        nav.route(waypoint(1), waypoint(4), 3).unwrap().unwrap(),
        [waypoint(1), waypoint(2), waypoint(4)]
    );
    nav.set_open(waypoint(2), waypoint(4), false).unwrap();
    assert_eq!(
        nav.route(waypoint(1), waypoint(4), 3).unwrap().unwrap(),
        [waypoint(1), waypoint(3), waypoint(4)]
    );
    assert_eq!(nav.route(waypoint(4), waypoint(1), 3).unwrap(), None);
}

#[test]
fn guard_uses_only_region_markers_for_coarse_hearing_and_expires_memory() {
    let a = waypoint(1);
    let b = waypoint(2);
    let nav = Navigation::new([(a, Vec3::ZERO), (b, Vec3::X * 10.0)], []).unwrap();
    let mut guard = Guard::new(a, NonZeroU32::new(10).unwrap());
    let mut stimulus = HearingStimulus {
        tick: 20,
        class: HearingStimulusClass::Movement,
        region: Some(RegionId(1)),
        approx_position: Some(Vec3::ZERO),
        uncertainty_radius_m: 1.0,
        margin_db_quantized: 3,
        region_only: true,
    };
    guard.observe_hearing(19, stimulus, &nav, |_| Some(b));
    assert_eq!(guard.goal(19), Goal::Patrol(a));
    guard.observe_hearing(20, stimulus, &nav, |region| {
        (region == RegionId(1)).then_some(b)
    });

    stimulus.tick = 19;
    guard.observe_hearing(21, stimulus, &nav, |_| Some(a));
    assert_eq!(guard.goal(29), Goal::Investigate(b));
    assert_eq!(guard.goal(30), Goal::Patrol(a));

    stimulus.tick = 31;
    guard.observe_hearing(31, stimulus, &nav, |_| Some(b));
    guard.clear_hearing();
    assert_eq!(guard.goal(31), Goal::Patrol(a));
}
