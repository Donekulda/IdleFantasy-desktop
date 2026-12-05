//! The window shell (ui.md "Window shell"): spawned once on entering `GameState::Playing`, its regions are
//! filled by `rebuild_regions`.

pub mod dock;
pub mod rail;
pub mod status_bar;
pub mod top_bar;

use bevy::prelude::*;

use super::mock::MockGame;
use super::theme::Theme;
use super::widgets::{ButtonKind, button, card, card_title, column, label, list_row, row, spacer};
use super::{ModalKind, OpenModal, Region};
use crate::GameState;

pub fn spawn_shell(mut commands: Commands, theme: Res<Theme>) {
    commands
        .spawn((
            Name::new("UiShell"),
            Node {
                width: percent(100.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(theme.background),
            DespawnOnExit(GameState::Playing),
        ))
        .with_children(|shell| {
            shell.spawn((
                Region::TopBar,
                Node {
                    height: px(theme.top_bar_height),
                    flex_shrink: 0.0,
                    border: UiRect::bottom(px(1.0)),
                    ..default()
                },
                BackgroundColor(theme.surface),
                BorderColor::all(theme.border),
            ));
            shell
                .spawn(Node {
                    flex_grow: 1.0,
                    min_height: px(0.0),
                    flex_direction: FlexDirection::Row,
                    ..default()
                })
                .with_children(|middle| {
                    middle.spawn((
                        Region::Rail,
                        Node {
                            border: UiRect::right(px(1.0)),
                            ..default()
                        },
                        BackgroundColor(theme.surface_alt),
                        BorderColor::all(theme.border),
                    ));
                    middle.spawn((
                        Region::Content,
                        Node {
                            flex_grow: 1.0,
                            min_width: px(0.0),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                    ));
                    middle.spawn((
                        Region::Dock,
                        Node {
                            width: px(theme.dock_width),
                            flex_shrink: 0.0,
                            border: UiRect::left(px(1.0)),
                            ..default()
                        },
                        BackgroundColor(theme.surface_alt),
                        BorderColor::all(theme.border),
                    ));
                });
            shell.spawn((
                Region::StatusBar,
                Node {
                    height: px(theme.status_bar_height),
                    flex_shrink: 0.0,
                    border: UiRect::top(px(1.0)),
                    ..default()
                },
                BackgroundColor(theme.surface),
                BorderColor::all(theme.border),
            ));
        });
}

#[derive(Component)]
pub struct ModalRoot;

/// Spawns or despawns the centred modal window when `OpenModal` changes.
pub fn sync_modal(
    mut commands: Commands,
    modal: Res<OpenModal>,
    theme: Res<Theme>,
    game: Res<MockGame>,
    roots: Query<Entity, With<ModalRoot>>,
) {
    if !modal.is_changed() {
        return;
    }
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let Some(kind) = modal.0 else {
        return;
    };
    commands
        .spawn((
            ModalRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100.0),
                height: percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(theme.backdrop),
            GlobalZIndex(100),
            DespawnOnExit(GameState::Playing),
        ))
        .observe(|click: On<PointerClick>, mut modal: ResMut<OpenModal>| {
            // Only a click on the backdrop itself closes, not one bubbling up from the window.
            if click.original_event_target() == click.entity {
                modal.0 = None;
            }
        })
        .with_children(|backdrop| {
            let mut window = card(backdrop, &theme);
            window.insert(Node {
                width: px(560.0),
                max_height: percent(80.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(theme.space_md),
                padding: UiRect::all(px(theme.space_xl)),
                border_radius: BorderRadius::all(px(theme.radius)),
                ..default()
            });
            window.with_children(|window| {
                window.spawn(row(theme.space_sm)).with_children(|header| {
                    header.spawn(card_title(&theme, modal_title(kind)));
                    header.spawn(spacer());
                    button(header, &theme, "Close (Esc)", ButtonKind::Secondary).observe(
                        |_: On<PointerClick>, mut modal: ResMut<OpenModal>| modal.0 = None,
                    );
                });
                modal_body(window, &theme, &game, kind);
            });
        });
}

fn modal_title(kind: ModalKind) -> &'static str {
    match kind {
        ModalKind::RecentSessions => "Recent sessions",
        ModalKind::Journal => "Journal",
        ModalKind::Settings => "Settings",
    }
}

fn modal_body(parent: &mut ChildSpawnerCommands, theme: &Theme, game: &MockGame, kind: ModalKind) {
    match kind {
        ModalKind::RecentSessions => {
            for session in &game.recent_sessions {
                list_row(parent, theme, false).with_children(|r| {
                    r.spawn(label(session.skill, theme.font_sm, theme.text));
                    r.spawn(label(session.activity, theme.font_sm, theme.text_muted));
                    r.spawn(spacer());
                    r.spawn(label(session.result, theme.font_sm, theme.primary));
                });
            }
        }
        ModalKind::Journal => {
            for event in game.events.iter().rev() {
                parent.spawn(label(event.as_str(), theme.font_sm, theme.text_muted));
            }
        }
        ModalKind::Settings => {
            parent.spawn(row(theme.space_lg)).with_children(|body| {
                body.spawn(column(theme.space_xs))
                    .with_children(|categories| {
                        for (i, name) in [
                            "General",
                            "Display",
                            "Audio",
                            "Saves",
                            "Keybindings",
                            "Credits",
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            list_row(categories, theme, i == 1).with_child(label(
                                name,
                                theme.font_sm,
                                theme.text,
                            ));
                        }
                    });
                body.spawn(column(theme.space_sm)).with_children(|detail| {
                    for line in [
                        "UI scale: 100%",
                        "Theme: Android default (navy / gold)",
                        "Window mode: windowed",
                        "Rail: collapse below 1100 px",
                    ] {
                        detail.spawn(label(line, theme.font_sm, theme.text_muted));
                    }
                    detail.spawn(label(
                        "Mock: settings are not wired yet.",
                        theme.font_xs,
                        theme.text_dim,
                    ));
                });
            });
        }
    }
}
