use bevy::prelude::*;

use crate::{flight::broom::Velocity as PlayerVelocity, player::Player};

pub struct BirdsPlugin;

#[derive(Component)]
struct Bird;

#[derive(Component)]
struct Velocity(Vec3);

// Welt
const WORLD_LIMIT: f32 = 110.0;
const BIRD_COUNT: usize = 15;
const BIRD_HEIGHT: f32 = 5.0;

// Geschwindigkeit
const START_SPEED: f32 = 3.0;
const MIN_SPEED: f32 = 1.5;
const MAX_SPEED: f32 = 8.0; // schneller als die Hexe (6), damit sie mithalten

// Boid-Regeln
const SEPARATION_RADIUS: f32 = 3.0;
const SEPARATION_WEIGHT: f32 = 5.0;
const ALIGNMENT_RADIUS: f32 = 8.0;
const ALIGNMENT_WEIGHT: f32 = 1.0;
const COHESION_RADIUS: f32 = 10.0;
const COHESION_WEIGHT: f32 = 0.5;

// Der Hexe folgen
const FOLLOW_WEIGHT: f32 = 3.0;
const FOLLOW_HEIGHT: f32 = 3.0;
const FOLLOW_SLOW_RADIUS: f32 = 10.0;
const CATCH_UP_SPEED: f32 = 3.0;
const START_DELAY: f32 = 5.0;

impl Plugin for BirdsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_birds);
        app.add_systems(FixedUpdate, move_birds);
    }
}

fn spawn_birds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Mesh und Material EINMAL erstellen, dann für alle Vögel wiederverwenden
    let bird_mesh = meshes.add(Cuboid::new(0.5, 0.5, 0.5));
    let bird_mat = materials.add(Color::srgb(0.1, 0.1, 0.1));

    for i in 0..BIRD_COUNT {
        let x = (i as f32 - 7.0) * 2.0;
        let z = (i % 3) as f32 * 2.0;
        // ähnliche Startrichtungen, damit sie als Gruppe starten
        let angle = (i as f32 - 7.0) * 0.1;
        let direction = Vec3::new(angle.cos(), 0.0, angle.sin());

        commands.spawn((
            Name::new(format!("Bird_{i}")),
            Bird,
            Mesh3d(bird_mesh.clone()),
            MeshMaterial3d(bird_mat.clone()),
            Transform::from_xyz(x, BIRD_HEIGHT, z),
            Velocity(direction * START_SPEED),
        ));
    }
}

fn move_birds(
    mut birds: Query<(&mut Transform, &mut Velocity), With<Bird>>,
    // Without<Bird>: Spieler und Vögel sind nie dieselbe Entity.
    // Sonst würden wir Transform gleichzeitig lesen und schreiben -> Fehler.
    player: Query<(&Transform, &PlayerVelocity), (With<Player>, Without<Bird>)>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();

    // Position (etwas über der Hexe) und Bewegung der Hexe.
    // Gibt es (noch) keinen Spieler, ist das Ziel None.
    let target = player
        .single()
        .ok()
        .map(|(t, v)| (t.translation + Vec3::Y * FOLLOW_HEIGHT, v.travel));

    // Phase 1: Positionen und Geschwindigkeiten aller Vögel kopieren
    let flock: Vec<(Vec3, Vec3)> = birds
        .iter()
        .map(|(transform, velocity)| (transform.translation, velocity.0))
        .collect();

    // Phase 2: Regeln anwenden
    for (mut transform, mut velocity) in birds.iter_mut() {
        let me = transform.translation;

        let mut separation = Vec3::ZERO;
        let mut velocity_sum = Vec3::ZERO;
        let mut alignment_count = 0;
        let mut position_sum = Vec3::ZERO;
        let mut cohesion_count = 0;

        for (other_pos, other_vel) in &flock {
            let diff = me - *other_pos;
            let distance = diff.length();

            if distance == 0.0 {
                continue; // das bin ich selbst
            }
            // Separation: weg von zu nahen Vögeln (je näher, desto stärker)
            if distance < SEPARATION_RADIUS {
                separation += diff.normalize() / distance;
            }
            // Alignment: Richtungen der Nachbarn sammeln
            if distance < ALIGNMENT_RADIUS {
                velocity_sum += *other_vel;
                alignment_count += 1;
            }
            // Cohesion: Positionen der Nachbarn sammeln
            if distance < COHESION_RADIUS {
                position_sum += *other_pos;
                cohesion_count += 1;
            }
        }

        let mut steering = separation * SEPARATION_WEIGHT;

        if alignment_count > 0 {
            let average_velocity = velocity_sum / alignment_count as f32;
            steering += (average_velocity - velocity.0) * ALIGNMENT_WEIGHT;
        }
        if cohesion_count > 0 {
            let center = position_sum / cohesion_count as f32;
            steering += (center - me) * COHESION_WEIGHT;
        }

        // Regel 4: Der Hexe folgen (ihre Bewegung übernehmen + aufholen)
        if let Some((target_pos, player_velocity)) = target
            && time.elapsed_secs() > START_DELAY
        {
            let to_target = target_pos - me;
            let distance = to_target.length();

            // Aufholen: weit weg -> mehr, nah dran -> weniger
            let catch_up = if distance < FOLLOW_SLOW_RADIUS {
                CATCH_UP_SPEED * (distance / FOLLOW_SLOW_RADIUS)
            } else {
                CATCH_UP_SPEED
            };

            // Wunsch: so fliegen wie die Hexe + ein Stück auf sie zu
            let desired_velocity = player_velocity + to_target.normalize_or_zero() * catch_up;
            steering += (desired_velocity - velocity.0) * FOLLOW_WEIGHT;
        }

        velocity.0 += steering * dt;
        velocity.0 = velocity.0.clamp_length(MIN_SPEED, MAX_SPEED);

        transform.translation += velocity.0 * dt;

        // Rand als Sicherheitsnetz
        let x = transform.translation.x;
        let z = transform.translation.z;
        if (x > WORLD_LIMIT && velocity.0.x > 0.0) || (x < -WORLD_LIMIT && velocity.0.x < 0.0) {
            velocity.0.x = -velocity.0.x;
        }
        if (z > WORLD_LIMIT && velocity.0.z > 0.0) || (z < -WORLD_LIMIT && velocity.0.z < 0.0) {
            velocity.0.z = -velocity.0.z;
        }
    }
}
