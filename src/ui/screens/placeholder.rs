use bevy::prelude::*;

use super::header;
use crate::ui::widgets::{card, card_title, label};
use crate::ui::{TownBuilding, UiCtx};

/// Town buildings that are not mocked yet.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx, building: TownBuilding) {
    let theme = &*ctx.theme;
    header(parent, theme, building.title(), "Town");
    card(parent, theme).with_children(|card| {
        card.spawn(card_title(theme, "Coming in phase 4"));
        card.spawn(label(
            "This building gets its screen once its SDK views exist (ui.md, section 4). On desktop it \
             will use two columns: offers on the left, current state on the right.",
            theme.font_sm,
            theme.text_muted,
        ));
    });
}
