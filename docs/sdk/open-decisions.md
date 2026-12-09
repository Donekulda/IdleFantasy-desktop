# Open decisions before Phase 3

Questions the authors still have to decide, collected from the three Phase 3 design proposals and the grilling session of
2026-12-07 to 2026-12-09. Each entry says what is open, why it matters, the proposer's recommendation and where the detail
lives. Nothing here blocks Phase 3 from starting: every proposal names an interim for what is not decided.

> Status: open. Proposals live in the SDK repo under `docs/proposals/core/` (branch `docs/phase-3-proposals`):
> `spheres-and-effects.md`, `game-clock.md`, `entropy.md`. Terms are in the SDK glossary (`docs/domains/glossary.md`).
> Part of the [SDK ToDo](todo.md).

## Decided since the proposals were written

- **Blessings allowed at once is a variable**, default 1 (2026-12-09). It limits how many effects of the `blessing` effect group
  can be active at the same time. It replaces the proposal's yes/no `group_conflict`. Still open: what happens when the limit is
  reached and another blessing is applied (see S2).

## Spheres and effects (`core/spheres-and-effects`)

- **S1. Which Elder Isle rule?** Options: **A** faithful (the Isle denies exactly what Android skips: boosts, blessings, Goose
  pet, prestige xp/yield, tool efficiency, ...; gear and combat terms keep applying), **B** tag-driven (content tags terms
  `mainland_only`, the Isle denies the tag, untagged terms apply), **C** simple (the Isle denies every source except gear and sigils).
  Recommendation: A for parity, B if mods should extend it. Side effect to know: gear and tool terms apply on the Isle today.
- **S2. Limit reached: block or replace?** With the blessing limit at 1, applying a different blessing either is refused
  (Android: `AlreadyActive`, `ChurchRepository.kt:110-111`) or replaces the oldest active one. Android only ever extends the same blessing.
- **S3. Keep `allow` rules?** Under default-allow and deny-wins they never change an outcome; keep for traces and a later
  default-deny sphere, or drop.
- **S4. Pouch lock until settlement, potion removed at settlement instead of at session start.** Proposed addition; prevents counting
  a potion twice. Confirm, and confirm the lock is an engine reason, not content.
- **S5. Where does the save-signature demotion of tampered imported ironman saves live?** The Android wrapper, `import_android_export`, or nowhere.
- **S6. `auto_use` needs combat-state Requirement leaves** (health percentage) that do not exist. Until then potions are used at the start in pouch order.
- **S7. Proposed additions, keep / change / drop each:** selector `except` and `kinds`; Requirement leaf `EffectActive`; extra actions
  (`apply_effect`, `travel`, `unequip`, `use_item`, `edit_pouch`, `hire`, `change_race`); `modifier_source` on effects; modifier kind
  `EffectDuration`; the names `SphereActivation` and `CalendarWindow` fields; effect `requires` with downgrade; `EffectRef::ActiveInGroup`;
  widening `SkipReason` so an effect that denies a term can be named.
- **S8. Ironman is wider than the glossary says.** Android also blocks buying, inn workers, the tower bonus, the seasonal XP boost,
  the monument blessing boon, race change and the prestige point cap, keeps DEFENSE blessings and the Aether Hatchling pet, and
  blocks every other pet. Decide which of these become Ironman rules and update the glossary entry.

## Game clock and offline settlement (`core/game-clock`)

- **G1. Does the base game keep working after the queue runs out (`continue_last`)?** Android stops. Faithful default is no, which
  makes the `segmented` strategy do nothing for the base game; it also decides what `offline_cap` bounds.
- **G2. Default `offline_cap` and `offline_efficiency`.** Android has no cap and 100%. Placeholders: 12 game hours, 100%.
- **G3. Do resets and calendar event windows follow warp?** Proposed: resets run on the game clock and follow warp, calendar windows stay
  on the wall calendar. The plan only decides that effect expiry uses game time.
- **G4. Warp cost model** (time essence per game second, allowed multipliers, maximum duration) and the conversion rate of offline time
  into `time_essence` for the `essence` strategy. Needs `core/currencies`.
- **G5. Is a one-minute cycle acceptable** when Android frames are 1/60 of a session (40 to 60 seconds)?
- **G6. Proposed additions, keep / change / drop each:** the Part A / Part B split of settlement; removing the queue drain and its
  catch-up budget; `clock_trust` capping game time instead of refusing completion; a wall clock set backwards holds game time; the `hours`
  form of content durations.

## Entropy, chances and luck (`core/entropy`)

- **E1. Exempt exact 0 and exact 1.0 chances (and weight 0) from entropy?** As written everything is blended, so at maximum entropy even
  a guaranteed event is 50%. Alternatives: a content marker (`"fixed": true`) or a rule that 0 and 1 are exempt.
- **E2. Is the rounding roll a chance?** `sigil_scaled_qty` and the fishing accumulator use a fractional roll to keep expected quantity
  exact. Proposed: exempt from entropy, so quantities do not depend on it.
- **E3. What is an extra outcome in an enemy spawn table?** A second enemy, or `luck_intervention: false` for spawn tables.
- **E4. Does `curves.json` gain a `quadratic` form** for the default `max * e^2`? Edits `core/modifier-activation`. Interim: built-in integer formula.
- **E5. Entropy and luck in closed-form settlement**: use the blended chances and add the expected extra outcome, or ignore both.
- **E6. Day-seeded generation (daily quests, guild, mercenaries, inn): shared by all saves as in Android, or per save?** The proposal chooses per save.
- **E7. Pet battle replays.** Imported battles with only a Kotlin seed cannot be replayed bit-identically; their stored frames still show.
- **E8. Seeded streams** (master seed, `fork`, one stream per session and per day, stored `stream_counter`) are a proposed addition.
- **E9. `encounter_rate`: drop the field or give it a use?** See the note below.

### Note on `encounter_rate`

Every dungeon, and the tower, carries `encounter_rate` (for example 0.24 for the Spider Den, 0.65 for the tower; 38 uses). It is
parsed into `DungeonData.encounterRate` in Android and passed in by tests and by the tower, but **no simulator code reads it**: combat
picks the next enemy from the weighted spawn list immediately (`CombatSimulator.kt:81-83,122`). Its name suggests "chance per minute
that an enemy shows up, otherwise the player idles", which would make quiet dungeons slower. Options: drop it (and say so in the
validator and docs), keep it as inert data for mods, or give it that meaning (a behaviour change, so a new proposal).

## Documents to update once these are decided

`docs/sdk/sessions-and-time.md`, `docs/sdk/state-model.md`, `docs/sdk/engine-api.md`, `docs/sdk/todo/phase-3-core-state.md`, the SDK
`core/modifiers`, `core/modifier-activation`, `core/currencies`, `core/sockets-and-sigils` proposals and the glossary Ironman entry. Each
proposal lists its own set under *Open questions*.

## Navigation

- Up: [SDK ToDo](todo.md)
