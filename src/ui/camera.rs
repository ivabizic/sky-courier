use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollPixelsPerLine},
    prelude::*,
    ui::RelativeCursorPosition,
    window::{CursorGrabMode, CursorOptions},
};

use super::debug_hud::DebugHudPanel;
use crate::player::Player;

const MOUSE_SENSITIVITY: f32 = 0.002;
const FOLLOW_DECAY_RATE: f32 = 8.0;
const ORBIT_DECAY_RATE: f32 = 18.0;
const INITIAL_ORBIT_ANGLES: Vec2 = Vec2::new(0.0, 0.45);
const ORBIT_AXES: Vec2 = Vec2::new(1.0, 0.0);
const PITCH_LIMIT: f32 = 1.2;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(crate::Screen::Playing), setup_camera)
            .init_resource::<DebugCameraState>()
            .add_systems(
                OnExit(crate::Screen::Playing),
                |mut state: ResMut<DebugCameraState>| *state = default(),
            )
            .add_systems(
                Update,
                (toggle_debug_camera, follow_player_camera, move_debug_camera)
                    .chain()
                    .in_set(crate::Gameplay),
            );
    }
}

//stores which camera mode is active and the angles for each mode
#[derive(Resource)]
pub struct DebugCameraState {
    pub enabled: bool,
    orbit_angles: Vec2,
    orbit_goal: Vec2,
    follow_distance: f32,
    follow_target: Vec3,
    debug_yaw: f32,
    debug_pitch: f32,
}

impl Default for DebugCameraState {
    fn default() -> Self {
        Self {
            enabled: false,
            orbit_angles: INITIAL_ORBIT_ANGLES,
            orbit_goal: INITIAL_ORBIT_ANGLES,
            follow_target: Vec3::ZERO,
            debug_yaw: 0.0,
            debug_pitch: 0.0,
            follow_distance: 10.0,
        }
    }
}

#[derive(Component)]
pub struct FollowCamera;

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(crate::Screen::Playing),
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        FollowCamera,
    ));
}

// F3 switches camera modes.
pub(crate) fn toggle_debug_camera(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<DebugCameraState>,
    camera_q: Query<&Transform, With<FollowCamera>>,
    mut cursor_options: Single<&mut CursorOptions>,
) {
    if keys.just_pressed(KeyCode::F3) {
        state.enabled = !state.enabled;

        if state.enabled {
            if let Ok(camera) = camera_q.single() {
                (state.debug_yaw, state.debug_pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
            }
            lock_cursor(&mut cursor_options);
        } else {
            unlock_cursor(&mut cursor_options);
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct FollowCameraInput<'w> {
    buttons: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    scroll_conversion: Res<'w, MouseScrollPixelsPerLine>,
}

pub(crate) fn follow_player_camera(
    mouse: FollowCameraInput,
    mut state: ResMut<DebugCameraState>,
    player_q: Query<&Transform, (With<Player>, Without<FollowCamera>)>,
    mut camera_q: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
    mut cursor_options: Single<&mut CursorOptions>,
    debug_panel: Query<(&Node, &RelativeCursorPosition), With<DebugHudPanel>>,
    time: Res<Time>,
) {
    if state.enabled {
        return;
    }

    if !cursor_options.visible
        || !debug_panel
            .single()
            .is_ok_and(|(node, cursor)| DebugHudPanel::under_cursor(node, cursor))
    {
        let scroll_y = mouse.scroll.to_lines(&mouse.scroll_conversion).delta.y;
        state.follow_distance = (state.follow_distance - scroll_y * 0.5).clamp(3.0, 30.0);
    }

    // right-click to move camera
    if mouse.buttons.just_pressed(MouseButton::Right) {
        lock_cursor(&mut cursor_options);
    }
    if mouse.buttons.just_released(MouseButton::Right) {
        unlock_cursor(&mut cursor_options);
    }

    if mouse.buttons.pressed(MouseButton::Right) {
        //nur horizontale bewegung
        state.orbit_goal += mouse.motion.delta * ORBIT_AXES * MOUSE_SENSITIVITY;
        state.orbit_goal.y = state.orbit_goal.y.clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    let Ok(player) = player_q.single() else {
        return;
    };

    let delta = time.delta_secs();
    let goal = player.translation + Vec3::Y;
    state
        .follow_target
        .smooth_nudge(&goal, FOLLOW_DECAY_RATE, delta);
    let orbit_goal = state.orbit_goal;
    state
        .orbit_angles
        .smooth_nudge(&orbit_goal, ORBIT_DECAY_RATE, delta);
    let [yaw, pitch] = state.orbit_angles.to_array();
    let target = state.follow_target;
    let distance = state.follow_distance;
    let flat_distance = distance * pitch.cos();
    let camera_offset = Vec3::new(
        yaw.sin() * flat_distance,
        distance * pitch.sin(),
        yaw.cos() * flat_distance,
    );

    for mut camera in &mut camera_q {
        camera.translation = target + camera_offset;
        camera.look_at(target, Vec3::Y);
    }
}

//debug mode: WASD flies, Space/Ctrl goes up or down, Shift goes faster, mouse looks around
fn move_debug_camera(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    mut state: ResMut<DebugCameraState>,
    mut camera_q: Query<&mut Transform, With<FollowCamera>>,
) {
    if !state.enabled {
        return;
    }

    let Ok(mut camera) = camera_q.single_mut() else {
        return;
    };

    // Mouse controls the debug camera
    state.debug_yaw -= mouse_motion.delta.x * MOUSE_SENSITIVITY;
    state.debug_pitch =
        (state.debug_pitch - mouse_motion.delta.y * MOUSE_SENSITIVITY).clamp(-1.54, 1.54);
    camera.rotation = Quat::from_euler(EulerRot::YXZ, state.debug_yaw, state.debug_pitch, 0.0);

    // Add up directions
    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction += *camera.forward();
    }
    if keys.pressed(KeyCode::KeyS) {
        direction += *camera.back();
    }
    if keys.pressed(KeyCode::KeyA) {
        direction += *camera.left();
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += *camera.right();
    }
    if keys.pressed(KeyCode::Space) {
        direction += Vec3::Y;
    }
    if keys.pressed(KeyCode::ControlLeft) {
        direction -= Vec3::Y;
    }

    let speed = if keys.pressed(KeyCode::ShiftLeft) {
        18.0
    } else {
        6.0
    };

    camera.translation += direction.normalize_or_zero() * speed * time.delta_secs();
}

pub(super) fn lock_cursor(cursor_options: &mut CursorOptions) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

pub(super) fn unlock_cursor(cursor_options: &mut CursorOptions) {
    cursor_options.visible = true;
    cursor_options.grab_mode = CursorGrabMode::None;
}
