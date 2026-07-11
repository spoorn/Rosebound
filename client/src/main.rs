use bevy::prelude::*;
use tracing::info;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);

    info!("world starting");

    app.add_systems(Startup, world_started);
    app.run();
}

fn world_started() {
    info!("world started");
}
