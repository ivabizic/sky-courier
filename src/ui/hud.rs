use bevy::{prelude::*, text::FontSize};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudData>()
        .add_systems(Startup, setup_hud)
        .add_systems(Update, render_hud);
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

fn setup_hud(mut commands: Commands) {
    //oben mittig: auftrag & zeit
    commands.spawn(Node {
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::FlexStart,
        padding: UiRect::all(px(12)),
        ..default()
    })
    .with_children(|root| {
        root.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(8)),
            ..default()
        })
        .with_children(|panel| {
            panel.spawn(hud_text(HudField::Target, 20.0, Color::WHITE));
            panel.spawn(hud_text(HudField::Time, 20.0, Color::WHITE));
        });
    });

    //oben rechts: coins & level
    commands.spawn((Node {
        position_type: PositionType::Absolute,
        top: px(12),
        right: px(12),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(8)),
        ..default()
    },
    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
    ))
    .with_children(|panel| {
        panel.spawn(hud_text(HudField::Coins, 20.0, Color::srgb(1.0, 0.9, 0.6)));
        panel.spawn(hud_text(HudField::Level, 20.0, Color::srgb(1.0, 0.9, 0.6)));
    });
}

fn render_hud(
    data: Res<HudData>,
    mut texts: Query<(&HudField, &mut Text, &mut TextColor)>
) {
    if !data.is_changed() {
        return;
    }
    for (field, mut text, mut color) in &mut texts {
        text.0 = match field {
            HudField::Target => match &data.target {
                Some(name) => format!("Ziel: {name}"),
                None => "Kein Auftrag".to_string(),
            },
            HudField::Time => {
                if data.target.is_some() {
                    format!("Zeit: {:.0} s", data.time_left)
                } else {
                    String::new()
                }
            }
            HudField::Coins => format!("Coins: {}", data.coins),
            HudField::Level => format!("Besen-Lv: {}", data.level),
        };
        if matches!(field, HudField::Time) {
            color.0 = if data.time_left < data.time_total * 0.2 {
                Color::srgb(1.0, 0.2, 0.2)
            } else {
                Color::WHITE
            }
        }
    }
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