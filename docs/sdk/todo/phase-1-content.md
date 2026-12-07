# Phase 1 - Content model and validation

All game data loads and is cross-checked; no game rules yet.

> Status: mostly done (2026-12-07). Open items are marked `[~]`; see the open questions below. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/content/`): content types and validation; ID representation.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/data/json/*.kt`, `inspiration/android/app/src/main/kotlin/com/fantasyidler/repository/GameDataRepository.kt`, `app/src/main/assets/data/**`.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## IDs and loading

- [~] Decide IDs: `Arc<str>` newtypes vs interned `u32` (open question 3 in the [roadmap](../roadmap.md)); record as an ADR. Not decided: content keys are plain `String`s in tables; there are no typed ID newtypes yet (the roadmap open question 3 is still open). Needed before `GameState` (Phase 3).
- [x] `Content::load(source)` that reads from an injected provider (embedded bytes first, directory later); no direct file access in the SDK. `Content::load(base, mods)` over a `ContentSource`; the embedded copy is the default.
- [x] Error type with file, path and field for every parse failure. `ContentError` names the layer and file.

## Content types (one serde type per data file)

- [x] Core: `xp_table`, `items`, `equipment`, `skills/*` (agility, crafting, farming, firemaking, fishing, mining, runecrafting, woodcutting), `ores`, `logs`, `fish`, `gems`, `bones`, `runes`, `spells`.
- [x] Recipes: `recipes/*` (construction, cooking, crafting, fletching, herblore, smithing).
- [x] Combat: `enemies`, `dungeons/*` (37 files), `raid_bosses`, `skilling_dungeons/*` (10 files), `thieving_npcs`.
- [x] Progression: `quests`, `daily_quests`, `weekly_quests`, `guild_quests`, `guild_daily_quests`, `slayer_tasks`, `prestige_paths`, `blessings`.
- [x] World and economy: `marketplace`, `trade_routes/*`, `buildings`, `house_tiles`, `crops`, `mercenaries`, `pets`, `pet_arena`, `carnival_prizes`, `seasonal_events`, `agility_courses`.
- [x] Leave out `official_themes` (client concern).

## Validation

- [x] `Content::validate()`: duplicate IDs, dangling references (item, enemy, recipe, skill), impossible values (negative XP, zero weights, empty loot tables). Rules V00 to V25.
- [x] Unit tests with deliberately broken fixtures, one per error class, asserting the exact error. `if-content/tests/*` and the unit tests in `load.rs`.
- [~] Test: every Android data file loads and validates (the real data, not fixtures). Superseded: Android data is no longer imported (ADR 0002). `embedded_content_validates` requires the SDK-owned base content to validate clean.

## Content sync

- [x] Embed a copy of the content in the SDK build.
- [~] CI diff between the embedded copy and `inspiration/android/.../assets/data`; decide the ownership strategy (open question 6). Superseded by ADR 0002: the SDK owns `content/`, so there is no diff against Android; parity uses fixtures frozen at `acb5e303`.

## Open questions

- **Typed IDs** (roadmap question 3): `Arc<str>` newtypes or interned `u32`? Write the ADR before Phase 3, because `GameState` needs it. The currencies proposal already assumes a typed `CurrencyId`.
- Does the Phase 1 gate now mean "the SDK-owned content validates", with the Android diff dropped for good?

## Gate

- [~] All Android data files load and validate in CI; broken fixtures yield precise errors. Met for the SDK-owned content; see above.

## Navigation

- Previous: [phase-0-workspace](phase-0-workspace.md)
- Next: [phase-2-pure-rules](phase-2-pure-rules.md)
