# UI and screens

UI conventions, screens and navigation of the desktop client, derived from the Android GUI.

> Status: draft - a proposal for review. It analyses the Android GUI (`inspiration/android`, Jetpack Compose)
> and proposes a desktop layout for the Bevy client. Nothing here is implemented yet.

## 1. What the Android GUI is

Sources: `app/src/main/kotlin/com/fantasyidler/ui/` (`navigation/`, `screen/`, `components/`, `theme/`) and the
F-Droid phone screenshots in `docs/fdroid/repo/com.tristinbaker.idlefantasy/en-US/phoneScreenshots/`.

### Shell and navigation

- **Bottom navigation bar with five tabs**: Skills, Combat, **Home** (centre, larger round button), Quests,
  Profile (`navigation/Screen.kt`, `AppNavigation.kt`). Tabs carry dot badges: claimable quests, prestige
  ready.
- **About 25 sub-screens pushed on top of a tab** with a back arrow: Shop, Inn, Guild Hall, Guild detail, Church,
  Builder, Slayer, Carnival, Monument, House, Bone Altar, Pet Arena, Pet battle, Tower, Seasonal event, Farming,
  Mercantile, Prestige detail, Worker skills, Settings (save slots, theme, theme editor, home screen, art
  credits), Elder Isle shop / armor master / lore master. `tabSubScreens` in `AppNavigation.kt` keeps track of
  which tab owns each sub-screen, so tapping a tab pops back to its root.
- **Top app bar** for each screen: a title, a right-aligned key stat (e.g. "Combat Lvl 110", "Tickets: 739") and
  action icons (Home: recent sessions, journal, settings).
- **Tab rows inside screens** (`TabRow`/`ScrollableTabRow` + `HorizontalPager`, swipeable): Skills (Skills /
  Expeditions), Combat (Combat Log / Dungeons / Gear / Skills), Quests (Timed / Gathering / Crafting / Combat /
  Special, with Daily / Weekly sub-tabs), Shop (Buy / Sell), Carnival (Idle / Active / Prize shop), Profile
  (10 tabs: Skills, Inventory, Gear, Pets, Achievements, Notes, Bestiary, Armory, Bonuses, Banners).
- **Profile has two layouts**: horizontal tabs, or a **left side rail** with the content on the right
  (`profileLayout` setting). The side rail is already a desktop-style master-detail layout.

### Content patterns

| Pattern | Where | Notes |
|---|---|---|
| Section header (small caps) + list rows | everywhere | "GATHERING", "COMBAT GEAR", "SPECIAL" |
| Skill row: icon with level badge, name, XP `cur / next`, gold progress bar, bonus lines, prestige stars | Skills, Combat > Skills | `components/SkillRowCard.kt` |
| Skill tile with circular level gauge | Profile > Skills | grid variant of the same data |
| Card with big countdown timer | Home session card, Combat log | "27m 58s (1:28 AM)", XP gained, level progress |
| Stat summary card | Home | combat level, total level, coins, active blessings and boosts |
| Town grid of icon buttons with badges | Home | Shop, Inn, Guild Hall, Church, Builder, Slayer, Carnival; Elder Isle variant |
| Event banner with progress | Home | seasonal event ("Sunspire Solstice") |
| Price rows: name, description, "×N in inventory", price, struck-through base price | Shop, Inn | quick quantity buttons (`QtyQuickButtons.kt`) |
| Equipment slot rows: slot, item, stats, unequip × | Combat > Gear, Profile > Gear | "Equip Best Gear" button |
| Quest row: title, goal, progress bar, reward, "Claim Reward" button, "Completed" tick | Quests, Guilds | "Hide completed" toggle |
| Dungeon / boss rows with level, runs, last result | Combat > Dungeons | details open in a sheet |

### Overlays

- **28 modal bottom sheets**: the skill activity pickers (`skills/*Sheet.kt`: gathering, crafting, agility,
  firemaking, prayer, runecrafting, thieving), dungeon and boss info, loadout pickers, character setup and
  customisation, recent sessions, journal, mercenary camp.
- **48 alert dialogs**: confirmations, lamp skill picker, pet arena dialogs, quantity editors.
- **Snackbar banner** (`AppBanner.kt`) for results and errors.
- **Combat session banner** (`CombatSessionBanner.kt`): live enemy HP bars, food, drops, XP and log.

### Visual language

- Material 3, dark by default: navy surfaces, lighter blue cards, **gold primary** for progress bars, prices and
  highlights, brown/amber "active session" cards, green for completed or claimable, red for HP. The scheme
  values are theme data loaded by `repository/ThemeRepository.kt`, not constants in `theme/`.
- Equipment tier colours in `theme/Color.kt` (Bronze `#CD7F32`, Iron, Steel, Mithril, Adamant, Rune, Dragon
  `#D62828`), plus `WarningAmber`.
- User themes and a theme editor (`ThemeSettingsScreen.kt`, `ThemeEditorScreen.kt`), font scale
  (`AppFontScale.kt`) and a contrast test (`ThemeContrastTest.kt`).
- Pixel-art character sprite and item and skill icons.

### What does not carry over to a desktop window

- A portrait, one-column layout uses a fraction of a 16:9 screen; most rows stretch to full width.
- The bottom bar plus the top bar plus the tab row take roughly 25% of the height before any content.
- The town buildings are two taps deep and live only on Home, so they are hard to reach from other screens.
- Bottom sheets hide the list the player came from; on desktop the list and the detail fit side by side.
- The running session is visible only on Home or in the combat log; on a phone the OS notification fills the
  gap, but a desktop window has no equivalent.
- Swipe paging, long-press and tap-to-expand have no natural mouse equivalent; hover and right-click do, and
  keyboard shortcuts are expected.

## 2. Desktop layout proposal

Design goals: keep the Android information architecture (players and the wiki know it) and the visual
language, but use the width for **persistent context** (navigation, the running session) and **master-detail**
in place of sheets.

### Window shell

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ Idle Fantasy   Adventurer the Runemaster · Combat 110 · Total 2130 · ● 19.0M  ⟲ ✎ ⚙ │ top bar
├────────────┬───────────────────────────────────────────────────────┬─────────────────┤
│ ⌂ Home     │  Skills                     [Skills] [Expeditions]    │ ACTIVE SESSION  │
│ ↗ Skills • │ ┌────────────────────────────┬──────────────────────┐ │ Fletching       │
│ ⛨ Combat   │ │ GATHERING                  │ Mining  Lv 81        │ │ Magic Longbow   │
│ ▤ Quests 3 │ │ ⛏ Mining   81 ▰▰▰▰▱ 2.2M  │ 2.2M / 2.4M XP       │ │ 27m 58s         │
│ ☺ Profile  │ │ 🎣 Fishing 96 ▰▰▰▰▱ 10.4M │ ×2.00 tool bonus     │ │ ▰▰▰▰▰▰▱▱ 76%    │
│ ────────── │ │ 🪓 Woodcut 88 ▰▰▰▰▱ 4.5M  │ ACTIVITIES           │ │ +21,270 XP      │
│ TOWN       │ │ CRAFTING                   │ ○ Copper ore   Lv 1  │ │ [Collect] [■]   │
│  Shop      │ │ ...                        │ ● Runite ore   Lv 85 │ │ QUEUE (2)       │
│  Inn       │ │                            │ Duration [1h ▾]      │ │ WORKERS (1)     │
│  Guild 4   │ │                            │ Preview: +31k XP     │ │ PET ARENA       │
│  Church    │ │                            │ [Start session]      │ │ BOOSTS          │
│  ...       │ └────────────────────────────┴──────────────────────┘ │ 2× XP 90h 14m   │
├────────────┴───────────────────────────────────────────────────────┴─────────────────┤
│ Collected 412 Runite ore · Level up: Mining 82                                 saved │ status bar
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Top bar** (one line, replaces `PlayerStatsBar` and the per-screen top app bars): character name and
  title, combat and total level, coins, and the Home actions (recent sessions, journal, settings). The
  screen-specific key stat moves into the screen header.
- **Left navigation rail** (replaces the bottom bar and the Home town grid):
  - Main sections in Android order, with Home on top: Home, Skills, Combat, Quests, Profile. Badges stay as
    they are on Android (count or dot).
  - **Town** group: Shop, Inn, Guild Hall, Church, Builder, Slayer Master, Carnival, plus the buildings
    unlocked later (Monument, House, Bone Altar, Pet Arena, Tower, Seasonal event). Only unlocked entries are
    listed; locked ones show a lock and the reason from the view (`activity.locked`), never a client-side
    level check.
  - **Elder Isle** group replaces Town while the player is on the isle, as Home does on Android.
  - It collapses to icons only below ~1100 px of window width.
- **Activity dock** on the right, always visible (replaces the Home session cards and the combat session
  banner when the dock is collapsed): the current session with its countdown, progress and Collect / Stop
  buttons, the queue, workers, the pet arena session and active boosts and blessings. A click opens the full
  view (Home or the combat log). It is the desktop stand-in for the Android session notification, so the
  player always sees when something can be collected.
- **Content area**: a screen header (title, key stat, tab row), then the screen. Wide screens use
  **master-detail**: list on the left, selection detail on the right.
- **Status bar**: the last event toast (replaces the snackbar `AppBanner`), save state, offline catch-up
  progress.

Minimum window 1280×720; scale with the UI scale setting (the desktop form of Android's font scale).

### Mapping Android patterns to desktop

| Android | Desktop |
|---|---|
| Bottom nav bar | Left navigation rail |
| Home town grid | Town group in the rail; Home keeps a compact overview |
| Sub-screen with back arrow | Rail entry; breadcrumb in the header when nested (Guild Hall › Mining Guild) |
| `TabRow` + swipe pager | Tab row with mouse click, `Ctrl+Tab` / `Ctrl+Shift+Tab`; no swipe |
| `ModalBottomSheet` (skill activity picker, dungeon / boss info, loadout) | **Detail pane** of the master-detail layout |
| `ModalBottomSheet` (character setup, journal, recent sessions) | Centred modal window |
| `AlertDialog` | Centred modal; `Enter` confirms, `Esc` cancels |
| Snackbar `AppBanner` | Toast in the status bar plus an event log (history) |
| Combat session banner | Combat > Log tab full view; summary in the activity dock |
| Tap to expand bonus breakdowns | **Hover tooltip** (XP breakdown, item stats, bonus sources) |
| Long-press on items | **Right-click context menu** (equip, sell, use, lock) |
| Quantity quick buttons | Same buttons plus typing the amount and mouse wheel on the field |
| OS session-complete notification | Activity dock and badges; optional OS notification while minimised |
| Profile side-rail layout | Default layout of Profile |

### Screens

| Screen | Android source | Desktop layout |
|---|---|---|
| Home | `HomeScreen.kt`, `HomeCards.kt` | Dashboard: welcome and character sprite, stats card, seasonal event banner, story progress, recent sessions and daily resets in a 2-3 column grid. The session cards move to the dock. |
| Skills | `SkillsScreen.kt`, `skills/*Sheet.kt` | Master-detail: skill list grouped by category (gathering, crafting, support) on the left; the activity picker from the sheet, the duration, the preview and Start on the right. Expeditions tab. |
| Combat | `CombatScreen.kt`, `DungeonInfoSheet.kt`, `BossInfoSheet.kt`, `LoadoutPickers.kt` | Tabs Log / Dungeons / Gear / Skills. Dungeons: list + info pane (monsters, drops, recommended level, Start). Gear: a paper-doll with slots in the middle, inventory filtered by slot on the right, combat style and spell on top. |
| Quests | `QuestsScreen.kt`, `StoryScreen.kt` | Group list (Timed, Gathering, Crafting, Combat, Special, Story) with claimable counts as a vertical sub-rail; quests in a table-like list; "Claim all" in the header. |
| Profile | `profile/*.kt` | The existing side-rail layout: Skills grid with circular gauges, Inventory as an icon grid with tooltips, Gear, Pets, Achievements, Notes, Bestiary, Armory, Bonuses, Banners. |
| Shop | `ShopScreen.kt` | Buy / Sell tabs; category list left, items as a table (name, owned, price, quantity, Buy). |
| Inn, Church, Builder, Monument, Bone Altar, Slayer | the `*Screen.kt` of the same name | Mostly one column of cards on Android; on desktop two columns (offers / current state). |
| Guild Hall, guild detail | `GuildHallScreen.kt`, `GuildDetailScreen.kt` | Master-detail: guild list with progress, guild detail on the right. |
| Worker skills | `WorkerSkillsScreen.kt` | Worker slots as columns. |
| Farming | `FarmingScreen.kt` | Plot grid with hover tooltips (crop, time left). |
| House | `HouseScreen.kt` | Canvas with mouse drag and wheel zoom in place of touch gestures (`HouseCanvasGestureTest.kt` describes the expected gestures). |
| Carnival, Pet Arena, Pet battle, Tower | the `*Screen.kt` of the same name | Mini-games keep their own layout centred in the content area; add keyboard controls where the game allows. |
| Seasonal event | `SeasonalEventScreen.kt` | Banner and tabs, as on Android. |
| Settings | `SettingsScreen.kt`, `SaveSlotsScreen.kt`, `Theme*Screen.kt` | Modal or full screen with a left category list: General, Display (UI scale, theme, window mode), Audio, Saves, Keybindings, Credits. Replaces the Android "home screen" settings with dock and rail options. |
| Onboarding, character setup | `OnboardingScreen.kt`, `CharacterSetupSheet.kt` | Full-window flow in `GameState::Menu` before Playing. |

### Input

- **Mouse first**, as on Android: every action is clickable. Hover gives tooltips; right-click opens context
  menus; the mouse back button and `Esc` go back or close the top modal.
- **Keyboard shortcuts**: `1`-`5` main sections, `Ctrl+1`.. town buildings in rail order, `Space` collect the
  finished session, `Ctrl+F` filter the current list, `Ctrl+Tab` next tab, `F11` fullscreen. Rebindable in
  Settings; detail in [input.md](input.md).

### Visual style

- Keep the Android palette as the default theme so the games are recognisable: navy surfaces, lighter blue
  cards, gold primary, amber for active sessions, green for completed, red for HP, tier colours for items.
- Define colours, spacing, corner radius and font sizes once as **theme tokens** (a Bevy `Resource`); the theme
  editor and the contrast check come later and edit the same tokens.
- Denser rows than on a phone (32-40 px instead of ~56-72 dp), because a mouse is precise.
- Pixel-art sprites and icons stay; scale them by whole numbers to keep the pixels sharp.

## 3. Bevy implementation notes

- **Stack**: `bevy_ui` (the `ui` feature is already on). Options for interactive widgets are the headless
  widgets that ship with Bevy or a small in-house widget set; immediate-mode egui is not proposed, because the
  game UI is the product, not a tool overlay. To decide in an ADR.
- **Routing**: a `Screen` sub-state of `GameState::Playing` (Home, Skills, Combat, Quests, Profile, Shop, ...).
  Each screen is a plugin that spawns its tree under the content root `OnEnter` and despawns it `OnExit`. The
  shell (top bar, rail, dock, status bar) is spawned once on entering Playing. A route may carry a parameter
  (the selected skill, dungeon or guild) in a resource, like Android's `skills/open/{skill}`.
- **Presentation state lives in the client**: selected tab, selection in master-detail, scroll positions per
  screen (Android had bugs here, see `ScrollStateRetentionUnitTest.kt`), dock collapsed, rail collapsed
  ([sdk-client-boundary.md](../architecture/sdk-client-boundary.md)).
- **Data flow**: screens read `Engine::view()` DTOs and refresh on SDK events, never by polling or recomputing
  (rules 3-5 of the boundary). The countdown in the dock is the only per-frame update, computed from the
  session view's end time and the clock.
- **Widget library** in `src/ui/widgets/`: button, icon button, card, section header, list row, skill row,
  progress bar (linear, circular), tab row, badge, tooltip, context menu, modal, toast, number field with quick
  buttons, scroll view. Every screen is built from these, so the look stays consistent and themeable.
- **Text**: every label resolves a localization key; English is the source language (see
  [AGENTS.md](../../AGENTS.md)).

## 4. Proposed phases

1. **Shell**: top bar, rail, empty dock, status bar, theme tokens, widget basics, `Screen` sub-state.
2. **Core loop**: Home, Skills (master-detail with the activity picker), the dock with the live session,
   Collect. This is the minimum playable idle loop.
3. **Combat and progression**: Combat (Dungeons, Gear, Log), Quests, Profile, Shop, Inn.
4. **Town**: Guild Hall, Church, Builder, Slayer, Monument, Bone Altar, Worker skills, Farming.
5. **Special screens**: House canvas, Carnival, Pet Arena and battle, Tower, Seasonal event, Elder Isle,
   theme editor.

The phases follow the SDK roadmap ([sdk/roadmap.md](../sdk/roadmap.md)): a screen is built when its domain's
views exist.

## 5. Open questions

- Is a third column (the activity dock) right at 1280 px, or should it collapse into the top bar on narrow
  windows?
- Home on desktop: a dashboard of its own, or merge it into the dock and start the player on Skills?
- Widget stack: Bevy's headless widgets, a third-party crate, or our own (ADR).
- Several sessions at once (worker, pet arena, main): does the dock show them all, or only the main one with a
  counter?
- Do we keep the user theme editor, or ship a fixed set of themes first?
- Controller / Steam Deck support: it would change focus navigation and should be decided before the widget
  library is written.
