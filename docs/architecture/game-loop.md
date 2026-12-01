# Game loop

Flow: Bevy `Update` → `engine.advance()` → events → UI.

> Status: draft. Mechanics: [sdk/sessions-and-time.md](../sdk/sessions-and-time.md).

## Not a tick loop

The first README sketch used `sdk::tick(dt)`. The Android reference does not work that way: an activity is a
**pre-simulated session** (60 minute-frames computed when it starts) that finishes at a wall-clock time, even if
the app was closed. A `dt`-based tick would break offline progress and require the app to be running. The SDK
therefore advances by **wall-clock time**, through `Engine::advance()`, which reads the injected `Clock`.

## Frame flow (desktop)

```text
startup:  load save bytes ─► Engine::load(content, snapshot, ports) ─► advance()   (offline catch-up happens here)
                                                              │
every Bevy frame (First/Update):                              ▼
  1. input systems     ─► Command events
  2. apply_commands    ─► engine.execute(cmd) ─► Outcome { events, summary }       (SDK mutates state)
  3. advance_engine    ─► engine.advance()   ─► events                             (cheap when nothing is due)
  4. events            ─► Bevy Events: audio cues, toasts, screen refresh requests
  5. UI systems        ─► engine.view().… ─► widgets                               (read-only)
  6. persistence       ─► if engine.is_dirty() (debounced) { write engine.snapshot() }
on exit:  write snapshot
```

`advance()` is idempotent and cheap when idle, so calling it every frame is fine; a client may instead wait for
`next_wakeup()`.

## Live session view

A running session already contains its 60 frames. The client shows progress by asking
`view().session(slot)`, which maps `now` onto the current frame (and, in combat, onto the per-tick hit lists) so the
UI animates a fight that was decided at start time. No SDK code runs "per frame" for this; it is a pure lookup.

## Offline progress

There is no special offline path. After a restart, `load` + `advance()` completes every session whose end time has
passed, starts queued actions with backdated start times, rolls any resets that were missed, and expires timed
effects. The player then sees `SessionCompleted` events and a **Collect** button; `Collect` settles the stored
frames into the character and returns a `CollectSummary`.

## Wake-ups when the app is closed

The desktop client has no background process, so nothing happens while it is closed and `advance()` catches up on
the next launch. Platforms with background capability (Android) schedule a single timer at `next_wakeup()` and call
`advance()` when it fires, then raise a notification from the returned events.

## Frame budget

The only non-trivial work is simulating a session at start (tens of µs to a few ms) and settling one at collect.
Both are synchronous and short; the client calls them from the main thread. A fully drained offline queue is
bounded by the queue size, so the worst case on load is a handful of simulations. If profiling ever disagrees, the
client can move the engine to a worker thread behind a channel without changing the SDK.
