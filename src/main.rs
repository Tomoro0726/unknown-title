use bevy::prelude::*;
use unknown_title::ui;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, ui::setup_ui)
        .run();
}
