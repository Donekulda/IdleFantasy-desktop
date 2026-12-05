use bevy::prelude::*;

use crate::ui::mock::fmt_compact;
use crate::ui::widgets::{ButtonKind, button, label, row, spacer};
use crate::ui::{ModalKind, OpenModal, UiCtx};

/// "Idle Fantasy   Adventurer the Runemaster | Combat 110 | Total 2130 | ● 19.0M   Sessions Journal Settings"
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let player = &ctx.game.player;
    let mut bar = row(theme.space_lg);
    bar.width = percent(100.0);
    bar.padding = UiRect::horizontal(px(theme.space_lg));
    parent.spawn(bar).with_children(|bar| {
        bar.spawn(label("Idle Fantasy", theme.font_lg, theme.primary));
        bar.spawn(spacer());
        bar.spawn(row(theme.space_sm)).with_children(|stats| {
            stats.spawn(label(
                format!("{} {}", player.name, player.title),
                theme.font_sm,
                theme.text,
            ));
            for stat in [
                format!("Combat {}", player.combat_level),
                format!("Total {}", player.total_level),
            ] {
                stats.spawn(label("|", theme.font_sm, theme.text_dim));
                stats.spawn(label(stat, theme.font_sm, theme.text_muted));
            }
            stats.spawn(label("|", theme.font_sm, theme.text_dim));
            stats.spawn(label(
                format!("Coins {}", fmt_compact(player.coins)),
                theme.font_sm,
                theme.primary,
            ));
        });
        bar.spawn(row(theme.space_xs)).with_children(|actions| {
            for (text, kind) in [
                ("Sessions", ModalKind::RecentSessions),
                ("Journal", ModalKind::Journal),
                ("Settings", ModalKind::Settings),
            ] {
                button(actions, theme, text, ButtonKind::Secondary).observe(
                    move |_: On<PointerClick>, mut modal: ResMut<OpenModal>| {
                        modal.0 = Some(kind);
                    },
                );
            }
        });
    });
}
