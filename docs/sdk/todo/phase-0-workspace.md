# Phase 0 - Workspace and test harness

An empty but green SDK that every later phase can add tests to.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Roadmap phase 0; no proposals needed (no Android logic is ported).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Workspace

- [ ] Convert `sdk/` into a Cargo workspace with the crates from [crate layout](../crate-layout.md): `if-content`, `if-core`, `if-sim`, facade `lib.rs`.
- [ ] Write the crate-layout document (currently a stub) with the module map and dependency direction (content <- core <- sim <- facade).
- [ ] Set edition, MSRV, lint table (`clippy::pedantic` where sensible, `unsafe_code = forbid`) in the workspace `Cargo.toml`.
- [ ] Remove the placeholder `sdk/src/main.rs`; the SDK is a library.

## CI and hooks

- [ ] CI job: `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`.
- [ ] CI job: docs index check (every `.md` under `docs/` is listed in its `index.toml`) via `prek`.
- [ ] CI check: forbid wall clock, file, network and global RNG use in SDK crates (grep or `clippy.toml` `disallowed-methods`).

## Test tooling

- [ ] Vet and add dev-dependencies (`proptest`, a fixture/snapshot helper) per the dependency-vetting skill.
- [ ] Create `tests/fixtures/` layout and a fixture loader helper.
- [ ] Document the Kotlin reference-table generator: a script that runs Android code and writes JSON fixtures (XP anchors, simulator distributions).
- [ ] Write [testing](../../../sdk/docs/process/testing.md): exact, statistical, property, scenario and golden-save tests; naming and fixture conventions.

## Desktop integration

- [ ] Enable `sdk` as a dependency in the desktop `Cargo.toml` and expose a trivial `sdk::version()`.
- [ ] Add a desktop smoke test that links the SDK.

## Gate

- [ ] `cargo test --workspace` is green in CI, the docs index check passes, and the desktop client builds against the SDK.

## Navigation

- Next: [phase-1-content](phase-1-content.md)
