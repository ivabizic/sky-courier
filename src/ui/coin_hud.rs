use bevy::{prelude::*, ui::UiSystems};

use crate::{
    city::{PlayerStats, check_delivery},
    flight::cargo::Cargo,
    player::Player,
};

pub(crate) struct CoinHudPlugin;

impl Plugin for CoinHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(crate::Screen::Playing), spawn_coin_hud)
            .add_systems(
                Update,
                update_coin_balance
                    .in_set(crate::Gameplay)
                    .after(check_delivery)
                    .run_if(resource_changed::<PlayerStats>),
            )
            .add_systems(
                PostUpdate,
                update_cargo_condition
                    .in_set(crate::Gameplay)
                    .before(UiSystems::Content),
            );
    }
}

#[derive(Component)]
struct CoinBalanceText;

#[derive(Component)]
struct CargoConditionText;

fn spawn_coin_hud(mut commands: Commands, stats: Res<PlayerStats>) {
    commands.spawn((
        super::GameHud,
        DespawnOnExit(crate::Screen::Playing),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            right: px(16),
            align_items: AlignItems::Center,
            column_gap: px(8),
            padding: UiRect::axes(px(12), px(7)),
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.10, 0.08, 0.05, 0.90)),
        children![
            (
                Node {
                    width: px(18),
                    height: px(18),
                    border: px(2).all(),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 0.75, 0.25)),
                BorderColor::all(Color::srgb(0.74, 0.45, 0.08)),
                children![(
                    Node {
                        width: px(3),
                        height: px(8),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.74, 0.45, 0.08)),
                )],
            ),
            (
                CoinBalanceText,
                Text::new(stats.money.to_string()),
                TextFont::from_font_size(18.0),
                TextColor(Color::srgb(1.0, 0.96, 0.86)),
            ),
            (
                CargoConditionText,
                Node {
                    display: Display::None,
                    margin: UiRect::left(px(4)),
                    ..default()
                },
                Text::default(),
                TextFont::from_font_size(16.0),
                TextColor(Color::srgb(1.0, 0.96, 0.86)),
            ),
        ],
    ));
}

fn update_coin_balance(
    stats: Res<PlayerStats>,
    mut balance: Single<&mut Text, With<CoinBalanceText>>,
) {
    balance.0 = stats.money.to_string();
}

fn update_cargo_condition(
    cargo: Query<&Cargo, With<Player>>,
    label: Single<(&mut Node, &mut Text), With<CargoConditionText>>,
) {
    let (node, mut text) = label.into_inner();
    let display = if let Ok(cargo) = cargo.single() {
        let label = if cargo.fragile {
            "Fragile cargo"
        } else {
            "Cargo"
        };
        text.set_if_neq(Text::new(format!(
            "{label} {:.0}%",
            cargo.condition() * 100.0
        )));
        Display::Flex
    } else {
        Display::None
    };
    node.map_unchanged(|node| &mut node.display)
        .set_if_neq(display);
}
