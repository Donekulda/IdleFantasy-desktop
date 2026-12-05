use bevy::prelude::*;

use crate::ui::theme::Theme;
use crate::ui::widgets::{HoverColors, badge, column, icon, label, section_header, spacer};
use crate::ui::{RailCollapsed, Screen, TownBuilding, UiCtx};

/// The left navigation rail: main sections, the Town group, and a collapse toggle.
pub fn build(parent: &mut ChildSpawnerCommands, ctx: &UiCtx) {
    let theme = &*ctx.theme;
    let collapsed = ctx.rail.0;
    let current = ctx.screen.get();
    let mut rail = column(2.0);
    rail.width = px(if collapsed {
        theme.rail_collapsed_width
    } else {
        theme.rail_width
    });
    rail.height = percent(100.0);
    rail.padding = UiRect::all(px(theme.space_sm));
    parent.spawn(rail).with_children(|rail| {
        let quests = ctx.game.claimable_quests();
        for screen in Screen::MAIN {
            let badge = (screen == Screen::Quests && quests > 0).then(|| quests.to_string());
            entry(rail, theme, &screen, current, collapsed, badge);
        }
        if collapsed {
            rail.spawn(Node {
                height: px(theme.space_md),
                ..default()
            });
        } else {
            section_header(rail, theme, "Town");
        }
        for building in TownBuilding::ALL {
            let badge = (building == TownBuilding::GuildHall).then(|| "4".to_string());
            entry(
                rail,
                theme,
                &Screen::Town(building),
                current,
                collapsed,
                badge,
            );
        }
        for locked in &ctx.game.locked_town {
            locked_entry(
                rail,
                theme,
                locked.name,
                locked.locked.unwrap_or(""),
                collapsed,
            );
        }
        rail.spawn(spacer());
        let toggle = if collapsed { ">>" } else { "<< Collapse" };
        rail.spawn((
            Node {
                padding: UiRect::all(px(theme.space_xs)),
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(theme.radius_sm)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            HoverColors {
                normal: Color::NONE,
                hover: theme.card,
            },
        ))
        .with_child(label(toggle, theme.font_xs, theme.text_dim))
        .observe(
            |_: On<PointerClick>, mut collapsed: ResMut<RailCollapsed>| {
                collapsed.0 = !collapsed.0;
            },
        );
    });
}

fn entry(
    rail: &mut ChildSpawnerCommands,
    theme: &Theme,
    screen: &Screen,
    current: &Screen,
    collapsed: bool,
    badge_text: Option<String>,
) {
    let selected = screen == current;
    let normal = if selected { theme.card } else { Color::NONE };
    let hover = if selected {
        theme.card
    } else {
        theme.card_hover.with_alpha(0.5)
    };
    let text_color = if selected { theme.primary } else { theme.text };
    let title = screen.title();
    let target = screen.clone();
    rail.spawn((
        Node {
            height: px(theme.row_height - 4.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(theme.space_sm),
            padding: UiRect::horizontal(px(theme.space_xs)),
            border: UiRect::left(px(3.0)),
            border_radius: BorderRadius::all(px(theme.radius_sm)),
            ..default()
        },
        BackgroundColor(normal),
        BorderColor::all(if selected { theme.primary } else { Color::NONE }),
        HoverColors { normal, hover },
    ))
    .observe(
        move |_: On<PointerClick>, mut next: ResMut<NextState<Screen>>| {
            next.set(target.clone());
        },
    )
    .with_children(|item| {
        icon(item, theme, title, text_color, 22.0);
        if !collapsed {
            item.spawn(label(title, theme.font_sm, text_color));
            item.spawn(spacer());
        }
        if let Some(text) = badge_text {
            badge(item, theme, &text, theme.primary);
        }
    });
}

fn locked_entry(
    rail: &mut ChildSpawnerCommands,
    theme: &Theme,
    name: &str,
    reason: &str,
    collapsed: bool,
) {
    rail.spawn(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(theme.space_sm),
        padding: UiRect::axes(px(theme.space_xs + 3.0), px(theme.space_xs)),
        ..default()
    })
    .with_children(|item| {
        icon(item, theme, name, theme.text_dim, 22.0);
        if !collapsed {
            item.spawn(column(0.0)).with_children(|text| {
                text.spawn(label(
                    format!("{name} (locked)"),
                    theme.font_sm,
                    theme.text_dim,
                ));
                text.spawn(label(reason, theme.font_xs, theme.text_dim));
            });
        }
    });
}
