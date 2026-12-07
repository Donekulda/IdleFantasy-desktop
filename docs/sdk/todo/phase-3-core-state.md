# Phase 3 - Core ports and state primitives

The building blocks shared by the simulators and the engine.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/persistence/`, `sessions/`): player state decomposition, inventory model.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/data/model/PlayerModels.kt`, `Player.kt`, `GlobalState.kt`, `SkillSession.kt`, `SessionFrame.kt`.
- Design docs: [state model](../state-model.md), [engine API](../engine-api.md).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Ports

- [ ] `Clock` trait (wall time plus timezone info) with a `FakeClock` for tests.
- [ ] `Rng` trait with a seeded implementation; a way to fork independent streams per session.
- [ ] Statistical test of `sigil_scaled_qty` (port of the 100,000-draw case of `SigilScaledQtyTest`: extra rate in 0.14..0.16 for `(1, 1.15)`), once the seeded `Rng` exists; the deterministic cases are already in `if-core/tests/sigil_scaled_qty.rs`.
- [ ] Error and result conventions from the [engine API](../engine-api.md).

## State

- [ ] `GameState` core: skills (xp, level), inventory, equipment, coins; typed IDs from Phase 1.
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
