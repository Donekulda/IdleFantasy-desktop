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
  return events
```

- It is **idempotent and monotone**: calling it twice with the same clock changes nothing the second time; a
  clock moving backwards never un-completes anything (see clock trust below).
- It is **cheap when idle**, so a client can call it every frame (`Update`) or only when `next_wakeup()` passes.
- Offline catch-up is just `advance` after a long gap: the queue drains as far as real time allows, exactly like
  `recoverActiveSession` / `completeOverdueSessions` today, without any platform boot hook.
- Early finishes: a boss or dungeon session can end before `ends_at` (kill or death). The SDK exposes
  `SessionPlan::effective_end()` (Android: `bossFightEndMs`, `bossEndAlarmOffsetMs`, `deathAlarmOffsetMs`) and
  `next_wakeup()` accounts for it.

## Time and resets

- All times are `Timestamp` (UTC epoch milliseconds). The SDK never calls the system clock.
- Daily/weekly/guild/bounty resets happen at a configurable local hour (`daily_reset_hour`, default 6). The SDK
  asks the `Clock` port for the UTC offset and **freezes `next_reset_at` when a set is generated**, as Android does,
  so a timezone change or DST jump cannot cause an early or instant reset. Weekly reset is Monday at the reset hour.
- Calendar-driven content (`SeasonalCalendar`, seasonal events) is computed from the same port; the content
  tables define event windows in month/day terms.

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
