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

- [ ] `Clock` trait (wall time plus timezone info) with a `FakeClock` for tests; a validation server is just another real-time
  source behind it.
- [ ] Game clock on top of it: `u64` ticks, `ticks_per_game_second` (default 10, fixed per save), cycles (default one game
  minute), a heartbeat rate with a stored anchor, warp; scheduled work jumps from cycle to cycle, never loops. The game
  clock always runs (monotonic while open); `SaveStamps` (previous and current save) give time away at load and wake-up; a
  negative gap is zero and goes to `integrity`.
- [ ] Clock kind variables per category (daily quests, guild dailies, weekly quests, bounty refresh, bounty refill, daily
  limits, purchase limits, event windows), default `real`; offline efficiency as a base variable plus the save's modifiers;
  `offline_cap` unset by default; `continue_last: false`.
- [ ] `Rng` trait with a seeded implementation; a way to fork independent streams per session and per day; day streams
  fork from a world seed (the save's own unless the host supplies one).
- [ ] Chance helpers on `Rng`: chances as unsigned integers on `chance_scale` (default 10 000, fixed per save; content
  floats 0.0-1.0 converted at load), the entropy blend (`p' = p + (0.5 - p) e`, weights toward the mean; exact 0, 1.0, weight 0 and the rounding roll exempt) and
  chaos intervention on weighted tables (curve of entropy, exclusive groups, set per table; extra spawns are reinforcements).
- [ ] Statistical test of `sigil_scaled_qty` (port of the 100,000-draw case of `SigilScaledQtyTest`: extra rate in 0.14..0.16 for `(1, 1.15)`), once the seeded `Rng` exists; the deterministic cases are already in `if-core/tests/sigil_scaled_qty.rs`.
- [ ] Error and result conventions from the [engine API](../engine-api.md).
- [ ] Reserve the modifier kinds `Luck` and `AntiLuck` and the `favours` field on rolls (SDK proposal `core/luck`); the
  mechanics come with the simulators. Cargo feature `luck` (default on).
- [ ] `integrity` module in `if-core` (SDK ADR 0010): the verdict type and the backward-clock signal; the signature
  verifier comes in Phase 7.

## State

- [ ] `GameState` core: skills (xp, level), inventory, equipment, coins; typed IDs (ADR 0006).
- [ ] Active set: the spheres (game mode, realm, events) and effects the player is in, with start, end
  (`At` game time, `SessionEnd`, `Charges`) and parameter; replaces the ironman flag, the realm flag, the blessing and
  XP boost expiries.
- [ ] Pouch: an equipped container item whose potions are the only ones usable in combat; locked from the start of a combat
  session until it settles, potions removed at settlement.
- [ ] Blessing limit as a variable (default 1): at the limit a different blessing is refused; `replace` names the one to remove.
- [ ] Policy: deny rules with `overridable`, allow rules lifting only overridable denies, wildcard deny over modifier sources
  with `except` and `kinds` (the Elder Isle list copies Android).
- [ ] Inventory operations: add, remove, stack limits, capacity, with invariant checks.
- [ ] Equipment slot rules and requirement checks (level, skill).

## Content clean-up

- [ ] Remove `encounter_rate` (decided 2026-12-10): `sdk/crates/if-content/src/schema/combat.rs:62`, the validator rule at
  `sdk/crates/if-content/src/validate.rs:627`, `sdk/crates/if-core/src/sim/tower.rs:17,59`, the tests in
  `sdk/crates/if-content/tests/tower.rs` and `sdk/crates/if-core/tests/tower.rs`, and the field in `sdk/content/`.
- [ ] Validator check for the content naming rules (SDK `docs/design/content-naming.md`); fix the `expedition_dungeon_key`
  slip in `seasonal_events.json`.
- [ ] Variables may reference variables (cycles rejected), the `quadratic` curve form.

## Tests

- [ ] Property tests: inventory never negative; equipping then unequipping is lossless; state clones are independent.
- [ ] Unit tests for requirement checks against real content.

## Gate

- [ ] Property tests are green and the CI check confirms there is no wall clock or global RNG in SDK crates.

## Navigation

- Previous: [phase-2-pure-rules](phase-2-pure-rules.md)
- Next: [phase-4-simulators](phase-4-simulators.md)
