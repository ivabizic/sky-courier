use bevy::prelude::*;

pub struct BirdsPlugin;

#[derive(Component)]
struct Bird;

impl Plugin for BirdsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_birds);
    }
}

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
        let z = (i % 3) as f32 * 2.0;   // leicht versetzt, damit es nach Schwarm aussieht

        commands.spawn((
            Name::new(format!("Bird_{i}")), // hilft beim Debuggen
            Bird,
            Mesh3d(bird_mesh.clone()),
            MeshMaterial3d(bird_mat.clone()),
            Transform::from_xyz(x, 10.0, z), // Höhe 10 = über den Dächern
        ));
    }
}
