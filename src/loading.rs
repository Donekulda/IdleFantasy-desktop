use crate::GameState;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_kira_audio::AudioPlugin;

pub struct LoadingPlugin;

// Loads all assets before the menu opens. Add `#[asset(path = "...")]` fields
// to `GameAssets` as audio and textures appear in `assets/`.
impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AudioPlugin).add_loading_state(
            LoadingState::new(GameState::Loading)
                .continue_to_state(GameState::Menu)
                .load_collection::<GameAssets>(),
        );
    }
}

#[derive(AssetCollection, Resource)]
pub struct GameAssets {}
