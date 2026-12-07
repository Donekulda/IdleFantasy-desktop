# Phase 2 - Pure rules (exact parity)

Deterministic formulas with exact numeric parity; the easiest and most testable ports first.

> Status: done except the items marked `[~]` (2026-12-07). Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.
> Most items landed in SDK PR #7; the rest is on the SDK branch `feat/phase-2-pure-rules`.

## Inputs

- Proposals (`sdk/docs/proposals/skills/`, `prestige/`): `XpTable`, prestige points, `TowerScaling`, tool efficiency, heirloom stats, modifier stacking.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/simulator/XpTable.kt`, `PrestigeBoosts.kt`, `TowerScaling.kt`, `HeirloomStats.kt`, `util/ToolEfficiency.kt`.
- Android tests to port: `XpTableTest`, `PrestigePointsTest`, `HeirloomStatsTest`, `LightArmorTest`, `SigilScaledQtyTest`.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## XP and levels

- [x] `xp::level_for_xp`, `xp_for_level`, `xp_to_next_level`; max level handling.
- [x] Tests: port `XpTableTest`; anchor level 99 = 13,034,431 XP; every level boundary against the `xp_table.json` fixture.
- [x] Property test: `level_for_xp(xp_for_level(n)) == n`, monotonic, no overflow at the maximum (`if-core/tests/properties.rs`).

## Prestige

- [x] Prestige points formula and `PrestigeBoosts` lookups; test: port `PrestigePointsTest`.
- [~] `TowerScaling` for floor scaling. Implemented against the shipped `tower.json`; the Kotlin dump (`fixtures/android/tower_scaling.json`) is a hand-off, with an ignored sweep test waiting for it.

## Equipment maths

- [x] Tool efficiency (`ToolEfficiency`) and heirloom stats (`HeirloomStats`); test: port `HeirloomStatsTest`.
- [~] Light armour rules and sigil-scaled quantities. Done: validator rules V24 and V25 (content half of `LightArmorTest`) and `sigil_scaled_qty` with its deterministic `SigilScaledQtyTest` cases. Deferred: the two damage comparisons (combat simulator) and the statistical 15% case (Phase 3 `Rng`).

## Modifiers

- [x] Modifier skeleton: one place that stacks boosts (additive vs multiplicative, caps), with a unit test per source.
- [x] Test: port `BonusAttributionTest` (`attribute_coins`, `blessing_xp_percent`, `ModifierSource::Pet`).

## Gate

- [~] The ported Kotlin unit tests and table fixtures pass with identical numbers. Met for everything except the two deferrals above and the tower dump.

## Decided on the way (2026-12-07)

Grilling the open questions of the proposals widened the design; the new proposals are in the SDK (`sdk/docs/proposals/core/`):
sockets and sigils (generic socket system, replaces the Elder-armour special case) and currencies (wallet, `Cost`, `Grant`,
`Quote`, `Limit`, a generic `shops.json`). They are not built in Phase 2: content in Phase 1 style, state in Phase 3, commands and
views in Phase 5. The generic list `ViewQuery` and the quote flow are recorded in [engine-api](../engine-api.md).

## Open questions

- **Tower dump** (hand-off): who runs the Kotlin dump into `fixtures/android/tower_scaling.json`, and when? Until then `TowerScaling` is checked only against the shipped `tower.json`.
- **Light-armour damage comparisons**: they need the combat simulator (Phase 4). Do they stay ordinal comparisons, or do we freeze Kotlin numbers as fixtures?
- **Four proposals are still `open`** and need a decision before they are built: `core/currencies`, `core/sockets-and-sigils`, `core/modifier-activation` and `core/content-reference`. ADR 0005 accepted the direction; what is missing is the build order (content reference tooling first, `schemars` to be vetted).
- **Provisional modifier ranks** (`Owned` 55, `Exists` 60, `Sigil` 45, `Pet` 35): confirm or re-weight when the activation and sockets proposals are built.
- **Coin attribution and the `Origin::Purchased` naming quirk** for the pet term: keep, or rename the origin?

## Navigation

- Previous: [phase-1-content](phase-1-content.md)
- Next: [phase-3-core-state](phase-3-core-state.md)
