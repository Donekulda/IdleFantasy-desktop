# Decisions before Phase 3

The questions the authors had to decide from the three Phase 3 design proposals, and the answers, from the grilling sessions of
2026-12-07 to 2026-12-10. Each entry gives the question and the decision. Detail lives in the SDK proposals.

> Status: decided (2026-12-10). Proposals live in the SDK repo under `docs/proposals/core/` (branch `docs/phase-3-decisions`):
> `spheres-and-effects.md`, `game-clock.md`, `entropy.md` and the new `luck.md`; ADRs 0007-0010; content naming in
> `docs/design/content-naming.md`. Terms are in the SDK glossary (`docs/domains/glossary.md`). Part of the [SDK ToDo](todo.md).

## Spheres and effects (`core/spheres-and-effects`)

- **S1. Elder Isle rule:** option A (faithful), written as data. The `elder_isle` realm carries a **deny** (the only term; "forbid" is
  not used) with a wildcard over modifier sources: keys are sources, `"*"` means every item of the source, `except` lists ids, `kinds`
  narrows to modifier kinds. The list copies Android: 2x and post-prestige boosts, blessings (overridable), the Goose pet, pet boost and
  drops, capes and heirlooms, prestige xp / yield / flow, tool efficiency and gem chance, mainland agility, floor and town duration, the
  mainland quest hooks. Gear, the prestige combat bonus and combat pets keep applying (to verify against Android with the content).
- **S2. Blessing limit:** a variable, default 1. At the limit a different blessing is **refused**; the refusal lists the active ones, a
  client hook may ask the player, and the apply sent again with `replace: <id>` removes exactly that one. Automatic sources never
  replace; the same blessing still extends. `group_conflict` is dropped.
- **S3. Allow rules stay.** An allow is needed when someone other than the deny's author adds an exception (event over realm, item or
  quest reward, mod, allow-list challenge mode). A deny is final unless `overridable: true`; an allow lifts only overridable denies.
  Ironman denies are final.
- **S4. Pouch lock until settlement**, potions removed at settlement; the lock is an engine reason. Confirmed.
- **S5. Save integrity:** a module `integrity` in `if-core` (SDK ADR 0010) holds the signature check, the verdict
  (`Verified | Unverified | Tampered`), the demotion and the clock checks; every ingress calls it. An unverifiable save imports without
  Ironman, with a notice. `import_android_export` keeps its name (it does not exist in code yet). A module, not a crate, until it
  needs its own dependencies.
- **S6. `auto_use` interim** (potions at the start in pouch order until combat-state leaves exist): accepted.
- **S7. Proposed additions:** all kept except `group_conflict`; the ranks of the `Sphere` and `Effect` modifier sources stay
  provisional until `core/modifiers` settles them.
- **S8. Ironman = Android**, in full. The glossary states the principle ("everything bought or granted rather than earned").

## Game clock and offline settlement (`core/game-clock`)

- **G1. `continue_last`** defaults to false: the base game stops when the queue runs out.
- **G2. Offline cap and efficiency:** `offline_cap` optional, unset. `offline_efficiency` is a base variable that the save's modifiers
  raise or lower (above 100% too, never below 0); it applies to every strategy and to the `time_essence` credit. Order: time away ->
  `clock_trust` -> cap -> efficiency -> payout or essence.
- **G3. Clock kind per category:** daily quests, guild dailies, weekly quests, seasonal bounty refresh, bounty refill cooldown, daily
  limits, purchase limits and event windows each have a variable `game` or `real`, default `real`, so the authors can test which mix an
  idle game needs. A validation server is a real-time source behind the `Clock` port. A switch applies at the next refresh.
- **G4. Warp values** (cost per game second, multiplier, offline-to-essence rate) start as `{ "var": "ticks_per_game_second" }`:
  starting values, revisited after currencies and playtesting. No maximum duration.
- **G5. One-minute cycle:** accepted.
- **G6. Proposed additions:** all kept. The game clock always runs (monotonic while the app is open); the save stores the real time of the
  previous and current save; a negative time away is zero and goes to `integrity`; a wake-up is handled like a load. `clock_trust` kept.
  Decided 2026-12-11: `clock_trust` is a switchable anti-cheat check (`anticheat_enabled`, `clock_trust_enabled`) for
  every game mode. Still open: the rule for a clock set far forwards.

## Entropy, chances and luck (`core/entropy`, `core/luck`)

- **E1.** Exact 0 and 1.0 chances and weight 0 are exempt from entropy, by rule.
- **E2.** The rounding roll is exempt. A luck-driven bonus or loss on random loot is a separate roll (`core/luck`).
- **E3.** "Luck intervention" is renamed **chaos intervention** and stays neutral. Spawn tables set it per table (`off` or `max_extra`);
  an extra outcome is a **reinforcement** (fights next); an ambush needs multi-enemy combat and comes later. Chaos and luck
  reinforcements share one cap.
- **E4.** `curves.json` gains the `quadratic` form.
- **E5.** Closed-form settlement uses expected values of entropy, luck and chaos intervention.
- **E6.** Day seeds are per save, from a world seed the host may supply (with the day boundary) for a future server; the SDK does no
  networking. Generated sets stay until their reset.
- **E7.** Imported pet battles show their stored frames only (`replay: frames_only`).
- **E8.** Seeded streams (master seed, `fork`, per session and per day, `stream_counter`): kept.
- **E9.** `encounter_rate` is **removed** (no code reads it; it confuses). Todo in [Phase 3](todo/phase-3-core-state.md).

### Luck (new proposal `core/luck`)

- Luck and anti-luck belong to entities (the player, enemies; summed from gear, religion, blessings, effects, spheres) and territories
  (dungeons, the tower, blessed areas). Territory modifiers name their target (itself, the player, enemies) and may have a condition.
- Rolls compare two sides: spawn and reinforcements territory vs player; hit and crit attacker vs defender; drops player vs enemy;
  gathering player vs place. `net = first - second`, each side and the net clamped by the variable `luck_max`.
- `effective = net x antiluck_base ^ anti_luck` (base in [0, 1], anti-luck of both sides adds up, applied once).
- A chance: `p' = p x (1 + effective / luck_max x strength)` per roll type, sign by whom the roll favours, 0 and 1.0 fixed, entropy first.
- Random loot: after rounding, a luck roll adds or removes a share (up to all); never guaranteed drops, quest rewards or crafts.
- Critical hits: `base x crit_multiplier + base x r x antiluck_factor`, `r` ranged by `|net|`; `crit_floor` is a bool (both designs are
  valid; may be fixed to one later).
- Switches: Cargo feature `luck` and a runtime variable; luck 0 draws no random numbers. Phase 3 only reserves the kinds and `favours`.

## Content conventions

- **Naming** (SDK `docs/design/content-naming.md`): `snake_case` ids, keys and enum values; lists plural, single values singular; unit
  and boolean suffixes; code names equal glossary terms.
- **References:** variables may reference variables (no arithmetic, cycles rejected); ids are plain strings typed by their field,
  `table:key` where a field can name several kinds.

## Questions asked and answers

| # | Question | Answer (date) |
|---|---|---|
| 1 | Blessing conflict (S2) | Limit is a variable, default 1 (2026-12-09); refuse at the limit, replace only by explicit choice (2026-12-10) |
| 2 | Elder Isle rule (S1) | Data in the realm, wildcard deny over sources with `except` and `kinds` (2026-12-09/10) |
| 3 | Proposed additions (S7, G6) | `clock_trust` kept (2026-12-09); all others kept except `group_conflict` (2026-12-10) |
| 4 | Game clock (G1-G5) | See above (2026-12-10) |
| 6 | `encounter_rate` (E9) | Removed (2026-12-10) |
| Q1 | "forbid" or "deny" | Deny |
| Q2 | Wildcard range | Keys are sources, `"*"` all items, `except`, `kinds`; no tags |
| Q3 | Block or replace | Refuse, client hook, `replace: <id>` |
| Q4 | Allow rules | Kept; allow lifts only `overridable` denies |
| Q5-Q9, Q11, Q12, Q16 | Pouch lock, integrity, `auto_use`, Ironman, continue, cycle, exempt 0/1, pet replays | As recommended |
| Q10 | Resets and events | Clock kind per category, default real |
| Q13 | Rounding roll | Exempt; luck loot roll separate |
| Q14 | Spawn tables and enemy luck | Reinforcement per table; luck by entity in `core/luck` |
| Q15 | Day seeds | Per save, host may supply the world seed |
| Q17 | `encounter_rate` | Remove |
| Q18 | Offline efficiency | Base variable, per-save modifiable; cap unset |
| Q19-Q27 | Luck | See *Luck* |
| Q28 | Isle deny list | Copy Android |
| Q29 | Additions | Keep all but `group_conflict` |
| Q30 | Clock set backwards | Game clock always runs; save stamps; zero time away |
| Q31, Q32 | Streams, `quadratic` | Keep |
| Q33 | Warp values | Reference `ticks_per_game_second`, revisit later, no max duration |
| Q34, Q35 | Naming, references | See *Content conventions* |

## Documents updated

SDK (branch `docs/phase-3-decisions`): glossary, the three proposals, `core/luck`, `core/modifier-activation`, ADRs 0007-0010,
`docs/design/content-naming.md`. Desktop: `sessions-and-time.md`, `state-model.md`, `engine-api.md`, `persistence.md`,
`todo/phase-3-core-state.md`. Still to update with their own work: `core/modifiers`, `core/currencies`, `core/sockets-and-sigils`
(listed in each proposal's *Open questions*).

## Navigation

- Up: [SDK ToDo](todo.md)
