# Architecture overview

SDK and client layers and the rule "no game rules in `src/`".

> Status: draft. Internal SDK design: [sdk/overview.md](../sdk/overview.md).

## Layers

```text
┌──────────────────────────────┐   ┌──────────────────────────────┐
│ Desktop client  (src/, Bevy) │   │ Android app (Kotlin, Compose) │   ← presentation only
│ window · UI · input · audio  │   │ UI · alarms · notifications   │
└──────────────┬───────────────┘   └──────────────┬───────────────┘
               │ direct Rust calls                 │ UniFFI (Kotlin bindings)
┌──────────────▼───────────────────────────────────▼───────────────┐
│ SDK  (sdk/ submodule, Rust)                                       │   ← all game logic
│ Engine · rules · simulators · content · text · save format        │
└──────────────────────────────────────────────────────────────────┘
```

| Layer | Owns | Must not |
|---|---|---|
| **SDK** | Rules, formulas, simulation, game state, content data, text tables, save format and migrations, offline catch-up, resets | Touch a window, GPU, audio device, disk, system clock, notifications, or any engine type |
| **Client** | Rendering, layout, input, audio, animations, UI preferences, platform scheduling (timers, alarms, notifications), where and when to write the save file | Compute XP, loot, damage, prices, unlock conditions, quest progress, reset times, or any value shown to the player that the SDK can provide |

The Android app is the **reference implementation** of the rules (`inspiration/android`) and a future consumer of
the same SDK; the desktop client is the first consumer.

## The rule, made testable

"No game rules in `src/`" is reviewed with three questions:

1. Does this code decide an *outcome* (a number, a yes/no, a reward)? It belongs in the SDK.
2. Could a second client need the same answer? It belongs in the SDK.
3. Does it only decide *how something looks, sounds, or when the platform wakes up*? It belongs in the client.

Typical client-side code that is allowed to look like logic: easing and animation timelines, formatting
numbers and durations, mapping `TextKey` to a localized string, mapping SDK `Event`s to sound cues, menu state.

## Where things live

| Concern | Document |
|---|---|
| Commands, events, views, ports | [SDK / client boundary](sdk-client-boundary.md), [sdk/engine-api.md](../sdk/engine-api.md) |
| Frame loop, offline progress, wake-ups | [Game loop](game-loop.md), [sdk/sessions-and-time.md](../sdk/sessions-and-time.md) |
| Crates and modules | [sdk/crate-layout.md](../sdk/crate-layout.md) |
| Saves | [sdk/persistence.md](../sdk/persistence.md) |
| Bindings for Android | [sdk/bindings.md](../sdk/bindings.md) |
| Bevy states, UI, audio, assets | [client/](../client/index.toml) |
| Why a submodule, why Bevy, why UniFFI | [decisions/](decisions/index.toml) |
