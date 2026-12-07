use bevy::{prelude::*, text::FontSize};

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

fn hud_text(field: HudField, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(""),
        field,
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::new(2.0, 2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.8)
        },
    )
}