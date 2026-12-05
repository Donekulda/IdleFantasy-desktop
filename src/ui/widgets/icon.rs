use bevy::prelude::*;

use super::label;
use crate::ui::theme::Theme;

/// A square icon placeholder showing the first letter of `name` until the pixel-art icons are in.
pub fn icon<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    name: &str,
    color: Color,
    size: f32,
) -> EntityCommands<'a> {
    let letter: String = name.chars().take(1).collect();
    let mut entity = parent.spawn((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(theme.radius_sm)),
            border: UiRect::all(px(1.0)),
            ..default()
        },
        BackgroundColor(theme.surface_alt),
        BorderColor::all(color),
    ));
    entity.with_child(label(letter, size * 0.5, color));
    entity
}
