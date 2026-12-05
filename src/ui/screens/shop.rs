use bevy::prelude::*;

use super::{header, master_detail};
use crate::ui::mock::{MockGame, ShopItemView, fmt_compact, fmt_count};
use crate::ui::theme::Theme;
use crate::ui::widgets::{
    ButtonKind, button, label, list_row, row, scroll_column, spacer, tab_row,
};
use crate::ui::{ShopUi, UiCtx};

const CATEGORIES: [&str; 5] = ["All", "Tools", "Food", "Potions", "Supplies"];
const QUANTITIES: [u64; 3] = [1, 10, 100];

/// Buy / Sell tabs, categories on the left, items as a table on the right.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let game = &*ctx.game;
    let ui = *ctx.shop;
    let coins = format!("Coins {}", fmt_compact(game.player.coins));
    header(parent, theme, "Shop", &coins).with_children(|h| {
        tab_row(h, theme, &["Buy", "Sell"], ui.tab, |ui: &mut ShopUi, i| {
            ui.tab = i;
        });
    });
    master_detail(
        parent,
        theme,
        px(160.0),
        |master| {
            for (index, name) in CATEGORIES.into_iter().enumerate() {
                list_row(master, theme, index == ui.category)
                    .with_child(label(name, theme.font_sm, theme.text))
                    .observe(move |_: On<PointerClick>, mut ui: ResMut<ShopUi>| {
                        ui.category = index;
                    });
            }
        },
        |detail| {
            detail.spawn(row(theme.space_xs)).with_children(|r| {
                r.spawn(label("Quantity", theme.font_sm, theme.text_muted));
                for (index, quantity) in QUANTITIES.into_iter().enumerate() {
                    let kind = if index == ui.quantity {
                        ButtonKind::Selected
                    } else {
                        ButtonKind::Secondary
                    };
                    button(r, theme, &format!("x{quantity}"), kind).observe(
                        move |_: On<PointerClick>, mut ui: ResMut<ShopUi>| ui.quantity = index,
                    );
                }
            });
            table_header(detail, theme);
            let selling = ui.tab == 1;
            let quantity = QUANTITIES[ui.quantity];
            scroll_column(detail, 2.0).with_children(|list| {
                for (index, item) in game.shop.iter().enumerate() {
                    let in_category = ui.category == 0 || item.category == CATEGORIES[ui.category];
                    if in_category && (!selling || item.owned > 0) {
                        let affordable = selling || item.price * quantity <= game.player.coins;
                        item_row(list, theme, item, index, quantity, selling, affordable);
                    }
                }
            });
        },
    );
}

fn cell(width: f32) -> Node {
    Node {
        width: px(width),
        flex_shrink: 0.0,
        ..default()
    }
}

fn table_header(parent: &mut ChildSpawnerCommands, theme: &Theme) {
    let mut header = row(theme.space_sm);
    header.padding = UiRect::axes(px(theme.space_sm + 3.0), px(theme.space_xs));
    parent.spawn(header).with_children(|r| {
        r.spawn(spacer())
            .with_child(label("ITEM", theme.font_xs, theme.text_dim));
        for (text, width) in [("OWNED", 80.0), ("PRICE", 90.0), ("", 110.0)] {
            r.spawn(cell(width))
                .with_child(label(text, theme.font_xs, theme.text_dim));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn item_row(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    item: &ShopItemView,
    index: usize,
    quantity: u64,
    selling: bool,
    affordable: bool,
) {
    let price = if selling { item.price / 2 } else { item.price };
    list_row(parent, theme, false).with_children(|r| {
        r.spawn(spacer()).with_children(|name| {
            name.spawn(label(item.name, theme.font_sm, theme.text));
        });
        r.spawn(cell(80.0)).with_child(label(
            fmt_count(item.owned),
            theme.font_sm,
            theme.text_muted,
        ));
        r.spawn(cell(90.0))
            .with_child(label(fmt_compact(price), theme.font_sm, theme.primary));
        r.spawn(cell(110.0)).with_children(|action| {
            let text = format!("{} x{quantity}", if selling { "Sell" } else { "Buy" });
            let kind = if affordable {
                ButtonKind::Primary
            } else {
                ButtonKind::Disabled
            };
            let mut button = button(action, theme, &text, kind);
            if affordable {
                button.observe(move |_: On<PointerClick>, mut game: ResMut<MockGame>| {
                    trade(&mut game, index, quantity, selling);
                });
            }
        });
    });
}

/// Mock trade; the SDK will own prices, stock and validation.
fn trade(game: &mut MockGame, index: usize, quantity: u64, selling: bool) {
    let item = &game.shop[index];
    let name = item.name;
    if selling {
        let quantity = quantity.min(item.owned);
        let total = item.price / 2 * quantity;
        game.shop[index].owned -= quantity;
        game.player.coins += total;
        game.events.push(format!(
            "Sold {quantity} {name} for {} coins",
            fmt_count(total)
        ));
    } else {
        let total = item.price * quantity;
        if total > game.player.coins {
            game.events
                .push(format!("Not enough coins for {quantity} {name}"));
            return;
        }
        game.shop[index].owned += quantity;
        game.player.coins -= total;
        game.events.push(format!(
            "Bought {quantity} {name} for {} coins",
            fmt_count(total)
        ));
    }
}
