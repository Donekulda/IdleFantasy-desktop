# Code simplification

> Status: draft.

Behaviour-preserving cleanup of the SDK follows the SDK's own
[simplification process](../../sdk/docs/process/simplification.md): `simplify/<topic>` branches cut from `main`, design
docs checked before code that does nothing is deleted, no phase numbers in code, and a "Needs reviewer decision" list
for uncertain items. This page adds what is specific to the desktop repository.

## The task tracker lives here

The SDK task tracker is [`docs/sdk/todo/`](../sdk/todo/index.toml). When a simplification finds code that belongs to a
documented design but is not tracked, the todo entry goes into the right phase file there, citing the SDK code and the
document that backs it. Work that fits no phase goes into [maintenance](../sdk/todo/maintenance.md). The tracker
changes go on a desktop branch named `simplify/sdk-todos` (or `simplify/<topic>`), merged before or with the SDK pull
request that deletes the matching comment.

## Bumping the submodule

SDK simplification lands as several SDK pull requests. The `sdk` submodule pointer in this repository is bumped once,
in one pull request, after they have all merged, not once per SDK pull request. Before that bump, check that the client
still builds against the new SDK:

```sh
cargo check --features dev
```

## Simplifying the client

Client code in `src/` follows the same rules. Its branches use the same `simplify/<topic>` prefix in this repository.
