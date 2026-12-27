#![doc = include_str!("../README.md")]

mod camera;
mod draw;
mod screenshot;

pub use camera::Orbit;
pub use draw::{Draw, colors, to_bevy};

use bevy::prelude::*;

/// What every view has: a window, an orbiting camera, two texts, and `Esc` to leave.
pub struct ViewerPlugin {
    /// The title of the window.
    pub title: &'static str,
    /// What the keys of this view do, shown at the bottom.
    pub keys: &'static str,
}

/// The text in the corner of the window. A view writes to it every frame.
#[derive(Component)]
pub struct Caption;

impl Plugin for ViewerPlugin {
    fn build(&self, app: &mut App) {
        let keys = self.keys;
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: self.title.to_owned(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(colors::PAPER))
        .add_plugins((camera::plugin, screenshot::plugin))
        .add_systems(Startup, widen_lines)
        .add_systems(Startup, move |mut commands: Commands| {
            commands.spawn((Caption, text("", px(16), auto())));
            let keys = format!("{keys}   mouse: look around   Esc: leave");
            commands.spawn(text(keys, auto(), px(16)));
        })
        .add_systems(Update, leave_on_escape);
    }
}

fn text(content: impl Into<String>, top: Val, bottom: Val) -> impl Bundle {
    (
        Text::new(content),
        TextColor(colors::INK),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top,
            bottom,
            ..default()
        },
    )
}

fn widen_lines(mut configs: ResMut<GizmoConfigStore>) {
    configs.config_mut::<DefaultGizmoConfigGroup>().0.line.width = 3.0;
}

fn leave_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
