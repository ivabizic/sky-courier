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

#[derive(SubStates, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[source(Screen = Screen::Playing)]
enum PlayState {
    #[default]
    Running,
    Paused,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Gameplay;

fn main() -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    setup_game(&mut app);
    app.run()
}

fn setup_game(app: &mut App) {
    app.add_plugins((
        ui::menu::MenuPlugin,
        PlayerPlugin,
        BroomPlugin,
        CameraPlugin,
        BirdsPlugin,
        CityPlugin,
        DeliveryTrailPlugin,
        CoinHudPlugin,
        DebugHudPlugin,
        HudPlugin,
    ))
    .init_state::<Screen>()
    .add_sub_state::<PlayState>()
    .configure_sets(Update, Gameplay.run_if(in_state(PlayState::Running)))
    .configure_sets(PostUpdate, Gameplay.run_if(in_state(PlayState::Running)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(1.0, 0.94, 0.82),
        brightness: 250.0,
        ..default()
    });
}