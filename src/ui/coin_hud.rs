use bevy::prelude::*;

use crate::city::{PlayerStats, check_delivery};

pub(crate) struct CoinHudPlugin;

impl Plugin for CoinHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_coin_hud).add_systems(
            Update,
            update_coin_balance
                .after(check_delivery)
                .run_if(resource_changed::<PlayerStats>),
        );
    }
}

#[derive(Component)]
struct CoinBalanceText;

fn spawn_coin_hud(mut commands: Commands, stats: Res<PlayerStats>) {
    commands.spawn((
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
        ],
    ));
}

fn update_coin_balance(
    stats: Res<PlayerStats>,
    mut balance: Single<&mut Text, With<CoinBalanceText>>,
) {
    balance.0 = stats.money.to_string();
}