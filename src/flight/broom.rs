use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{
    cargo::{Cargo, cargo_crate, load_cargo, unload_cargo, update_cargo_visibility},
    collision::{LandingPads, resolve_motion},
    delivery_trail::DeliveryTrailOrigin,
    wind::apply_wind,
};
use crate::{
    city::{accept_order, check_delivery},
    player::{LandedOn, Player, spawn_player},
    shared::HouseCollider,
    ui::camera::{DebugCameraState, FollowCamera, follow_player_camera, toggle_debug_camera},
};

pub(crate) const HORIZONTAL_SPEED: f32 = 6.0;
const TURN_DECAY_RATE: f32 = 14.0;
const GRAVITY: f32 = 9.8;
const BROOM_THRUST: f32 = 19.6;
const MAX_CLIMB_SPEED: f32 = 3.0;
const MAX_SINK_SPEED: f32 = 0.8;
const MAX_DESCENT_SPEED: f32 = 3.0;
const LOAD_FACTOR_PER_KG: f32 = 0.08;
const MAX_LOAD_FACTOR: f32 = 1.9;
const BROOM_HANDLE_LENGTH: f32 = 1.85;
const BROOM_HANDLE_CENTER: Vec3 = Vec3::new(0.0, -0.3, -0.2);
const TRAIL_OFFSET_FROM_HANDLE_CENTER: Vec3 = Vec3::new(0.0, 0.12, -BROOM_HANDLE_LENGTH / 2.0);

pub struct BroomPlugin;

impl Plugin for BroomPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, attach_broom.after(spawn_player))
            .add_systems(Update, load_cargo.after(accept_order).before(fly_broom))
            .add_systems(
                Update,
                (unload_cargo, update_cargo_visibility)
                    .chain()
                    .after(check_delivery),
            )
            .add_systems(
                Update,
                (apply_wind, fly_broom)
                    .chain()
                    .after(toggle_debug_camera)
                    .before(check_delivery)
                    .before(follow_player_camera)
                    .run_if(|camera: Res<DebugCameraState>| !camera.enabled),
            );
    }
}

#[derive(Component, Default)]
pub(crate) struct Velocity {
    pub(crate) flight: Vec3,
    pub(crate) wind: Vec3,
    pub(crate) travel: Vec3,
}

pub(crate) fn cargo_load_factor(cargo: Option<&Cargo>) -> f32 {
    cargo.map_or(1.0, |cargo| {
        (1.0 + cargo.weight.max(0.0) * LOAD_FACTOR_PER_KG).min(MAX_LOAD_FACTOR)
    })
}

fn fly_broom(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut players: Query<
        (&mut Transform, &mut Velocity, &mut LandedOn, Option<&Cargo>),
        With<Player>,
    >,
    camera: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    houses: Query<(&Transform, &HouseCollider), Without<Player>>,
    pads: LandingPads,
) {
    let Ok(camera) = camera.single() else {
        return;
    };

    let camera_forward = camera.forward();
    let forward = Vec3::new(camera_forward.x, 0.0, camera_forward.z).normalize_or_zero();
    let right = forward.cross(Vec3::Y);
    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += right;
    }

    let horizontal = direction.normalize_or_zero() * HORIZONTAL_SPEED;
    let (thrust, sink_limit) = if keys.pressed(KeyCode::Space) {
        (BROOM_THRUST, MAX_SINK_SPEED)
    } else if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        (-BROOM_THRUST, MAX_DESCENT_SPEED)
    } else {
        (0.0, MAX_SINK_SPEED)
    };
    let delta = time.delta_secs();

    for (mut transform, mut velocity, mut landed_on, cargo) in &mut players {
        let load = cargo.map_or(1.0, |cargo| {
            (1.0 + cargo.weight.max(0.0) * LOAD_FACTOR_PER_KG).min(MAX_LOAD_FACTOR)
        });
        velocity.flight.x = horizontal.x;
        velocity.flight.z = horizontal.z;
        velocity.flight.y = (velocity.flight.y + (thrust - GRAVITY * load) * delta)
            .clamp(-sink_limit * load, MAX_CLIMB_SPEED / load);

        let contact = resolve_motion(
            transform.translation,
            (velocity.flight + velocity.wind) * delta,
            &houses,
            &pads,
        );
        transform.translation = contact.position;
        landed_on.0 = contact.pad;
        if contact.vertical_blocked {
            velocity.flight.y = 0.0;
        }
        velocity.travel = if delta > 0.0 {
            (transform.translation - previous) / delta
        } else {
            Vec3::ZERO
        };

        if horizontal != Vec3::ZERO {
            let heading = Transform::IDENTITY.looking_to(horizontal, Vec3::Y).rotation;
            transform
                .rotation
                .smooth_nudge(&heading, TURN_DECAY_RATE, delta);
        }
    }
}

fn attach_broom(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player: Single<Entity, With<Player>>,
) {
    commands.entity(*player).insert((
        Velocity::default(),
        children![
            (
                Name::new("Broom Handle"),
                Mesh3d(meshes.add(Cylinder::new(0.05, BROOM_HANDLE_LENGTH))),
                MeshMaterial3d(materials.add(Color::srgb(0.38, 0.2, 0.09))),
                Transform::from_translation(BROOM_HANDLE_CENTER)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ),
            (
                DeliveryTrailOrigin,
                Transform::from_translation(BROOM_HANDLE_CENTER + TRAIL_OFFSET_FROM_HANDLE_CENTER,),
            ),
            (
                Name::new("Broom Bristles"),
                Mesh3d(meshes.add(Cone {
                    radius: 0.18,
                    height: 0.55,
                })),
                MeshMaterial3d(materials.add(Color::srgb(0.73, 0.5, 0.19))),
                Transform::from_xyz(0.0, -0.3, 0.85)
                    .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
            ),
            cargo_crate(&mut meshes, &mut materials),
        ],
    ));
}
