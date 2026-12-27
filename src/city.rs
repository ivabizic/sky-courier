use bevy::{asset::uuid::Uuid, prelude::*};
use crate::shared::HouseCollider;


use crate::{
    flight::{broom::HORIZONTAL_SPEED, cargo::Cargo, wind::spawn_wind_zones},
    player::{LandedOn, Player},
    shared::*,
};
const MAP_SIZE: f32 = 240.0;
const HOUSE_EDGE_MARGIN: f32 = 4.0;
const HOUSE_SPACING: f32 = 8.0;
const DELIVERY_REWARD: u32 = 5;
const DELIVERY_APPROACH_TIME: f32 = 30.0;

pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<OrderCreated>()
            .add_message::<OrderAccepted>()
            .add_message::<DeliveryCompleted>()
            .add_message::<DeliveryFailed>()
            .add_message::<DeliveryCancelled>()
            .add_systems(OnExit(crate::Screen::Playing), reset_orders)
            .init_resource::<OpenOrders>()
            .init_resource::<ActiveOrder>()
            .init_resource::<PlayerStats>()
            .insert_resource(OrderTimer(Timer::from_seconds(5.0, TimerMode::Repeating)))
            .insert_resource(SimpleRng(12345))
            .add_systems(
                OnEnter(crate::Screen::Playing),
                (spawn_debug_scene, spawn_city, spawn_wind_zones),
            )
            .add_systems(
                Update,
                (
                    create_orders,
                    collect_orders,
                    accept_order,
                    cancel_order,
                    check_delivery,
                )
                    .chain()
                    .in_set(crate::Gameplay),
            );
    }
}

fn reset_orders(mut commands: Commands, mut timer: ResMut<OrderTimer>) {
    commands.insert_resource(OpenOrders::default());
    commands.insert_resource(ActiveOrder::default());
    commands.insert_resource(PlayerStats::default());
    commands.insert_resource(SimpleRng(12345));
    timer.0.reset();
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

    fn next_coordinate(&mut self, limit: f32) -> f32 {
        const STEPS: usize = 1 << 24;
        let fraction = self.next_range(STEPS) as f32 / STEPS as f32;
        (2.0 * fraction - 1.0) * limit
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
        DespawnOnExit(crate::Screen::Playing),
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 20.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DespawnOnExit(crate::Screen::Playing),
        Mesh3d(meshes.add(Cuboid::new(MAP_SIZE, 1.0, MAP_SIZE))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.7, 0.4))),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
}

/// Häuser (Würfel), Landing Spots (gelbe Scheiben) und Villager (Kapseln).
fn spawn_city(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
   let house_scene = asset_server.load(
        GltfAssetLabel::Scene(0).from_asset("models/Houses.glb")
    );
    let spot_mesh = meshes.add(Cylinder::new(
        LandingSpot::RADIUS,
        LandingSpot::HALF_HEIGHT * 2.0,
    ));
    let spot_mat = materials.add(Color::srgb(1.0, 0.85, 0.2));
    let villager_mesh = meshes.add(Capsule3d::new(0.4, 1.0));
    let villager_mat = materials.add(Color::srgb(0.3, 0.4, 0.9));

    let names = [
        "Anna", "Ben", "Clara", "David", "Emma", "Felix", "Greta", "Hugo", "Ida", "Jonas", "Kira",
        "Lea", "Mara", "Noah", "Oskar", "Paul", "Rosa", "Sofia", "Theo", "Vera", "Anton", "Bruno",
        "Carla", "Dora", "Elin", "Frieda", "Hannah", "Jakob", "Lina", "Milo",
    ];
    let mut rng = SimpleRng(Uuid::new_v4().as_u128() as u64);
    let mut positions = Vec::<Vec2>::with_capacity(names.len());
    let limit = MAP_SIZE * 0.5 - HOUSE_EDGE_MARGIN;
    let spacing_squared = HOUSE_SPACING * HOUSE_SPACING;

    for (i, name) in names.into_iter().enumerate() {
        let position = loop {
            let candidate = Vec2::new(rng.next_coordinate(limit), rng.next_coordinate(limit));
            if candidate.length_squared() >= spacing_squared
                && positions
                    .iter()
                    .all(|other| other.distance_squared(candidate) >= spacing_squared)
            {
                break candidate;
            }
        };
        positions.push(position);
        let Vec2 { x, y: z } = position;
     
        let house_height = 6.15;
        let house_half_size = Vec3::new(2.42, house_height / 1.5, 3.075);

        commands.spawn((
            WorldAssetRoot(house_scene.clone()), 
            HouseCollider {                            
                half_size: house_half_size,
            },
            Transform::from_xyz(x, 0.0, z),
        ));


        let house_height = 4.5; // Höhe GLB-Hauses (ggf. später anpassen, falls das Modell höher/niedriger ist)

        commands.spawn((
            DespawnOnExit(crate::Screen::Playing),
            Name::new(format!("House_{i}")),
            HouseCollider {
                half_size: house.half_size,
            },
            Mesh3d(house_mesh.clone()),
            MeshMaterial3d(house_mat.clone()),
            Transform::from_xyz(x, house.half_size.y, z),
        ));
      
        let spot = commands
            .spawn((
                DespawnOnExit(crate::Screen::Playing),
                Name::new(format!("LandingSpot_{i}")),
                LandingSpot { id: i as u32 },
                Mesh3d(spot_mesh.clone()),
                MeshMaterial3d(spot_mat.clone()),
                Transform::from_xyz(x, house_height + LandingSpot::HALF_HEIGHT, z),
            ))
            .id();

        commands.spawn((
            DespawnOnExit(crate::Screen::Playing),
            Name::new(name),
            Villager {
                name: name.to_string(),
                home: spot,
            },
            Mesh3d(villager_mesh.clone()),
            MeshMaterial3d(villager_mat.clone()),
            Transform::from_xyz(x + 3.0, 0.9, z),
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
    player: Query<&Transform, With<Player>>,
    spots: Query<(&Name, &Transform), With<LandingSpot>>,
    mut writer: MessageWriter<OrderAccepted>,
) {
    if active.order.is_some() || open.0.is_empty() || !keys.just_pressed(KeyCode::KeyE) {
        return;
    }

    let mut order = open.0.remove(0);

    if let Ok((name, transform)) = spots.get(order.to) {
        if let Ok(player) = player.single() {
            let distance = player.translation.xz().distance(transform.translation.xz());
            let travel_time = (distance / HORIZONTAL_SPEED + DELIVERY_APPROACH_TIME).ceil();
            order.time_limit = order.time_limit.max(travel_time);
        }
        info!(
            "Auftrag angenommen! Ziel: {} bei {:?} ({:.0} s)",
            name, transform.translation, order.time_limit
        );
    }

    active.time_left = order.time_limit;
    active.failed = false;
    active.order = Some(order.clone());

    writer.write(OrderAccepted(order));
}
/// Bricht den aktiven Auftrag ab, wenn X gedrückt wird.
pub(crate) fn cancel_order(
    keys: Res<ButtonInput<KeyCode>>,
    mut active: ResMut<ActiveOrder>,
    mut writer: MessageWriter<DeliveryCancelled>,
) {
    // Nur wenn X gedrückt wurde UND ein Auftrag aktiv ist
    if active.order.is_none() || !keys.just_pressed(KeyCode::KeyX) {
        return;
    }

    active.order = None;
    active.time_left = 0.0;
    active.failed = false;

    writer.write(DeliveryCancelled);
    info!("Auftrag abgebrochen.");
}

/// Prüft, ob der Spieler den Auftrag rechtzeitig abliefert.
pub(crate) fn check_delivery(
    time: Res<Time>,
    mut active: ResMut<ActiveOrder>,
    player: Query<(&LandedOn, Option<&Cargo>), With<Player>>,
    mut completed: MessageWriter<DeliveryCompleted>,
    mut failed: MessageWriter<DeliveryFailed>,
    mut stats: ResMut<PlayerStats>,
) {
    if active.failed {
        return;
    }

    let Some(destination) = active.order.as_ref().map(|order| order.to) else {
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

    let Ok((landing, cargo)) = player.single() else {
        return;
    };

    if landing.0 == Some(destination) {
        let condition = cargo.map_or(1.0, Cargo::condition);
        let reward = (DELIVERY_REWARD as f32 * condition).round() as u32;
        active.order = None;
        active.time_left = 0.0;

        completed.write(DeliveryCompleted { reward });

        stats.completed_deliveries += 1;
        stats.money += reward;

        info!(
            "Lieferung erfolgreich! +{reward} Münzen (Frachtzustand {:.0} %)",
            condition * 100.0
        );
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
/// Wird gesendet, wenn der Spieler einen Auftrag mit X abbricht.
#[derive(Message)]
pub struct DeliveryCancelled;
