use bevy::prelude::*;

use super::{HoverColors, label};
use crate::ui::theme::Theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    /// Gold, the main action of a pane (Start session, Collect, Buy).
    Primary,
    /// Card coloured, secondary actions.
    Secondary,
    /// Selected state of a toggle group (duration, quantity).
    Selected,
    /// Destructive actions (Stop).
    Danger,
    /// Greyed out, not clickable.
    Disabled,
}

/// A text button. Attach the action with `.observe(|_: On<PointerClick>, ...| ...)`.
pub fn button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    text: &str,
    kind: ButtonKind,
) -> EntityCommands<'a> {
    let (normal, hover, text_color) = match kind {
        ButtonKind::Primary => (theme.primary, theme.primary.lighter(0.08), theme.on_primary),
        ButtonKind::Secondary => (theme.card, theme.card_hover, theme.text),
        ButtonKind::Selected => (theme.card_selected, theme.card_selected, theme.primary),
        ButtonKind::Danger => (theme.danger.darker(0.15), theme.danger, theme.text),
        ButtonKind::Disabled => (theme.surface, theme.surface, theme.text_dim),
    };
    let mut entity = parent.spawn((
        Node {
            padding: UiRect::axes(px(theme.space_md), px(theme.space_xs + 2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(theme.radius_sm)),
            border: UiRect::all(px(1.0)),
            ..default()
        },
        BackgroundColor(normal),
        BorderColor::all(if kind == ButtonKind::Selected {
            theme.primary
        } else {
            Color::NONE
        }),
        HoverColors { normal, hover },
    ));
    entity.with_child(label(text, theme.font_sm, text_color));
    entity
}
