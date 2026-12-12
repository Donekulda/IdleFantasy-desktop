# Code review with CodeRabbit

> Status: draft.

[CodeRabbit](https://coderabbit.ai) reviews every pull request automatically. It is a helper for fast
development, not a gate: its checks are warnings, and CI stays the only thing that blocks a merge.

The SDK has the same setup, documented in `sdk/docs/process/code-review.md`.

## Configuration

`.coderabbit.yaml` in the repository root uses `inheritance: true`, so it merges with the shared base (the
CodeRabbit organization settings) and only states what is specific to this repository:

- `chill` profile, drafts skipped, PRs on any base branch are reviewed (topic branches are used for development).
- Pre-merge checks (title, description, linked issue) are warnings only.
- `src/**` is the Bevy client: it only presents state; game rules belong in the SDK.
- `sdk/**` and `inspiration/**` are submodules reviewed in their own repositories and are excluded here.

## Using it as a progress tracker

- The walkthrough comment on a PR summarises what changed; unresolved threads and warnings are what is left.
- `@coderabbitai configuration` in a PR shows the effective configuration after inheritance.

## Setup

Install the CodeRabbit GitHub App on the repository and set the shared base in the CodeRabbit organization
settings. Nothing in the repository does this.
