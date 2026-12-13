use bevy::prelude::*;

use crate::{city::DeliveryCompleted, player::Player, shared::OrderAccepted};

#[derive(Component)]
pub struct Cargo {
    pub weight: f32,
    pub fragile: bool,
}

#[derive(Component)]
pub(super) struct CargoCrate;

pub(super) fn sync_cargo(
    mut commands: Commands,
    mut accepted: MessageReader<OrderAccepted>,
    mut completed: MessageReader<DeliveryCompleted>,
    player: Single<Entity, With<Player>>,
) {
    let order = accepted.read().last();
    if !completed.is_empty() {
        completed.clear();
        commands.entity(*player).remove::<Cargo>();
        return;
    }

    let Some(OrderAccepted(order)) = order else {
        return;
    };

    let cargo = Cargo {
        weight: order.weight,
        fragile: order.fragile,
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
    player: Single<Entity, With<Player>>,
) {
    if !completed.is_empty() {
        completed.clear();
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
