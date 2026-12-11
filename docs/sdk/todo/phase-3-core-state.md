# Phase 3 - Core ports and state primitives

The building blocks shared by the simulators and the engine.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.
> Built on SDK branches that await merging (`[x]` done, `[~]` partly, with what is left).

## Inputs

- Proposals (`sdk/docs/proposals/state/`): player state decomposition, inventory and equipment.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/data/model/PlayerModels.kt`, `Player.kt`, `GlobalState.kt`, `SkillSession.kt`, `SessionFrame.kt`.
- Design docs: [state model](../state-model.md), [engine API](../engine-api.md), [sessions and time](../sessions-and-time.md).
- Prerequisites (see the [SDK ToDo](../todo.md#phase-3---core-ports-and-state-primitives)): typed IDs (SDK ADR 0006) and
  the proposals `core/spheres-and-effects`, `core/game-clock` and `core/entropy` with their ADRs. Terms: [SDK glossary](../../../sdk/docs/domains/glossary.md).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Ports

- [x] `Clock` trait (wall time plus timezone info) with a `FakeClock` for tests; a validation server is just another real-time
  source behind it.
- [x] Game clock on top of it: `u64` ticks, `ticks_per_game_second` (default 10, fixed per save), cycles (default one game
  minute), a heartbeat rate with a stored anchor, warp; scheduled work jumps from cycle to cycle, never loops. The game
  clock always runs (monotonic while open); `SaveStamps` (previous and current save) give time away at load and wake-up; a
  negative gap is zero and goes to `integrity`.
- [x] Clock kind variables per category (daily quests, guild dailies, weekly quests, bounty refresh, bounty refill, daily
  limits, purchase limits, event windows), default `real`; offline efficiency as a base variable plus the save's modifiers;
  `offline_cap` unset by default; `continue_last: false`. Settlement, which reads the offline settings, is Phase 5.
- [x] `Rng` trait with a seeded implementation; a way to fork independent streams per session and per day; day streams
  fork from a world seed (the save's own unless the host supplies one).
- [~] Chance helpers on `Rng`: chances as unsigned integers on `chance_scale` (default 10 000, fixed per save), the entropy
  blend (`p' = p + (0.5 - p) e`, weights toward the mean; exact 0, 1.0, weight 0 and the rounding roll exempt) and
  chaos intervention on weighted tables (curve of entropy, exclusive groups, set per table; extra spawns are reinforcements).
  *Left, with the first simulators:* content chance fields stay floats and are converted with the save's scale when a table
  is built (the scale is per save, so not at load); no `chaos_intervention` or `exclusive` fields in content.
- [x] Statistical test of `sigil_scaled_qty` (port of the 100,000-draw case of `SigilScaledQtyTest`: extra rate in 0.14..0.16 for `(1, 1.15)`), once the seeded `Rng` exists; the deterministic cases are already in `if-core/tests/sigil_scaled_qty.rs`.
- [~] Error and result conventions from the [engine API](../engine-api.md).
  *Left:* the `log` facade is used only by `integrity`.
- [x] Reserve the modifier kinds `Luck` and `AntiLuck` and the `favours` field on rolls (SDK proposal `core/luck`); the
  mechanics come with the simulators. Cargo feature `luck` (default on).
- [x] `integrity` module in `if-core` (SDK ADR 0010): the verdict type and the backward-clock signal; the signature
  verifier comes in Phase 7.

## State

- [x] `GameState` core: skills (xp, level), inventory, equipment, coins; typed IDs (ADR 0006).
- [x] Active set: the spheres (game mode, realm, events) and effects the player is in, with start, end
  (`At` game time, `SessionEnd`, `Charges`) and parameter; replaces the ironman flag, the realm flag, the blessing and
  XP boost expiries. The data is tracked in [active set content](active-set-content.md).
- [x] Pouch: the only potions usable in combat; locked from the start of a combat session until it settles, potions
  removed at settlement; `pouch_slots` and `pouch_stack` variables. The pouch item and `fail_chance` are in
  [active set content](active-set-content.md).
- [x] Blessing limit as a variable (default 1): at the limit a different blessing is refused; `replace` names the one to remove.
- [x] Policy: deny rules with `overridable`, allow rules lifting only overridable denies, wildcard deny over modifier sources
  with `except` and `kinds` (the Elder Isle list copies Android).
- [x] Inventory operations: add, remove, stack limits, capacity, with invariant checks (`inventory_slots`, `max_stack`).
- [x] Equipment slot rules and requirement checks (level, skill).

## Configuration

- [x] `variables.json` split into `int`, `float`, `bool` and `string` blocks.
- [x] Anti-cheat switches: `anticheat_enabled`, `clock_trust_enabled`, `clock_skew_tolerance_seconds`. This answers for
  now that clock trust is configurable for every game mode; the far-forward clock rule is still open.

## Content clean-up

- [x] Remove `encounter_rate` (decided 2026-12-10): `sdk/crates/if-content/src/schema/combat.rs:62`, the validator rule at
  `sdk/crates/if-content/src/validate.rs:627`, `sdk/crates/if-core/src/sim/tower.rs:17,59`, the tests in
  `sdk/crates/if-content/tests/tower.rs` and `sdk/crates/if-core/tests/tower.rs`, and the field in `sdk/content/`.
- [~] Validator check for the content naming rules (SDK `docs/design/content-naming.md`); fix the `expedition_dungeon_key`
  slip in `seasonal_events.json`.
  *Left:* only table keys are checked.
- [x] Variables may reference variables (cycles rejected), the `quadratic` curve form.

## Tests

- [x] Property tests: inventory never negative; equipping then unequipping is lossless; state clones are independent.
- [x] Unit tests for requirement checks against real content.

## Gate

- [~] Property tests are green and the CI check confirms there is no wall clock or global RNG in SDK crates.
  *Left:* green locally; CI runs when the pull requests are opened.

## Desktop

Not started. Plan: [SDK test bed](../../client/sdk-testbed.md).

- [ ] Adapt `src/content.rs` and `src/ui/mock.rs` to typed IDs, then move the `sdk` pointer (unblocks all below).
- [ ] `PlayerState` resource wrapping SDK `GameState`; the skills screen reads XP and levels from it instead of `MockGame`.
- [ ] Inventory and equipment panels: add, remove and equip actions, SDK errors shown as toasts; requirement locks via `Requirement::explain`.
- [ ] Coins in the top bar from `GameState`.
- [ ] `Lab` screen (feature `dev`): game clock readout (ticks, cycle, game time), warp and "pretend N hours away" on a `FakeClock`; time away and the integrity signal.
- [ ] Lab: chance roller (chance, entropy slider, N rolls, observed rate) and a weighted-table roller with chaos intervention.
- [ ] Lab: active set editor (add sphere or effect, expire by game time), the blessing refusal dialog with `replace`, the policy view of what a realm denies, the pouch.
- [ ] Headless glue tests: `PlayerState` round-trips through a Bevy `App` update ([testing](../../process/testing.md#client-glue-tests)).

## Navigation

- Previous: [phase-2-pure-rules](phase-2-pure-rules.md)
- Next: [phase-4-simulators](phase-4-simulators.md)
