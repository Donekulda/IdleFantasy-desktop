# Testing

SDK tests and headless tests of Bevy systems.

> Status: planned - only the section below is written, and no client glue test exists yet.

## Client glue tests

Rules are tested in the SDK. Client tests only check the glue between SDK state and Bevy: build an `App` without a
window or renderer, insert the resource (for example `PlayerState`), run `update`, and assert on the resource or the
components. Plan: [SDK test bed](../client/sdk-testbed.md).
