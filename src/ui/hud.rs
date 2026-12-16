use crate::city::ActiveOrder;
use crate::shared::Villager;
use bevy::{prelude::*, text::FontSize};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudData>()
            .add_systems(Startup, setup_hud)
            .add_systems(Update, (sync_hud, render_hud).chain());
    }
}

#[derive(Resource)]
struct HudData {
    target: Option<String>,
    time_left: f32,
    time_total: f32,
    cargo_weight: Option<f32>,
    cargo_fragile: bool,
}

impl Default for HudData {
    fn default() -> Self {
        Self {
            target: Some("None".to_string()),
            time_left: 0.0,
            time_total: 0.0,
            cargo_weight: None,
            cargo_fragile: false,
        }
    }
}

#[derive(Component)]
enum HudField {
    Target,
    Time,
    Cargo,
    CancelHint,
}

fn setup_hud(mut commands: Commands) {
    //oben links: Ziel, Gewicht & Abbruchhinweis
    commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::FlexStart,
            padding: UiRect::all(px(12)),
            ..default()
        })
        .with_children(|root| {
            root.spawn((Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(4),
                padding: UiRect::axes(px(14), px(10)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.12, 0.78)),
            ))
            .with_children(|panel| {
                panel.spawn(hud_text(HudField::Target, 20.0, Color::WHITE));
                panel.spawn(hud_text(HudField::Cargo, 17.0, Color::WHITE));
                panel.spawn(hud_text(HudField::CancelHint, 14.0, Color::srgba(1.0, 1.0, 1.0, 0.7)));
            });
        });

    //oben mitte: Zeit
    commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexStart,
            padding: UiRect::all(px(12)),
            ..default()
        })
        .with_children(|root| {
            root.spawn(hud_text(HudField::Time, 22.0, Color::WHITE));
        });
            
}

fn render_hud(data: Res<HudData>, mut texts: Query<(&HudField, &mut Text, &mut TextColor, &mut Node)>) {
    if !data.is_changed() {
        return;
    }
    for (field, mut text, mut color, mut node) in &mut texts {
        text.0 = match field {
            HudField::Target => match &data.target {
            Some(name) => format!("Ziel: {name}"),
            None => "Kein Auftrag".to_string(),
        },
            HudField::Time => {
            if data.target.is_some() {
                node.display = Display::Flex;
                let secs = data.time_left.max(0.0);
                color.0 = if data.time_left < data.time_total * 0.2 {
                    Color::srgb(1.0, 0.2, 0.2)
                } else {
                    Color::WHITE
                };
                if secs < 10.0 {
                    format!("Zeit: {secs:.1} s")
                } else {
                    format!("Zeit: {secs:.0} s")
                }
            } else {
                node.display = Display::None;
                color.0 = Color::WHITE;
                String::new()
            }
            }
            HudField::Cargo => match data.cargo_weight {
                Some(w) if data.cargo_fragile => {
                    color.0 = Color::srgb(1.0, 0.75, 0.25);
                    format!("Fracht: {w:.1} kg (Zerbrechlich)")
                }
                Some(w) => {
                    color.0 = Color::WHITE;
                    format!("Fracht: {w:.1} kg")
                }
                None => {
                    color.0 = Color::WHITE;
                    String::new()
                }
            }
            HudField::CancelHint => {
                if data.target.is_some() {
                    "[X] Auftrag abbrechen".to_string()
                } else {
                    String::new()
                }
            }
        };
    }
}

fn sync_hud(active: Res<ActiveOrder>, villagers: Query<&Villager>, mut data: ResMut<HudData>) {
    data.time_left = active.time_left;
    match &active.order {
        Some(order) => {
            data.time_total = order.time_limit;
            data.target = villagers
                .iter()
                .find(|v| v.home == order.to)
                .map(|v| v.name.clone());
            data.cargo_weight = Some(order.weight);
            data.cargo_fragile = order.fragile;
        }
        None => {
            data.time_total = 0.0;
            data.target = None;
            data.cargo_weight = None;
            data.cargo_fragile = false;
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
            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
        },
    )
}
