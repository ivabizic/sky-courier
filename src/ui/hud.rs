use bevy::prelude::*;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudData>();
    }
}

#[derive(Resource)]
struct HudData {
    target: Option<String>,
    time_left: f32,
    time_total: f32,
    coins: u32,
    level: u32,
}

impl Default for HudData {
    fn default() -> Self {
        Self {
            target: Some("Anna".to_string()),
            time_left: 42.0,
            time_total: 60.0,
            coins: 420,
            level: 1,
        }
    }
}

#[derive(Component)]
enum HudField {
    Target,
    Time,
    Coins,
    Level,
}