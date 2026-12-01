# SDK / client boundary

API, events and state ownership between the layers.

> Status: draft. Full API sketch: [sdk/engine-api.md](../sdk/engine-api.md).

## Contract in one table

| Direction | Mechanism | Examples |
|---|---|---|
| Client → SDK, intent | `Engine::execute(Command)` | `StartSession`, `Collect`, `Equip`, `Buy`, `Prestige`, `ClaimDaily` |
| Client → SDK, time | `Engine::advance()` (reads the injected `Clock`) | every frame, or when `next_wakeup()` passes |
| SDK → Client, what happened | `Vec<Event>` returned from `execute` / `advance` | `LevelUp`, `SessionCompleted`, `LootGranted`, `DailyReset`, `Notice` |
| SDK → Client, what is true now | `Engine::view()` queries returning read-only DTOs | `SkillView`, `SessionView`, `PreviewView`, `QuestLogView` |
| SDK → Client, persistence | `snapshot()` bytes, `is_dirty()` | client writes the file; SDK never touches disk |
| Client → SDK, environment | `Clock`, `RngSource` ports | wall clock, monotonic clock, UTC offset |

## State ownership

- **The SDK owns all game state** (`GameState`). The client holds no copy that it mutates; it may cache
  *view results* for the current frame.
- **The client owns presentation state**: Bevy `States` (loading, menu, playing), selected tab, scroll positions,
  animation progress, UI preferences (theme, font scale, layout toggles), window settings.
- **Settings that look like game state but are UI** (hide completed quests, collapsible town grid) live in the
  client settings file, not in the save ([sdk/state-model.md](../sdk/state-model.md)).
- Mutating `GameState` from outside the engine is impossible by API design (mutators are crate-private), so every
  state change is a `Command` or time passing, and always emits its events.

## Rules for the client

1. Send a command for every player action; do not pre-apply the result locally. Optimistic UI is limited to
   animations.
2. Treat `CommandError` as data to display (`NotEnoughCoins { need, have }`), not as exceptions.
3. Enable/disable controls from views (`activity.locked: Option<LockReason>`), never by re-checking levels.
4. Show text by resolving `Text`/`TextKey`; never build game sentences from raw numbers in code.
5. React to events; do not poll state to detect changes.
6. Save when `is_dirty()` (debounced) and on exit; load through `Engine::load` and then call `advance()`.

## Rules for the SDK

1. No engine, UI, audio, filesystem, network or system-time dependency, and no global state.
2. Anything the client needs to display is exposed as a view or event field, so the client never recomputes it.
3. Public types are plain data (`Clone`, `serde`), so they cross FFI unchanged.
4. Breaking API changes bump the SDK version and are called out in the SDK changelog; the client pins the submodule
   commit ([ADR 0001](decisions/0001-sdk-as-submodule.md)).

## Per-domain split

Each domain doc pair states its half of the contract: `domains/<name>/rules.md` (SDK: formulas, data, commands,
events) and `domains/<name>/client.md` (screens and which views/events they use).
