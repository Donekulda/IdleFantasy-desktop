# Phase 1 - Content model and validation

All game data loads and is cross-checked; no game rules yet.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/content/`): content types and validation; ID representation.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/data/json/*.kt`, `inspiration/android/app/src/main/kotlin/com/fantasyidler/repository/GameDataRepository.kt`, `app/src/main/assets/data/**`.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## IDs and loading

- [ ] Decide IDs: `Arc<str>` newtypes vs interned `u32` (open question 3 in the [roadmap](../roadmap.md)); record as an ADR.
- [ ] `Content::load(source)` that reads from an injected provider (embedded bytes first, directory later); no direct file access in the SDK.
- [ ] Error type with file, path and field for every parse failure.

## Content types (one serde type per data file)

- [ ] Core: `xp_table`, `items`, `equipment`, `skills/*` (agility, crafting, farming, firemaking, fishing, mining, runecrafting, woodcutting), `ores`, `logs`, `fish`, `gems`, `bones`, `runes`, `spells`.
- [ ] Recipes: `recipes/*` (construction, cooking, crafting, fletching, herblore, smithing).
- [ ] Combat: `enemies`, `dungeons/*` (37 files), `raid_bosses`, `skilling_dungeons/*` (10 files), `thieving_npcs`.
- [ ] Progression: `quests`, `daily_quests`, `weekly_quests`, `guild_quests`, `guild_daily_quests`, `slayer_tasks`, `prestige_paths`, `blessings`.
- [ ] World and economy: `marketplace`, `trade_routes/*`, `buildings`, `house_tiles`, `crops`, `mercenaries`, `pets`, `pet_arena`, `carnival_prizes`, `seasonal_events`, `agility_courses`.
- [ ] Leave out `official_themes` (client concern).

## Validation

- [ ] `Content::validate()`: duplicate IDs, dangling references (item, enemy, recipe, skill), impossible values (negative XP, zero weights, empty loot tables).
- [ ] Unit tests with deliberately broken fixtures, one per error class, asserting the exact error.
- [ ] Test: every Android data file loads and validates (the real data, not fixtures).

## Content sync

- [ ] Embed a copy of the content in the SDK build.
- [ ] CI diff between the embedded copy and `inspiration/android/.../assets/data`; decide the ownership strategy (open question 6).

## Gate

- [ ] All Android data files load and validate in CI; broken fixtures yield precise errors.

## Navigation

- Previous: [phase-0-workspace](phase-0-workspace.md)
- Next: [phase-2-pure-rules](phase-2-pure-rules.md)
