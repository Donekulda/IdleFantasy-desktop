use crate::GameState;
use bevy::prelude::*;

// Bevy-side presentation of the idle game. The rules (skills, combat,
// dungeons, ...) belong in the SDK; systems here only call into it and render
// the result.
pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), setup_gameplay);
    }
}

fn setup_gameplay(mut commands: Commands) {
    commands.spawn(Camera2d);
}
