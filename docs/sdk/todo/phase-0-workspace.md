# Phase 0 - Workspace and test harness

An empty but green SDK that every later phase can add tests to.

> Status: mostly done (2026-12-07). Open items are marked `[~]`; the decisions below settle how they are done. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Roadmap phase 0; no proposals needed (no Android logic is ported).
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Workspace

- [x] Convert `sdk/` into a Cargo workspace with the crates from [crate layout](../crate-layout.md): `if-content`, `if-core`, `if-sim`, facade `lib.rs`. Done; `if-sim` is not created yet: ADR 0004 creates crates when their first code arrives, and the `sim` module lives in `if-core` until then.
- [x] Write the crate-layout document (currently a stub) with the module map and dependency direction (content <- core <- sim <- facade).
- [~] Set edition, MSRV, lint table (`clippy::pedantic` where sensible, `unsafe_code = forbid`) in the workspace `Cargo.toml`. Edition 2024 and `#![forbid(unsafe_code)]` per crate are set; there is no `[workspace.lints]` table and no MSRV yet.
- [x] Remove the placeholder `sdk/src/main.rs`; the SDK is a library.

## CI and hooks

- [x] CI job: `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`. (`.github/workflows/ci.yml` also builds `if-content` without default features.)
- [~] CI job: docs index check (every `.md` under `docs/` is listed in its `index.toml`) via `prek`. Not done: neither CI nor the SDK `prek.toml` checks the `index.toml` files; only the desktop AGENTS rule asks for it.
- [~] CI check: forbid wall clock, file, network and global RNG use in SDK crates (grep or `clippy.toml` `disallowed-methods`). Not done: no grep or `disallowed-methods` check exists. A one-off grep found no wall clock or global RNG in the SDK crates (2026-12-07).

## Test tooling

- [~] Vet and add dev-dependencies (`proptest`, a fixture/snapshot helper) per the dependency-vetting skill. `proptest` 1.12 is added and used; no snapshot helper (golden files are read by hand).
- [~] Create `tests/fixtures/` layout and a fixture loader helper. The layout is `fixtures/android/` (documented in its README), read by individual tests; no shared loader helper.
- [x] Document the Kotlin reference-table generator: a script that runs Android code and writes JSON fixtures (XP anchors, simulator distributions). See `fixtures/android/README.md` (XP table, tower dump).
- [~] Write [testing](../../../sdk/docs/process/testing.md): exact, statistical, property, scenario and golden-save tests; naming and fixture conventions. Only the CI section is written; parity, property and scenario test conventions are still to come.

## Desktop integration

- [~] Enable `sdk` as a dependency in the desktop `Cargo.toml` and expose a trivial `sdk::version()`. The dependency is enabled; `sdk::version()` does not exist.
- [x] Add a desktop smoke test that links the SDK. The desktop unit tests use the SDK XP table, prestige rule and content; the facade test lives in `sdk/tests/facade.rs`.

## Decided (2026-12-08)

The open items above are one SDK tooling PR, due before Phase 3:

- **Docs index check**: a Rust test in each repo walks `docs/` and checks every `.md` against its `index.toml`; it runs
  with `cargo test` in CI, and a `prek` hook calls it locally.
- **Lints and MSRV**: a `[workspace.lints]` table with `unsafe_code = "forbid"` and `clippy::pedantic` as warnings, allowing
  `module_name_repetitions`, `must_use_candidate` and `missing_errors_doc`; `rust-version = "1.85"` with a CI job on 1.85.
  All new warnings are fixed in the same PR.
- **Determinism check**: `clippy.toml` `disallowed-methods` / `disallowed-types` (wall clock, `std::fs`, `std::net`,
  `std::env::var`, and global RNG once an RNG crate is added); tests that need one use `#[allow]` with a reason.
- **Snapshot helper**: not needed yet; revisited, with dependency vetting, in Phase 4 (simulator distributions).

## Gate

- [~] `cargo test --workspace` is green in CI, the docs index check passes, and the desktop client builds against the SDK. Met except the docs index check (see CI above).

## Navigation

- Next: [phase-1-content](phase-1-content.md)
