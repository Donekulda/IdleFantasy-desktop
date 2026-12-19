# SDK ToDo

Phased work list for building the SDK after the Android reference. Every phase ends with a gate that can be
verified by tests, so the SDK is testable at each step.

> Status: draft. Refines the phases of the [roadmap](roadmap.md); paths are relative to the `sdk/` submodule.

Each phase has its own detailed list in [`todo/`](todo/index.toml).
Work that belongs to no phase (defects, docs structure, tooling) is in [maintenance](todo/maintenance.md).

## Rules for every phase

- **Proposal first.** Before code is modelled on Android code, the [`sdk-port-proposer`](../../.claude/agents/sdk-port-proposer.md)
  subagent writes a proposal in `sdk/docs/proposals/<domain>/`. Code follows only after a decision.
- **Tests first** (red, green, refactor). A phase is done only when its gate passes in CI.
- **Pin the reference.** Record the analysed `inspiration/android` commit in each proposal.
- **Docs follow code.** When a proposal is implemented, set `decision = "implemented"` and describe the result in
  `docs/domains/<domain>/rules.md`; keep every `index.toml` current.
- **Stability and performance first.** Closed-form maths over simulation; propose cheaper alternatives before
  adding an expensive feature.
- No SDK code touches wall clock, files, network or global RNG; all of it arrives through ports.

## Phase 0 - Workspace and test harness

Details: [phase-0-workspace](todo/phase-0-workspace.md)

Goal: an empty but green SDK that every later phase can add tests to.

- [x] Convert `sdk/` to a workspace; crates per [crate layout](crate-layout.md) (`if-content`, `if-core`, `if-sim`, facade).
- [~] CI: `fmt`, `clippy -D warnings`, `test`, docs index check (`prek`).
- [~] Add test dependencies (`proptest`, a snapshot/fixture helper) after dependency vetting.
- [x] Parity fixture workflow: a documented script that generates reference tables from the Kotlin code into `tests/fixtures/`.
- [~] Write [testing](../../sdk/docs/process/testing.md) (currently a stub): exact, statistical, property, scenario and golden-save tests.
- [~] Enable `sdk` as a dependency in the desktop `Cargo.toml`.

Gate: `cargo test --workspace` is green in CI; desktop builds against the SDK.

## Phase 1 - Content model and validation

Details: [phase-1-content](todo/phase-1-content.md)

Goal: all game data loads and is cross-checked, with no game rules yet.

- [x] Proposal: content types from `assets/data/**` (skills, items, equipment, enemies, dungeons, recipes, quests, ...).
- [~] Typed IDs (resolve the open question: `Arc<str>` newtypes vs interned `u32`).
- [x] Serde types for each JSON file, starting with `xp_table`, `items`, `skills/*`, then the rest.
- [x] `Content::load` and `Content::validate()`: dangling references, duplicate IDs, impossible values.
- [~] Embedded content copy (done); the CI diff against Android is superseded by ADR 0002 (the SDK owns `content/`).
- [x] Tests: the embedded content loads and validates clean; deliberately broken fixtures produce precise errors.

Gate: all Android data files load and validate in CI.

## Phase 2 - Pure rules (exact parity)

Details: [phase-2-pure-rules](todo/phase-2-pure-rules.md)

Goal: deterministic formulas with exact numeric parity; the easiest and most testable ports first.

- [x] `XpTable` and level lookup (anchor: level 99 = 13,034,431 XP); port `XpTableTest`.
- [x] Prestige points and `PrestigeBoosts`; port `PrestigePointsTest`.
- [x] `TowerScaling`, `ToolEfficiency`, `HeirloomStats`; port `HeirloomStatsTest` (tower: Kotlin dump still to generate).
- [x] Modifier skeleton: how boosts stack, in one place, with unit tests per source.
- [x] Property tests: `level = f(xp)`, monotonic XP, no overflow at max level.

Gate: ported Kotlin unit tests and table fixtures are green with identical numbers.

## Phase 3 - Core ports and state primitives

Details: [phase-3-core-state](todo/phase-3-core-state.md)

Goal: the building blocks the simulators and the engine share.

Prerequisites (decided 2026-12-08 while grilling the Phase 0-2 open questions; one branch and PR each):

1. SDK tooling: workspace lints and MSRV, the `clippy.toml` determinism check, the docs index test in both repos.
2. Typed IDs: SDK ADR 0006, the `id_type!` newtypes and the switch of the `Content` keys.
3. Proposals (`sdk-port-proposer`, docs only): `core/spheres-and-effects` (spheres, effects, policy, pouch, failure
   outcomes, Elder Isle rule), `core/game-clock` (ticks, cycles, heartbeat, warp, offline settlement),
   `core/entropy` (entropy, chaos intervention, chance scale), plus `core/luck` (new, 2026-12-10).
4. SDK ADRs 0007-0010 from those proposals. Their open questions were decided on 2026-12-10
   ([decisions before Phase 3](open-decisions.md)). The spheres and effects code then lands inside Phase 3.

- [x] `Clock` and `Rng` ports; a fake clock and a seeded RNG for tests.
- [x] Error type and result conventions from the [engine API](engine-api.md).
- [x] `GameState` core: skills, inventory, equipment, coins (see [state model](state-model.md)).
- [x] Inventory operations (add, remove, stack limits) with invariants.
- [x] Property tests: inventory never negative, equipment slot rules, state clones are independent.
- [ ] Desktop test bed: [plan](../client/sdk-testbed.md), [todo](todo/phase-3-core-state.md#desktop). Phase 3 is the first phase with one.

The effects, spheres and pouch data are tracked apart: [active set content](todo/active-set-content.md).

The code is on SDK branches that await merging; what is left per item is in the [detailed list](todo/phase-3-core-state.md).

Gate: property tests green; no use of wall clock or global RNG (enforced by a lint or grep check in CI).

## Phase 4 - Simulators (statistical parity)

Details: [phase-4-simulators](todo/phase-4-simulators.md)

Goal: the stochastic core, one simulator at a time, each testable alone. Easiest first.

- [ ] Statistical parity harness: N seeds, fixed inputs, compare mean and percentiles with Kotlin fixtures within tolerance.
- [ ] `SkillSimulator` for gathering (mining, woodcutting, fishing) with typed input structs.
- [ ] Remaining skill simulators: crafting, firemaking, runecrafting, agility, farming.
- [ ] `ThievingSimulator`.
- [ ] `SkillingDungeonSimulator`.
- [ ] `MercantileSimulator` and `CarnivalSimulator`.
- [ ] `CombatSimulator` split into steps: hit tables and max hit, food selection, ammo and runes, then dungeon, boss, raid. Keep the Kotlin simulator tests as the specification.
- [ ] `PetBattle`.
- [ ] Property tests: loot settlement conserves items; a session's frames are non-decreasing in XP.

Gate: each simulator passes its ported tests and its statistical comparison; deterministic sub-steps match hand-computed values.

## Phase 5 - Engine vertical slice

Details: [phase-5-engine-slice](todo/phase-5-engine-slice.md)

Goal: the first playable loop, mining only, driven by the desktop client.

- [ ] `Engine`, command and event types, read-only views.
- [ ] `StartSession`, `advance(now)` and `Collect` for mining and one dungeon.
- [ ] Offline catch-up and reset handling from [sessions and time](sessions-and-time.md).
- [ ] Snapshot v1 (serialize and restore `GameState`); resolve the binary format question.
- [ ] Scenario tests with a fake clock: offline for 10 h, clock moved backwards, DST jump, timezone change before a daily reset, ironman clock trust (`SessionClockTrustTest`).
- [ ] Property tests: `advance` is idempotent and monotone; snapshots round-trip.
- [ ] Desktop client: menu, Play, start mining, collect, restart with the save intact.

Gate: the desktop client completes a mining session and the state survives a restart.

## Phase 6 - Breadth, one domain at a time

Details: [phase-6-breadth](todo/phase-6-breadth.md)

Goal: the rest of the game. Each domain starts with an audit of its Android ViewModel and a proposal.

- [ ] Queue, workers, mercenaries.
- [ ] Quests: daily, weekly, long-term, guild, story, hidden achievements.
- [ ] Economy: shop, marketplace, trade routes.
- [ ] Guilds.
- [ ] Town and housing; church and slayer; blessings.
- [ ] Pets and arena.
- [ ] Prestige flow (resets).
- [ ] Seasonal events and Elder Isle (resolve built-in vs content-driven).
- [ ] Per domain: unit and scenario tests, views, a Bevy screen, `rules.md` marked `stable`.

Gate: a domain is done when SDK rules, views and a Bevy screen exist and its `rules.md` is `stable`.

## Phase 7 - Persistence and Android import

Details: [phase-7-persistence-import](todo/phase-7-persistence-import.md)

Goal: players can move a character over from the Android app.

- [ ] Save migrations, each with a before and after golden file.
- [ ] Save slots.
- [ ] `import_android_export` and the ironman signature.
- [ ] Fuzz target for the importer and content/state loading.

Gate: real Android exports import without warnings; round-trip tests are green.

## Phase 8 - Bindings and Android pilot

Details: [phase-8-bindings-pilot](todo/phase-8-bindings-pilot.md)

Goal: the Android app runs on SDK simulators.

- [ ] `if-ffi` crate and generated Kotlin bindings.
- [ ] Kotlin sample app.
- [ ] Swap the simulators inside the Android app (adoption steps 1-2 in [bindings](bindings.md)).
- [ ] Decide release cadence, semver and version pinning.

Gate: the Android build passes its own tests with SDK-backed simulators.
