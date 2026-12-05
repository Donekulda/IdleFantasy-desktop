use bevy::ecs::component::Mutable;
use bevy::prelude::*;

use super::{ButtonKind, button};
use crate::ui::theme::Theme;

/// A row of tabs; clicking tab `i` calls `select(&mut *resource, i)`, which rebuilds the screen.
pub fn tab_row<R: Resource + Component<Mutability = Mutable>>(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    labels: &[&str],
    active: usize,
    select: fn(&mut R, usize),
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(theme.space_xs),
            ..default()
        })
        .with_children(|tabs| {
            for (i, text) in labels.iter().enumerate() {
                let kind = if i == active {
                    ButtonKind::Selected
                } else {
                    ButtonKind::Secondary
                };
                button(tabs, theme, text, kind).observe(
                    move |_: On<PointerClick>, mut resource: ResMut<R>| select(&mut *resource, i),
                );
            }
        });
}
