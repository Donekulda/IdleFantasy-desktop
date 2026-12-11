# Active set content

The spheres, effects and pouch data on top of the active set code, which is part of
[Phase 3](phase-3-core-state.md). Like the other content, it is filled in separately from the code that reads it.

> Status: draft. Part of the [SDK ToDo](../todo.md).

## Inputs

- Proposal `sdk/docs/proposals/core/spheres-and-effects.md` and SDK ADR 0007.
- Rules in force: `sdk/docs/domains/state/rules.md`.

## Effects

- [ ] Move the blessings into `effects.json` (group `blessing`), from `blessings.json`.
- [ ] XP and skill boosts as effects, replacing the expiry fields of Android.
- [ ] Effect requirements.
- [ ] Upgrade chains (an effect that replaces its weaker form).

## Spheres

- [ ] The `ironman` game mode.
- [ ] Calendar windows for event spheres.
- [ ] Elder Isle: check the deny list against Android; capes and heirlooms are only approximated by source and kind.

## Pouch

- [ ] The pouch as an equipped container item that gives the slots (`pouch_slots` is the stand-in).
- [ ] `fail_chance`.

## Tests

- [ ] Every shipped effect and sphere passes validation and has a test of what it changes.

## Navigation

- Up: [SDK ToDo](../todo.md)
