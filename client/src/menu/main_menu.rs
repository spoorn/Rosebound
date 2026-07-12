//! Main-menu scene presentation

use bevy::prelude::*;
use bevy::{
    app::AppExit,
    image::{ImageLoaderSettings, ImageSampler},
    window::{PrimaryWindow, WindowResized},
};

use crate::AppScreen;

/// Native dimensions of the authored menu artwork
const BACKGROUND_SIZE: Vec2 = Vec2::new(3840.0, 2160.0);
const BUTTON_NORMAL: Color = Color::srgba(0.10, 0.035, 0.12, 0.88);
const BUTTON_HOVERED: Color = Color::srgba(0.24, 0.055, 0.18, 0.94);
const BUTTON_PRESSED: Color = Color::srgba(0.42, 0.08, 0.25, 0.98);
const BORDER_NORMAL: Color = Color::srgb(0.63, 0.23, 0.42);
const BORDER_HOVERED: Color = Color::srgb(0.94, 0.48, 0.69);
const BORDER_PRESSED: Color = Color::srgb(1.0, 0.72, 0.84);
const BUTTON_TEXT: Color = Color::srgb(1.0, 0.82, 0.90);

/// Identifies the sprite resized with the primary window
#[derive(Component)]
struct Background;

#[derive(Clone, Copy, Component, Debug, Eq, PartialEq)]
enum MenuAction {
    NewGame,
    Quit,
}

/// Registers the main-menu lifecycle and presentation systems
pub fn register(app: &mut App) {
    app.add_systems(OnEnter(AppScreen::MainMenu), spawn)
        .add_systems(
            Update,
            (resize_background, handle_buttons).run_if(in_state(AppScreen::MainMenu)),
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

    // Spawn background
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

    // Spawn main menu with buttons
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(8.0),
                top: Val::Percent(42.0),
                width: Val::Px(280.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                ..default()
            },
            DespawnOnExit(AppScreen::MainMenu),
        ))
        .with_children(|menu| {
            spawn_button(menu, MenuAction::NewGame, "NEW GAME");
            spawn_button(menu, MenuAction::Quit, "QUIT");
        });
}

/// Spawns a button attached to a parent Node
fn spawn_button(parent: &mut ChildSpawnerCommands, action: MenuAction, label: &str) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(64.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BUTTON_NORMAL),
            BorderColor::all(BORDER_NORMAL),
        ))
        .with_child((
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(28.0),
                ..default()
            },
            TextColor(BUTTON_TEXT),
        ));
}

/// Handle main menu button presses
fn handle_buttons(
    mut buttons: Query<
        (
            &Interaction,
            &MenuAction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Changed<Interaction>,
    >,
    mut app_exit: MessageWriter<AppExit>,
) {
    for (interaction, action, mut background, mut border) in &mut buttons {
        let (background_color, border_color) = button_colors(*interaction);
        background.0 = background_color;
        *border = BorderColor::all(border_color);

        if *interaction == Interaction::Pressed && *action == MenuAction::Quit {
            app_exit.write(AppExit::Success);
        }
    }
}

fn button_colors(interaction: Interaction) -> (Color, Color) {
    match interaction {
        Interaction::None => (BUTTON_NORMAL, BORDER_NORMAL),
        Interaction::Hovered => (BUTTON_HOVERED, BORDER_HOVERED),
        Interaction::Pressed => (BUTTON_PRESSED, BORDER_PRESSED),
    }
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

    #[test]
    fn button_states_have_distinct_colors() {
        let normal = button_colors(Interaction::None);
        let hovered = button_colors(Interaction::Hovered);
        let pressed = button_colors(Interaction::Pressed);

        assert_ne!(normal, hovered);
        assert_ne!(hovered, pressed);
        assert_ne!(normal, pressed);
    }
}
