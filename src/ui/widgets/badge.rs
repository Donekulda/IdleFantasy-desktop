use bevy::prelude::*;

use super::label;
use crate::ui::theme::Theme;

/// A small pill with a count or short text, e.g. claimable quests in the rail.
pub fn badge<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    text: &str,
    color: Color,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn((
        Node {
            padding: UiRect::axes(px(6.0), px(1.0)),
            min_width: px(18.0),
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(color),
    ));
    entity.with_child(label(text, theme.font_xs, theme.on_primary));
    entity
}
