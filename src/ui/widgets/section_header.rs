use bevy::prelude::*;

use super::label;
use crate::ui::theme::Theme;

/// A small-caps section header ("GATHERING", "QUEUE (2)").
pub fn section_header<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    text: &str,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn(Node {
        padding: UiRect::new(px(2.0), px(0.0), px(theme.space_sm), px(2.0)),
        flex_shrink: 0.0,
        ..default()
    });
    entity.with_child(label(text.to_uppercase(), theme.font_xs, theme.text_dim));
    entity
}
