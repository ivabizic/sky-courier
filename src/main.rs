use bevy::prelude::*;

mod city;
mod flight;
mod player;
mod shared;
mod ui;

use city::CityPlugin;
use flight::{broom::BroomPlugin, delivery_trail::DeliveryTrailPlugin};
use player::PlayerPlugin;
use ui::{
    camera::CameraPlugin, coin_hud::CoinHudPlugin, debug_hud::DebugHudPlugin, hud::HudPlugin,
};

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    MainMenu,
    Settings,
    Playing,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Gameplay;

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins,
            ui::menu::MenuPlugin,
            PlayerPlugin,
            BroomPlugin,
            CameraPlugin,
            CityPlugin,
            DeliveryTrailPlugin,
            CoinHudPlugin,
            DebugHudPlugin,
            HudPlugin,
        ))
        .init_state::<Screen>()
        .configure_sets(Update, Gameplay.run_if(in_state(Screen::Playing)))
        .configure_sets(PostUpdate, Gameplay.run_if(in_state(Screen::Playing)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            brightness: 250.0,
            ..default()
        })
        .run()
}
