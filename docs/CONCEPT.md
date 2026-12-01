# Documentation concept

Development documentation for Idle Fantasy – Desktop (Rust + Bevy). It is written for both humans and AI
agents, so it is machine-navigable: every folder has an `index.toml` describing what it contains.

## Principles

1. **The domain is the unit of documentation.** Each game system (skills, combat, quests, ...) has its own
   folder in [`domains/`](domains/index.toml). Game rules (SDK) and presentation (client) are separate documents.
2. **The SDK is the source of truth for rules.** `domains/*/rules.md` describes the formulas and data
   implemented by [`sdk/`](../sdk). The client (`src/`) defines no rules; see
   [architecture](architecture/overview.md).
3. **The index is binding.** No document or folder exists outside the `index.toml` of its folder.
4. **Navigate top-down through indexes.** Read `docs/index.toml`, pick a folder, open its `index.toml`, and so
   on down to the document. There is no need to walk the file system.
5. **A stub beats nothing.** A new document starts with status `planned` and a one-sentence body, and is
   filled in as the domain gets implemented.

## Structure

```text
docs/
├── CONCEPT.md            # this file
├── index.toml            # root index
├── architecture/         # layers, SDK <-> client boundary, game loop
│   └── decisions/        # ADRs (numbered decision records)
├── sdk/                  # internal design of the Rust SDK (crates, state, engine API, bindings)
├── domains/              # game domains (one folder = one game system)
│   ├── skills/  prestige/  sessions/  quests/  guilds/  housing/
│   ├── blessings/  pets/  persistence/
│   ├── combat/           # subfolders: dungeons, raids, tower, expeditions
│   └── economy/          # subfolders: shop, mercantile, inn, carnival
├── client/               # Bevy client: states, UI, audio, assets, input
└── process/              # build, CI/release, documentation conventions, testing
```

Every domain folder contains the same core documents:

| File | Content |
|---|---|
| `overview.md` | What the domain is, how it fits into the game, dependencies on other domains |
| `rules.md` | Rules, formulas, data tables – the basis for the SDK |
| `client.md` | Screens, Bevy plugins and SDK events the client displays |

A domain may add further documents (e.g. `combat/damage-model.md`) and subfolders when the split is natural
(dungeons are part of combat but have their own data).

## `index.toml` format

Every folder (including subfolders) has an `index.toml` with the same schema:

```toml
[folder]
name    = "combat"                 # folder name
title   = "Combat"                 # human-readable title
summary = "One sentence about the contents."
layer   = "sdk+client"             # sdk | client | sdk+client | meta
parent  = "../index.toml"          # absent only in the root

[[documents]]                      # files in this folder
path    = "overview.md"            # relative to the folder
title   = "Domain overview"
summary = "One sentence."
status  = "planned"                # planned | draft | stable | deprecated

[[folders]]                        # subfolders
path    = "dungeons"
index   = "dungeons/index.toml"    # always links to the subfolder's index
title   = "Dungeons"
```

Rules:

- `path` and `index` are relative to the folder the index lives in.
- Every `.md` in a folder is listed under `[[documents]]`; every subfolder is listed under `[[folders]]` and
  has its own `index.toml`.
- `status`: `planned` (stub only), `draft` (in progress), `stable` (matches the implementation), `deprecated`.
- `layer` says which layer a folder concerns; `meta` covers process and the documentation itself.

## Adding content

- **New document:** create the `.md` and add a `[[documents]]` block to the `index.toml` of the same folder.
- **New domain or subfolder:** create the folder with an `index.toml` (copy an existing domain), add a
  `[[folders]]` entry to the parent's index and set `parent`.
- **Move or delete:** update the parent index and every affected folder's index in the same commit.
- **Decisions affecting architecture:** add an ADR in `architecture/decisions/` with the next number.

Terms follow the [glossary](domains/glossary.md); reference game data and naming come from the Android
version in `inspiration/android`.
