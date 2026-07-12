pub mod assets;
pub mod menu;
pub mod window;

use assets::load::asset_path;
use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use menu::MenuPlugin;
use tracing::info;
use window::GameWindowPlugin;

/// High-level client screens used to schedule presentation setup and cleanup.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum AppScreen {
    #[default]
    MainMenu,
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
            .set(window::bevy_window_plugin()),
    );

    info!("world starting");

    app.insert_resource(ClearColor(Color::srgb_u8(18, 9, 24)))
        .init_state::<AppScreen>()
        .add_plugins((GameWindowPlugin, MenuPlugin))
        .add_systems(Startup, world_started);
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
