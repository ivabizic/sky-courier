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
const HORIZONTAL_RESPONSE: f32 = 5.0;
const BRAKING_RESPONSE: f32 = 7.0;
const STOP_SPEED: f32 = 0.02;
const VERTICAL_RESPONSE: f32 = 6.0;
const ATTITUDE_RESPONSE: f32 = 9.0;
const MAX_BANK_ANGLE: f32 = 0.4;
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
        app.add_systems(
            OnEnter(crate::Screen::Playing),
            attach_broom.after(spawn_player),
        )
        .add_systems(
            Update,
            load_cargo
                .in_set(crate::Gameplay)
                .after(accept_order)
                .before(fly_broom),
        )
        .add_systems(
            Update,
            (unload_cargo, update_cargo_visibility)
                .chain()
                .in_set(crate::Gameplay)
                .after(check_delivery),
        )
        .add_systems(
            Update,
            (apply_wind, fly_broom)
                .chain()
                .in_set(crate::Gameplay)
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
    pub(super) in_wind_zone: bool,
    blocked_axes: BVec3,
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
        (
            &mut Transform,
            &mut Velocity,
            &mut LandedOn,
            Option<&mut Cargo>,
        ),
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
    if keys.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        direction += forward;
    }
    if keys.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        direction -= forward;
    }
    if keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        direction -= right;
    }
    if keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        direction += right;
    }

    let target_horizontal = direction.normalize_or_zero() * HORIZONTAL_SPEED;
    let braking = target_horizontal == Vec3::ZERO;
    let horizontal_response = if braking {
        BRAKING_RESPONSE
    } else {
        HORIZONTAL_RESPONSE
    };
    let climb = keys.pressed(KeyCode::Space);
    let descend = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let delta = time.delta_secs();

    for (mut transform, mut velocity, mut landed_on, cargo) in &mut players {
        let load = cargo_load_factor(cargo.as_deref());
        let target_vertical = if climb {
            MAX_CLIMB_SPEED / load
        } else if descend {
            -MAX_DESCENT_SPEED * load
        } else {
            -MAX_SINK_SPEED * load
        };
        let previous_flight = velocity.flight;
        let mut horizontal = previous_flight.with_y(0.0);
        horizontal.smooth_nudge(&target_horizontal, horizontal_response, delta);
        if braking && horizontal.length_squared() < STOP_SPEED * STOP_SPEED {
            horizontal = Vec3::ZERO;
        }
        let mut vertical = previous_flight.y;
        vertical.smooth_nudge(&target_vertical, VERTICAL_RESPONSE, delta);
        velocity.flight = horizontal.with_y(vertical);

        let previous = transform.translation;
        let approach_velocity = velocity.flight + velocity.wind;
        let contact = resolve_motion(previous, approach_velocity * delta, &houses, &pads);
        if delta > 0.0 {
            if let Some(mut cargo) = cargo {
                let new_contact = contact.blocked & !velocity.blocked_axes;
                let impact = Vec3::select(new_contact, approach_velocity, Vec3::ZERO);
                let speed_change = Vec3::select(
                    contact.blocked,
                    Vec3::ZERO,
                    velocity.flight - previous_flight,
                );
                cargo.apply_flight_damage(
                    speed_change.length(),
                    impact.length(),
                    velocity.in_wind_zone,
                    delta,
                );
            }
            velocity.blocked_axes = contact.blocked;
        }
        transform.translation = contact.position;
        landed_on.0 = contact.pad;
        if contact.blocked.y {
            velocity.flight.y = 0.0;
        }
        velocity.travel = if delta > 0.0 {
            (transform.translation - previous) / delta
        } else {
            Vec3::ZERO
        };

        update_broom_attitude(&mut transform, horizontal, target_horizontal, delta);
    }
}

fn update_broom_attitude(
    transform: &mut Transform,
    horizontal: Vec3,
    target_horizontal: Vec3,
    delta: f32,
) {
    let forward = if horizontal == Vec3::ZERO {
        transform.forward().with_y(0.0).normalize()
    } else {
        horizontal.normalize()
    };
    let right = forward.cross(Vec3::Y);
    let turn = target_horizontal.dot(right) / HORIZONTAL_SPEED;
    let speed_fraction = horizontal.length() / HORIZONTAL_SPEED;
    let bank = -MAX_BANK_ANGLE * turn * speed_fraction;
    let heading = Transform::IDENTITY.looking_to(forward, Vec3::Y).rotation;
    let attitude = heading * Quat::from_rotation_z(bank);
    transform
        .rotation
        .smooth_nudge(&attitude, ATTITUDE_RESPONSE, delta);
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
