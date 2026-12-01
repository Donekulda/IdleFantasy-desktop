# SDK overview

Design of the Idle Fantasy SDK: a Rust library that owns **all game logic and state** and is consumed by
several thin clients (the Bevy desktop client first, the original Android app later).

> Status: draft. This is the overall design only; concrete APIs are sketched, not final. Reference
> implementation analysed: `inspiration/android` (Kotlin, ~20k lines outside `ui/`, ~16k lines of ViewModels).

## Goals

1. **Everything that is a game rule lives in the SDK**: formulas, simulation, loot, XP, boosts, quests,
   resets, offline progress, save format. A client only renders views and sends commands.
2. **One implementation, several hosts.** Bevy links the crate directly; Android uses generated Kotlin
   bindings ([bindings](bindings.md)). Same rules, same saves, same bugs fixed once.
3. **Deterministic and testable without an engine, a clock or a disk.** Time, randomness and storage are
   injected ([engine API](engine-api.md)).
4. **Save compatible with the Android app**, so a player can move a character between versions
   ([persistence](persistence.md)).

Non-goals: rendering, audio, input, notifications, alarms, file or database access, networking, UI preferences
(theme, font scale, layout toggles).

## What the Android analysis tells us

The Android app is a good rules reference but a poor architecture to copy 1:1. The points below drive the design.

| Finding in `inspiration/android` | Consequence for the SDK |
|---|---|
| The game is **not tick-based**. A session is a 1-hour activity whose 60 per-minute frames are simulated up front (`SkillSimulator`, `CombatSimulator`), stored, and applied when the player collects. Offline play is the same mechanism. | The SDK is *wall-clock driven*: `advance(now)`, not `tick(dt)`. The README's `sdk::tick(dt)` sketch is superseded ([game loop](../architecture/game-loop.md)). |
| Simulators in `simulator/` are mostly pure, but take up to ~35 positional parameters and use `Random.Default`. | Typed input structs and an injected RNG; the simulators port almost directly ([crate layout](crate-layout.md)). |
| **Rules leak into ViewModels.** `HomeViewModel` (2.3k lines) contains `collectDungeonSession`, `collectBossSession`, `collectTowerSession`, ...; `CombatViewModel`, `SkillsViewModel`, `ShopViewModel` hold more. | These become SDK *commands* (`Collect`, `Buy`, ...). The client never reimplements them. |
| `PlayerFlags` is a ~390-line god object (~150 fields) mixing game state (quests, blessings, house, pity counters) with UI preferences (`font_scale`, `theme_preference`, `collapsible_town_grid`). | Split into typed sub-states and move UI preferences to the client ([state model](state-model.md)). |
| Everything is **stringly typed**: `skillName` is `"combat"`, `"boss"`, `"tower"`, `"expedition"` or a skill key; items are plain strings. | Enums for activity kinds, newtype IDs for content keys. |
| **JSON inside JSON**: `Player.skillXp`, `.inventory`, `.flags` and `SkillSession.frames` are JSON strings inside Room columns; `PlayerExport` repeats that. | Native typed state; a converter reads the legacy shape ([persistence](persistence.md)). |
| **Platform code is mixed into repositories**: `AlarmManager`, `SystemClock.elapsedRealtime`, `Settings.Global.BOOT_COUNT`, `Calendar`, `Context.assets`, `Mutex`. | Replaced by ports and a single-owner engine ([engine API](engine-api.md), [sessions and time](sessions-and-time.md)). |
| Modifiers are scattered: 2x boost, blessing, prestige nodes, pets, heirlooms, sigils, cape, potions are applied in different repositories. | One `modifiers` module with a fixed, tested composition order. |
| ~5,900 UI strings in 10 XML files, English plus 22 translations, resolved by key convention (`item_<key>_name`) via `GameStrings`. | SDK returns text *references*, never strings ([content and text](content-and-text.md)). |
| Game data is 1.3 MB of JSON under `assets/data/` (~35 files plus `dungeons/`, `recipes/`, `skills/`, `skilling_dungeons/`, `trade_routes/`). | Reused as-is; the SDK validates cross references at load time. |

## Shape of the SDK

```text
              ┌────────────────────────────── client (Bevy / Android) ──────────────────────────────┐
              │ input → Command            Event → UI / audio / notifications        View → screens │
              └───────────────┬───────────────────────▲──────────────────────────────▲─────────────┘
                              │ execute(cmd)           │ events                       │ queries
              ┌───────────────▼────────────────────────┴──────────────────────────────┴─────────────┐
              │ Engine                                                                                │
              │   GameState (owned)   Content (immutable)   ports: Clock · RngSource                 │
              │   modules: sessions · combat · skills · quests · guilds · town · economy · …         │
              └───────────────────────────────────────────┬───────────────────────────────────────────┘
                                                          │ snapshot() / load()
                                                  save format (versioned, serde)
```

Key properties:

- **Single owner, synchronous.** `Engine` is a plain struct mutated through `&mut self`. No async, no
  threads, no interior mutability inside the SDK. This removes the Android `playerMutex` problem class
  (there is a `PlayerMutexCoverageTest` just to police it) and makes the API trivially bindable.
- **Commands in, events and views out.** Every state change is a `Command`; every observable consequence is an
  `Event`. Views are read-only DTOs computed by the SDK (progress fractions, previews, "can I start this?").
- **Content is data, state is data, logic is functions.** Static content (`Content`) is loaded once and shared
  (`Arc`); `GameState` is serializable; rules are free functions over both.

## Document map

| Document | Content |
|---|---|
| [crate-layout.md](crate-layout.md) | Workspace crates, module map, Android-to-Rust mapping |
| [state-model.md](state-model.md) | `GameState` decomposition, IDs, what moves out of `PlayerFlags` |
| [engine-api.md](engine-api.md) | `Engine`, commands, events, views, ports, errors, determinism |
| [sessions-and-time.md](sessions-and-time.md) | Session lifecycle, offline catch-up, queue, workers, resets, clock trust |
| [content-and-text.md](content-and-text.md) | Game data loading and validation, localization tables |
| [persistence.md](persistence.md) | Snapshot format, migrations, save slots, Android import |
| [bindings.md](bindings.md) | Bevy integration, UniFFI for Android, FFI rules |
| [roadmap.md](roadmap.md) | Phases, parity testing, open questions |
