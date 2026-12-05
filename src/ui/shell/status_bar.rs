use bevy::prelude::*;

use crate::ui::UiCtx;
use crate::ui::widgets::{label, row, spacer};

/// The last event toast on the left, the save state on the right.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let mut bar = row(theme.space_md);
    bar.width = percent(100.0);
    bar.padding = UiRect::horizontal(px(theme.space_md));
    parent.spawn(bar).with_children(|bar| {
        let last = ctx.game.events.last().map(String::as_str).unwrap_or("");
        bar.spawn(label(last, theme.font_xs, theme.text_muted));
        bar.spawn(spacer());
        bar.spawn(label(
            format!("{} events | saved", ctx.game.events.len()),
            theme.font_xs,
            theme.text_dim,
        ));
    });
}
