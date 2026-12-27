//! `VIEWER_SCREENSHOT=picture.png` saves one picture of a view and leaves.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

/// Frames to wait: the window, the font and the motion need a moment.
const WAIT: u32 = 240;

#[derive(Resource)]
struct Target(PathBuf);

pub(crate) fn plugin(app: &mut App) {
    if let Some(path) = std::env::var_os("VIEWER_SCREENSHOT") {
        app.insert_resource(Target(path.into()))
            .add_systems(Update, capture);
    }
}

fn capture(mut commands: Commands, target: Res<Target>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == WAIT {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(target.0.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
