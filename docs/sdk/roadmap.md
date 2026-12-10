# Roadmap and testing

Order of work, how parity with the Android app is verified, and what is still undecided.

> Status: draft. Phases are ordered by dependency, not dated.

## Phases

| # | Phase | Delivers | Exit criterion |
|---|---|---|---|
| 0 | **Workspace and test harness** | `sdk/` workspace, facade `lib.rs`, CI | `cargo test --workspace` is green in CI; desktop builds against the SDK |
| 1 | **Content model and validation** | `if-content` with all JSON types, `Content::validate()`, embedded content | All Android `assets/data` files load and validate in CI |
| 2 | **Pure rules** | `XpTable`, levels, prestige points, `TowerScaling`, tool efficiency, heirloom stats, modifiers skeleton | Exact numeric parity with Android unit tests (`XpTableTest`, `PrestigePointsTest`, `HeirloomStatsTest`) |
| 3 | **Core ports and state** | `Clock`, `Rng`, `GameState` core (skills, inventory, equipment), active set and policy | Property tests green; no wall clock or global RNG in SDK crates |
| 4 | **Simulators** | Gathering, thieving, crafting, skilling dungeon, mercantile, carnival, combat (dungeon, boss, raid), pet battle | Statistical parity (below) and ported simulator tests green |
| 5 | **Engine vertical slice** | `Engine`, `StartSession` / `advance` / `Collect` for mining and one dungeon, events, views, snapshot v1 | Desktop client starts a mining session, `advance` completes it, collect levels the skill, state survives a restart |
| 6 | **Breadth** | Queue, workers, mercenaries, quests, guilds, economy, town and housing, church and slayer, pets and arena, farming, seasonal, Elder Isle | Per-domain checklists in `docs/domains/*/rules.md` marked `stable` |
| 7 | **Persistence and import** | Save migrations, slots, `import_android_export`, ironman signature | Real Android exports import without warnings; round-trip tests |
| 8 | **Bindings and Android pilot** | `if-ffi`, Kotlin sample, simulators swapped inside the Android app (adoption steps 1-2) | Android build passes its own tests with SDK-backed simulators |

Numbers match the [SDK ToDo](todo.md).

### Phase 0 status

Done (merged as IdleFantasy-sdk#1): workspace with facade `sdk` and `if-content` (strict serde schema for the 98
content files, duplicate-rejecting `KeyMap` tables, public `ContentSource` port with embedded and `fs`-gated
directory sources, `Content::validate()` returning errors and warnings), SDK-owned `sdk/content/` imported from
Android `acb5e303`, and the `sdk` dependency enabled in the desktop `Cargo.toml`. The content design (no order in
content, layers and mods, requirement expressions, traits, Fluent text) is decided in
[SDK ADR 0002](../../sdk/docs/architecture/decisions/0002-content-model-layers-and-text.md).

Merged: content layers (IdleFantasy-sdk#2: base first, mods after, later wins; `null` removes an entry;
`layer.json` manifests with ignore patterns and the base `content_version`; per-entry provenance naming the layer)
and SDK CI (IdleFantasy-sdk#4: fmt, clippy, tests with the base content validating clean, a no-default-features
build).

In review: the `Requirement` expression tree with legacy gate fields converted at load, `evaluate`/`explain` over
a `RequirementState` trait, reference and cycle validation, and the traits framework (IdleFantasy-sdk#5); the
first desktop consumer (IdleFantasy-desktop#5, which adds `docs/client/content.md`): the client loads the base plus
mods from `mods/load_order.txt`, and the skills screen lists the SDK gathering tables with their requirement locks.
Phase 0 is complete when both are merged.

### Phase 2 status

Done (branch `feat/phase-1-pure-rules` in the `sdk` submodule), in the new `if-core` crate: the XP table and levels,
prestige points and boosts, heirloom resolution, tool efficiency, the Mercantile ladder, tower floors and enemy
scaling, and the modifier stack with gear, set and tool sources (decided in
[SDK ADR 0003](../../sdk/docs/architecture/decisions/0003-equipment-modifiers-tags-and-sets.md)). The exit criterion is met:
`crates/if-core/tests/android_parity.rs` ports every case of `XpTableTest`, `PrestigePointsTest` and `HeirloomStatsTest`
(`slotForSkill` is replaced by content-derived `heirloom_for_skill`). The workspace split is kept
([SDK ADR 0004](../../sdk/docs/architecture/decisions/0004-keep-the-workspace-split.md)); `combat_style` is now a closed enum.
Still to do: a parity sweep of tower floors 1 to 300 against real Kotlin output; the prestige and other sources of the
modifier stack (Phase 3); `if-ffi` (Phase 8).

### Phase 3 status

Built on SDK branches that await merging: clock and game clock, seeded rolls, error conventions, luck reservation
and the integrity stub, `GameState`, the active set with its policy and pouch, and the gate tests. What is left per
item is in [phase-3-core-state](todo/phase-3-core-state.md). This is the first phase with a desktop
[test bed](../client/sdk-testbed.md).

Phases 4-6 are developed alongside the desktop client screens, one domain at a time: a domain is "done" when the
SDK rules, the views and a Bevy screen all exist. The skeleton in this repo (menu → Play) is the first consumer.

## Testing strategy

1. **Exact parity for deterministic math.** XP table, scaling, point formulas, cost/price rules: ported Kotlin tests
   plus table fixtures extracted from Android (known anchors such as level 99 = 13,034,431 XP).
2. **Statistical parity for stochastic simulators.** Kotlin `Random` and Rust RNGs differ, so seeds cannot be
   shared. For each simulator, run N seeds on a fixed set of inputs and compare distributions (mean/percentiles of
   XP, items, kills, deaths) against the Kotlin implementation within tolerance; commit the Kotlin-generated
   reference tables as fixtures. Deterministic sub-steps (accumulators, hit tables, max hit, food selection) are
   additionally unit-tested against hand-computed values.
3. **Property tests** (`proptest`): inventory never negative, level = f(xp), settlement conserves loot, `advance` is
   idempotent and monotone, snapshot round-trips, a session's frames are non-decreasing in XP.
4. **Scenario tests with a fake clock.** Offline for 10 h with a 3-deep queue; timezone change before a daily reset;
   clock moved backwards; DST jump; ironman clock-trust cases from `SessionClockTrustTest`.
5. **Golden saves.** Android export fixtures (see [persistence](persistence.md)); every save-format migration has a
   before/after file.
6. **Content validation in CI** and a content/state fuzz target for the importer.
7. **Engine-free by design**: no test needs Bevy; the desktop client's tests only check the glue.

## Risks

- **Combat parity** is the largest and subtlest port; `CombatSimulator` alone has tick-level behaviour (double hit,
  second chance, food order, ammo tiers, rune chains, enemy carry-over between frames). Budget for iterations and
  keep the Kotlin simulator tests as the specification.
- **Hidden rules in UI code.** Gating, previews and "estimated XP" logic in ViewModels will only be found by
  reading each screen's ViewModel; each domain port starts with an audit of its ViewModel
  (`HomeViewModel`, `SkillsViewModel`, `CombatViewModel`, `CraftingViewModel`, `ShopViewModel`, `InventoryViewModel`,
  `TowerViewModel`, `CarnivalViewModel`, ...).
- **Moving target.** The Android app is actively developed (issue-numbered fixes in comments). Mitigation: pin a
  reference commit of the `inspiration/android` submodule per phase and record deltas in each domain's `rules.md`.
- **Save size** with frames; see [sessions and time](sessions-and-time.md) for the seed-based fallback.

## Open questions

1. ~~**Text format**~~: decided in SDK ADR 0002: Fluent (`.ftl`) compiled into an embedded table, translators on
   Weblate, Android translations imported once.
2. **Sprites and shared art**: stay Android-owned, move to a shared assets repo, or be duplicated per client.
3. ~~**IDs**~~: decided 2026-12-08 (SDK ADR 0006, to be written): one `Arc<str>` newtype per kind with a private field, so
   interning stays possible; see [phase 1](todo/phase-1-content.md).
4. **Binary snapshot format** (`postcard` vs `bincode` vs JSON-only) and compression.
5. **Elder Isle and seasonal events** as built-in modules or content-driven plugins, given how much they reuse core rules.
6. ~~**Who owns the content JSON**~~: decided in SDK ADR 0002: the SDK owns `content/`; Android data is no longer
   imported, and parity tests use fixtures frozen at `acb5e303`.
7. **Release cadence**: SDK semver, tagging and how the desktop and Android repos pin versions.
8. **License**: Android, SDK and this repo are all GPL-3.0, so porting code is allowed; keep attribution of derived
   logic in the SDK `README` and per-file headers where code is translated closely.
