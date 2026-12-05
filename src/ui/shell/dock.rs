use bevy::prelude::*;

use crate::ui::mock::{MockGame, fmt_count, fmt_duration};
use crate::ui::widgets::{
    ButtonKind, button, column, label, list_row, progress_bar_tagged, row, scroll_column,
    section_header, spacer,
};
use crate::ui::{Screen, UiCtx};

#[derive(Component)]
pub struct SessionCountdown;

#[derive(Component)]
pub struct SessionPercent;

#[derive(Component)]
pub struct SessionProgressFill;

/// The activity dock: the running session, queue, workers and boosts.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let game = &*ctx.game;
    let now = ctx.now();
    let mut dock = column(theme.space_sm);
    dock.width = percent(100.0);
    dock.height = percent(100.0);
    dock.padding = UiRect::all(px(theme.space_md));
    parent.spawn(dock).with_children(|dock| {
        section_header(dock, theme, "Active session");
        match &game.session {
            Some(session) => {
                dock.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(theme.space_xs + 2.0),
                        padding: UiRect::all(px(theme.space_md)),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(theme.radius)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(theme.active_surface),
                    BorderColor::all(theme.active),
                ))
                .with_children(|card| {
                    card.spawn(label(session.skill, theme.font_sm, theme.text_muted));
                    card.spawn(label(session.activity, theme.font_md, theme.text));
                    card.spawn((
                        label(
                            countdown(session.remaining(now)),
                            theme.font_xl,
                            theme.primary,
                        ),
                        SessionCountdown,
                    ));
                    let progress = session.progress(now);
                    progress_bar_tagged(card, theme, progress, theme.primary, SessionProgressFill);
                    card.spawn(row(theme.space_sm)).with_children(|line| {
                        line.spawn((
                            label(percent_text(progress), theme.font_xs, theme.text_muted),
                            SessionPercent,
                        ));
                        line.spawn(spacer());
                        line.spawn(label(
                            format!("+{} XP", fmt_count(session.xp)),
                            theme.font_xs,
                            theme.done,
                        ));
                    });
                    card.spawn(row(theme.space_xs)).with_children(|actions| {
                        button(actions, theme, "Collect (Space)", ButtonKind::Primary).observe(
                            |_: On<PointerClick>, time: Res<Time>, mut game: ResMut<MockGame>| {
                                game.collect(time.elapsed_secs_f64());
                            },
                        );
                        button(actions, theme, "Stop", ButtonKind::Danger)
                            .observe(|_: On<PointerClick>, mut game: ResMut<MockGame>| game.stop());
                    });
                });
            }
            None => {
                list_row(dock, theme, false)
                    .with_child(label(
                        "Idle - pick an activity in Skills",
                        theme.font_sm,
                        theme.text_muted,
                    ))
                    .observe(|_: On<PointerClick>, mut next: ResMut<NextState<Screen>>| {
                        next.set(Screen::Skills);
                    });
            }
        }

        scroll_column(dock, theme.space_xs).with_children(|list| {
            section_header(list, theme, &format!("Queue ({})", game.queue.len()));
            for entry in &game.queue {
                list_row(list, theme, false).with_children(|r| {
                    r.spawn(column(0.0)).with_children(|text| {
                        text.spawn(label(entry.activity, theme.font_sm, theme.text));
                        text.spawn(label(entry.skill, theme.font_xs, theme.text_dim));
                    });
                    r.spawn(spacer());
                    r.spawn(label(entry.duration, theme.font_xs, theme.text_muted));
                });
            }
            section_header(list, theme, &format!("Workers ({})", game.workers.len()));
            for worker in &game.workers {
                list_row(list, theme, false).with_children(|r| {
                    r.spawn(column(0.0)).with_children(|text| {
                        text.spawn(label(worker.name, theme.font_sm, theme.text));
                        text.spawn(label(
                            format!("{} - {}", worker.skill, worker.activity),
                            theme.font_xs,
                            theme.text_dim,
                        ));
                    });
                });
            }
            section_header(list, theme, &format!("Boosts ({})", game.boosts.len()));
            for boost in &game.boosts {
                list_row(list, theme, false).with_children(|r| {
                    r.spawn(label(boost.name, theme.font_sm, theme.primary));
                    r.spawn(spacer());
                    r.spawn(label(
                        fmt_duration(boost.remaining_secs),
                        theme.font_xs,
                        theme.text_muted,
                    ));
                });
            }
        });
    });
}

fn countdown(remaining: f64) -> String {
    if remaining <= 0.0 {
        "Ready".to_string()
    } else {
        fmt_duration(remaining)
    }
}

fn percent_text(progress: f32) -> String {
    format!("{:.0}%", progress * 100.0)
}

/// The only per-frame UI update: the session countdown and progress, computed from the session's start,
/// duration and the clock.
pub fn tick_session(
    time: Res<Time>,
    game: Res<MockGame>,
    mut countdowns: Query<&mut Text, (With<SessionCountdown>, Without<SessionPercent>)>,
    mut percents: Query<&mut Text, (With<SessionPercent>, Without<SessionCountdown>)>,
    mut fills: Query<&mut Node, With<SessionProgressFill>>,
) {
    let Some(session) = &game.session else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let progress = session.progress(now);
    for mut text in &mut countdowns {
        text.0 = countdown(session.remaining(now));
    }
    for mut text in &mut percents {
        text.0 = percent_text(progress);
    }
    for mut node in &mut fills {
        node.width = percent(progress * 100.0);
    }
}
