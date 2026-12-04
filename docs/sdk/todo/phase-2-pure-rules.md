# Phase 2 - Pure rules (exact parity)

Deterministic formulas with exact numeric parity; the easiest and most testable ports first.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/skills/`, `prestige/`): `XpTable`, prestige points, `TowerScaling`, tool efficiency, heirloom stats, modifier stacking.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/simulator/XpTable.kt`, `PrestigeBoosts.kt`, `TowerScaling.kt`, `HeirloomStats.kt`, `util/ToolEfficiency.kt`.
- Android tests to port: `XpTableTest`, `PrestigePointsTest`, `HeirloomStatsTest`, `LightArmorTest`, `SigilScaledQtyTest`.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## XP and levels

- [ ] `XpTable::level_for_xp`, `xp_for_level`, `xp_to_next`; max level handling.
- [ ] Tests: port `XpTableTest`; anchor level 99 = 13,034,431 XP; every level boundary against the `xp_table.json` fixture.
- [ ] Property test: `level_for_xp(xp_for_level(n)) == n`, monotonic, no overflow at the maximum.

## Prestige

- [ ] Prestige points formula and `PrestigeBoosts` lookups; test: port `PrestigePointsTest`.
- [ ] `TowerScaling` for floor scaling; table fixture from Kotlin.

## Equipment maths

- [ ] Tool efficiency (`ToolEfficiency`) and heirloom stats (`HeirloomStats`); test: port `HeirloomStatsTest`.
- [ ] Light armour rules and sigil-scaled quantities; ports of `LightArmorTest` and `SigilScaledQtyTest`.

## Modifiers

- [ ] Modifier skeleton: one place that stacks boosts (additive vs multiplicative, caps), with a unit test per source.
- [ ] Test: port `BonusAttributionTest`.

## Gate

- [ ] The ported Kotlin unit tests and table fixtures pass with identical numbers.

## Navigation

- Previous: [phase-1-content](phase-1-content.md)
- Next: [phase-3-core-state](phase-3-core-state.md)
