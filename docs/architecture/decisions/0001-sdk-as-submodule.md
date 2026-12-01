# ADR 0001: SDK as a git submodule

Why game logic lives in a separate, engine-independent repository.

> Status: draft (decision taken; records the rationale).

## Context

The game exists as an Android app (Kotlin) with all rules in that code base. We are building a desktop client
(Rust + Bevy) and want the original Android app to be able to use the same rules later. Rules written inside the
Bevy project would be unusable by Android and entangled with engine types.

## Decision

Game logic lives in its own repository, [`IdleFantasy-sdk`](https://github.com/Donekulda/IdleFantasy-sdk), pulled
into this repo as the git submodule `sdk/`. It is a pure Rust library with no engine dependency. The desktop
client depends on it by path; the Android app will depend on a tagged release through UniFFI bindings
([ADR 0003](0003-uniffi-bindings.md)). The Android code base is also mirrored read-only as the submodule
`inspiration/android` as the rules reference.

## Consequences

- Rules can be tested without Bevy, Android or a GPU.
- Two repositories to change for a feature that needs both rules and UI: SDK commit first, then bump the
  submodule pointer in the same PR as the client change.
- The SDK must stay free of client concerns; this is enforced by crate dependencies (no Bevy, no `std::fs`/time in
  `if-core`) and by review ([architecture overview](../overview.md)).
- Versioning: the SDK uses semver tags; the desktop client pins a commit, Android pins a tag.

## Alternatives considered

- **SDK inside `src/` as a module:** simplest, but ties logic to this repo and blocks Android reuse.
- **Cargo workspace in this repo:** same coupling as above; a separate repo lets Android CI consume it.
- **Port rules separately in each client:** the current state (Kotlin only); guarantees divergence.
