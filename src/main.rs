use bevy::prelude::*;

mod birds;
mod city;
mod flight;
mod player;
mod shared;
mod ui;

use birds::BirdsPlugin;
use city::CityPlugin;
use flight::{broom::BroomPlugin, delivery_trail::DeliveryTrailPlugin};
use player::PlayerPlugin;
use ui::{camera::CameraPlugin, coin_hud::CoinHudPlugin, debug_hud::DebugHudPlugin, hud::HudPlugin};

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PlayerPlugin,
            CameraPlugin,
            CityPlugin,
            BirdsPlugin,
            BroomPlugin,
            DeliveryTrailPlugin,
            CoinHudPlugin,
            DebugHudPlugin,
            HudPlugin,
        ))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            brightness: 250.0,
            ..default()
        })
        .run()
}

