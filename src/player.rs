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
    asset_server: Res<AssetServer>,
) {
    commands.spawn((
        DespawnOnExit(crate::Screen::Playing),
        Name::new("Player"),
        Player,
        WorldAssetRoot(
            asset_server.load(
                GltfAssetLabel::Scene(0).from_asset("models/Wi.glb") 
            )
        ),
        Transform::from_xyz(0.0, PLAYER_HALF_SIZE, 0.0),
    ));
}
