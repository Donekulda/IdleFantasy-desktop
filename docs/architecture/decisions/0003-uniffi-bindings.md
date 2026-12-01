# ADR 0003: UniFFI for Android bindings

How the Rust SDK is exposed to the original Kotlin Android app.

> Status: draft (proposed).

## Context

The SDK should be usable from the Android app, whose logic is Kotlin. We need a binding mechanism that handles a
data-heavy API (records, enums with payloads, errors, callbacks for the clock) with little hand-written glue.

## Decision

Expose the SDK through a dedicated crate `if-ffi` using **UniFFI** proc-macros, generating Kotlin sources and a
`cdylib` built per Android ABI with `cargo-ndk`. The FFI surface is coarse-grained: one `Engine` object, plain-data
records/enums for commands, events and views, a `Clock` callback interface, snapshots as byte arrays. Details:
[sdk/bindings.md](../../sdk/bindings.md).

## Consequences

- The SDK crates stay free of FFI concerns; only `if-ffi` depends on `uniffi`.
- Public SDK types must be expressible as UniFFI records/enums (no borrowed returns, no generics across the
  boundary); this is a design constraint on the engine API and is already reflected in it.
- Swift (iOS) bindings come almost free if ever needed.
- Android needs a Rust toolchain and NDK targets in CI.
- Generated bindings add a build step and an `FFI_API_VERSION` check to catch mismatched native libraries.

## Alternatives considered

Hand-written JNI, `jni-rs`/`flapigen`, JSON-over-FFI, a Kotlin Multiplatform rewrite of the logic; see the
comparison table in [sdk/bindings.md](../../sdk/bindings.md#why-not-other-options).
