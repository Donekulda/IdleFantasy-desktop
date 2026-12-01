# Bindings

How the same SDK is consumed by the Bevy desktop client and by the original Android app.

> Status: draft. Tooling choice is recorded in [ADR 0003](../architecture/decisions/0003-uniffi-bindings.md).

## Hosts

| Host | Language | Linkage | Binding |
|---|---|---|---|
| Desktop client (this repo, `src/`) | Rust | `sdk = { path = "sdk" }` rlib | none: direct calls |
| Android app (`IdleFantasy-android`) | Kotlin | `libif_ffi.so` per ABI (`arm64-v8a`, `armeabi-v7a`, `x86_64`) | UniFFI-generated Kotlin |
| Future: CLI/test harness, web | Rust / wasm | rlib / `wasm32` | none / `wasm-bindgen` later |

## Desktop (Bevy)

- `Engine` lives in a Bevy `Resource` (`Res<SdkEngine>`); one system calls `engine.advance()` each frame (or when
  `next_wakeup()` passes) and writes the returned events into Bevy `Event`s. UI systems read `engine.view()` and
  send commands as Bevy events that a single "apply commands" system forwards to `engine.execute`.
- The client implements `Clock` with `std::time::SystemTime` (and `Instant` for `monotonic()`), supplies a
  `UtcOffset` from the OS, and persists snapshots on `is_dirty()`.
- Flow details: [game loop](../architecture/game-loop.md) and [SDK/client boundary](../architecture/sdk-client-boundary.md).

## Android (UniFFI)

The SDK is exposed to Kotlin through `if-ffi`, a `cdylib` crate using [UniFFI](https://mozilla.github.io/uniffi-rs/)
proc-macros. Reasons: first-class Kotlin output (records, enums with data, sealed hierarchies, callback interfaces,
`suspend`-free simple objects), Gradle/cargo-ndk integration, and the same crate can later emit Swift.

### FFI surface rules

1. **Coarse-grained.** The interface is `Engine` + a handful of DTOs, not hundreds of domain objects. A screen
   fetches one `view` record per refresh, not 40 getters.
2. **Data crosses, objects do not.** `Command`, `Event`, `Outcome` and every `View` are UniFFI `Record`/`Enum`
   types (plain data, copied). Only `Engine` is an `Object`. No borrowed references leave the SDK, so the `Views<'_>`
   borrow in the Rust API becomes an owned snapshot in `if-ffi`.
3. **Thread safety in the wrapper.** `if-ffi::EngineHandle` wraps `Mutex<Engine>`; every exported method locks for
   its short synchronous duration. Kotlin calls from `Dispatchers.Default`/`IO`; none of the calls suspends, and
   none takes more than a few ms. Holding the lock across an `advance()` after a long offline gap is acceptable
   because the queue is bounded.
4. **Ports as callback interfaces.** `Clock` is a UniFFI `callback_interface` implemented in Kotlin
   (`System.currentTimeMillis`, `SystemClock.elapsedRealtime`, `Settings.Global.BOOT_COUNT`, `TimeZone`). RNG
   defaults to the SDK's own OS entropy and is not exposed.
5. **Snapshots are bytes.** `snapshot()` returns `ByteArray`; Kotlin stores it (a file, or a single Room BLOB
   replacing the multi-table JSON). `import_android_export(json)` is exposed for the one-time import of legacy saves.
6. **Errors are enums.** `CommandError`, `LoadError` map to Kotlin sealed exceptions with structured fields.
7. **Text.** `Text` resolution is exposed (`resolve(text, lang)`), or Android keeps resolving keys from its own
   `strings.xml` during the transition via the `TextKey` string form ([content and text](content-and-text.md)).
8. **Versioning.** The FFI crate has its own `FFI_API_VERSION`; Kotlin checks it at load time and fails fast on a
   mismatched `.so`.

### Android adoption path

Android is the *original* app and keeps working while the SDK matures. The Kotlin code is replaced bottom-up,
smallest and purest first, so each step ships independently:

1. **Pure functions and simulators** (`simulator/*`): Kotlin `XpTable`, `TowerScaling`, `SkillSimulator`,
   `CombatSimulator`, ... become thin wrappers over `if-ffi` calls. Inputs and outputs are DTOs with the same fields,
   so ViewModels and Room do not change. Highest value (the code that is hardest to keep identical), lowest risk,
   and Android's existing simulator tests become cross-implementation checks.
2. **Content** (`GameDataRepository`) read through the SDK; the JSON assets disappear from the Android repo.
3. **Collect/settlement and modifiers** (`HomeViewModel.collect*`, `BoostRepository`, `PlayerRepository.applySessionResults`)
   move behind `Command::Collect`; Room still stores state, handed to the engine as a snapshot per operation.
4. **Whole engine**: Room is replaced by snapshot storage and `Engine` becomes the single state owner; Android keeps
   Compose UI, notifications and alarms, driven by `next_wakeup()` and events. This is the end state that matches
   the desktop client.

Steps 1-2 need no state migration. Step 3 introduces dual state (Room + engine) for a while, which is why it is
only worth doing after the engine is feature-complete on desktop ([roadmap](roadmap.md)).

Build integration (outside this repo): `cargo ndk` produces the `.so` files, `uniffi-bindgen` the Kotlin sources, a
Gradle task wires both in; the SDK repo publishes tagged releases the Android repo pins, the same way this repo pins
`sdk/` as a submodule ([ADR 0001](../architecture/decisions/0001-sdk-as-submodule.md)).

## Why not other options

| Option | Rejected because |
|---|---|
| Hand-written JNI | Boilerplate and `unsafe` for every type; does not scale to this surface |
| JSON-over-FFI (`fn call(json) -> json`) | Simple, but loses types on the Kotlin side and parses on every call; kept as an internal escape hatch for the snapshot/import path only |
| `jni-rs` / `flapigen` | More manual than UniFFI for Kotlin records and callbacks |
| Kotlin Multiplatform port of the logic | Does not give Bevy anything; duplicates the Rust rewrite |
| Rewrite Android UI in Bevy | Out of scope; the Android app is the original and keeps Compose |
