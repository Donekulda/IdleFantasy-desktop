//! The screens of the content area. Each module builds its screen from `UiCtx`; the screen root carries
//! `DespawnOnExit` of its `Screen`, so leaving the screen removes it.

mod combat;
mod home;
mod placeholder;
mod profile;
mod quests;
mod shop;
mod skills;

use bevy::prelude::*;

use super::theme::Theme;
use super::widgets::{label, row, spacer};
use super::{Screen, TownBuilding, UiCtx};

pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let screen = ctx.screen.get().clone();
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                min_height: px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(theme.space_md),
                padding: UiRect::all(px(theme.space_lg)),
                ..default()
            },
            DespawnOnExit(screen.clone()),
        ))
        .with_children(|root| match screen {
            Screen::Home => home::build(root, ctx),
            Screen::Skills => skills::build(root, ctx),
            Screen::Combat => combat::build(root, ctx),
            Screen::Quests => quests::build(root, ctx),
            Screen::Profile => profile::build(root, ctx),
            Screen::Town(TownBuilding::Shop) => shop::build(root, ctx),
            Screen::Town(building) => placeholder::build(root, ctx, building),
        });
}

/// The screen header: title and key stat on the left; the caller adds tabs or actions as children.
pub fn header<'a>(
    parent: &'a mut ChildSpawnerCommands,
    theme: &Theme,
    title: &str,
    stat: &str,
) -> EntityCommands<'a> {
    let mut node = row(theme.space_md);
    node.flex_shrink = 0.0;
    let mut header = parent.spawn(node);
    header.with_children(|h| {
        h.spawn(label(title, theme.font_xl, theme.text));
        h.spawn(label(stat, theme.font_sm, theme.text_muted));
        h.spawn(spacer());
    });
    header
}

/// A two-pane master-detail row filling the rest of the screen: `master` builds the list on the left,
/// `detail` the selection's pane on the right.
pub fn master_detail(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    master_width: Val,
    master: impl FnOnce(&mut ChildSpawnerCommands),
    detail: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn(Node {
            flex_grow: 1.0,
            min_height: px(0.0),
            flex_direction: FlexDirection::Row,
            column_gap: px(theme.space_lg),
            ..default()
        })
        .with_children(|split| {
            split
                .spawn(Node {
                    width: master_width,
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    min_height: px(0.0),
                    ..default()
                })
                .with_children(master);
            split
                .spawn(Node {
                    flex_grow: 1.0,
                    min_width: px(0.0),
                    flex_direction: FlexDirection::Column,
                    min_height: px(0.0),
                    ..default()
                })
                .with_children(detail);
        });
}
