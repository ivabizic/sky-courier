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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollPixelsPerLine},
        post_process::dof::DepthOfField,
        state::app::StatesPlugin,
        ui_widgets::Activate,
        window::CursorOptions,
    };

    fn click(app: &mut App, label: &str) {
        let world = app.world_mut();
        let entity = world
            .query::<(&Text, &ChildOf)>()
            .iter(world)
            .find(|(text, _)| text.0 == label)
            .unwrap()
            .1
            .parent();
        world.trigger(Activate { entity });
        app.update();
    }

    fn escape(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.update();
    }

    #[test]
    fn pause_preserves_the_run_and_main_menu_clears_it() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            bevy::diagnostic::DiagnosticsPlugin,
        ))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<AccumulatedMouseScroll>()
        .init_resource::<MouseScrollPixelsPerLine>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
        app.world_mut().spawn(CursorOptions::default());
        setup_game(&mut app);
        app.update();
        click(&mut app, "Start");
        app.world_mut().resource_mut::<city::PlayerStats>().money = 5;
        escape(&mut app);
        let world = app.world_mut();
        assert!(world.resource::<Time<Virtual>>().is_paused());
        assert_eq!(world.query::<&DepthOfField>().iter(world).count(), 1);
        click(&mut app, "Continue");
        let world = app.world_mut();
        assert!(!world.resource::<Time<Virtual>>().is_paused());
        assert_eq!(world.query::<&DepthOfField>().iter(world).count(), 0);
        assert_eq!(world.resource::<city::PlayerStats>().money, 5);
        escape(&mut app);
        escape(&mut app);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        escape(&mut app);
        click(&mut app, "Main Menu");
        let world = app.world_mut();
        assert!(!world.resource::<Time<Virtual>>().is_paused());
        assert_eq!(world.query::<&player::Player>().iter(world).count(), 0);
        assert_eq!(world.query::<&shared::LandingSpot>().iter(world).count(), 0);
        click(&mut app, "Start");
        let world = app.world_mut();
        assert_eq!(world.query::<&player::Player>().iter(world).count(), 1);
        assert_eq!(world.resource::<city::PlayerStats>().money, 0);
    }
}

