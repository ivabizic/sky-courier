use bevy::prelude::*;

pub(crate) const PLAYER_HALF_SIZE: f32 = 0.5;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(crate::Screen::Playing), spawn_player);
    }
}

#[derive(Component)]
#[require(LandedOn)]
pub struct Player;

#[derive(Component, Default)]
pub(crate) struct LandedOn(pub(crate) Option<Entity>);

pub(crate) fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        DespawnOnExit(crate::Screen::Playing),
        Name::new("Player"),
        Player,
        Mesh3d(meshes.add(Cuboid::from_size(Vec3::splat(PLAYER_HALF_SIZE * 2.0)))),
        MeshMaterial3d(materials.add(Color::srgb(0.8, 0.2, 0.2))),
        Transform::from_xyz(0.0, PLAYER_HALF_SIZE, 0.0),
    ));
}
