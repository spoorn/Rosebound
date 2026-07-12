use bevy::prelude::*;
use bevy::window::{
    MonitorSelection, PrimaryWindow, WindowMode, WindowPlugin as BevyWindowPlugin, WindowPosition,
    WindowResolution,
};

/// Logical size restored whenever the client leaves fullscreen.
const DEFAULT_WINDOWED_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

pub struct GameWindowPlugin;

impl Plugin for GameWindowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WindowedPlacement>()
            .init_resource::<DisplayTransition>()
            .add_systems(
                Update,
                (apply_display_transition, toggle_fullscreen).chain(),
            );
    }
}

pub fn bevy_window_plugin() -> BevyWindowPlugin {
    BevyWindowPlugin {
        primary_window: Some(Window {
            mode: WindowMode::Windowed,
            position: WindowPosition::Centered(MonitorSelection::Primary),
            resolution: WindowResolution::new(
                DEFAULT_WINDOWED_SIZE.x as u32,
                DEFAULT_WINDOWED_SIZE.y as u32,
            ),
            // Only static window sizes are supported
            resizable: false,
            ..default()
        }),
        ..default()
    }
}

/// Window placement retained across borderless-fullscreen transitions.
#[derive(Resource)]
struct WindowedPlacement {
    position: WindowPosition,
}

impl Default for WindowedPlacement {
    fn default() -> Self {
        Self {
            position: WindowPosition::Centered(MonitorSelection::Current),
        }
    }
}

/// Defers mode and geometry changes so the window backend can apply them in separate frames
///
/// This prevents issues where switching between windowed and fullscreen modes in the same frame
/// can cause artifacts
#[derive(Default, Eq, PartialEq, Resource)]
enum DisplayTransition {
    #[default]
    Idle,
    EnterFullscreen,
    ExitFullscreen,
}

/// Begins a staged fullscreen transition when either supported shortcut is pressed.
fn toggle_fullscreen(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut windowed_placement: ResMut<WindowedPlacement>,
    mut transition: ResMut<DisplayTransition>,
) {
    if *transition != DisplayTransition::Idle || !fullscreen_toggle_requested(&keyboard) {
        return;
    }

    match window.mode {
        WindowMode::Windowed => {
            windowed_placement.position = window.position;
            *transition = DisplayTransition::EnterFullscreen;
        }
        _ => {
            window.mode = WindowMode::Windowed;
            *transition = DisplayTransition::ExitFullscreen;
        }
    }
}

/// Applies pending mode or geometry changes on the frame after a shortcut is handled.
fn apply_display_transition(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    windowed_placement: Res<WindowedPlacement>,
    mut transition: ResMut<DisplayTransition>,
) {
    match *transition {
        DisplayTransition::Idle => return,
        DisplayTransition::EnterFullscreen => {
            window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        }
        DisplayTransition::ExitFullscreen => {
            window.position = windowed_placement.position;
            window
                .resolution
                .set(DEFAULT_WINDOWED_SIZE.x, DEFAULT_WINDOWED_SIZE.y);
        }
    }

    *transition = DisplayTransition::Idle;
}

fn fullscreen_toggle_requested(keyboard: &ButtonInput<KeyCode>) -> bool {
    let alt_pressed = keyboard.pressed(KeyCode::AltLeft) || keyboard.pressed(KeyCode::AltRight);

    keyboard.just_pressed(KeyCode::F11) || (alt_pressed && keyboard.just_pressed(KeyCode::Enter))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f11_requests_a_fullscreen_toggle() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::F11);

        assert!(fullscreen_toggle_requested(&keyboard));
    }

    #[test]
    fn alt_enter_requests_a_fullscreen_toggle() {
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::AltLeft);
        keyboard.press(KeyCode::Enter);

        assert!(fullscreen_toggle_requested(&keyboard));
    }
}
