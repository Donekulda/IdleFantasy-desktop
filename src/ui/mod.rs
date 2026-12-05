//! The desktop UI (docs/client/ui.md): the window shell (top bar, navigation rail, activity dock, status
//! bar) and the screens in the content area.
//!
//! The data is mocked (`mock.rs`) until the SDK exposes its views; gathering activities and their locks
//! already come from the SDK content (`crate::content`). Every region is rebuilt from the data
//! and the presentation state when they change; only the dock countdown updates every frame.
//!
// TODO(l10n): labels are plain English strings; move them to the localization tables once they exist.

mod mock;
mod screens;
mod shell;
mod theme;
mod widgets;

use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::GameState;
use crate::content::GameContent;
use mock::MockGame;
use theme::Theme;

/// Window width (logical px) below which the navigation rail collapses to icons.
const RAIL_COLLAPSE_WIDTH: f32 = 1100.0;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<Screen>()
            .init_resource::<Theme>()
            .init_resource::<MockGame>()
            .init_resource::<RailCollapsed>()
            .init_resource::<OpenModal>()
            .init_resource::<SkillsUi>()
            .init_resource::<CombatUi>()
            .init_resource::<QuestsUi>()
            .init_resource::<ProfileUi>()
            .init_resource::<ShopUi>()
            .add_plugins(widgets::WidgetsPlugin)
            .add_systems(OnEnter(GameState::Playing), shell::spawn_shell)
            .add_systems(
                Update,
                (
                    keyboard_shortcuts,
                    collapse_rail_on_resize,
                    rebuild_regions,
                    shell::sync_modal,
                    shell::dock::tick_session,
                )
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

/// The screen shown in the content area, a sub-state of `GameState::Playing`.
#[derive(SubStates, Clone, PartialEq, Eq, Hash, Debug, Default)]
#[source(GameState = GameState::Playing)]
pub enum Screen {
    #[default]
    Home,
    Skills,
    Combat,
    Quests,
    Profile,
    Town(TownBuilding),
}

impl Screen {
    pub const MAIN: [Screen; 5] = [
        Screen::Home,
        Screen::Skills,
        Screen::Combat,
        Screen::Quests,
        Screen::Profile,
    ];

    pub fn title(&self) -> &'static str {
        match self {
            Screen::Home => "Home",
            Screen::Skills => "Skills",
            Screen::Combat => "Combat",
            Screen::Quests => "Quests",
            Screen::Profile => "Profile",
            Screen::Town(building) => building.title(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TownBuilding {
    Shop,
    Inn,
    GuildHall,
    Church,
    Builder,
    Slayer,
    Carnival,
}

impl TownBuilding {
    pub const ALL: [TownBuilding; 7] = [
        Self::Shop,
        Self::Inn,
        Self::GuildHall,
        Self::Church,
        Self::Builder,
        Self::Slayer,
        Self::Carnival,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Shop => "Shop",
            Self::Inn => "Inn",
            Self::GuildHall => "Guild Hall",
            Self::Church => "Church",
            Self::Builder => "Builder",
            Self::Slayer => "Slayer Master",
            Self::Carnival => "Carnival",
        }
    }
}

/// Whether the rail shows icons only. Set from the window width; the rail's toggle flips it.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RailCollapsed(pub bool);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModalKind {
    RecentSessions,
    Journal,
    Settings,
}

/// The centred modal window, if one is open. `Esc` closes it.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpenModal(pub Option<ModalKind>);

/// Skills screen presentation state: tab, master-detail selection, duration choice.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct SkillsUi {
    pub tab: usize,
    pub skill: usize,
    pub activity: Option<usize>,
    pub duration: usize,
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct CombatUi {
    pub tab: usize,
    pub dungeon: usize,
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuestsUi {
    pub group: usize,
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProfileUi {
    pub section: usize,
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ShopUi {
    pub tab: usize,
    pub category: usize,
    pub quantity: usize,
}

/// Everything a region needs to build itself: theme, data and presentation state.
#[derive(SystemParam)]
pub struct UiCtx<'w> {
    pub theme: Res<'w, Theme>,
    pub game: Res<'w, MockGame>,
    pub content: Res<'w, GameContent>,
    pub time: Res<'w, Time>,
    pub screen: Res<'w, State<Screen>>,
    pub rail: Res<'w, RailCollapsed>,
    pub skills: Res<'w, SkillsUi>,
    pub combat: Res<'w, CombatUi>,
    pub quests: Res<'w, QuestsUi>,
    pub profile: Res<'w, ProfileUi>,
    pub shop: Res<'w, ShopUi>,
}

impl UiCtx<'_> {
    pub fn now(&self) -> f64 {
        self.time.elapsed_secs_f64()
    }

    fn screen_state_changed(&self) -> bool {
        self.screen.is_changed()
            || self.skills.is_changed()
            || self.combat.is_changed()
            || self.quests.is_changed()
            || self.profile.is_changed()
            || self.shop.is_changed()
    }
}

/// A shell region whose children are rebuilt from `UiCtx` when its inputs change.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    TopBar,
    Rail,
    Content,
    Dock,
    StatusBar,
}

fn rebuild_regions(mut commands: Commands, ctx: UiCtx, regions: Query<(Entity, &Region)>) {
    let game = ctx.game.is_changed() || ctx.theme.is_changed();
    let rail = game || ctx.screen.is_changed() || ctx.rail.is_changed();
    let content = game || ctx.screen_state_changed();
    for (entity, region) in &regions {
        let dirty = match region {
            Region::TopBar | Region::Dock | Region::StatusBar => game,
            Region::Rail => rail,
            Region::Content => content,
        };
        if !dirty {
            continue;
        }
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|parent| match region {
                Region::TopBar => shell::top_bar::build(parent, &ctx),
                Region::Rail => shell::rail::build(parent, &ctx),
                Region::Content => screens::build(parent, &ctx),
                Region::Dock => shell::dock::build(parent, &ctx),
                Region::StatusBar => shell::status_bar::build(parent, &ctx),
            });
    }
}

fn keyboard_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut next_screen: ResMut<NextState<Screen>>,
    mut game: ResMut<MockGame>,
    mut modal: ResMut<OpenModal>,
) {
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ];
    for (key, screen) in digits.into_iter().zip(Screen::MAIN) {
        if keys.just_pressed(key) {
            next_screen.set(screen);
        }
    }
    if keys.just_pressed(KeyCode::Space) && game.session.is_some() {
        game.collect(time.elapsed_secs_f64());
    }
    if keys.just_pressed(KeyCode::Escape) {
        modal.set_if_neq(OpenModal(None));
    }
}

fn collapse_rail_on_resize(
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut last_width: Local<f32>,
    mut collapsed: ResMut<RailCollapsed>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let width = window.width();
    // Only react to width changes, so the rail toggle is not undone by unrelated window changes.
    if width == *last_width {
        return;
    }
    *last_width = width;
    collapsed.set_if_neq(RailCollapsed(width < RAIL_COLLAPSE_WIDTH));
}
