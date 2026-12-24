//! Headless reference case for the audio, bot input, and physics handoff.

use crate::{ACTOR, Input, Replay, run_replay};
use glam::{Vec2, Vec3};
use rg_audio::{
    HearingConfig, PortalGraph, SoundOccurrenceKind, SoundPropagationEngine, WorldSoundEvent,
};
use rg_core::{
    ActionId, AudiencePolicy, CueKey, EventId, GrantRevision, NoOcclusion, RegionId, RoomId,
    SeatId, SoundBankId, SystemId, TeamDisclosureRule, TeamId,
};
use rg_input::BotIntentInput;
use rg_physics::PhysicsError;
use rg_world::ai::{Goal, Guard, Link, Navigation, WaypointId};
use std::num::NonZeroU32;

const APPROACH: WaypointId = WaypointId(1);
const INVESTIGATE: WaypointId = WaypointId(2);
const REGION: RegionId = RegionId(2);
const SEAT: SeatId = SeatId(1);

/// Run the reference room with a guard investigating an authorized region-only audio cue.
pub fn bot_replay(render_rate: u32) -> Result<Replay, PhysicsError> {
    let mut navigation = Navigation::new(
        [
            (APPROACH, Vec3::new(0.0, 0.0, 0.4)),
            (INVESTIGATE, Vec3::new(0.0, 0.0, -4.4)),
        ],
        [Link {
            from: APPROACH,
            to: INVESTIGATE,
            cost: NonZeroU32::new(1).unwrap(),
            open: false,
        }],
    )
    .map_err(|_| PhysicsError::InvalidInput)?;
    let mut guard = Guard::new(APPROACH, NonZeroU32::new(360).unwrap());
    let mut propagation =
        SoundPropagationEngine::new(PortalGraph::new(8), HearingConfig::default());
    run_replay(render_rate, |room| {
        let (_, frame) = room.frames();
        if frame.tick == 0 {
            let cue = room_cue();
            let rule = TeamDisclosureRule {
                owner_team: TeamId(2),
                exact_revealed_to_enemies: false,
                hint_region: Some(REGION),
                revision: GrantRevision(1),
            };
            let stimulus = propagation
                .evaluate_hearing(
                    &cue,
                    SEAT,
                    Some(TeamId(1)),
                    frame.eye,
                    RoomId(1),
                    &rule,
                    &NoOcclusion,
                )
                .ok_or(PhysicsError::InvalidInput)?;
            guard.observe_hearing(frame.tick, stimulus, &navigation, |region| {
                (region == REGION).then_some(INVESTIGATE)
            });
        }

        // The door is open to this standing capsule once its bottom is at 1.89 m.
        navigation
            .set_open(APPROACH, INVESTIGATE, frame.door.position().y >= 3.25)
            .map_err(|_| PhysicsError::InvalidInput)?;
        let goal = match guard.goal(frame.tick) {
            Goal::Patrol(point) | Goal::Investigate(point) => point,
        };
        let current = navigation
            .nearest(frame.feet)
            .ok_or(PhysicsError::InvalidInput)?;
        let next_waypoint = navigation
            .route(current, goal, 2)
            .map_err(|_| PhysicsError::InvalidInput)?
            .and_then(|route| route.get(1).copied())
            .unwrap_or(current);
        let target = navigation
            .position(next_waypoint)
            .ok_or(PhysicsError::InvalidInput)?;
        let delta = target - frame.feet;
        let movement = Vec2::new(delta.x, -delta.z);
        let bot = BotIntentInput {
            desired_move: if movement.length_squared() > 0.08 * 0.08 {
                movement * 3.0
            } else {
                Vec2::ZERO
            },
            pressed: if frame.tick == 145 {
                vec![ActionId::Interact]
            } else {
                Vec::new()
            },
            ..Default::default()
        };
        let tick = frame.tick + 1;
        let command = bot.into_tick_command(ACTOR.owner.epoch, SEAT, tick as u32, tick);
        command.validate().map_err(|_| PhysicsError::InvalidInput)?;

        let (yaw, pitch) = command.aim_angles_rad();
        Ok(Input {
            movement: command.move_vec(),
            yaw,
            pitch,
            crouch: command.is_held(ActionId::Crouch),
            sprint: command.is_held(ActionId::Sprint),
            jump: command.was_pressed(ActionId::Jump),
            toggle_door: command.was_pressed(ActionId::Interact),
            ..Default::default()
        })
    })
}

fn room_cue() -> WorldSoundEvent {
    let event_id = EventId {
        epoch: ACTOR.owner.epoch,
        tick: 0,
        system: SystemId::Audio,
        order: 0,
    };
    let kind = SoundOccurrenceKind::Ambience {
        bank: SoundBankId(1),
    };
    WorldSoundEvent {
        event_id,
        cue_key: CueKey::for_event(event_id, kind.kind_tag(), 0),
        source_actor: None,
        source_gen: 0,
        source_team: Some(TeamId(2)),
        source_owner_seat: None,
        audience: AudiencePolicy::Public,
        world_position: Vec3::new(-2.0, 0.8, -6.0),
        room: RoomId(2),
        coarse_region: Some(REGION),
        loudness_db_at_ref: 60.0,
        reference_radius_m: 1.0,
        max_range_m: 20.0,
        kind,
        subtitle_key: None,
        is_predicted: false,
        layers: Vec::new(),
        tick: 0,
        priority: 0,
    }
}
