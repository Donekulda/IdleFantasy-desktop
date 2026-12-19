# Agent guidelines

Instructions for AI coding agents (and humans) working in this repository.

## Language policy

- **English is the default and preferred language** for everything: code, identifiers, comments, commit
  messages, issues, pull requests, documentation and agent output committed to the repo. This is a public
  open source project, and English keeps it accessible to the whole community.
- **Other languages may coexist.** Some files or parts of the documentation can deliberately be written in
  another language (for example Czech) to diversify the perspectives and phrasing AI agents work with.
  Such content is welcome, but it is the exception, not the rule.
- **Do not translate existing non-English content** unless asked to. Do not silently convert an English file to
  another language.
- **When in doubt, write English.** If you add a non-English document, keep an English counterpart or at least
  an English `summary` in its `index.toml` entry, so the content stays discoverable.
- Game text that is localized (UI strings, lore) belongs in the localization tables, not in code or docs;
  English is the source language there too.

## Project orientation

- Start with [`docs/CONCEPT.md`](docs/CONCEPT.md); navigate the docs top-down through `index.toml` files.
- Game rules live in the SDK (`sdk/` submodule); the Bevy client in `src/` only presents them.
- Keep every `.md` under `docs/` listed in the `index.toml` of its folder.
- `docs/solutions/` holds documented solutions to past problems (bugs, patterns), by category with YAML
  frontmatter (`module`, `tags`, `problem_type`); relevant when implementing or debugging in a documented area.

## Porting from the Android game

- The Android app is a tested reference, not a specification for the SDK; see
  [`sdk/AGENTS.md`](sdk/AGENTS.md) and [`sdk/docs/CONCEPT.md`](sdk/docs/CONCEPT.md).
- The SDK is meant to replace the game logic of the Android app. Before an SDK function or struct is modelled
  on the Android original (`inspiration/android`), its origin and how the SDK would replace it in the Android
  code base are documented first by the [`sdk-port-proposer`](.claude/agents/sdk-port-proposer.md) subagent.
  It writes only proposals (`sdk/docs/proposals/<domain>/<name>.md`) and never touches code.

## Branches and pull requests

- **Always work on a branch, never directly on `main`.** Before making any change, create a topic branch
  (for example `docs/agents-branch-workflow`, `feat/inventory-panel`, `fix/save-crash`), unless you are
  already on one.
- **Every branch is meant to become a pull request.** Keep it focused on one change, so it can be reviewed
  and merged on its own.
- Commit on the branch as usual; publishing (`git push`) and opening the pull request are hand-offs to the
  user (see Guardrails). Tell them the branch name and what the pull request should contain.
- Behaviour-preserving cleanup uses `simplify/<topic>` branches and follows
  [code simplification](docs/process/simplification.md); SDK todos it finds go into `docs/sdk/todo/`.
- After a solved, verified problem, offer once to invoke the `ce-compound` skill at the completion checkpoint when the work corrected a wrong belief about how something behaves: an approach that failed, a review finding that exposed a real defect, or an assumption, document, or first diagnosis that turned out wrong. A naming, style, or preference change does not count. Work that went as first planned does not need the offer. Do not judge whether the lesson deserves a document: `ce-compound` decides whether it qualifies and what holds it (a test, a lint rule, a coding standard, or a learning), and writes nothing when nothing qualifies. Offer at the checkpoint so what it writes can ship in the PR that produced it, and only where the repository treats captured learnings as tracked, committed knowledge.

## Guardrails

- Claude Code hooks in [`.claude/settings.json`](.claude/settings.json) block destructive, history-rewriting and
  publishing commands (`git push`, `reset --hard`, `--no-verify`, `cargo publish`, ...) and edits to protected
  paths (vendored skills, `inspiration/`, secrets, the guardrails themselves). Details:
  [agent guardrails](docs/process/agent-guardrails.md).
- A blocked action is a hand-off, not an obstacle: tell the user what you wanted to run and why. Never work
  around a hook by other means. Agents without hook support follow the same rules by hand.
