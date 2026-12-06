use bevy::prelude::*;

use crate::ui::UiCtx;
use crate::ui::widgets::{label, row, spacer};

/// The last event toast on the left; the loaded content layers and the save state on the right.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let mut bar = row(theme.space_md);
    bar.width = percent(100.0);
    bar.padding = UiRect::horizontal(px(theme.space_md));
    parent.spawn(bar).with_children(|bar| {
        let last = ctx.game.events.last().map(String::as_str).unwrap_or("");
        bar.spawn(label(last, theme.font_xs, theme.text_muted));
        bar.spawn(spacer());
        let content = ctx.content.content;
        let layers: Vec<&str> = content.layers().iter().map(|l| l.name.as_str()).collect();
        let issues = ctx.content.report.errors.len() + ctx.content.report.warnings.len();
        bar.spawn(label(
            format!(
                "content v{} {}{} | {} events | saved",
                content.content_version().unwrap_or(0),
                layers.join("+"),
                if issues > 0 {
                    format!(" ({issues} issues)")
                } else {
                    String::new()
                },
                ctx.game.events.len()
            ),
            theme.font_xs,
            theme.text_dim,
        ));
    });
}
