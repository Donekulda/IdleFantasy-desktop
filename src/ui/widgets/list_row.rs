use bevy::prelude::*;

use super::HoverColors;
use crate::ui::theme::Theme;

/// A dense, hoverable list row (`theme.row_height` tall). `selected` highlights it as the current
/// master-detail selection.
pub fn list_row<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    selected: bool,
) -> EntityCommands<'a> {
    let normal = if selected {
        theme.card_selected
    } else {
        theme.card
    };
    let hover = if selected {
        theme.card_selected
    } else {
        theme.card_hover
    };
    parent.spawn((
        Node {
            min_height: px(theme.row_height),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(theme.space_sm),
            padding: UiRect::axes(px(theme.space_sm), px(theme.space_xs)),
            border_radius: BorderRadius::all(px(theme.radius_sm)),
            border: UiRect::left(px(3.0)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(normal),
        BorderColor::all(if selected { theme.primary } else { Color::NONE }),
        HoverColors { normal, hover },
    ))
}
