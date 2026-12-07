use bevy::prelude::*;

use super::combat::gear_rows;
use super::{header, master_detail};
use crate::ui::mock::{MockGame, fmt_compact};
use crate::ui::theme::Theme;
use crate::ui::widgets::{card, card_title, label, list_row, progress_bar, scroll_column};
use crate::ui::{ProfileUi, UiCtx};

const SECTIONS: [&str; 10] = [
    "Skills",
    "Inventory",
    "Gear",
    "Pets",
    "Achievements",
    "Notes",
    "Bestiary",
    "Armory",
    "Bonuses",
    "Banners",
];

/// The Android side-rail layout: section list on the left, the section on the right.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let game = &*ctx.game;
    let ui = *ctx.profile;
    let player = &game.player;
    header(
        parent,
        theme,
        "Profile",
        &format!("{} {}", player.name, player.title),
    );
    master_detail(
        parent,
        theme,
        px(180.0),
        |master| {
            for (index, name) in SECTIONS.into_iter().enumerate() {
                list_row(master, theme, index == ui.section)
                    .with_child(label(name, theme.font_sm, theme.text))
                    .observe(move |_: On<PointerClick>, mut ui: ResMut<ProfileUi>| {
                        ui.section = index;
                    });
            }
        },
        |detail| match ui.section {
            0 => skills_grid(detail, theme, game),
            1 => inventory_grid(detail, theme, game),
            2 => {
                scroll_column(detail, 2.0).with_children(|list| gear_rows(list, theme, &game.gear));
            }
            8 => bonuses(detail, theme, game),
            section => {
                card(detail, theme).with_children(|c| {
                    c.spawn(card_title(theme, SECTIONS[section]));
                    c.spawn(label("Not mocked yet.", theme.font_sm, theme.text_muted));
                });
            }
        },
    );
}

fn grid(columns: u16, gap: f32) -> Node {
    Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::flex(columns, 1.0),
        column_gap: px(gap),
        row_gap: px(gap),
        ..default()
    }
}

fn skills_grid(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame) {
    scroll_column(parent, 0.0).with_children(|scroll| {
        scroll.spawn(grid(4, theme.space_sm)).with_children(|grid| {
            for skill in &game.skills {
                card(grid, theme).with_children(|tile| {
                    tile.spawn(label(skill.name, theme.font_sm, theme.text));
                    tile.spawn(label(
                        format!("Lv {}", skill.level()),
                        theme.font_lg,
                        theme.primary,
                    ));
                    progress_bar(tile, theme, skill.progress(), theme.primary);
                    tile.spawn(label(
                        format!("{} XP", fmt_compact(skill.xp)),
                        theme.font_xs,
                        theme.text_dim,
                    ));
                });
            }
        });
    });
}

fn inventory_grid(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame) {
    scroll_column(parent, 0.0).with_children(|scroll| {
        scroll.spawn(grid(6, theme.space_sm)).with_children(|grid| {
            for item in &game.inventory {
                let border = item.tier.map_or(theme.border, |t| theme.tier(t));
                grid.spawn((
                    Node {
                        height: px(84.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::all(px(theme.space_sm)),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(theme.radius_sm)),
                        ..default()
                    },
                    BackgroundColor(theme.card),
                    BorderColor::all(border),
                ))
                .with_children(|tile| {
                    tile.spawn(label(item.name, theme.font_xs, theme.text));
                    tile.spawn(label(
                        format!("x{}", fmt_compact(item.quantity)),
                        theme.font_sm,
                        theme.primary,
                    ));
                });
            }
        });
    });
}

/// Prestige points each skill would award now; the amounts come from the SDK prestige rule.
fn bonuses(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame) {
    scroll_column(parent, 0.0).with_children(|scroll| {
        card(scroll, theme).with_children(|c| {
            c.spawn(card_title(theme, "Prestige"));
            let total: u32 = game.skills.iter().map(|s| s.prestige_points()).sum();
            c.spawn(label(
                format!("Ready to prestige: +{total} points"),
                theme.font_sm,
                theme.text,
            ));
            for skill in game.skills.iter().filter(|s| s.prestige_points() > 0) {
                c.spawn(label(
                    format!("{}: +{} points", skill.name, skill.prestige_points()),
                    theme.font_xs,
                    theme.text_muted,
                ));
            }
        });
    });
}
