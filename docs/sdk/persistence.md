# Persistence

Snapshot format, versioning, save slots and compatibility with Android saves.

> Status: draft. Domain-level description: [domains/persistence](../domains/persistence/index.toml).

## Android baseline

- **Live state** is a Room (SQLite) DB at schema version 9 with explicit migrations; JSON blobs in text columns.
- **Export/import** (`PlayerExport`): a JSON file with the player columns as JSON *strings*, `questProgress`,
  `farmingPatches`, `sessions` (`SkillSessionExport`: frames as a JSON string), `exported_at`, and an HMAC `sig`
  that matters only for ironman characters (an edited ironman save imports but loses ironman).
- **Save slots**: up to `MAX_SLOTS` characters. The live DB holds only the active one; inactive slots are stored as
  export files under `filesDir/save_slots/` with a lightweight `SaveSlotMeta` (flags, levels, coins,
  `last_played_at`) for the picker. Switching = snapshot out, import in, re-register alarms.
- **Backups** are scheduled by `BackupScheduler`.
- Import of an *unfinished* session keeps absolute end times for slot switches but freezes remaining time for
  manual file imports.

## SDK design

### Snapshot

`Engine::snapshot()` / `Engine::load()` use one self-contained, versioned document:

```text
Snapshot {
  format: "idlefantasy-save",
  version: u32,                 // SaveVersion; bumped on every schema change
  content_version: u32,
  sim_version: u32,             // simulation algorithm generation for stored plans
  saved_at: Timestamp,
  state: GameState,             // everything, including sessions with frames
  sig: Option<Sig>,             // ironman integrity, same deterrence level as Android
}
```

- Encoding: `serde` JSON for the portable/exported form (human-diffable, matches Android's choice) and a
  compact binary form (`postcard`/`bincode`, optionally zstd) for the live save. Both are lossless views of the
  same type; exporting is `format = Json`. Size is dominated by session frames, so compression is optional.
- The engine never touches the disk. A client calls `snapshot()` when `is_dirty()` is true (debounced), and
  writes atomically (temp file + rename on desktop; a Room row or file on Android).

### Versioning and migration

- `SaveVersion` increases monotonically; `if-save` holds a chain `migrate_N_to_N+1(raw: Value) -> Value` operating
  on `serde_json::Value`, so old shapes never need their Rust types kept around. Each migration has a fixture
  test (old file → expected new file), the equivalent of Android's `MIGRATION_x_y` objects and
  `SaveRoundTripTest`.
- One-shot data migrations that Android runs in repositories (`migrateHpKey`, `migrateLegacyPrestigePointsIfNeeded`,
  `migratePetsFromInventory`, `migrateSeenItems`) become snapshot migrations, not startup side effects.
- A save newer than the SDK refuses to load (`LoadError::TooNew`) rather than guessing.
- Content changes (a renamed item) are handled by a keyed `content_migrations` table applied on load.

### Android compatibility

`if-save::android` provides:

```rust
pub fn import_android_export(json: &str) -> Result<ImportedSave, ImportError>;   // PlayerExport (+ sessions)
pub fn export_android(state: &GameState) -> Result<String, ExportError>;         // optional, for round-trip back to Android
pub struct ImportedSave { pub state: GameState, pub ui_prefs: LegacyUiPrefs, pub warnings: Vec<ImportWarning> }
```

- It parses the nested-JSON-string layout (`skillLevels`, `skillXp`, `inventory`, `equipped`, `flags`, `pets`),
  maps `PlayerFlags` onto the SDK sub-states, converts the flat `SessionFrame` JSON into `Frame` enums, and
  returns UI-only flags separately so the client can keep the player's theme and font scale.
- Unknown flags are kept in `ImportedSave.warnings` (never silently dropped) so we notice Android features the
  SDK does not model yet.
- Verification is by **round-trip fixtures**: real exports from the Android test-suite (`SaveRoundTripTest`) and
  the app are checked in under `sdk/tests/fixtures/android/` and must import without warnings once the relevant
  domain is implemented.
- Export back to Android is *best effort and optional*; it is only needed if both apps stay in use side by side.
  Android remains able to read its own format, so the dependency direction is Rust ← Android, not both ways, until
  Android adopts the SDK ([roadmap](roadmap.md)).
- Ironman `sig`: Android signs with an HMAC key shipped in an open-source app, i.e. deterrence only. The SDK
  verifies the Android signature on import to preserve ironman status, and signs its own snapshots with the same
  scheme; the key is a constant and the limitation is documented rather than hidden. Decided 2026-12-10 (SDK ADR 0010):
  every check that judges a save lives in the `integrity` module of `if-core` (signature, verdict `Verified | Unverified |
  Tampered`, demotion, clock checks), called by every ingress (native load, Android import, later server sync). A save that
  cannot be verified imports, but without ironman, and with a notice.

### Save slots

`SlotManager` lives in `if-save` and works on opaque snapshot bytes plus a `SlotMeta` (character name, appearance
keys, levels summary, coins, `last_played_at`, ironman) so a picker never deserializes full saves. The client
supplies a `SlotStore` implementation (directory on desktop, app files dir on Android):

```rust
pub trait SlotStore { fn list(&self) -> Vec<SlotMeta>; fn read(&self, slot: u8) -> Result<Vec<u8>, _>; fn write(&mut self, slot: u8, bytes: &[u8], meta: &SlotMeta) -> Result<(), _>; fn delete(&mut self, slot: u8) -> Result<(), _>; }
```

Because the SDK engine has no background activity, an inactive slot simply stays frozen in its snapshot and
`advance()` catches it up from the stored absolute times on load. This matches Android ("incomplete sessions keep
their absolute end times, they finish in real time while the character is inactive").

### What is **not** in the snapshot

UI preferences and custom themes (client settings file), `global_state` keys that are purely UX
(`onboarding_complete`; the daily-dig keys `hole_depth` / `last_dig_time` move into `Stats` if they affect rewards), the active
slot pointer (client), and alarms (derived from `next_wakeup()`).
