use bevy::prelude::*;

use super::{header, master_detail};
use crate::ui::mock::{MockGame, QuestView, fmt_count};
use crate::ui::theme::Theme;
use crate::ui::widgets::{
    ButtonKind, badge, button, column, label, list_row, progress_bar, scroll_column, spacer,
};
use crate::ui::{QuestsUi, UiCtx};

/// Group sub-rail with claimable counts on the left, the group's quests on the right.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let game = &*ctx.game;
    let ui = *ctx.quests;
    let claimable = game.claimable_quests();
    header(parent, theme, "Quests", &format!("{claimable} to claim")).with_children(|h| {
        let kind = if claimable > 0 {
            ButtonKind::Primary
        } else {
            ButtonKind::Disabled
        };
        let mut claim_all = button(h, theme, "Claim all", kind);
        if claimable > 0 {
            claim_all.observe(|_: On<PointerClick>, mut game: ResMut<MockGame>| {
                let mut claimed = 0;
                for quest in game.quest_groups.iter_mut().flat_map(|g| &mut g.quests) {
                    if quest.claimable() {
                        quest.claimed = true;
                        claimed += 1;
                    }
                }
                game.events.push(format!("Claimed {claimed} quest rewards"));
            });
        }
    });
    master_detail(
        parent,
        theme,
        px(200.0),
        |master| {
            for (index, group) in game.quest_groups.iter().enumerate() {
                list_row(master, theme, index == ui.group)
                    .with_children(|r| {
                        r.spawn(label(group.name, theme.font_sm, theme.text));
                        r.spawn(spacer());
                        let count = group.claimable();
                        if count > 0 {
                            badge(r, theme, &count.to_string(), theme.done);
                        }
                    })
                    .observe(move |_: On<PointerClick>, mut ui: ResMut<QuestsUi>| {
                        ui.group = index;
                    });
            }
        },
        |detail| {
            let Some(group) = game.quest_groups.get(ui.group) else {
                return;
            };
            scroll_column(detail, 2.0).with_children(|list| {
                for (index, quest) in group.quests.iter().enumerate() {
                    quest_row(list, theme, quest, ui.group, index);
                }
            });
        },
    );
}

fn quest_row(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    quest: &QuestView,
    group: usize,
    index: usize,
) {
    let mut row = list_row(parent, theme, false);
    row.insert(Node {
        min_height: px(56.0),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(theme.space_md),
        padding: UiRect::axes(px(theme.space_md), px(theme.space_sm)),
        border_radius: BorderRadius::all(px(theme.radius_sm)),
        flex_shrink: 0.0,
        ..default()
    });
    row.with_children(|r| {
        r.spawn(Node {
            width: px(260.0),
            ..column(2.0)
        })
        .with_children(|text| {
            text.spawn(label(quest.title, theme.font_sm, theme.text));
            text.spawn(label(quest.goal, theme.font_xs, theme.text_dim));
        });
        r.spawn(Node {
            flex_grow: 1.0,
            ..column(2.0)
        })
        .with_children(|progress| {
            let fraction = quest.progress as f32 / quest.target.max(1) as f32;
            progress_bar(progress, theme, fraction, theme.primary);
            progress.spawn(label(
                format!(
                    "{} / {}",
                    fmt_count(quest.progress as u64),
                    fmt_count(quest.target as u64)
                ),
                theme.font_xs,
                theme.text_muted,
            ));
        });
        r.spawn(Node {
            width: px(140.0),
            ..default()
        })
        .with_child(label(quest.reward, theme.font_xs, theme.primary));
        r.spawn(Node {
            width: px(110.0),
            justify_content: JustifyContent::End,
            ..default()
        })
        .with_children(|action| {
            if quest.claimed {
                action.spawn(label("Completed", theme.font_sm, theme.done));
            } else if quest.claimable() {
                button(action, theme, "Claim", ButtonKind::Primary).observe(
                    move |_: On<PointerClick>, mut game: ResMut<MockGame>| {
                        let quest = &mut game.quest_groups[group].quests[index];
                        quest.claimed = true;
                        let event = format!("Claimed {}: {}", quest.title, quest.reward);
                        game.events.push(event);
                    },
                );
            } else {
                action.spawn(label("In progress", theme.font_xs, theme.text_dim));
            }
        });
    });
}
