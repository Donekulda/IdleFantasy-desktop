# Sessions and time

The heart of the game loop: how an activity runs, how offline progress works and how the SDK handles real time.

> Status: draft. Rule details belong in [domains/sessions](../domains/sessions/index.toml); this document fixes
> the SDK mechanics.

## Android model (what we keep)

1. The player starts an activity (mine iron ore, run a dungeon, fight a boss, craft, ...).
2. The whole session is **simulated immediately**: 60 minute-frames of XP, items, kills, damage, food used.
3. The frames are stored with `started_at` and `ends_at` (nominally +1 h, shortened by Agility via
   `sessionDurationMs`). Nothing is applied to the player yet.
4. When `now >= ends_at` the session is *completed* (an alarm on Android, a watchdog `completeOverdueSessions`
   as a fallback because Doze can delay alarms by hours).
5. On **collect**, the stored frames are settled into the player state (XP with boosts, loot, food/ammo/rune
   deductions, quest progress, pets, achievements) and the session row is deleted.
6. Further actions may be queued (3 by default, more with the Queue Master building and Monument; Elder Isle
   stays at 3); when a session completes the next one is simulated and started, with
   any overdue time fed in as *backdated* offline catch-up (`backdateMs`).
7. Hired workers run a second/third session slot in parallel with an efficiency multiplier.

This is the core of the game and it is already a good fit for a library: it is deterministic given a seed, it needs
no per-frame processing and it makes offline progress free. The SDK keeps it unchanged in behaviour.

## SDK model

```rust
pub struct SessionPlan {
    pub id: SessionId,
    pub realm: Realm,                       // Mainland | ElderIsle
    pub owner: Owner,                       // Player | Worker { slot, efficiency }
    pub kind: ActivityKind,                 // enum, replaces skillName "combat"/"boss"/"tower"/...
    pub activity: ActivityId,               // "iron_ore", "dark_cave", boss key, tower floor, ...
    pub started_at: Timestamp,
    pub ends_at: Timestamp,                 // nominal end
    pub status: SessionStatus,              // Running | Completed | Collected
    pub frames: Vec<Frame>,                 // len == duration in minutes (60, or boss duration)
    pub context: SessionContext,            // seed, sim_version, level_at_start, catalyst, consumed materials,
                                            // gear_at_start, heirloom mirror targets, clock anchor
}
```

Differences from `SkillSession` + `SessionFrame`:

- **`Frame` is an enum payload**, not a 40-field struct where most fields are "Combat only" or "Raids only".
  `Frame { minute, xp_before, xp_after, level_before, level_after, items, payload: GatherFrame | CombatFrame |
  RaidFrame | PetFrame | ... }`. The legacy flat JSON is converted on import ([persistence](persistence.md)).
- **Settlement is a pure function** per kind: `settle(&mut GameState, &Content, &SessionPlan) -> CollectSummary`.
  It replaces `collectGenericSkillSession`, `collectDungeonSession`, `collectBossSession`, `collectTowerSession`,
  `collectMercantileSession`, `collectExpeditionSession` that today sit in `HomeViewModel` and are partly
  duplicated for workers (`collectWorkerSession`) and the Tower screen.
- **Slots are first-class**: `SessionSlot::{Player, Worker(1|2), PetArena}` in `SessionBook` replaces
  `worker_slot` integers and the special-cased pet arena slot.
- The same plan feeds the **live view**: `view().session(slot)` interpolates inside the current frame from
  `now`. The Android combat banner needs `player_hits`, `enemy_hits`, `spawns_after_kills`, ... for this; they
  stay in `CombatFrame` and are only used for presentation, never for rules at collect time except where
  Android already uses them (death, food consumed).

Storage cost: 60 frames per session, several sessions pending, plus worker and queue entries. Frames are compact
in memory (small vectors, interned item IDs) and snapshots may be compressed; if size matters later, a plan can be
stored as `(inputs, seed, sim_version)` and re-simulated, at the cost of requiring content stability. That
optimization is **not** in the first version because Android saves already contain frames.

## `advance()`: the replacement for `tick(dt)`

```text
advance(now):
  for each running session with ends_at <= now (boss/dungeon: death or kill offset, see below):
        mark Completed, emit SessionCompleted
        if slot has queue: pop next, simulate it starting at the previous end time (backdated), emit QueueAdvanced
        repeat until the head session ends after `now` or the queue is empty
  roll resets whose next_reset_at <= now (daily, weekly, guild, seasonal bounty); emit DailyReset, ...
  expire blessings, XP boost, mercenary contracts; refresh farming patches' ready flags
        (decided 2026-12-08: effects in the active set, expired at cycle boundaries; see below)
  return events
```

- It is **idempotent and monotone**: calling it twice with the same clock changes nothing the second time; a
  clock moving backwards never un-completes anything and gives zero time away (decided 2026-12-10, see below).
- It is **cheap when idle**, so a client can call it every frame (`Update`) or only when `next_wakeup()` passes.
- Offline catch-up is just `advance` after a long gap: the queue drains as far as real time allows, exactly like
  `recoverActiveSession` / `completeOverdueSessions` today, without any platform boot hook.
- Early finishes: a boss or dungeon session can end before `ends_at` (kill or death). The SDK exposes
  `SessionPlan::effective_end()` (Android: `bossFightEndMs`, `bossEndAlarmOffsetMs`, `deathAlarmOffsetMs`) and
  `next_wakeup()` accounts for it.

## Game clock and offline settlement (decided 2026-12-08)

Design in the SDK proposal `core/game-clock` (open points decided 2026-12-10); terms in the [SDK glossary](../../sdk/docs/domains/glossary.md).
Once built, this replaces the queue-only offline catch-up described above.

- **Game clock.** Game time is a `u64` count of ticks. `ticks_per_game_second` is a variable (default 10) fixed per save;
  content writes durations in game seconds, minutes or hours, never in ticks. The `Clock` port still supplies wall time; a
  **heartbeat** turns it into ticks at a rate, from an anchor stored in the save. Ticks only move forward, and the game
  clock **always runs**: while the app is open it follows the monotonic clock. Real time is used only for the save stamps
  (the real time of the previous and of the current save), for resets and windows whose category is `real`, and for time
  away at load and at wake-up (phones may pause the monotonic clock in sleep, so a wake-up is treated like a load). A
  real time earlier than the last save gives zero time away and is reported to the SDK `integrity` module.
- **Cycles.** Scheduled work (expiries, charges, resets) happens at cycle boundaries (cycle length a variable, default one
  game minute, aligned with the session frames), so it can be up to one cycle late, never early.
- **No loop.** The heartbeat is a rate, not a timer: `advance` jumps to the next cycle that has work, and `next_wakeup()`
  reports it. A **warp** multiplies the rate, so sessions, effects and charges speed up together; resets only
  when their category is set to `game`. Warp values (cost, multiplier, offline-to-essence rate) start as references to
  `ticks_per_game_second`, to be revisited after currencies and playtesting; there is no maximum duration.
- **Offline settlement** is a game rule, set by a trait on a game-mode sphere (chosen at save creation, or the base
  default). Strategies, built in this order:
  1. `segmented`: the offline span is cut where the active set changes (an effect ends, an event starts), each segment is
     computed in closed form with the rates of its start (expected values of entropy, luck and chaos intervention).
  2. `simulate`: the same segments with a stochastic draw per segment.
  3. `essence`: offline time becomes `time_essence`, spent on warps.
- **The base game stops when the queue runs out** (`continue_last: false`, as Android); modes and mods may continue.
- **Offline efficiency** (every strategy): the authors' variable is the base (default 1.0), the save's own `OfflineEfficiency`
  modifiers raise or lower it, above 1.0 too, never below 0. Order: time away, then the `clock_trust` limit, then the cap,
  then the efficiency, then payout or `time_essence`.
- **Offline cap.** `offline_cap` is an optional content variable, unset by default (no cap, as Android).
- A session uses the effects active at its start, like `level_at_start`.

## Time and resets

- All times are `Timestamp` (UTC epoch milliseconds). The SDK never calls the system clock.
- Daily/weekly/guild/bounty resets happen at a configurable local hour (`daily_reset_hour`, default 6). The SDK
  asks the `Clock` port for the UTC offset and **freezes `next_reset_at` when a set is generated**, as Android does,
  so a timezone change or DST jump cannot cause an early or instant reset. Weekly reset is Monday at the reset hour.
- Calendar-driven content (`SeasonalCalendar`, seasonal events) is computed from the same port; the content
  tables define event windows in month/day terms.
- **Clock kind per category** (decided 2026-12-10): daily quests, guild dailies, weekly quests, the seasonal bounty refresh,
  the bounty refill cooldown, daily limits, purchase limits and event windows each have a content variable `game` or `real`,
  default `real` (Android). Activity (sessions, effects, charges, quest progress) always uses game time. The switch lets the
  authors test whether an idle game should require daily visits. A validation server is a real-time source behind the
  `Clock` port, not a third kind. A changed switch applies at the next refresh.

## Clock trust (ironman)

Android stamps `start_elapsed_ms` (monotonic) and `start_boot_count` on every session and, **for ironman characters
only**, rejects completion when wall-clock progress exceeds monotonic progress plus a tolerance (`hasTrustedClock`).
It fails open if the anchor is missing, the device rebooted, or the monotonic delta is negative.

SDK version: the check moves into `advance`/`Collect`, driven by the `Clock` port's `monotonic()` and `boot_id()`.
Platforms without those (a desktop that cannot supply them) return `None` and the check fails open, which is the
same behaviour as Android on missing data. The duplicated call sites in `HomeViewModel` and `TowerViewModel`
vanish. It is deterrence, not security, and is documented as such.

## Concurrency inside the SDK

Android guards read-modify-write with `playerMutex` and a `watchdogMutex`, and `PlayerMutexCoverageTest` exists to
catch methods that forget the lock. In the SDK `&mut Engine` makes lost updates impossible by construction. A
host that calls the engine from several threads (Android UI + a background service) serializes access with its
own `Mutex` ([bindings](bindings.md)).

## Platform side effects the client owns

The SDK only *reports* when something will happen; the platform decides how to wake up and notify:

| Android mechanism | SDK replacement |
|---|---|
| `AlarmManager` per session, `BootReceiver`, `FarmPatchAlarmReceiver`, `BuffAlarmReceiver` | `next_wakeup()`; the client schedules one alarm/timer and calls `advance()` when it fires |
| `SessionNotificationManager` | `Event::SessionCompleted`, `Event::BlessingExpired`, `Event::WorkerFinished` carry what the text needs |
| `BackupScheduler` | `is_dirty()` + `snapshot()`; the client schedules backups |
| Foreground "session running" banner | `view().session(slot)` |
