# Phase 7 - Persistence and Android import

Players can move a character from the Android app.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/persistence/`): save format, migrations, slots, Android export format.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/repository/SaveSlotRepository.kt`, `data/db/AppDatabase.kt`, `BackupScheduler.kt`.
- Android tests to port: `MigrationTest`, `SaveRoundTripTest`, `SaveSlotIntegrationTest`, `SaveSlotSwitchTest`.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Migrations

- [ ] Versioned snapshot header and a migration chain; each migration has a golden before and after file.

## Slots

- [ ] Save slots in the SDK model; storage stays behind an injected port.

## Android import

- [ ] `import_android_export` that maps an Android export to `GameState`, with a warnings list.
- [ ] Ironman signature handling.
- [ ] Legacy prestige migration: grant `LEGACY_POINTS_PER_LEVEL` (3) per legacy prestige level, as Android v1.14.0 does
  (`if-core/src/skills/prestige.rs`; proposal `prestige/prestige-points`).
- [ ] Golden Android export fixtures (real saves, anonymised).

## Robustness

- [ ] Fuzz target for the importer and for content/state loading; no panics on malformed input.
- [ ] Round-trip tests: Android export -> SDK state -> snapshot -> restore.

## Gate

- [ ] Real Android exports import without warnings and the round-trip tests are green.

## Navigation

- Previous: [phase-6-breadth](phase-6-breadth.md)
- Next: [phase-8-bindings-pilot](phase-8-bindings-pilot.md)
