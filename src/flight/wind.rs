use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::broom::Velocity;
use crate::{player::Player, shared::WindZone};

const WIND_DRAG: f32 = 5.0;

pub(super) fn apply_wind(
    time: Res<Time>,
    zones: Query<(&WindZone, &Transform)>,
    mut players: Query<(&Transform, &mut Velocity), With<Player>>,
) {
    for (player, mut velocity) in &mut players {
        let mut accelerations = zones
            .iter()
            .filter_map(|(zone, center)| {
                zone.acceleration_at(center.translation, player.translation)
            })
            .peekable();
        velocity.in_wind_zone = accelerations.peek().is_some();
        let acceleration = accelerations.sum::<Vec3>();

        velocity
            .wind
            .smooth_nudge(&(acceleration / WIND_DRAG), WIND_DRAG, time.delta_secs());
    }
}

pub(crate) fn spawn_wind_zones(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let marker_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.85, 0.95),
        unlit: true,
        ..default()
    });
    let arrow_mesh = meshes.add(Triangle2d::new(
        Vec2::new(-0.65, -0.5),
        Vec2::new(0.65, -0.5),
        Vec2::new(0.0, 0.9),
    ));
    let flat = Quat::from_rotation_x(-FRAC_PI_2);

    for (name, center, radius, direction, strength) in [
        (
            "Central Wind Zone",
            Vec3::new(0.0, 4.0, -13.0),
            10.0,
            Dir3::X,
            7.0,
        ),
        (
            "East Wind Zone",
            Vec3::new(48.0, 6.0, -38.0),
            16.0,
            Dir3::NEG_Z,
            8.0,
        ),
        (
            "West Wind Zone",
            Vec3::new(-62.0, 8.0, 28.0),
            20.0,
            Dir3::NEG_X,
            9.0,
        ),
    ] {
        let ground = Vec3::new(0.0, 0.025 - center.y, 0.0);
        let footprint = (radius * radius - center.y * center.y).sqrt();
        let yaw = (-direction.x).atan2(-direction.z);
        let arrow_rotation = Quat::from_rotation_y(yaw) * flat;

        commands
            .spawn((
                DespawnOnExit(crate::Screen::Playing),
                Name::new(name),
                WindZone {
                    radius,
                    direction,
                    strength,
                },
                Transform::from_translation(center),
                Visibility::default(),
            ))
            .with_children(|zone| {
                zone.spawn((
                    Mesh3d(meshes.add(Annulus::new(footprint - 0.2, footprint))),
                    MeshMaterial3d(marker_material.clone()),
                    Transform::from_translation(ground).with_rotation(flat),
                ));
                for offset in [-0.5, 0.0, 0.5] {
                    zone.spawn((
                        Mesh3d(arrow_mesh.clone()),
                        MeshMaterial3d(marker_material.clone()),
                        Transform::from_translation(ground + *direction * footprint * offset)
                            .with_rotation(arrow_rotation),
                    ));
                }
            });
    }
}
