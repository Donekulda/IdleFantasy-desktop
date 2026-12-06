#![allow(clippy::type_complexity)]

mod content;
mod gameplay;
mod loading;
mod menu;
mod ui;

use crate::content::ContentPlugin;
use crate::gameplay::GameplayPlugin;
use crate::loading::LoadingPlugin;
use crate::menu::MenuPlugin;
use crate::ui::UiPlugin;

use bevy::app::App;
#[cfg(debug_assertions)]
use bevy::diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin};
use bevy::prelude::*;

#[derive(States, Default, Clone, Eq, PartialEq, Debug, Hash)]
pub enum GameState {
    // Assets are loaded by the LoadingPlugin
    #[default]
    Loading,
    // The main menu waits for player interaction
    Menu,
    // The idle game itself runs, driven by the SDK
    Playing,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Content first: the UI builds its data from it.
        app.init_state::<GameState>().add_plugins((
            ContentPlugin,
            LoadingPlugin,
            MenuPlugin,
            GameplayPlugin,
            UiPlugin,
        ));

        #[cfg(debug_assertions)]
        {
            app.add_plugins((
                FrameTimeDiagnosticsPlugin::default(),
                LogDiagnosticsPlugin::default(),
            ));
        }
    }
}
