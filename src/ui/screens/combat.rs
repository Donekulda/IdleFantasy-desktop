use bevy::prelude::*;

use super::{header, master_detail};
use crate::ui::mock::{GearSlotView, MockGame};
use crate::ui::theme::Theme;
use crate::ui::widgets::{
    ButtonKind, button, card, card_title, column, label, list_row, progress_bar, row,
    scroll_column, section_header, spacer, tab_row,
};
use crate::ui::{CombatUi, UiCtx};

/// Tabs Log / Dungeons / Gear / Skills.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let ui = *ctx.combat;
    let stat = format!("Combat Lvl {}", ctx.game.player.combat_level);
    header(parent, theme, "Combat", &stat).with_children(|h| {
        tab_row(
            h,
            theme,
            &["Log", "Dungeons", "Gear", "Skills"],
            ui.tab,
            |ui: &mut CombatUi, i| ui.tab = i,
        );
    });
    match ui.tab {
        0 => log(parent, theme, &ctx.game),
        1 => dungeons(parent, theme, &ctx.game, ui),
        2 => {
            parent.spawn(row(theme.space_md)).with_children(|r| {
                r.spawn(label(
                    "Style: Melee (Aggressive) | Spell: none | Food: Shark x356",
                    theme.font_sm,
                    theme.text_muted,
                ));
                r.spawn(spacer());
                button(r, theme, "Equip best gear", ButtonKind::Primary).observe(
                    |_: On<PointerClick>, mut game: ResMut<MockGame>| {
                        game.events.push("Equipped best gear (mock)".to_string());
                    },
                );
            });
            scroll_column(parent, 2.0).with_children(|list| gear_rows(list, theme, &ctx.game.gear));
        }
        _ => combat_skills(parent, theme),
    }
}

fn log(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame) {
    card(parent, theme).with_children(|c| {
        c.spawn(card_title(theme, "Taverley Dungeon - wave 3/3"));
        for (name, hp, max, color) in [
            ("You", 82.0, 99.0, theme.done),
            ("Blue dragon", 40.0, 105.0, theme.danger),
        ] {
            c.spawn(row(theme.space_md)).with_children(|r| {
                r.spawn(Node {
                    width: px(110.0),
                    ..default()
                })
                .with_child(label(name, theme.font_sm, theme.text));
                r.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|bar| {
                    progress_bar(bar, theme, hp / max, color);
                });
                r.spawn(label(
                    format!("{hp:.0}/{max:.0} HP"),
                    theme.font_xs,
                    theme.text_muted,
                ));
            });
        }
    });
    section_header(parent, theme, "Combat log");
    scroll_column(parent, 2.0).with_children(|list| {
        for line in &game.combat_log {
            list_row(list, theme, false).with_child(label(*line, theme.font_sm, theme.text_muted));
        }
    });
}

fn dungeons(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame, ui: CombatUi) {
    master_detail(
        parent,
        theme,
        percent(40.0),
        |master| {
            scroll_column(master, 2.0).with_children(|list| {
                for (index, dungeon) in game.dungeons.iter().enumerate() {
                    list_row(list, theme, index == ui.dungeon)
                        .with_children(|r| {
                            r.spawn(column(0.0)).with_children(|text| {
                                text.spawn(label(dungeon.name, theme.font_sm, theme.text));
                                text.spawn(label(
                                    format!("{} runs - {}", dungeon.runs, dungeon.last_result),
                                    theme.font_xs,
                                    theme.text_dim,
                                ));
                            });
                            r.spawn(spacer());
                            r.spawn(label(
                                format!("Lv {}", dungeon.level),
                                theme.font_sm,
                                theme.primary,
                            ));
                        })
                        .observe(move |_: On<PointerClick>, mut ui: ResMut<CombatUi>| {
                            ui.dungeon = index;
                        });
                }
            });
        },
        |detail| {
            let Some(dungeon) = game.dungeons.get(ui.dungeon) else {
                return;
            };
            card(detail, theme).with_children(|c| {
                c.spawn(row(theme.space_md)).with_children(|r| {
                    r.spawn(card_title(theme, dungeon.name));
                    r.spawn(spacer());
                    r.spawn(label(
                        format!("Recommended Lv {}", dungeon.level),
                        theme.font_sm,
                        theme.primary,
                    ));
                });
                c.spawn(label(
                    format!("Runs: {} | Last: {}", dungeon.runs, dungeon.last_result),
                    theme.font_xs,
                    theme.text_muted,
                ));
                for (title, entries) in [("Monsters", &dungeon.monsters), ("Drops", &dungeon.drops)]
                {
                    section_header(c, theme, title);
                    for entry in entries {
                        c.spawn(label(format!("- {entry}"), theme.font_sm, theme.text));
                    }
                }
                let name = dungeon.name;
                c.spawn(row(0.0)).with_children(|r| {
                    r.spawn(spacer());
                    button(r, theme, "Start", ButtonKind::Primary).observe(
                        move |_: On<PointerClick>, mut game: ResMut<MockGame>| {
                            game.events.push(format!("Entered {name} (mock)"));
                        },
                    );
                });
            });
        },
    );
}

/// Equipment slot rows; shared with Profile > Gear.
pub fn gear_rows(parent: &mut ChildSpawnerCommands, theme: &Theme, gear: &[GearSlotView]) {
    for slot in gear {
        list_row(parent, theme, false).with_children(|r| {
            r.spawn(Node {
                width: px(80.0),
                ..default()
            })
            .with_child(label(slot.slot, theme.font_sm, theme.text_muted));
            match slot.item {
                Some((name, tier, stats)) => {
                    r.spawn(label(name, theme.font_sm, theme.tier(tier)));
                    r.spawn(spacer());
                    r.spawn(label(stats, theme.font_xs, theme.text_muted));
                    r.spawn(label("x", theme.font_sm, theme.text_dim));
                }
                None => {
                    r.spawn(label("empty", theme.font_sm, theme.text_dim));
                }
            }
        });
    }
}

fn combat_skills(parent: &mut ChildSpawnerCommands, theme: &Theme) {
    scroll_column(parent, 2.0).with_children(|list| {
        for (name, level, progress) in [
            ("Attack", 99, 1.0),
            ("Strength", 99, 1.0),
            ("Defence", 95, 0.42),
            ("Hitpoints", 99, 1.0),
            ("Ranged", 90, 0.77),
            ("Magic", 88, 0.15),
            ("Slayer", 84, 0.63),
        ] {
            list_row(list, theme, false).with_children(|r| {
                r.spawn(Node {
                    width: px(120.0),
                    ..default()
                })
                .with_child(label(name, theme.font_sm, theme.text));
                r.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|bar| {
                    progress_bar(bar, theme, progress, theme.primary);
                });
                r.spawn(label(format!("Lv {level}"), theme.font_sm, theme.primary));
            });
        }
    });
}
