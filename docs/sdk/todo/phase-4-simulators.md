# Phase 4 - Simulators (statistical parity)

The stochastic core, one simulator at a time, each testable on its own. Easiest first.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/<skills|combat|economy|pets>/`): one per simulator.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/simulator/*.kt` (SkillSimulator 449 lines, CombatSimulator 861, PetBattle 568, others under 130).
- Reference: Kotlin `Random` and Rust RNGs differ, so seeds cannot be shared; compare distributions.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Parity harness

- [ ] Harness: run N seeds on fixed inputs, compare mean and percentiles of XP, items, kills and deaths with Kotlin fixtures within tolerance.
- [ ] Typed input structs replacing the 35-positional-parameter Kotlin signatures.

## Skill simulators

- [ ] `SkillSimulator` gathering: mining, woodcutting, fishing. Ports: `SkillSimulatorPureTest`, `SkillSimulatorRngTest`, `SkillSimulatorFishingBaseLossTest`.
- [ ] Remaining skills: crafting, firemaking, runecrafting, agility, farming (`FarmingRepository` rules separately in Phase 6).
- [ ] `ThievingSimulator` with `thieving_npcs.json`.
- [ ] `SkillingDungeonSimulator`; port `SkillingDungeonSimulatorTest`.

## Economy minigames

- [ ] `MercantileSimulator`; port `MercantileSimulatorTest`.
- [ ] `CarnivalSimulator`.

## Combat (largest risk; keep Kotlin tests as the specification)

- [ ] Step 1: hit tables, max hit, double hit and second chance; hand-computed unit tests.
- [ ] Read the modifier kinds `damage_dealt`, `damage_taken` and `combat_stat` from the modifier stack. Content accepts and
  validates them today, but no rule reads them (`if-content/src/schema/modifiers.rs`; ADR 0003; SDK design
  `equipment-modifiers-and-sets.md`).
- [ ] Step 2: food selection and reservation; ports `FoodReservationTest`, `BacklogFoodReservationTest`.
- [ ] Step 3: ammo tiers and rune chains; port `BossRuneChainTest`, `DungeonRuneCollectTest`.
- [ ] Step 4: dungeon, boss and raid flows incl. enemy carry-over between frames; ports `CombatSimulatorTest`, `BossDeathDiedFlagTest`, `BossEnemyKeyCollisionTest`.

## Pets

- [ ] `PetBattle`; ports `PetBattleTest`, `PetBattleReplayTest`.

## Chances and loot

- [ ] Resolve the modifier kinds `entropy` and `chaos_intervention` from the stack into the roll's entropy and the chaos
  chance. Their specs exist (`if-core/src/modifiers/kind.rs`), but `Rolls::new` takes entropy from its caller and
  `ChanceVars` reads only the variable (SDK ADR 0009; proposal `core/entropy`).
- [ ] Route `sigil_scaled_qty` through the rounding roll `Rolls::fraction` and drop its `f64` `u` parameter when the
  skill simulator settles loot (`if-core/src/economy/sigil.rs`; ADR 0009; proposal `core/entropy`). Today only tests
  call it, with a hand-built float.

## Cross-cutting tests

- [ ] Property tests: loot settlement conserves items; a session's frames are non-decreasing in XP.
- [ ] Performance check (Criterion or a timed test) so the stability and performance principle is measured.

## Gate

- [ ] Every simulator passes its ported tests and its statistical comparison; deterministic sub-steps match hand-computed values.

## Navigation

- Previous: [phase-3-core-state](phase-3-core-state.md)
- Next: [phase-5-engine-slice](phase-5-engine-slice.md)
