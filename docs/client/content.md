# Content and mods

> Status: implemented for the skills screen; the rest of the UI is still mocked.

The client loads the game content through the SDK (`sdk::Content`, ADR 0002 in the SDK repository) when the
app starts (`src/content.rs`, `ContentPlugin`):

1. The SDK base layer (embedded in the binary) is always first.
2. Mods follow, in the order of `mods/load_order.txt`: one mod directory name per line; blank lines and
   `# comments` are skipped. Directories that are not listed are not loaded. The later layer wins.
3. The merged content is validated; the result (layers, error and warning counts) goes to the log, the event
   log and the status bar (`content v1 base+my_mod`).

The mods directory is `mods/` in the working directory, or the path in `IDLE_FANTASY_MODS`. It is player data
and is not committed (`.gitignore`).

A mod is a directory laid out like `sdk/content`, usually partial: a file it does not have changes nothing.
The SDK rules apply: a later layer replaces whole entries, `null` removes one, an unknown `.json` file is an
error, and `layer.json` may give the mod a `name`, a `version` and `ignore` patterns (`.*`, `_*` and
`layer.json` are always ignored). The client reads the files (the SDK does no IO) through `ModDir`, its own
`ContentSource`.

If the mod set fails to load (invalid JSON, an unknown file, the same name twice, ...), the client logs the
error with the mod's name, drops all mods and starts with the base alone; the event log says `Mods disabled`.

## Example

```text
mods/
  load_order.txt        harder_mining
  harder_mining/
    layer.json          { "name": "harder_mining", "version": "0.1.0" }
    ores.json           { "iron_ore": { ..., "requires": { "skill_level": { "skill": "fishing", "level": 99 } } },
                          "coal": null }
```

## What the UI uses

- Skills screen: the Mining, Woodcutting and Fishing activities are the SDK `ores`, `trees` and `fish`
  tables. Since the SDK defines no display order, the client sorts them by level, then by name.
- Locks: each activity's `requires` is evaluated against the player through the SDK `RequirementState`
  trait; a locked activity shows its unmet conditions (`Needs Fishing 99`). Until the engine exists, the
  player state is the mock's (`PlayerLevels` in `src/ui/mock.rs`).
- XP per hour takes the content's `time_per_*` as seconds per action; the unit is not defined yet.
- Names are the content's `display_name` until the SDK text tables (`if-text`) exist.
