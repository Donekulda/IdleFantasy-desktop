use bevy::prelude::*;

use super::{header, master_detail};
use crate::ui::mock::{MockGame, SkillCategory, SkillView, fmt_compact, fmt_count};
use crate::ui::theme::Theme;
use crate::ui::widgets::{
    ButtonKind, button, card, card_title, column, icon, label, list_row, progress_bar, row,
    scroll_column, section_header, spacer, tab_row,
};
use crate::ui::{SkillsUi, UiCtx};

const DURATIONS: [(&str, f64); 4] = [
    ("15m", 900.0),
    ("1h", 3_600.0),
    ("4h", 14_400.0),
    ("8h", 28_800.0),
];

/// Master-detail: skills grouped by category on the left; the selected skill's activity picker,
/// duration, preview and Start on the right.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let ui = *ctx.skills;
    let total: u32 = ctx.game.skills.iter().map(|s| s.level()).sum();
    header(parent, theme, "Skills", &format!("Skill total {total}")).with_children(|h| {
        tab_row(
            h,
            theme,
            &["Skills", "Expeditions"],
            ui.tab,
            |ui: &mut SkillsUi, i| {
                ui.tab = i;
            },
        );
    });
    if ui.tab == 1 {
        expeditions(parent, theme);
        return;
    }
    master_detail(
        parent,
        theme,
        percent(42.0),
        |master| skill_list(master, theme, &ctx.game, ui),
        |detail| skill_detail(detail, ctx, ui),
    );
}

fn skill_list(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame, ui: SkillsUi) {
    scroll_column(parent, 2.0).with_children(|list| {
        for category in SkillCategory::ALL {
            section_header(list, theme, category.label());
            for (index, skill) in game
                .skills
                .iter()
                .enumerate()
                .filter(|(_, s)| s.category == category)
            {
                skill_row(list, theme, skill, index == ui.skill).observe(
                    move |_: On<PointerClick>, mut ui: ResMut<SkillsUi>| {
                        if ui.skill != index {
                            ui.skill = index;
                            ui.activity = None;
                        }
                    },
                );
            }
        }
    });
}

fn skill_row<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    skill: &SkillView,
    selected: bool,
) -> EntityCommands<'a> {
    let mut entity = list_row(parent, theme, selected);
    entity.with_children(|r| {
        icon(r, theme, skill.name, theme.primary, 26.0);
        r.spawn(Node {
            width: px(110.0),
            ..column(0.0)
        })
        .with_children(|text| {
            text.spawn(label(skill.name, theme.font_sm, theme.text));
            text.spawn(label(
                format!("{} XP", fmt_compact(skill.xp)),
                theme.font_xs,
                theme.text_dim,
            ));
        });
        r.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|bar| {
            progress_bar(bar, theme, skill.progress(), theme.primary);
        });
        r.spawn(Node {
            width: px(48.0),
            justify_content: JustifyContent::End,
            ..default()
        })
        .with_child(label(
            format!("Lv {}", skill.level()),
            theme.font_sm,
            theme.primary,
        ));
    });
    entity
}

fn skill_detail(parent: &mut ChildSpawnerCommands, ctx: &UiCtx, ui: SkillsUi) {
    let theme = &*ctx.theme;
    let Some(skill) = ctx.game.skills.get(ui.skill) else {
        return;
    };
    // Locks come from the SDK requirement of each content entry (mock activities: the skill level).
    let locks: Vec<Option<String>> = skill
        .activities
        .iter()
        .map(|a| a.locked(&ctx.game, skill))
        .collect();
    let selected = ui
        .activity
        .unwrap_or_else(|| locks.iter().rposition(Option::is_none).unwrap_or(0));

    let mut pane = card(parent, theme);
    pane.insert(Node {
        flex_grow: 1.0,
        min_height: px(0.0),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme.space_sm),
        padding: UiRect::all(px(theme.space_lg)),
        border_radius: BorderRadius::all(px(theme.radius)),
        ..default()
    });
    pane.with_children(|pane| {
        pane.spawn(row(theme.space_md)).with_children(|r| {
            icon(r, theme, skill.name, theme.primary, 40.0);
            r.spawn(column(2.0)).with_children(|text| {
                text.spawn(card_title(theme, skill.name));
                text.spawn(label(
                    format!(
                        "{} / {} XP",
                        fmt_compact(skill.xp),
                        fmt_compact(skill.next_level_xp())
                    ),
                    theme.font_xs,
                    theme.text_muted,
                ));
            });
            r.spawn(spacer());
            r.spawn(label(
                format!("Lv {}", skill.level()),
                theme.font_xl,
                theme.primary,
            ));
        });
        progress_bar(pane, theme, skill.progress(), theme.primary);
        if !skill.bonus.is_empty() {
            pane.spawn(label(skill.bonus, theme.font_xs, theme.done));
        }

        section_header(pane, theme, "Activities");
        scroll_column(pane, 2.0).with_children(|list| {
            for (index, activity) in skill.activities.iter().enumerate() {
                let lock = &locks[index];
                let is_unlocked = lock.is_none();
                let mut entity = list_row(list, theme, is_unlocked && index == selected);
                let (radio, color) = match (is_unlocked, index == selected) {
                    (false, _) => ("[x]", theme.text_dim),
                    (true, true) => ("(*)", theme.primary),
                    (true, false) => ("( )", theme.text_muted),
                };
                entity.with_children(|r| {
                    r.spawn(label(radio, theme.font_sm, color));
                    r.spawn(label(
                        activity.name,
                        theme.font_sm,
                        if is_unlocked {
                            theme.text
                        } else {
                            theme.text_dim
                        },
                    ));
                    r.spawn(spacer());
                    r.spawn(label(
                        format!("{} XP/h", fmt_compact(activity.xp_per_hour)),
                        theme.font_xs,
                        theme.text_dim,
                    ));
                    r.spawn(Node {
                        min_width: px(52.0),
                        justify_content: JustifyContent::End,
                        ..default()
                    })
                    .with_child(match lock {
                        None => label(
                            format!("Lv {}", activity.level_required),
                            theme.font_sm,
                            theme.text_muted,
                        ),
                        Some(reason) => {
                            label(format!("Needs {reason}"), theme.font_sm, theme.danger)
                        }
                    });
                });
                if is_unlocked {
                    entity.observe(move |_: On<PointerClick>, mut ui: ResMut<SkillsUi>| {
                        ui.activity = Some(index);
                    });
                }
            }
        });

        let activity = &skill.activities[selected];
        let (_, secs) = DURATIONS[ui.duration];
        pane.spawn(row(theme.space_xs)).with_children(|r| {
            r.spawn(label("Duration", theme.font_sm, theme.text_muted));
            r.spawn(Node {
                width: px(theme.space_sm),
                ..default()
            });
            for (index, (text, _)) in DURATIONS.iter().enumerate() {
                let kind = if index == ui.duration {
                    ButtonKind::Selected
                } else {
                    ButtonKind::Secondary
                };
                button(r, theme, text, kind).observe(
                    move |_: On<PointerClick>, mut ui: ResMut<SkillsUi>| ui.duration = index,
                );
            }
        });
        pane.spawn(row(theme.space_md)).with_children(|r| {
            let preview = (activity.xp_per_hour as f64 * secs / 3600.0) as u64;
            r.spawn(label(
                format!("Preview: +{} XP", fmt_count(preview)),
                theme.font_md,
                theme.done,
            ));
            r.spawn(spacer());
            let skill_name = skill.name;
            let activity = activity.clone();
            button(r, theme, "Start session", ButtonKind::Primary).observe(
                move |_: On<PointerClick>, time: Res<Time>, mut game: ResMut<MockGame>| {
                    game.start(skill_name, &activity, secs, time.elapsed_secs_f64());
                },
            );
        });
    });
}

fn expeditions(parent: &mut ChildSpawnerCommands, theme: &Theme) {
    scroll_column(parent, theme.space_sm).with_children(|list| {
        for (name, level, time, status) in [
            ("Kharidian Desert", 40, "2h", "Available"),
            ("Fremennik Isles", 65, "4h", "Available"),
            ("Wilderness Ruins", 85, "8h", "Requires total level 2200"),
        ] {
            card(list, theme).with_children(|c| {
                c.spawn(row(theme.space_md)).with_children(|r| {
                    r.spawn(card_title(theme, name));
                    r.spawn(label(format!("Lv {level}"), theme.font_sm, theme.primary));
                    r.spawn(label(time, theme.font_sm, theme.text_muted));
                    r.spawn(spacer());
                    r.spawn(label(status, theme.font_xs, theme.text_dim));
                });
            });
        }
    });
}
