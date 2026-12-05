use bevy::prelude::*;

use crate::ui::theme::Theme;

/// A linear progress bar filling `fraction` (0..=1) of its width.
pub fn progress_bar<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    fraction: f32,
    color: Color,
) -> EntityCommands<'a> {
    progress_bar_tagged(parent, theme, fraction, color, ())
}

/// A progress bar whose fill entity carries `fill_tag`, so a system can move it.
pub fn progress_bar_tagged<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    fraction: f32,
    color: Color,
    fill_tag: impl Bundle,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn((
        Node {
            width: percent(100.0),
            height: px(6.0),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(3.0)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(theme.track),
    ));
    entity.with_child((
        Node {
            width: percent(fraction.clamp(0.0, 1.0) * 100.0),
            height: percent(100.0),
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        BackgroundColor(color),
        fill_tag,
    ));
    entity
}
