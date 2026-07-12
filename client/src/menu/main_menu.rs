//! Main-menu scene presentation.

use bevy::prelude::*;
use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    window::{PrimaryWindow, WindowResized},
};

use crate::AppScreen;

/// Native dimensions of the authored menu artwork
const BACKGROUND_SIZE: Vec2 = Vec2::new(3840.0, 2160.0);

/// Identifies the sprite resized with the primary window
#[derive(Component)]
struct Background;

/// Registers the main-menu lifecycle and presentation systems
pub fn register(app: &mut App) {
    app.add_systems(OnEnter(AppScreen::MainMenu), spawn)
        .add_systems(
            Update,
            resize_background.run_if(in_state(AppScreen::MainMenu)),
        );
}

/// Creates the camera and aspect-preserving background for the main-menu screen.
fn spawn(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    let background = asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            // Non-integer display scales need filtering to avoid uneven pixel widths
            settings.sampler = ImageSampler::linear();
        })
        .load("menu/menu_background_4k.png");
    let viewport_size = window.size();

    commands.spawn((Camera2d, DespawnOnExit(AppScreen::MainMenu)));
    commands.spawn((
        Sprite {
            image: background,
            custom_size: Some(contain_size(viewport_size, BACKGROUND_SIZE)),
            ..default()
        },
        Background,
        DespawnOnExit(AppScreen::MainMenu),
    ));
}

/// Resizes the background after the primary window changes dimensions.
fn resize_background(
    mut resize_messages: MessageReader<WindowResized>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
    mut backgrounds: Query<&mut Sprite, With<Background>>,
) {
    let viewport_size = resize_messages
        .read()
        .filter(|message| message.window == *primary_window)
        .last()
        .map(|message| Vec2::new(message.width, message.height));

    let Some(viewport_size) = viewport_size else {
        return;
    };

    for mut sprite in &mut backgrounds {
        sprite.custom_size = Some(contain_size(viewport_size, BACKGROUND_SIZE));
    }
}

/// Fits an image entirely inside a viewport without changing its aspect ratio
fn contain_size(viewport: Vec2, image: Vec2) -> Vec2 {
    image * (viewport.x / image.x).min(viewport.y / image.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contain_size_matches_equal_aspect_ratio() {
        assert_eq!(
            contain_size(Vec2::new(2560.0, 1440.0), BACKGROUND_SIZE),
            Vec2::new(2560.0, 1440.0)
        );
    }

    #[test]
    fn contain_size_letterboxes_a_tall_viewport() {
        let size = contain_size(Vec2::new(800.0, 1200.0), BACKGROUND_SIZE);

        assert_eq!(size.x, 800.0);
        assert_eq!(size.y, 450.0);
    }

    #[test]
    fn contain_size_pillarboxes_an_ultrawide_viewport() {
        let size = contain_size(Vec2::new(3440.0, 1440.0), BACKGROUND_SIZE);

        assert_eq!(size.x, 2560.0);
        assert_eq!(size.y, 1440.0);
    }
}
