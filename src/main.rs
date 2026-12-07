use bevy::prelude::*;

mod ui;
mod city;
mod player;
mod shared;

use ui::camera::CameraPlugin;
use ui::hud::HudPlugin;
use city::CityPlugin;
use player::PlayerPlugin;

fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, PlayerPlugin, CameraPlugin, HudPlugin, CityPlugin))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            brightness: 250.0,
            ..default()
        })
        .run()
}
