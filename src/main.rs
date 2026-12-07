use bevy::prelude::*;

mod ui;
mod engine;
mod game;
mod modules;
mod city;
mod player;
mod shared;

use ui::camera::CameraPlugin;
use city::CityPlugin;
use player::PlayerPlugin;

use std::process::ExitCode;

use engine::{Engine, EngineConfig};
use game::GameState;
use modules::{GameLogicModule, InputProcessingModule};

use bevy::prelude::*;

fn main() -> ExitCode {
    let config = EngineConfig::default();

    let mut engine = Engine::new(config);
    engine.register_tick(Box::new(InputProcessingModule), 1);
    engine.register_tick(Box::new(GameLogicModule), 1);

    let mut state = GameState::default();
    engine.run(&mut state);
  
     App::new()
        .add_plugins((DefaultPlugins, PlayerPlugin, CameraPlugin, CityPlugin))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            brightness: 250.0,
            ..default()
        })
        .run();
  
    ExitCode::SUCCESS
}