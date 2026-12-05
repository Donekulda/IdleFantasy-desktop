// disable console on windows for release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::DefaultPlugins;
use bevy::prelude::*;
use bevy::window::WindowResizeConstraints;
use idle_fantasy::GamePlugin;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb_u8(0x0e, 0x14, 0x24)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Idle Fantasy".to_string(),
                resolution: (1600, 900).into(),
                resize_constraints: WindowResizeConstraints {
                    min_width: 1280.0,
                    min_height: 720.0,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .run();
}
