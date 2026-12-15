use bevy::{
    picking::hover::Hovered,
    post_process::dof::{DepthOfField, DepthOfFieldMode},
    prelude::*,
    state::state::FreelyMutableState,
    text::FontSize,
    ui::Pressed,
    ui_widgets::{Activate, Button, observe},
    window::CursorOptions,
};

use super::{
    GameHud,
    camera::{DebugCameraState, FollowCamera, lock_cursor, unlock_cursor},
};
use crate::{PlayState, Screen};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::MainMenu), show_menu)
            .add_systems(OnEnter(Screen::Settings), show_menu)
            .add_systems(OnEnter(PlayState::Paused), pause)
            .add_systems(OnExit(PlayState::Paused), unpause)
            .add_systems(Update, toggle_pause.run_if(in_state(Screen::Playing)))
            .add_systems(Update, style_buttons);
    }
}

const INK: Color = Color::srgb(0.06, 0.18, 0.29);
const GOLD: Color = Color::srgb(1.0, 0.76, 0.29);

fn menu_layout() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(14),
        ..default()
    }
}

fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<PlayState>>,
    mut next: ResMut<NextState<PlayState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(match state.get() {
            PlayState::Running => PlayState::Paused,
            PlayState::Paused => PlayState::Running,
        });
    }
}

fn pause(
    mut commands: Commands,
    mut time: ResMut<Time<Virtual>>,
    camera: Single<Entity, With<FollowCamera>>,
    mut cursor: Single<&mut CursorOptions>,
    mut hud: Query<&mut Visibility, With<GameHud>>,
) {
    time.pause();
    unlock_cursor(&mut cursor);
    for mut visibility in &mut hud {
        *visibility = Visibility::Hidden;
    }
    // Focus closer than the near plane so the entire city is out of focus.
    commands.entity(*camera).insert(DepthOfField {
        mode: DepthOfFieldMode::Gaussian,
        focal_distance: 0.05,
        aperture_f_stops: 1.0,
        max_circle_of_confusion_diameter: 18.0,
        ..default()
    });
    commands.spawn((
        DespawnOnExit(PlayState::Paused),
        GlobalZIndex(20),
        Node {
            position_type: PositionType::Absolute,
            ..menu_layout()
        },
        BackgroundColor(INK.with_alpha(0.35)),
        children![
            button("Continue", PlayState::Running, GOLD),
            button("Main Menu", Screen::MainMenu, Color::WHITE),
        ],
    ));
}

fn unpause(
    mut commands: Commands,
    mut time: ResMut<Time<Virtual>>,
    cameras: Query<Entity, With<FollowCamera>>,
    mut hud: Query<&mut Visibility, With<GameHud>>,
    mut cursor: Single<&mut CursorOptions>,
    debug: Res<DebugCameraState>,
    screen: Res<State<Screen>>,
) {
    time.unpause();
    for camera in &cameras {
        commands.entity(camera).remove::<DepthOfField>();
    }
    for mut visibility in &mut hud {
        *visibility = Visibility::Inherited;
    }
    if debug.enabled && *screen.get() == Screen::Playing {
        lock_cursor(&mut cursor);
    }
}

fn show_menu(mut commands: Commands, screen: Res<State<Screen>>) {
    let current = *screen.get();
    commands.spawn((Camera2d, DespawnOnExit(current)));
    commands
        .spawn((
            DespawnOnExit(current),
            menu_layout(),
            BackgroundGradient(vec![
                LinearGradient::to_bottom(vec![
                    ColorStop::auto(Color::srgb(0.28, 0.66, 0.88)),
                    ColorStop::auto(Color::srgb(0.72, 0.90, 0.97)),
                    ColorStop::auto(Color::srgb(1.0, 0.91, 0.75)),
                ])
                .into(),
            ]),
        ))
        .with_children(|root| {
            let main = current == Screen::MainMenu;
            root.spawn((
                Text::new(if main { "Sky Courier" } else { "Settings" }),
                TextFont {
                    font_size: FontSize::VMin(10.0),
                    ..default()
                },
                TextColor(INK),
                Node {
                    margin: UiRect::bottom(px(20)),
                    ..default()
                },
            ));
            if main {
                root.spawn(button("Start", Screen::Playing, GOLD));
                root.spawn(button("Settings", Screen::Settings, Color::WHITE));
            } else {
                root.spawn(button("Back", Screen::MainMenu, Color::WHITE));
            }
        });
}

#[derive(Component)]
struct MenuButton(Color);

fn button<S: FreelyMutableState + Copy>(
    label: &'static str,
    destination: S,
    color: Color,
) -> impl Bundle {
    (
        Button,
        MenuButton(color),
        Hovered::default(),
        Node {
            width: px(232),
            max_width: percent(85),
            height: px(56),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(color),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(INK),
        )],
        observe(move |_: On<Activate>, mut next: ResMut<NextState<S>>| next.set(destination)),
    )
}

fn style_buttons(mut buttons: Query<(&MenuButton, &Hovered, Has<Pressed>, &mut BackgroundColor)>) {
    for (button, hovered, pressed, mut background) in &mut buttons {
        let color = match (hovered.get(), pressed) {
            (_, true) => button.0.darker(0.14),
            (true, _) => button.0.mix(&Color::srgb(1.0, 0.62, 0.12), 0.45),
            _ => button.0,
        };
        background.set_if_neq(BackgroundColor(color));
    }
}
