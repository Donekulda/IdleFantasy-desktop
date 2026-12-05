use bevy::prelude::*;

use super::header;
use crate::ui::mock::{fmt_compact, fmt_duration};
use crate::ui::widgets::{
    card, card_title, column, label, list_row, progress_bar, row, scroll_column, spacer,
};
use crate::ui::{Screen, UiCtx};

/// Dashboard: event banner, welcome, stats, story, recent sessions and daily resets in a grid.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let game = &*ctx.game;
    header(parent, theme, "Home", "Day 214");
    scroll_column(parent, theme.space_md).with_children(|scroll| {
        scroll
            .spawn(Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
                column_gap: px(theme.space_md),
                row_gap: px(theme.space_md),
                ..default()
            })
            .with_children(|grid| {
                // Seasonal event banner across the full width.
                let mut banner = card(grid, theme);
                banner.insert((
                    Node {
                        grid_column: GridPlacement::span(3),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(theme.space_sm),
                        padding: UiRect::all(px(theme.space_lg)),
                        border: UiRect::left(px(4.0)),
                        border_radius: BorderRadius::all(px(theme.radius)),
                        ..default()
                    },
                    BackgroundColor(theme.active_surface),
                    BorderColor::all(theme.active),
                ));
                banner.with_children(|b| {
                    b.spawn(row(theme.space_md)).with_children(|line| {
                        line.spawn(label("Sunspire Solstice", theme.font_lg, theme.primary));
                        line.spawn(label("Seasonal event", theme.font_xs, theme.text_muted));
                        line.spawn(spacer());
                        line.spawn(label("6d 04h left", theme.font_sm, theme.text_muted));
                    });
                    progress_bar(b, theme, 0.62, theme.active);
                    b.spawn(label(
                        "Tickets: 739 | 62% of the event track | next reward: Solstice cape",
                        theme.font_xs,
                        theme.text_muted,
                    ));
                });

                card(grid, theme).with_children(|c| {
                    c.spawn(card_title(
                        theme,
                        &format!("Welcome back, {}", game.player.name),
                    ));
                    c.spawn(row(theme.space_md)).with_children(|r| {
                        r.spawn((
                            Node {
                                width: px(96.0),
                                height: px(96.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(px(theme.radius_sm)),
                                ..default()
                            },
                            BackgroundColor(theme.surface_alt),
                        ))
                        .with_child(label(
                            "sprite",
                            theme.font_xs,
                            theme.text_dim,
                        ));
                        r.spawn(column(theme.space_xs)).with_children(|text| {
                            text.spawn(label(game.player.title, theme.font_sm, theme.text_muted));
                            text.spawn(label(
                                "While you were away:",
                                theme.font_xs,
                                theme.text_dim,
                            ));
                            text.spawn(label("+412 Runite ore", theme.font_sm, theme.text));
                            text.spawn(label("+31,120 Mining XP", theme.font_sm, theme.done));
                        });
                    });
                });

                card(grid, theme).with_children(|c| {
                    c.spawn(card_title(theme, "Stats"));
                    let p = &game.player;
                    for (name, value) in [
                        ("Combat level", p.combat_level.to_string()),
                        ("Total level", p.total_level.to_string()),
                        ("Coins", fmt_compact(p.coins)),
                        ("Active boosts", game.boosts.len().to_string()),
                        ("Quests to claim", game.claimable_quests().to_string()),
                    ] {
                        c.spawn(row(theme.space_sm)).with_children(|r| {
                            r.spawn(label(name, theme.font_sm, theme.text_muted));
                            r.spawn(spacer());
                            r.spawn(label(value, theme.font_sm, theme.text));
                        });
                    }
                });

                card(grid, theme).with_children(|c| {
                    c.spawn(card_title(theme, "Story"));
                    c.spawn(label(
                        "Chapter 4: The Elder Isle",
                        theme.font_sm,
                        theme.text,
                    ));
                    c.spawn(label(
                        "Reach total level 2200",
                        theme.font_xs,
                        theme.text_muted,
                    ));
                    progress_bar(c, theme, 2130.0 / 2200.0, theme.primary);
                    list_row(c, theme, false)
                        .with_child(label("Open quests", theme.font_sm, theme.primary))
                        .observe(|_: On<PointerClick>, mut next: ResMut<NextState<Screen>>| {
                            next.set(Screen::Quests);
                        });
                });

                card(grid, theme).with_children(|c| {
                    c.spawn(card_title(theme, "Recent sessions"));
                    for session in &game.recent_sessions {
                        c.spawn(column(0.0)).with_children(|text| {
                            text.spawn(label(
                                format!("{} - {}", session.skill, session.activity),
                                theme.font_sm,
                                theme.text,
                            ));
                            text.spawn(label(session.result, theme.font_xs, theme.text_muted));
                        });
                    }
                });

                card(grid, theme).with_children(|c| {
                    c.spawn(card_title(theme, "Daily resets"));
                    for (name, secs) in [
                        ("Daily quests", 5.0 * 3600.0 + 12.0 * 60.0),
                        ("Shop restock", 3_780.0),
                        ("Weekly quests", 3.0 * 86_400.0 + 4.0 * 3600.0),
                    ] {
                        c.spawn(row(theme.space_sm)).with_children(|r| {
                            r.spawn(label(name, theme.font_sm, theme.text_muted));
                            r.spawn(spacer());
                            r.spawn(label(fmt_duration(secs), theme.font_sm, theme.text));
                        });
                    }
                });
            });
    });
}
