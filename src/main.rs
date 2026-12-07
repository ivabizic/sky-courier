use bevy::prelude::*;

mod birds;
mod city;
mod player;
mod shared;
mod ui;

use birds::BirdsPlugin;
use city::CityPlugin;
use player::PlayerPlugin;
use ui::camera::CameraPlugin;

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PlayerPlugin,
            CameraPlugin,
            CityPlugin,
            BirdsPlugin,
        ))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            brightness: 250.0,
            ..default()
        })
        .run()
}
