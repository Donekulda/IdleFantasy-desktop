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

## Porting from the Android game

- The Android app is a tested reference, not a specification for the SDK; see
  [`sdk/AGENTS.md`](sdk/AGENTS.md) and [`sdk/docs/CONCEPT.md`](sdk/docs/CONCEPT.md).
- Before an SDK function or struct is modelled on the Android original (`inspiration/android`), its origin
  and the proposed SDK replacement are documented first by the
  [`sdk-port-proposer`](.claude/agents/sdk-port-proposer.md) subagent. It writes only proposals
  (`sdk/docs/proposals/<domain>/<name>.md`) and never touches code.
