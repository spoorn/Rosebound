//! Menu presentation and screen lifecycle.

pub mod main_menu;

use bevy::prelude::*;

/// Installs menu entities and keeps their presentation synchronized with the window.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        main_menu::register(app);
    }
}
