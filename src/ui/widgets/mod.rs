//! Small widget set every screen is built from, so the look stays consistent and themeable. Each helper
//! spawns into a `ChildSpawnerCommands` and returns the `EntityCommands` of its root, so the caller can add
//! children or observers.

mod badge;
mod button;
mod card;
mod icon;
mod list_row;
mod progress_bar;
mod scroll;
mod section_header;
mod tab_row;

pub use badge::badge;
pub use button::{ButtonKind, button};
pub use card::{card, card_title};
pub use icon::icon;
pub use list_row::list_row;
pub use progress_bar::{progress_bar, progress_bar_tagged};
pub use scroll::scroll_column;
pub use section_header::section_header;
pub use tab_row::tab_row;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

pub struct WidgetsPlugin;

impl Plugin for WidgetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_hover_colors);
    }
}

/// Background colours of an interactive node; `apply_hover_colors` switches them on hover.
#[derive(Component, Clone, Copy, Debug)]
#[require(Hovered)]
pub struct HoverColors {
    pub normal: Color,
    pub hover: Color,
}

fn apply_hover_colors(
    mut nodes: Query<(&Hovered, &HoverColors, &mut BackgroundColor), Changed<Hovered>>,
) {
    for (hovered, colors, mut background) in &mut nodes {
        background.0 = if hovered.get() {
            colors.hover
        } else {
            colors.normal
        };
    }
}

/// A text node in the given size and colour.
pub fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

/// An empty node that takes the remaining space of a flex row or column.
pub fn spacer() -> impl Bundle {
    Node {
        flex_grow: 1.0,
        ..default()
    }
}

/// A flex row with the given gap, centred vertically.
pub fn row(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

/// A flex column with the given gap.
pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}
