# Crate layout

Workspace structure of `sdk/` and the mapping from the Android code base.

> Status: draft. Crate names are provisional.

## Workspace

`sdk/` is currently a single binary package with `fn main()`. It becomes a Cargo workspace. The root package
keeps the name `sdk` and is a **thin facade library**, so the existing `sdk = { path = "sdk" }` dependency in the
desktop `Cargo.toml` works unchanged.

```text
sdk/
├── Cargo.toml            # [workspace] + facade package `sdk` (re-exports)
├── src/lib.rs            # pub use if_core::*; pub use if_content::...
├── crates/
│   ├── if-content/       # static game data: types, loader, validation (no logic)
│   ├── if-core/          # GameState, Engine, rules, simulators, modifiers
│   ├── if-text/          # localization tables and key resolution
│   ├── if-save/          # snapshot format, migrations, Android import/export
│   └── if-ffi/           # UniFFI scaffolding for Android (cdylib), not built for desktop
├── content/              # game data JSON (single source, see content-and-text.md)
└── locales/              # text tables
```

Dependency direction (no cycles, nothing depends on `if-ffi`):

```text
if-ffi ──► sdk(facade) ──► if-save ──► if-core ──► if-content
                      └──► if-text                      ▲
                                                 (core uses content types only)
```

Why split instead of one crate: `if-content` and `if-text` are useful alone (a content validator or a
translation tool should not compile the simulators); `if-save` isolates legacy-format code that will shrink
over time; `if-ffi` keeps `uniffi` out of the desktop build. Splitting further (one crate per domain) is
deliberately **not** done: domains share state heavily and the boundary would be artificial.

Constraints for every crate: `#![forbid(unsafe_code)]` (except `if-ffi` scaffolding), no `std::time`, no
`std::fs`, no thread-local or global RNG, `wasm32`-clean where cheap. Dependencies stay small: `serde`,
`serde_json`, `thiserror`, a seedable RNG (`rand` + `rand_pcg` or `rand_chacha`).

## Module map of `if-core`

```text
if-core/src/
├── engine.rs            # Engine, Command, Event, CommandError, ports
├── state/               # GameState and sub-states (see state-model.md)
├── modifiers/           # XP / loot / speed / defense multipliers, single composition order
├── skills/              # xp_table, levels, capes, prestige
├── sessions/            # SessionPlan, lifecycle, queue, workers, offline, settle (collect)
├── sim/                 # pure simulators: gathering, thieving, crafting, combat, boss, tower, pet_battle, ...
├── combat/              # loadouts, gear comparison, food/ammo/rune supply, survival estimate
├── quests/              # daily, weekly, long-term, guild quests, main story, achievements
├── guilds/  town/  housing/  church/  slayer/  pets/  farming/
├── economy/             # shop, mercantile, inn, carnival, marketplace
├── seasonal/            # events calendar, bounties, monument
└── views/               # read-only DTOs handed to clients
```

## Android → Rust mapping

| Android (`com.fantasyidler`) | Rust | Notes |
|---|---|---|
| `simulator/XpTable`, `PrestigePoints`, `TowerScaling`, `HeirloomStats`, `PrestigeBoosts`, `MercantilePerks`, `util/ToolEfficiency` | `skills/`, `modifiers/`, `sim/tower` | Pure; port first, exact numeric parity tests |
| `simulator/SkillSimulator`, `ThievingSimulator`, `MercantileSimulator`, `CarnivalSimulator`, `SkillingDungeonSimulator` | `sim/` | Replace positional parameters with input structs |
| `simulator/CombatSimulator` (dungeon, boss, raid), `PetBattle` | `sim/combat`, `sim/pet_battle` | Largest single port (~860 + ~570 lines); statistical parity tests |
| `data/json/*` (40 files) | `if-content` | `serde` types over the same JSON |
| `data/model/*`, `PlayerFlags` | `state/` | Decomposed, see [state-model.md](state-model.md) |
| `repository/PlayerRepository` (2.4k lines) | `skills/`, `modifiers/`, `state/inventory`, `economy/` | Splits by concern; the mutex disappears |
| `repository/SessionRepository`, `QueuedSessionStarter`, `WorkerQueuedSessionStarter`, `FoodReservation` | `sessions/` | Alarms and boot-count removed (ports) |
| `ui/viewmodel/*` collect logic (`HomeViewModel.collect*`), loadout/preview logic | `sessions::settle`, `combat/`, `views/` | The big logic extraction |
| `repository/Daily/Weekly/Quest/Guild/Story/HiddenAchievements` | `quests/`, `guilds/` | |
| `repository/House/Town/Church/Slayer/Farming/Monument/Seasonal*/Title/Boost` | `housing/ town/ church/ slayer/ farming/ seasonal/ modifiers/` | |
| `repository/SaveSlotRepository`, `BackupScheduler`, `PlayerExport` | `if-save` | Scheduling and file IO stay in the client |
| `util/GameStrings`, `res/values*/strings*.xml` | `if-text` | |
| `receiver/*`, `notification/*`, `MainActivity`, `di/*`, Room DAOs | **client only** | Platform glue; SDK exposes `next_wakeup()` and events instead |
| `ui/theme`, `ui/components`, `ui/screen`, `CharacterSprite`, `ThemeRepository`, `CustomTheme` | **client only** | Themes and appearance rendering are presentation |
