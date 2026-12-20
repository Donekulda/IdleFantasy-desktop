# Phase 5 - Engine vertical slice

The first playable loop (mining), driven by the desktop client.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/sessions/`): session lifecycle, offline catch-up, clock trust, snapshot v1.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/repository/SessionRepository.kt`, `QueuedSessionStarter.kt`, `data/model/SkillSession.kt`.
- Design docs: [sessions and time](../sessions-and-time.md), [persistence](../persistence.md), [game loop](../../architecture/game-loop.md).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Engine

- [ ] `Engine` with command, event and view types per the [engine API](../engine-api.md).
- [ ] Commands `StartSession`, `Collect`; `advance(now)` completing sessions from wall-clock time.
- [ ] Mining end to end, then one dungeon.

## Time

- [ ] Offline catch-up and daily/weekly reset handling.
- [ ] Scenario tests with `FakeClock`: offline 10 h, clock moved backwards, DST jump, timezone change before a daily reset.
- [ ] Port `SessionClockTrustTest` and `OfflineCatchUpMutexTest` (ironman clock trust).

## Integrity

- [ ] Route the save-integrity signal into the load verdict: `integrity::clock_signal` and `Verdict` exist, but nothing
  calls them, and no rule says how a signal changes the verdict or reaches the player (SDK ADR 0010, which planned the
  backward-clock routing for Phase 3).

## Snapshot v1

- [ ] Serialize and restore `GameState` plus active session; decide the binary format and compression (open question 4).
- [ ] Property tests: snapshot round-trips; `advance` is idempotent and monotone.

## Desktop client

- [ ] Wire menu -> Play -> start mining -> collect in the Bevy client; engine runs in the client, rendering reads views only.
- [ ] Save on exit, load on start; test with a headless Bevy app for the glue only.

## Gate

- [ ] The desktop client completes a mining session, collecting levels the skill, and the state survives a restart.

## Navigation

- Previous: [phase-4-simulators](phase-4-simulators.md)
- Next: [phase-6-breadth](phase-6-breadth.md)
