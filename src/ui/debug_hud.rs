use std::{fmt::Write, time::Duration};

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseScroll, MouseScrollPixelsPerLine},
    picking::Pickable,
    prelude::*,
    time::Real,
    ui::{RelativeCursorPosition, UiSystems},
    window::CursorOptions,
};

use super::camera::{DebugCameraState, FollowCamera, follow_player_camera};
use crate::{
    city::{ActiveOrder, DeliveryCompleted, OpenOrders, OrderTimer, PlayerStats},
    flight::{
        broom::{Velocity, cargo_load_factor},
        cargo::Cargo,
    },
    player::{PLAYER_HALF_SIZE, Player},
    shared::{LandingSpot, Order, Villager, WindZone},
};

const PANEL_COLOR: Color = Color::srgba(0.035, 0.065, 0.10, 0.96);
const BORDER_COLOR: Color = Color::srgb(0.22, 0.36, 0.44);
const ACCENT_COLOR: Color = Color::srgb(0.48, 0.91, 0.84);
const TEXT_COLOR: Color = Color::srgb(0.88, 0.94, 0.97);
const REFRESH_INTERVAL: Duration = Duration::from_millis(150);

pub struct DebugHudPlugin;

impl Plugin for DebugHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .init_resource::<DebugHudState>()
            .add_systems(
                OnExit(crate::Screen::Playing),
                |mut state: ResMut<DebugHudState>| *state = default(),
            )
            .add_systems(OnEnter(crate::Screen::Playing), spawn_debug_hud)
            .add_systems(
                Update,
                (toggle_hud, scroll_panel)
                    .chain()
                    .in_set(crate::Gameplay)
                    .before(follow_player_camera),
            )
            .add_systems(
                PostUpdate,
                update_readouts
                    .in_set(crate::Gameplay)
                    .before(UiSystems::Content),
            );
    }
}

#[derive(Resource, Default)]
struct DebugHudState {
    open: bool,
}

#[derive(Component)]
pub(crate) struct DebugHudPanel;

impl DebugHudPanel {
    pub(crate) fn under_cursor(node: &Node, cursor: &RelativeCursorPosition) -> bool {
        node.display != Display::None && cursor.cursor_over()
    }
}

#[derive(Component)]
enum Readout {
    Performance,
    Flight,
    Wind,
    Orders,
}

fn spawn_debug_hud(mut commands: Commands) {
    commands
        .spawn((
            super::GameHud,
            DespawnOnExit(crate::Screen::Playing),
            Name::new("Debug HUD"),
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                right: px(14),
                top: px(14),
                bottom: px(14),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            GlobalZIndex(10),
            Pickable::IGNORE,
        ))
        .with_children(|hud| {
            hud.spawn((
                DebugHudPanel,
                Node {
                    display: Display::None,
                    width: px(420),
                    max_width: percent(100),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::scroll_y(),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(PANEL_COLOR),
                BorderColor::all(BORDER_COLOR),
                ScrollPosition::default(),
                RelativeCursorPosition::default(),
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.0,
                        padding: UiRect::all(px(14)),
                        row_gap: px(11),
                        ..default()
                    })
                    .with_children(|content| {
                        for (title, readout) in [
                            ("Performance", Readout::Performance),
                            ("Flight & cargo", Readout::Flight),
                            ("Wind", Readout::Wind),
                            ("Orders & deliveries", Readout::Orders),
                        ] {
                            content.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(3),
                                    ..default()
                                },
                                children![
                                    hud_text(title, 14.0, ACCENT_COLOR),
                                    (readout, hud_text("", 14.0, TEXT_COLOR)),
                                ],
                            ));
                        }
                    });
            });
        });
}

fn hud_text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

fn toggle_hud(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<DebugHudState>,
    mut panel: Single<&mut Node, With<DebugHudPanel>>,
) {
    if keys.just_pressed(KeyCode::F4) {
        state.open = !state.open;
        panel.display = if state.open {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn scroll_panel(
    panel: Single<
        (
            &Node,
            &RelativeCursorPosition,
            &ComputedNode,
            &mut ScrollPosition,
        ),
        With<DebugHudPanel>,
    >,
    cursor_options: Single<&CursorOptions>,
    wheel: Res<AccumulatedMouseScroll>,
    scroll_conversion: Res<MouseScrollPixelsPerLine>,
) {
    let (node, cursor, computed, mut scroll) = panel.into_inner();
    if !cursor_options.visible || !DebugHudPanel::under_cursor(node, cursor) {
        return;
    }

    let delta = wheel.to_pixels(&scroll_conversion).delta.y;
    if delta != 0.0 {
        let max_offset = (computed.content_size().y - computed.size().y).max(0.0)
            * computed.inverse_scale_factor();
        scroll.0.y = (scroll.0.y - delta).clamp(0.0, max_offset);
    }
}

#[derive(SystemParam)]
struct FlightData<'w, 's> {
    player: Query<
        'w,
        's,
        (
            &'static Transform,
            &'static Velocity,
            Option<&'static Cargo>,
        ),
        With<Player>,
    >,
    camera: Query<'w, 's, &'static Transform, With<FollowCamera>>,
    camera_state: Res<'w, DebugCameraState>,
    zones: Query<'w, 's, (Option<&'static Name>, &'static WindZone, &'static Transform)>,
}

#[derive(SystemParam)]
struct OrderData<'w, 's> {
    open: Res<'w, OpenOrders>,
    active: Res<'w, ActiveOrder>,
    stats: Res<'w, PlayerStats>,
    timer: Res<'w, OrderTimer>,
    spots: Query<'w, 's, (&'static LandingSpot, &'static Transform)>,
    villagers: Query<'w, 's, &'static Villager>,
    deliveries: MessageReader<'w, 's, DeliveryCompleted>,
    last_reward: Local<'s, Option<u32>>,
}

fn update_readouts(
    state: Res<DebugHudState>,
    time: Res<Time<Real>>,
    mut next_refresh: Local<Duration>,
    diagnostics: Res<DiagnosticsStore>,
    flight: FlightData,
    mut orders: OrderData,
    mut readouts: Query<(&Readout, &mut Text)>,
) {
    if orders.stats.is_changed() && orders.stats.completed_deliveries == 0 {
        *orders.last_reward = None;
    }
    if let Some(delivery) = orders.deliveries.read().last() {
        *orders.last_reward = Some(delivery.reward);
    }

    if !state.open || (!state.is_changed() && time.elapsed() < *next_refresh) {
        return;
    }
    *next_refresh = time.elapsed() + REFRESH_INTERVAL;

    for (readout, mut text) in &mut readouts {
        let content = match readout {
            Readout::Performance => {
                let fps = diagnostics
                    .get(&FrameTimeDiagnosticsPlugin::FPS)
                    .and_then(|sample| sample.smoothed());
                let frame_ms = diagnostics
                    .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
                    .and_then(|sample| sample.smoothed());
                match (fps, frame_ms) {
                    (Some(fps), Some(ms)) => format!("{fps:.0} FPS  /  {ms:.2} ms per frame"),
                    _ => "Measuring frame time…".into(),
                }
            }
            Readout::Flight => flight.describe_flight(),
            Readout::Wind => flight.describe_wind(),
            Readout::Orders => orders.describe_orders(
                flight
                    .player
                    .single()
                    .ok()
                    .map(|(player, _, _)| player.translation),
            ),
        };
        text.set_if_neq(Text(content));
    }
}

impl FlightData<'_, '_> {
    fn describe_flight(&self) -> String {
        let Ok((player, velocity, cargo)) = self.player.single() else {
            return "Player unavailable".into();
        };
        let position = player.translation;
        let altitude = (position.y - PLAYER_HALF_SIZE).max(0.0);
        let (mode, travel) = if self.camera_state.enabled {
            ("Free camera (broom paused)", Vec3::ZERO)
        } else {
            ("Follow camera", velocity.travel)
        };
        let mut output = format!(
            "{mode}\nPosition {}  /  Altitude {altitude:.2} u\nSpeed {:.2} u/s  /  Horizontal {:.2}  /  Vertical {:+.2}\nBroom velocity {} u/s",
            xyz(position),
            travel.length(),
            travel.xz().length(),
            travel.y,
            xyz(velocity.flight)
        );
        if let Ok(camera) = self.camera.single() {
            let _ = write!(output, "\nCamera position {}", xyz(camera.translation));
        }
        let load = cargo_load_factor(cargo);
        match cargo {
            Some(cargo) => {
                let _ = write!(
                    output,
                    "\nCargo {:.1} kg  /  {}  /  Load ×{load:.2}",
                    cargo.weight,
                    fragility(cargo.fragile)
                );
            }
            None => output.push_str("\nCargo empty  /  0.0 kg  /  Load ×1.00"),
        }
        output
    }

    fn describe_wind(&self) -> String {
        let Ok((player, velocity, _)) = self.player.single() else {
            return "Player unavailable".into();
        };
        let mut acceleration = Vec3::ZERO;
        let mut active_zones = String::new();
        for (name, zone, center) in &self.zones {
            if let Some(effect) = zone.acceleration_at(center.translation, player.translation) {
                acceleration += effect;
                let name = name.map_or("Wind zone", Name::as_str);
                let _ = write!(active_zones, "\n{name}  /  {} u/s²", xyz(effect));
            }
        }
        if active_zones.is_empty() {
            active_zones.push_str("\nOutside wind zones");
        }
        format!(
            "Zone acceleration {} u/s²\nWind drift {} u/s{active_zones}",
            xyz(acceleration),
            xyz(velocity.wind)
        )
    }
}

impl OrderData<'_, '_> {
    fn describe_orders(&self, player: Option<Vec3>) -> String {
        let mut output = format!(
            "Delivered {}  /  Balance {}",
            self.stats.completed_deliveries, self.stats.money
        );
        if let Some(reward) = *self.last_reward {
            let _ = write!(output, "  /  Last payout +{reward}");
        }
        output.push('\n');
        if let Some(order) = &self.active.order {
            let status = if self.active.failed {
                "Failed"
            } else {
                "In progress"
            };
            let _ = write!(
                output,
                "{status}  /  {:.1} of {:.0} s left\n{}",
                self.active.time_left,
                order.time_limit,
                self.describe_order(order)
            );
            if let Ok((_, target)) = self.spots.get(order.to) {
                let _ = write!(output, "\nDestination {}", xyz(target.translation));
                if let Some(player) = player {
                    let distance = player.xz().distance(target.translation.xz());
                    let _ = write!(output, "  /  {distance:.1} u away (XZ)");
                }
            }
        } else {
            output.push_str("No active order");
        }

        let _ = write!(
            output,
            "\n\nOpen orders ({})  /  Next in {:.1} s",
            self.open.0.len(),
            self.timer.seconds_until_next_order()
        );
        if self.active.order.is_none() && !self.open.0.is_empty() {
            output.push_str("\nPress E to accept the oldest order");
        }
        for (index, order) in self.open.0.iter().enumerate() {
            let _ = write!(
                output,
                "\n{}. {}  /  {:.0} s",
                index + 1,
                self.describe_order(order),
                order.time_limit
            );
        }
        output
    }

    fn describe_order(&self, order: &Order) -> String {
        format!(
            "{} → {}  /  {:.1} kg  /  {}",
            self.spot_label(order.from),
            self.spot_label(order.to),
            order.weight,
            fragility(order.fragile)
        )
    }

    fn spot_label(&self, entity: Entity) -> String {
        let Ok((spot, _)) = self.spots.get(entity) else {
            return format!("Spot {entity}");
        };
        self.villagers
            .iter()
            .find(|villager| villager.home == entity)
            .map_or_else(
                || format!("Roof {}", spot.id),
                |villager| format!("{} ({})", villager.name, spot.id),
            )
    }
}

fn xyz(value: Vec3) -> String {
    format!("({:.2}, {:.2}, {:.2})", value.x, value.y, value.z)
}

fn fragility(fragile: bool) -> &'static str {
    if fragile { "Fragile" } else { "Standard" }
}
