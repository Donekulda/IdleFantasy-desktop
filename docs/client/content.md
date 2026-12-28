# Content and mods

> Status: implemented for the skills screen; the rest of the UI is still mocked.

The client loads the game content through the SDK (`sdk::Content`, ADRs 0002 and 0011 in the SDK repository) when the
app starts (`src/content.rs`, `ContentPlugin`):

1. The SDK base pack (`example`, embedded in the binary) is always first.
2. Mods follow, in the order of `mods/load_order.txt`: one mod directory name per line; blank lines and
   `# comments` are skipped. Directories that are not listed are not loaded. The later pack wins.
3. The merged content is validated; the result (packs, error and warning counts) goes to the log, the event
   log and the status bar (`content v1.0.0 example+my_mod`; the version is the base pack's).

The mods directory is `mods/` in the working directory, or the path in `IDLE_FANTASY_MODS`. It is player data
and is not committed (`.gitignore`).

A mod is a content pack (ADR 0011 in the SDK): a folder whose `content.index.toml` gives its `id` (equal to
the folder name), `name`, `version`, `kind = "mod"` and `format`. Its data lives in `data/<namespace>/<table>/*.json`.
Entries in `data/<mod id>/` are the mod's own (`my_mod:key`); entries in the base's folder (`data/example/`)
override the base, and a bare key there is the base's id. The SDK rules apply: a later pack replaces whole
entries, `null` removes one, an unknown file is an error, and the index may add `ignore` patterns and
`replace_paths`. The client reads the files (the SDK does no IO) through `ModDir`, its own `ContentSource`.

If the mod set fails to load (invalid JSON, an unknown file, the same name twice, ...), the client logs the
error with the mod's name, drops all mods and starts with the base alone; the event log says `Mods disabled`.

## Example

```text
mods/
  load_order.txt        harder_mining
  harder_mining/
    content.index.toml  id = "harder_mining"  name = "Harder mining"  version = "0.1.0"
                        kind = "mod"  format = { min = 1, max = 1 }
    data/example/ores/ores.json
                        { "iron_ore": { ..., "requires": { "skill_level": { "skill": "fishing", "level": 99 } } },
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
