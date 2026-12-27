use crate::shared::HouseCollider;
use bevy::{
    asset::{RenderAssetUsages, uuid::Uuid},
    mesh::{PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use bevy::shader::ShaderRef::Path;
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
            .init_resource::<OrderFeedbackMessage>()
             .add_systems(Startup, setup_order_feedback_banner)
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
                    check_delivery,
                    animate_grass,
                    handle_failed_order,
                    update_order_feedback_banner,
                )
                    .chain(),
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

#[derive(Component)]
struct GrassField {
    base_positions: Vec<[f32; 3]>,
    tip_weights: Vec<f32>, // 0.0 = Wurzel (fest), 1.0 = Spitze (beweglich)
}

/// Berechnet die Geländehöhe an (x, z).
/// Außerhalb der Stadtmitte entstehen sanfte Low-Poly-Hügel,
/// während der Bereich der Häuser nahe y = 0.0 bleibt, damit nichts schwebt.
fn terrain_height(x: f32, z: f32) -> f32 {
    let dist_from_center = Vec2::new(x, z).length();
    // Sanfter Übergang: Innen (wo Häuser stehen) flach bei 0.0, nach außen hin hügelig
    let edge_factor = ((dist_from_center - 35.0) / 55.0).clamp(0.0, 1.0);

    let wave1 = (x * 0.06).sin() * (z * 0.06).cos() * 1.2;
    let wave2 = ((x + z) * 0.13).sin() * 0.4;
    (wave1 + wave2) * edge_factor
}

/// Kamera, Licht, Low-Poly-Boden und wehendes Gras.
fn spawn_debug_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        DespawnOnExit(crate::Screen::Playing),
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 20.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // 1. Unterteiltes Plane-Mesh als Low-Poly-Terrain
    let subdivisions = 80; // Feineres Raster -> deutlich dichtere Grasverteilung
    let mut terrain_mesh = Mesh::from(
        Plane3d::default()
            .mesh()
            .size(MAP_SIZE, MAP_SIZE)
            .subdivisions(subdivisions),
    );

    let mut grass_positions = Vec::new();
    let mut rng = SimpleRng(98765);

    if let Some(VertexAttributeValues::Float32x3(positions)) =
        terrain_mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for pos in positions.iter_mut() {
            let h = terrain_height(pos[0], pos[2]);
            pos[1] = h;

            // 95 % Abdeckung und 4 Büschel pro Rasterpunkt für einen dichten Grasteppich
            if rng.next_range(100) < 85 {
                for _ in 0..2 {
                    let offset_x = rng.next_coordinate(2.0);
                    let offset_z = rng.next_coordinate(2.0);
                    let gx = (pos[0] + offset_x).clamp(-MAP_SIZE * 0.49, MAP_SIZE * 0.49);
                    let gz = (pos[2] + offset_z).clamp(-MAP_SIZE * 0.49, MAP_SIZE * 0.49);
                    grass_positions.push(Vec3::new(gx, terrain_height(gx, gz), gz));
                }
            }
        }
    }

    // Echter Low-Poly-Look durch getrennte Dreiecks-Normalen
    terrain_mesh.duplicate_vertices();
    terrain_mesh.compute_flat_normals();

    commands.spawn((
        Name::new("LowPolyTerrain"),
        Mesh3d(meshes.add(terrain_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.7, 0.4),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::IDENTITY,
    ));

    // 2. Low-Poly-Gras als ein gemeinsames Mesh spawnen
    let (grass_mesh, grass_field) = build_low_poly_grass_mesh(&grass_positions);
    commands.spawn((
    
        Name::new("LowPolyGrass"),
        grass_field,
        Mesh3d(meshes.add(grass_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.78, 0.45),
            perceptual_roughness: 0.9,
            cull_mode: None,
            ..default()
        })),
        Transform::IDENTITY,
    ));

   
}

/// Baut aus allen Graspositionen ein einzelnes, performantes Low-Poly-Mesh.
fn build_low_poly_grass_mesh(positions: &[Vec3]) -> (Mesh, GrassField) {
    let mut vertices = Vec::with_capacity(positions.len() * 27);
    let mut tip_weights = Vec::with_capacity(positions.len() * 27);

    for (i, &base) in positions.iter().enumerate() {
        for blade in 0..3 {
            let angle = (blade as f32) * 2.1 + (i as f32) * 0.37;
            let ox = angle.cos() * 0.18;
            let oz = angle.sin() * 0.18;

            let h = 0.45 + ((i + blade) % 5) as f32 * 0.1;
            let w = 0.11; // Breiter als vorher (0.06) -> füllt die Fläche deutlich dichter

            let ground_y = base.y + 0.005;

            let p0 = [base.x + ox - w, ground_y, base.z + oz - w];
            let p1 = [base.x + ox + w, ground_y, base.z + oz - w];
            let p2 = [base.x + ox, ground_y, base.z + oz + w];
            let tip = [base.x + ox, ground_y + h, base.z + oz];

            // 3 Dreiecke direkt ohne Indices hinzufügen -> compute_flat_normals() funktioniert sofort
            vertices.extend_from_slice(&[p0, p1, tip, p1, p2, tip, p2, p0, tip]);
            tip_weights.extend_from_slice(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices.clone());
    mesh.compute_flat_normals();

    (
        mesh,
        GrassField {
            base_positions: vertices,
            tip_weights,
        },
    )
}

/// Bewegt das Gras sanft im Wind, ohne andere Systeme zu beeinflussen.
fn animate_grass(
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    query: Query<(&Mesh3d, &GrassField)>,
) {
    let t = time.elapsed_secs();

    for (mesh_handle, grass) in &query {
        let Some(mut mesh) = meshes.get_mut(&mesh_handle.0) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };

        for ((pos, orig), &weight) in positions
            .iter_mut()
            .zip(grass.base_positions.iter())
            .zip(grass.tip_weights.iter())
        {
            if weight > 0.0 {
                // Windwelle wandert über x und z, bewegt die Spitze nach links/rechts (x)
                let gust = (t * 2.5 + orig[0] * 0.2 + orig[2] * 0.15).sin();
                pos[0] = orig[0] + gust * 0.18 * weight;
            }
        }
    }
}

/// Häuser (Würfel), Landing Spots (gelbe Scheiben) und Villager (Kapseln).
fn spawn_city(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let house_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/Houses.glb"));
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
        let ground_y = terrain_height(x, z);

        commands.spawn((
            WorldAssetRoot(house_scene.clone()),
            HouseCollider {
                half_size: house_half_size,
            },
            Transform::from_xyz(x, ground_y, z),
        ));

        let spot_height = 4.5; // Höhe für den LandingSpot auf dem GLB-Haus
        let _spot = commands
            .spawn((
                Name::new(format!("LandingSpot_{i}")),
                LandingSpot { id: i as u32 },
                Mesh3d(spot_mesh.clone()),
                MeshMaterial3d(spot_mat.clone()),
                Transform::from_xyz(x, ground_y + spot_height + LandingSpot::HALF_HEIGHT, z),
            ))
            .id();


       

                let house_height = 4.5; // Höhe GLB-Hauses (ggf. später anpassen, falls das Modell höher/niedriger ist)

        let spot = commands
            .spawn((
                Name::new(format!("LandingSpot_{i}")),
                LandingSpot { id: i as u32 },
                Mesh3d(spot_mesh.clone()),
                MeshMaterial3d(spot_mat.clone()),
                Transform::from_xyz(x, ground_y + house_height + LandingSpot::HALF_HEIGHT, z),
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
            Transform::from_xyz(x + 3.0, terrain_height(x + 3.0, z) + 0.9, z),
        ));


        commands.spawn((
            DespawnOnExit(crate::Screen::Playing),
            Name::new(name),
            Villager {
                name: name.to_string(),
                home: spot,
            },
            Mesh3d(villager_mesh.clone()),
            MeshMaterial3d(villager_mat.clone()),
            Transform::from_xyz(x + 3.0, terrain_height(x + 3.0, z) + 0.9, z),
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
    mut feedback: ResMut<OrderFeedbackMessage>,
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
    active.confirm_cancel = false;
    active.order = Some(order.clone());
    feedback.clear();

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

/// Prüft, ob der Spieler den Auftrag rechtzeitig und unbeschädigt abliefert.
pub(crate) fn check_delivery(
    time: Res<Time>,
    mut active: ResMut<ActiveOrder>,
    mut feedback: ResMut<OrderFeedbackMessage>,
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

    let Ok((landing, cargo)) = player.single() else {
        return;
    };

    // Verbleibende Zeit herunterzählen.
    active.time_left -= time.delta_secs();

    // Prüfung: Zeit abgelaufen ODER Fracht bei 0 %?
    let time_expired = active.time_left <= 0.0;
    let cargo_destroyed = cargo.is_some_and(|c| c.condition() <= 0.0);

    if time_expired || cargo_destroyed {
        active.time_left = 0.0;
        active.failed = true;
        active.confirm_cancel = false;
        failed.write(DeliveryFailed);

        let reason = if cargo_destroyed {
            "Fracht zerstört (0%)!"
        } else {
            "Zeit abgelaufen!"
        };

        feedback.set_persistent(format!(
            "{reason} Drücke [R] zum Wiederholen oder [X] zum Abbrechen."
        ));
        info!("{reason} Drücke R zum Wiederholen oder X zum Abbrechen.");
        return;
    }

    if landing.0 == Some(destination) {
        let condition = cargo.map_or(1.0, Cargo::condition);
        let reward = (DELIVERY_REWARD as f32 * condition).round() as u32;
        active.order = None;
        active.time_left = 0.0;
        active.confirm_cancel = false;
        feedback.set_timed(format!("Lieferung erfolgreich! +{reward} Münzen"));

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
    pub confirm_cancel: bool,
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

#[derive(Message)]
pub struct DeliveryCancelled;

/// Speichert eine Rückmeldung für den Spieler auf dem Bildschirm (optional mit 5s-Timer).
#[derive(Resource, Default)]
pub struct OrderFeedbackMessage {
    pub text: Option<String>,
    pub timer: Option<Timer>,
}

impl OrderFeedbackMessage {
    pub fn set_persistent(&mut self, msg: impl Into<String>) {
        self.text = Some(msg.into());
        self.timer = None;
    }

    pub fn set_timed(&mut self, msg: impl Into<String>) {
        self.text = Some(msg.into());
        self.timer = Some(Timer::from_seconds(5.0, TimerMode::Once));
    }

    pub fn clear(&mut self) {
        self.text = None;
        self.timer = None;
    }
}

#[derive(Component)]
pub(crate) struct OrderFeedbackBanner;

/// Steuert [R] Wiederholen und [X] Abbrechen (inkl. Sicherheitsabfrage [X]/[C] während des Flugs).
pub(crate) fn handle_failed_order(
    keys: Res<ButtonInput<KeyCode>>,
    mut active: ResMut<ActiveOrder>,
    mut feedback: ResMut<OrderFeedbackMessage>,
    player: Query<&Transform, With<Player>>,
    spots: Query<&Transform, With<LandingSpot>>,
    mut accepted_writer: MessageWriter<OrderAccepted>,
    mut failed_writer: MessageWriter<DeliveryFailed>,
) {
    if active.order.is_none() {
        active.failed = false;
        active.confirm_cancel = false;
        return;
    }

    // 1. FALL: Auftrag ist bereits gescheitert (Zeit 0 oder Fracht 0 %)
    if active.failed {
        // [R] Auftrag nochmal versuchen
        if keys.just_pressed(KeyCode::KeyR) {
            let mut new_time_limit = 60.0;
            let mut restarted_order = None;

            if let Some(order) = (&mut *active).order.as_mut() {
                if let (Ok(player_tf), Ok(spot_tf)) = (player.single(), spots.get(order.to)) {
                    let distance = player_tf.translation.xz().distance(spot_tf.translation.xz());
                    let travel_time = (distance / HORIZONTAL_SPEED + DELIVERY_APPROACH_TIME).ceil();
                    order.time_limit = order.time_limit.max(travel_time);
                }
                new_time_limit = order.time_limit;
                restarted_order = Some(order.clone());
            }

            active.time_left = new_time_limit;
            active.failed = false;
            feedback.set_timed("Auftrag neu gestartet! Viel Erfolg!");
            info!("Auftrag wird wiederholt ({:.0} s)!", new_time_limit);

            if let Some(order) = restarted_order {
                accepted_writer.write(OrderAccepted(order));
            }
        }
        // [X] Gescheiterten Auftrag komplett abbrechen
        else if keys.just_pressed(KeyCode::KeyX) {
            active.order = None;
            active.time_left = 0.0;
            active.failed = false;
            failed_writer.write(DeliveryFailed); // <-- Sendet Signal zum Entfernen des Pakets
            feedback.set_timed("Auftrag abgebrochen. Drücke [E] für einen neuen Auftrag.");
            info!("Auftrag abgebrochen.");
        }
        return;
    }

    // 2. FALL: Auftrag läuft noch -> Vorzeitiges Abbrechen mit Bestätigung ([X] -> [X] oder [C])
    if active.confirm_cancel {
        if keys.just_pressed(KeyCode::KeyX) {
            active.order = None;
            active.time_left = 0.0;
            active.confirm_cancel = false;
            failed_writer.write(DeliveryFailed); // <-- Entfernt das Paket auch bei vorzeitigem Abbruch
            feedback.set_timed("Auftrag vorzeitig beendet. Drücke [E] für einen neuen Auftrag.");
            info!("Auftrag vorzeitig abgebrochen.");
        } else if keys.just_pressed(KeyCode::KeyC) {
            active.confirm_cancel = false;
            feedback.clear();
            info!("Abbruch abgebrochen – Auftrag läuft weiter.");
        }
    } else if keys.just_pressed(KeyCode::KeyX) {
        active.confirm_cancel = true;
        feedback.set_persistent(
            "Sind Sie sicher, ob Sie vorzeitig beenden wollen? [X] Bestätigen / [C] Abbrechen",
        );
    }
}

/// Aktualisiert den Hinweistext auf dem Bildschirm und blendet zeitgesteuerte Texte nach 5s aus.
pub(crate) fn update_order_feedback_banner(
    time: Res<Time>,
    mut feedback: ResMut<OrderFeedbackMessage>,
    mut query: Query<&mut Text, With<OrderFeedbackBanner>>,
) {
    if let Some(timer) = &mut feedback.timer {
        timer.tick(time.delta());
        if timer.just_finished() {
            feedback.clear();
        }
    }

    if !feedback.is_changed() {
        return;
    }

    for mut text in &mut query {
        text.0 = feedback.text.clone().unwrap_or_default();
    }
}

/// UI-Banner beim Start spawnen
fn setup_order_feedback_banner(
    asset_server: Res<AssetServer>,
    mut commands: Commands
) {
    commands.spawn((
        OrderFeedbackBanner,
        Text::new(""),
        TextFont {
            font: asset_server.load("fonts/FiraMono-Medium.ttf").into(),
            font_size: FontSize::Px(24.0),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.3, 0.3)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(40.0),
            left: Val::Px(40.0),
            ..default()
        },
    ));
}


