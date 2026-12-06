# Phase 8 - Bindings and Android pilot

The Android app runs on SDK simulators.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals (`sdk/docs/proposals/bindings/`): FFI surface and adoption steps.
- Design doc: [bindings](../bindings.md).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## FFI

- [ ] `if-ffi` crate with generated Kotlin bindings (UniFFI); an FFI-safe subset of the engine API.
- [ ] Tests: Rust-side FFI tests plus a Kotlin sample that calls the SDK.

## Android pilot

- [ ] Swap the Android simulators for SDK calls (adoption steps 1-2); keep Kotlin tests running against the SDK.
- [ ] Compare Android behaviour before and after on the same fixtures.

## Release

- [ ] SDK semver, tagging and version pinning for the desktop and Android repos (open question 7).
- [ ] Attribution of translated logic in the SDK `README` and file headers (open question 8).

## Gate

- [ ] The Android build passes its own tests with SDK-backed simulators.

## Navigation

- Previous: [phase-7-persistence-import](phase-7-persistence-import.md)
