pub mod assets;
pub mod menu;

use assets::load::asset_path;
use bevy::prelude::*;
use bevy::{
    asset::AssetPlugin,
    window::{
        MonitorSelection, PrimaryWindow, WindowMode, WindowPlugin, WindowPosition, WindowResolution,
    },
};
use menu::MenuPlugin;
use tracing::info;

/// Logical size restored whenever the client leaves fullscreen.
const DEFAULT_WINDOWED_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

/// High-level client screens used to schedule presentation setup and cleanup.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum AppScreen {
    #[default]
    MainMenu,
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

fn main() {
    #[cfg(target_os = "linux")]
    prefer_x11_on_wsl();

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: asset_path(),
                ..default()
            })
            .set(WindowPlugin {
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
            }),
    );

    info!("world starting");

    app.insert_resource(ClearColor(Color::srgb_u8(18, 9, 24)))
        .init_state::<AppScreen>()
        .add_plugins(MenuPlugin)
        .init_resource::<WindowedPlacement>()
        .init_resource::<DisplayTransition>()
        .add_systems(Startup, world_started)
        .add_systems(
            Update,
            (apply_display_transition, toggle_fullscreen).chain(),
        );
    app.run();
}

/// Selects X11 under WSLg because Wayland intentionally prevents application-controlled placement
/// such as centering the window when switching to windowed mode
#[cfg(target_os = "linux")]
fn prefer_x11_on_wsl() {
    let is_wsl = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .is_ok_and(|release| release.to_ascii_lowercase().contains("microsoft"));

    if is_wsl && std::env::var_os("DISPLAY").is_some() {
        // WSLg's Wayland backend cannot position windows. This runs before Bevy
        // starts its task pools, so no other application thread can read the env.
        unsafe {
            std::env::remove_var("WAYLAND_DISPLAY");
            std::env::remove_var("WAYLAND_SOCKET");
        }
    }
}

fn world_started() {
    info!("world started");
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
