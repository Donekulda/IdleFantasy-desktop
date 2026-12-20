# Maintenance and cross-cutting work

Work that belongs to no single phase: defects found while simplifying, tooling and documentation structure.

> Status: draft. Part of the [SDK ToDo](../todo.md). Found by the first whole-SDK simplification pass (December 2026,
> [process](../../../sdk/docs/process/simplification.md)).

## Defects (each on its own `fix/` branch)

- [ ] Sphere travel requirements are never validated: `gates.rs` lists every `requires` field by hand and misses
  `SphereActivation::Travel { requires }`, which `content/spheres.json` uses and `ActiveSet` evaluates. Branch
  `fix/validate-sphere-travel`.
- [ ] A skill-scoped `tool_efficiency` modifier with `op: add` never applies: `gear_modifiers` drops every skill-scoped
  entry for the working skill, and `tool_modifiers` keeps only `mul` ones. The validator accepts `add`. Branch
  `fix/tool-efficiency-add-op`.
- [ ] Duplicate ids within one pack: table files reject an id defined twice in one pack, but variables and curves only
  check within one define file, so two define files of one pack can define the same variable and the later one wins.
  `Content::load` documents "within one pack an id may appear once per table".
- [ ] A policy selector's `table` is a free string that is never checked, so a typo loads and the rule never matches.
  Decide whether policy tables are `Table` names (a test uses `"shops"`, which is not one) and validate them.

## Design decisions

- [ ] Loading does not enforce validation: `Content::load` never runs `validate`, while `if-core` assumes validated
  content (for example `blessing_limit = 1.5` acts as 2). Options: validate inside `load`, or a checked-content type
  that `if-core` requires. Brainstorm before building.

## Documentation

- [ ] One home for the SDK design docs. `docs/sdk/*.md` here and `sdk/docs/design/*.md` overlap: five SDK files are
  stubs whose content lives here, and `content-and-text.md` and `crate-layout.md` exist in both and have drifted.
  Make `sdk/docs` canonical. Options, to decide after checks:
  - symlinks from `docs/sdk/` into `sdk/docs/`: check `core.symlinks` on Windows, CI checkouts and a symlink into a
    submodule that is not checked out yet, and the docs `index.toml` checker;
  - **(recommended)** link stubs: `docs/sdk/` keeps an `index.toml` and short files that link into `sdk/docs/`;
  - a generated copy with a CI check that fails on drift.
  Moving this task tracker into `sdk/docs/` belongs to the same task.

## Tooling

- [ ] Run `cargo-semver-checks` in SDK CI once the SDK publishes releases, so a removed or changed public item is flagged.
- [ ] Optionally, a GitHub Action that opens a pull request bumping the `sdk` submodule pointer after SDK merges.

## Content

- [ ] First base equipment sets for testing: a proposal first, then branch `content/base-equipment-sets`. Membership
  from the Android ownership groups (Coastal armour, Dwarven tools, optionally Elder), placeholder bonuses, in a
  test-content layer behind a `test-content` cargo feature; tests replace `the_shipped_content_has_no_sets_yet`.

## Navigation

- Back to the [SDK ToDo](../todo.md)
