# Phase 3 - Core ports and state primitives

The building blocks shared by the simulators and the engine.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/persistence/`, `sessions/`): player state decomposition, inventory model.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/data/model/PlayerModels.kt`, `Player.kt`, `GlobalState.kt`, `SkillSession.kt`, `SessionFrame.kt`.
- Design docs: [state model](../state-model.md), [engine API](../engine-api.md), [sessions and time](../sessions-and-time.md).
- Prerequisites (see the [SDK ToDo](../todo.md#phase-3---core-ports-and-state-primitives)): typed IDs (SDK ADR 0006) and
  the proposals `core/spheres-and-effects`, `core/game-clock` and `core/entropy` with their ADRs. Terms: [SDK glossary](../../../sdk/docs/domains/glossary.md).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Ports

- [ ] `Clock` trait (wall time plus timezone info) with a `FakeClock` for tests.
- [ ] Game clock on top of it: `u64` ticks, `ticks_per_game_second` (default 10, fixed per save), cycles (default one game
  minute), a heartbeat rate with a stored anchor, warp; scheduled work jumps from cycle to cycle, never loops.
- [ ] `Rng` trait with a seeded implementation; a way to fork independent streams per session.
- [ ] Chance helpers on `Rng`: chances as unsigned integers on `chance_scale` (default 10 000, fixed per save; content
  floats 0.0-1.0 converted at load), the entropy blend (`p' = p + (0.5 - p) e`, weights toward the mean) and luck
  intervention on weighted tables (curve of entropy, exclusive groups, per-table opt-out).
- [ ] Statistical test of `sigil_scaled_qty` (port of the 100,000-draw case of `SigilScaledQtyTest`: extra rate in 0.14..0.16 for `(1, 1.15)`), once the seeded `Rng` exists; the deterministic cases are already in `if-core/tests/sigil_scaled_qty.rs`.
- [ ] Error and result conventions from the [engine API](../engine-api.md).

## State

- [ ] `GameState` core: skills (xp, level), inventory, equipment, coins; typed IDs (ADR 0006).
- [ ] Active set: the spheres (game mode, realm, events) and effects the player is in, with start, end
  (`At` game time, `SessionEnd`, `Charges`) and parameter; replaces the ironman flag, the realm flag, the blessing and
  XP boost expiries.
- [ ] Pouch: an equipped container item whose potions are the only ones usable in combat; locked while combat runs.
- [ ] Inventory operations: add, remove, stack limits, capacity, with invariant checks.
- [ ] Equipment slot rules and requirement checks (level, skill).

## Tests

- [ ] Property tests: inventory never negative; equipping then unequipping is lossless; state clones are independent.
- [ ] Unit tests for requirement checks against real content.

## Gate

- [ ] Property tests are green and the CI check confirms there is no wall clock or global RNG in SDK crates.

## Navigation

- Previous: [phase-2-pure-rules](phase-2-pure-rules.md)
- Next: [phase-4-simulators](phase-4-simulators.md)
