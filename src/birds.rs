use bevy::prelude::*;

pub struct BirdsPlugin;

#[derive(Component)]
struct Bird;
const WORLD_LIMIT : f32=110.0;

impl Plugin for BirdsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_birds);
        app.add_systems(FixedUpdate, move_birds);
    }
}
#[derive(Component)]
struct Velocity(Vec3);

fn spawn_birds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Mesh und Material EINMAL erstellen, dann für alle Vögel wiederverwenden
    let bird_mesh = meshes.add(Cuboid::new(0.5, 0.5, 0.5)); // Klammern + Floats
    let bird_mat = materials.add(Color::srgb(0.1, 0.1, 0.1)); // dunkel, gut sichtbar

    // 15 Vögel: i läuft von 0 bis 14
    for i in 0..15 {
        // Position aus i berechnen: nebeneinander in einer Reihe
        let x = (i as f32 - 7.0) * 2.0; // von -14 bis +14
        let z = (i % 3) as f32 * 2.0; // leicht versetzt, damit es nach Schwarm aussieht
        let angle = i as f32 / 15.0 * std::f32::consts::TAU;
        let direction = Vec3::new(angle.cos(), 0.0, angle.sin());
        let velocity = direction * 3.0; // 3 Einheiten pro Sekunde
        commands.spawn((
            Name::new(format!("Bird_{i}")), // hilft beim Debuggen
            Bird,
            Mesh3d(bird_mesh.clone()),
            MeshMaterial3d(bird_mat.clone()),
            Transform::from_xyz(x, 5.0, z), // Höhe 5
            Velocity(velocity), //jeder Vogel hat eine eigene Richtung und Geschwindigkeit
        ));
    }
}
fn move_birds(mut query: Query<(&mut Transform, &mut Velocity), With<Bird>>, time: Res<Time>) {
    for (mut transform, mut velocity) in query.iter_mut() {
        transform.translation += velocity.0 * time.delta_secs();


    let x = transform.translation.x;
    let z = transform.translation.z;
    if(x > WORLD_LIMIT && velocity.0.x > 0.0 || x < -WORLD_LIMIT && velocity.0.x < -0.0) {
        velocity.0.x = -velocity.0.x; // Richtungswechsel
    }
    if (z > WORLD_LIMIT && velocity.0.z > 0.0 || z < -WORLD_LIMIT && velocity.0.z < -0.0) {
        velocity.0.z = -velocity.0.z; // Richtungswechsel
    }

    
}
}
