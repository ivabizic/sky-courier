use bevy::prelude::*;

use crate::{
    city::{DeliveryCompleted, DeliveryFailed, DeliveryCancelled},
    player::Player,
    shared::OrderAccepted,
};

const MANEUVER_DAMAGE_PER_SPEED_CHANGE: f32 = 0.28;
const IMPACT_DAMAGE_PER_SPEED: f32 = 0.14;
const WIND_TOLERANCE_FACTOR: f32 = 0.8;

#[derive(Component)]
pub struct Cargo {
    pub weight: f32,
    pub fragile: bool,
    condition: f32,
}

impl Cargo {
    pub(crate) fn condition(&self) -> f32 {
        self.condition
    }

    pub(super) fn apply_flight_damage(
        &mut self,
        speed_change: f32,
        impact_speed: f32,
        in_wind_zone: bool,
        delta: f32,
    ) {
        let (safe_acceleration, safe_impact_speed) = if self.fragile {
            (42.0, 1.7)
        } else {
            (45.0, 2.4)
        };
        let tolerance = if in_wind_zone {
            WIND_TOLERANCE_FACTOR
        } else {
            1.0
        };
        let maneuver_damage = (speed_change - safe_acceleration * tolerance * delta).max(0.0)
            * MANEUVER_DAMAGE_PER_SPEED_CHANGE;
        let impact_damage =
            (impact_speed - safe_impact_speed * tolerance).max(0.0) * IMPACT_DAMAGE_PER_SPEED;
        self.condition = (self.condition - maneuver_damage - impact_damage).max(0.0);
    }
}

#[derive(Component)]
pub(super) struct CargoCrate;

pub(super) fn load_cargo(
    mut commands: Commands,
    mut accepted: MessageReader<OrderAccepted>,
    player: Single<Entity, With<Player>>,
) {
    let Some(OrderAccepted(order)) = accepted.read().last() else {
        return;
    };

    let cargo = Cargo {
        weight: order.weight,
        fragile: order.fragile,
        condition: 1.0,
    };
    info!(
        "loaded fright: {} kg, fragile: {}",
        cargo.weight, cargo.fragile
    );
    commands.entity(*player).insert(cargo);
}

pub(super) fn unload_cargo(
    mut commands: Commands,
    mut completed: MessageReader<DeliveryCompleted>,
    mut failed: MessageReader<DeliveryFailed>,
    mut cancelled: MessageReader<DeliveryCancelled>,
    player: Single<Entity, With<Player>>,
) {
    let mut should_unload = false;

    if !completed.is_empty() || !cancelled.is_empty() {
        completed.clear();
        cancelled.clear();
        should_unload = true;
    }

    if !failed.is_empty() {
        failed.clear();
        should_unload = true;
    }

    if should_unload {
        commands.entity(*player).remove::<Cargo>();
    }
}

pub(super) fn cargo_crate(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> impl Bundle {
    (
        Name::new("Cargo Crate"),
        CargoCrate,
        Mesh3d(meshes.add(Cuboid::new(0.48, 0.42, 0.42))),
        MeshMaterial3d(materials.add(Color::srgb(0.9, 0.64, 0.32))),
        Transform::from_xyz(0.0, -0.04, 0.72),
        Visibility::Hidden,
    )
}

pub(super) fn update_cargo_visibility(
    loaded: Query<(), With<Cargo>>,
    mut crates: Query<(&ChildOf, &mut Visibility), With<CargoCrate>>,
) {
    for (parent, mut visibility) in &mut crates {
        let target = if loaded.contains(parent.parent()) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(target);
    }
}
