# SDK test bed

What the desktop client adds so that SDK features can be tried by hand. Real screens come first; a developer-only
`Lab` screen covers what has no player-facing screen yet.

> Status: draft - a plan; none of it is built. Todo: [Phase 3](../sdk/todo/phase-3-core-state.md#desktop).

## Prerequisite

The `sdk` submodule pointer stays on the old SDK `main` until the client builds against typed IDs. Adapt
`src/content.rs` and `src/ui/mock.rs`, then move the pointer to the SDK `main` that holds Phase 3. Everything below
needs it.

## Real screens

A `PlayerState` resource wraps the SDK `GameState` and replaces the matching `MockGame` data.

| Screen | SDK calls |
|---|---|
| Skills | `skills().xp/level`, `grant_xp`, `total_level`, `combat_level` |
| Inventory | `add_item`, `remove_item`, `inventory().iter()`; refusals as toasts |
| Equipment | `equip`, `unequip`, `LoadoutSlot`; requirement locks from `Requirement::explain` |
| Top bar | `coins`, `earn_coins`, `spend_coins` |

## Lab screen (cargo feature `dev`)

| Panel | Shows and does | SDK |
|---|---|---|
| Clock | ticks, cycle, game time; warp (`set_rate`); "pretend N hours away"; time away and the integrity signal | `time::FakeClock`, `Heartbeat`, `SaveStamps`, `integrity` |
| Rolls | a chance with an entropy slider rolled N times and the observed rate; a weighted table with chaos intervention | `rng::Rolls` |
| Active set | add a sphere or effect, expire by game time, the blessing refusal with `replace` | `enter_sphere`, `apply_effect`, `expire_effects` |
| Policy | which modifier sources a realm denies (Elder Isle) | `active::Policy` |
| Pouch | load potions, start and settle a combat | `pouch_put`, `begin_combat`, `settle_combat` |

The limits (`inventory_slots`, `max_stack`, `pouch_slots`, `pouch_stack`), the clock kinds and the anti-cheat
switches are variables, so a test mod's `variables.json` changes them.

The shipped `effects.json` is empty, so the active-set panel needs a test mod with effects in the group `blessing`.

## Checks by hand

| SDK area | Check |
|---|---|
| Clock | Ticks advance at 10/s; "away 10 h" gives 10 h of time away; a clock moved back gives 0 and a signal |
| Rolls | The same seed gives the same rolls; entropy 1.0 pulls a 10 % chance to 50 %; 0 % and 100 % never move |
| State | Equipping an item below its level is refused with the requirement; the inventory never goes negative |
| Active set | A second blessing is refused at limit 1; `replace` swaps it; the Elder Isle lists the denied sources |

## Glue tests

Headless, without a window: `PlayerState` round-trips through a Bevy `App` update. See
[testing](../process/testing.md#client-glue-tests).
