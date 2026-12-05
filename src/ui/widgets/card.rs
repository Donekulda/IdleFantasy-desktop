use bevy::prelude::*;

use super::label;
use crate::ui::theme::Theme;

/// A rounded card column.
pub fn card<'a>(parent: &'a mut ChildSpawnerCommands, theme: &Theme) -> EntityCommands<'a> {
    parent.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(theme.space_sm),
            padding: UiRect::all(px(theme.space_lg)),
            border_radius: BorderRadius::all(px(theme.radius)),
            ..default()
        },
        BackgroundColor(theme.card),
    ))
}

/// The title line of a card.
pub fn card_title(theme: &Theme, text: &str) -> impl Bundle {
    label(text, theme.font_md, theme.text)
}
