use bevy::prelude::*;

use crate::{
    flight::wind::spawn_wind_zones,
    player::Player,
    shared::*,
};
const MAP_SIZE: f32 = 240.0;

pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<OrderCreated>()
            .add_message::<OrderAccepted>()
            .add_message::<DeliveryCompleted>()
            .add_message::<DeliveryFailed>()
            .init_resource::<OpenOrders>()
            .init_resource::<ActiveOrder>()
            .init_resource::<PlayerStats>()
            .insert_resource(OrderTimer(Timer::from_seconds(5.0, TimerMode::Repeating)))
            .insert_resource(SimpleRng(12345))
            .add_systems(Startup, (spawn_debug_scene, spawn_city, spawn_wind_zones))
            .add_systems(
    Update,
    (
        create_orders,
        collect_orders,
        accept_order,
        check_delivery,
    )
        .chain(),
);
    }
}

#[derive(Resource)]
pub(crate) struct OrderTimer(Timer);

impl OrderTimer {
    pub(crate) fn seconds_until_next_order(&self) -> f32 {
        self.0.remaining_secs()
    }
}

/// Ein winziger Zufallsgenerator, damit wir kein extra Paket brauchen.
#[derive(Resource)]
struct SimpleRng(u64);

impl SimpleRng {
    fn next_range(&mut self, max: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % max
    }
}

/// Kamera, Licht und Boden. Die Kamera gehört später der Kamera-Person.
fn spawn_debug_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    /*
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 25.0, 30.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
     */
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 20.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(MAP_SIZE, 1.0, MAP_SIZE))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.7, 0.4))),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
}

/// Häuser (Würfel), Landing Spots (gelbe Scheiben) und Villager (Kapseln).
fn spawn_city(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let house_mesh = meshes.add(Cuboid::new(4.0, 3.0, 4.0));
    let house_mat = materials.add(Color::srgb(0.9, 0.6, 0.4));
    let spot_mesh = meshes.add(Cylinder::new(1.2, 0.2));
    let spot_mat = materials.add(Color::srgb(1.0, 0.85, 0.2));
    let villager_mesh = meshes.add(Capsule3d::new(0.4, 1.0));
    let villager_mat = materials.add(Color::srgb(0.3, 0.4, 0.9));

    let positions = [
        (-12.0, -8.0),
        (-4.0, 6.0),
        (8.0, -6.0),
        (14.0, 8.0),
        (0.0, -14.0),
    ];
    let names = ["Anna", "Ben", "Clara", "David", "Emma"];

    for (i, (x, z)) in positions.iter().enumerate() {
        commands.spawn((
            Name::new(format!("House_{i}")),
            Mesh3d(house_mesh.clone()),
            MeshMaterial3d(house_mat.clone()),
            Transform::from_xyz(*x, 1.5, *z),
        ));

        let spot = commands
            .spawn((
                Name::new(format!("LandingSpot_{i}")),
                LandingSpot { id: i as u32 },
                Mesh3d(spot_mesh.clone()),
                MeshMaterial3d(spot_mat.clone()),
                Transform::from_xyz(*x, 3.1, *z),
            ))
            .id();

        commands.spawn((
            Name::new(names[i]),
            Villager {
                name: names[i].to_string(),
                home: spot,
            },
            Mesh3d(villager_mesh.clone()),
            MeshMaterial3d(villager_mat.clone()),
            Transform::from_xyz(*x + 3.0, 0.9, *z),
        ));
    }
}

/// Alle 5 Sekunden entsteht ein zufälliger Auftrag.
fn create_orders(
    time: Res<Time>,
    mut timer: ResMut<OrderTimer>,
    mut rng: ResMut<SimpleRng>,
    villagers: Query<&Villager>,
    mut writer: MessageWriter<OrderCreated>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    let list: Vec<&Villager> = villagers.iter().collect();
    if list.len() < 2 {
        return;
    }
    let a = rng.next_range(list.len());
    let mut b = rng.next_range(list.len());
    while b == a {
        b = rng.next_range(list.len());
    }
    let order = Order {
        from: list[a].home,
        to: list[b].home,
        weight: 1.0 + rng.next_range(10) as f32,
        fragile: rng.next_range(4) == 0,
        time_limit: 60.0,
    };
    info!(
        "Neuer Auftrag: {} -> {} ({} kg, zerbrechlich: {}, {} s)",
        list[a].name, list[b].name, order.weight, order.fragile, order.time_limit
    );
    writer.write(OrderCreated(order));
}

/// Speichert neu erzeugte Aufträge in der Liste der offenen Aufträge.
fn collect_orders(mut reader: MessageReader<OrderCreated>, mut open: ResMut<OpenOrders>) {
    for message in reader.read() {
        open.0.push(message.0.clone());
        info!("Auftrag zur offenen Liste hinzugefügt!");
    }
}

/// Nimmt den ältesten offenen Auftrag an, wenn E gedrückt wird.
pub(crate) fn accept_order(
    keys: Res<ButtonInput<KeyCode>>,
    mut open: ResMut<OpenOrders>,
    mut active: ResMut<ActiveOrder>,
    spots: Query<(&Name, &Transform), With<LandingSpot>>,
    mut writer: MessageWriter<OrderAccepted>,
) {
    if active.order.is_some() || open.0.is_empty() || !keys.just_pressed(KeyCode::KeyE) {
        return;
    }

    let order = open.0.remove(0);

    active.time_left = order.time_limit;
    active.failed = false;
    active.order = Some(order.clone());

    if let Ok((name, transform)) = spots.get(order.to) {
        info!(
            "Auftrag angenommen! Ziel: {} bei {:?}",
            name, transform.translation
        );
    }

    writer.write(OrderAccepted(order));
}


/// Prüft, ob der Spieler den Auftrag rechtzeitig abliefert.
pub(crate) fn check_delivery(
    time: Res<Time>,
    mut active: ResMut<ActiveOrder>,
    player: Query<&Transform, With<Player>>,
    spots: Query<&Transform, With<LandingSpot>>,
    mut completed: MessageWriter<DeliveryCompleted>,
    mut failed: MessageWriter<DeliveryFailed>,
    mut stats: ResMut<PlayerStats>,
) {
    if active.failed {
        return;
    }

    let Some(order) = active.order.clone() else {
        return;
    };

    // Verbleibende Zeit herunterzählen.
    active.time_left -= time.delta_secs();

    // Zeitlimit überschritten?
    if active.time_left <= 0.0 {
        active.time_left = 0.0;
        active.failed = true;
        failed.write(DeliveryFailed);
        info!("Auftrag gescheitert! Drücke R zum Wiederholen oder X zum Abbrechen.");
        return;
    }

    let Ok(player_transform) = player.single() else {
        return;
    };

    let Ok(spot_transform) = spots.get(order.to) else {
        return;
    };

    // Abstand auf der horizontalen Spielebene berechnen.
    let player_pos = player_transform.translation;
    let spot_pos = spot_transform.translation;

    let horizontal_distance =
        Vec2::new(player_pos.x, player_pos.z)
            .distance(Vec2::new(spot_pos.x, spot_pos.z));

        info!(
    "Lieferungscheck: Spieler {:?}, Ziel {:?}, Abstand {:.2}",
    player_pos,
    spot_pos,
    horizontal_distance
);

    // Lieferung erfolgreich, wenn der Spieler nah genug am Ziel ist.
    if horizontal_distance < 5.0 {
        active.order = None;
        active.time_left = 0.0;

        let mut reward = 10;
        reward += (order.weight * 2.0) as u32;

        if order.fragile {
            reward += 5;
        }

        completed.write(DeliveryCompleted { reward });

        stats.completed_deliveries += 1;
        stats.money += reward;

        info!("Lieferung erfolgreich! +{} Geld", reward);
    }
}


/// Speichert alle Aufträge, die noch angenommen werden können.
#[derive(Resource, Default)]
pub struct OpenOrders(pub Vec<Order>);

/// Speichert den aktuell angenommenen Auftrag.
#[derive(Resource, Default)]
pub struct ActiveOrder {
    pub order: Option<Order>,
    pub time_left: f32,
    pub failed: bool,
}

/// Speichert die Statistiken des Spielers.
#[derive(Resource, Default)]
pub struct PlayerStats {
    pub completed_deliveries: u32,
    pub money: u32,
}

/// Wird gesendet, wenn eine Lieferung erfolgreich abgeschlossen wurde.
#[derive(Message)]
pub struct DeliveryCompleted {
    pub reward: u32,
}

/// Wird gesendet, wenn eine Lieferung fehlschlägt.
#[derive(Message)]
pub struct DeliveryFailed;
