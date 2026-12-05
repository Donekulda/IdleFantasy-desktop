use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

/// A column that fills the remaining height and scrolls vertically with the mouse wheel.
pub fn scroll_column<'a>(parent: &'a mut ChildSpawnerCommands, gap: f32) -> EntityCommands<'a> {
    parent.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_height: px(0.0),
            row_gap: px(gap),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
    ))
}
