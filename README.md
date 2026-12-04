<a id="top"></a>

# Idle Fantasy – Desktop (Rust)

<p align="center">
  <b>Language / Jazyk:</b>
  <a href="#english"><b>English</b></a> ·
  <a href="#cestina">Čeština</a>
</p>

<p align="center">
  <a href="#en-architecture">Architecture</a> ·
  <a href="#en-game-systems">Game systems</a> ·
  <a href="#en-repository">Repository</a> ·
  <a href="#en-build">Build &amp; run</a> ·
  <a href="#en-hooks">Git hooks</a> ·
  <a href="#en-agents">Agentic development</a> ·
  <a href="#en-ci">CI &amp; releases</a> ·
  <a href="#en-docs">Documentation</a> ·
  <a href="#en-license">License</a>
</p>

---

<a id="english"></a>

## English

Desktop version of the idle RPG **Idle Fantasy**, written in Rust on top of the [Bevy](https://bevy.org) engine.
It targets **Windows, Linux and macOS**. The project layout is based on
[bevy_game_template](https://github.com/NiklasEi/bevy_game_template) (without the mobile and web parts).

> **Status:** project skeleton. The app starts, loads (empty) assets and shows a menu with a *Play* button.
> There is no game logic yet – it will live in the SDK (see below).

<a id="en-architecture"></a>

### Architecture

The project is split into two layers:

| Layer | Where | Responsible for |
|---|---|---|
| **SDK** | [`sdk/`](sdk) (git submodule, [IdleFantasy-sdk](https://github.com/Donekulda/IdleFantasy-sdk)) | Game rules and data: skills, combat, dungeons, quests, economy, saving, offline progress. No engine dependency. |
| **Desktop client** | [`src/`](src) | The Bevy app: window, UI, input, audio, game states. It only calls the SDK and presents the results. |

Rule: **no game rules in `src/`**. The client holds Bevy state (menu, camera, UI) and translates
SDK events into what is shown on screen, so the SDK can be shared with other clients (e.g. mobile).

> **SDK note:** the submodule currently only has a "Hello, world!" `fn main()` and no library target.
> The `sdk = { path = "sdk" }` dependency in [`Cargo.toml`](Cargo.toml) stays commented out until the SDK
> exposes `src/lib.rs`. The table below is an **integration plan**, not a description of an existing API.

<a id="en-game-systems"></a>

### Game systems and their SDK integration

The list of systems follows the reference [Android version](inspiration/android) (submodule `inspiration/android`).
For each system the SDK provides logic and data, the client provides the screen (a Bevy plugin in `src/gameplay/`).

| Game system | Provided by the SDK | Shown by the client |
|---|---|---|
| **Skills** (23: gathering, crafting, support, combat) | XP curves, levels, speeds, drops | Skill list, progress bars |
| **Prestige** (level 99 → reset for points) | Prestige trees, race bonuses | Tree screen |
| **Sessions and offline progress** | Yield for elapsed time (up to 1 h) | *Collect* button, loot summary |
| **Combat and dungeons** (37, Melee/Ranged/Magic) | Combat simulation, difficulty, gear comparison | Live combat view |
| **Raid bosses and mercenaries** | Splitting attacks across the party, daily mercenary rotation | Party HP, recruitment |
| **Infinite Tower** | Floor scaling, milestone rewards | Floor leaderboard |
| **Expeditions** | Lore note finds, dungeon unlocks | Expedition map |
| **Quests** (189, daily and long-term) | Progress tracking, daily reset, rewards | Quest log |
| **Guilds** (20, ranks 1–10) | Reputation, daily requirements, rewards | Guild screen |
| **Builder's Workshop and Housing** | Building upgrades, plot and furniture plans | House editor |
| **Shop, Mercantile, Inn, Carnival** | Prices, trade routes, tickets, food | Trading screens |
| **Church and Slayer** | Blessings (XP / Defense / Coins), slayer tasks | Status icons, task panel |
| **Pets** | Drops, passive bonuses | Collection |
| **Saving and localization** | State serialization, text tables | Load/save, language picker |

Typical flow of one game loop:

```text
Bevy Update ──► sdk::tick(dt) ──► events (XP, loot, level-up, session end)
                                        │
                  Bevy systems ◄────────┘  translated into UI, sound, notifications
```

<a id="en-repository"></a>

### Repository layout

```text
.
├── Cargo.toml            # dependencies, profiles (dev / release / dist)
├── .cargo/config.toml    # cargo aliases and settings (`cargo dev`)
├── src/
│   ├── main.rs           # entry point: window, DefaultPlugins, GamePlugin
│   ├── lib.rs            # GamePlugin, GameState (Loading → Menu → Playing)
│   ├── loading.rs        # asset loading (bevy_asset_loader) + audio
│   ├── menu.rs           # main menu
│   └── gameplay/         # presentation of game systems on top of the SDK
├── assets/               # audio and textures
├── docs/                 # development documentation (start with CONCEPT.md)
├── presentations/        # slide decks
├── sdk/                  # submodule: game logic (IdleFantasy-sdk)
├── inspiration/android/  # submodule: reference Android version
├── AGENTS.md             # rules for AI agents (and humans)
├── skills-lock.json      # sources and versions of vendored agent skills
├── .agents/              # skills (skills/) and their source licenses (licenses/)
├── .claude/, .hermes/    # subagents and symlinks to .agents/skills
├── prek.toml             # git hooks (prek)
├── scripts/              # helper scripts (skill checks)
└── .github/workflows/    # CI and releases
```

<a id="en-build"></a>

### Build and run

Requirements: Rust (2024 edition, current stable). After cloning, fetch the submodules:

```bash
git clone --recurse-submodules <url>
# or in an existing clone:
git submodule update --init
```

```bash
cargo run                  # regular run
cargo run --features dev   # faster incremental builds (dynamic Bevy linking)
cargo build --profile dist # optimized release build
```

On Linux, Bevy needs system libraries; on Debian/Ubuntu:
`libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`
(see [Bevy Linux dependencies](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md)).

<a id="en-hooks"></a>

### Git hooks (prek)

Pre-commit and pre-push checks run through [prek](https://prek.j178.dev) (a fast `pre-commit` replacement).
The configuration lives in [`prek.toml`](prek.toml); the SDK has its own `sdk/prek.toml` (prek does not include submodules in the workspace).

```bash
prek install --prepare-hooks   # once after cloning
prek run --all-files           # run all hooks manually
```

- **pre-commit:** whitespace, end of files, TOML/YAML/JSON, symlinks, private keys, `cargo fmt`
  and the skill check (`scripts/check-skills.py`).
- **pre-push:** `cargo clippy -D warnings`.
- Vendored skills (`.agents/skills/`) and license texts are excluded from hooks – they must stay
  byte-identical to upstream.
- Markdown (`*.md`) is not checked – documentation is mainly for humans and formatting hooks would only add noise.

<a id="en-agents"></a>

### Agentic development

AI agent tooling is part of the repository so every contributor has the same environment:

- [`AGENTS.md`](AGENTS.md) – rules for agents; [`.claude/agents/`](.claude/agents) – project subagents.
- [`.agents/skills/`](.agents/skills) – third-party skills installed with the
  [`skills`](https://github.com/vercel-labs/skills) CLI (`npx skills add …`). `.claude/skills/` and
  `.hermes/skills/` are only symlinks into `.agents/skills/` (on Windows you need `git config core.symlinks true`).
- [`skills-lock.json`](skills-lock.json) – **source of truth for provenance**: repository, commit and path of every skill.

The skills are not our work and are not covered by the project's GPL-3.0; the licenses of their sources apply.
License texts (and NOTICE files for Apache-2.0) are in [`.agents/licenses/`](.agents/licenses):

| Source | Skills | License |
|---|---|---|
| [gamedev-skills/awesome-gamedev-agent-skills](https://github.com/gamedev-skills/awesome-gamedev-agent-skills) | bevy-ecs | Apache-2.0 |
| [mattpocock/skills](https://github.com/mattpocock/skills) | domain-modeling, grill-me, grill-with-docs, grilling | MIT |
| [vercel-labs/skills](https://github.com/vercel-labs/skills) | find-skills | MIT |
| [affaan-m/ECC](https://github.com/affaan-m/ECC) | kotlin-patterns, rust-patterns | MIT |
| [wshobson/agents](https://github.com/wshobson/agents) | rust-async-patterns | MIT |
| [apollographql/skills](https://github.com/apollographql/skills) | rust-best-practices | MIT |
| [github/awesome-copilot](https://github.com/github/awesome-copilot) | create-github-action-workflow-specification, git-flow-branch-creator, github-issues | MIT |
| [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) | git-workflow-and-versioning | MIT |
| [j178/prek](https://github.com/j178/prek) | prek | MIT |

When adding a skill from a new source, save its license as `.agents/licenses/<owner>_<repo>.txt`
and add a row to the table; the `check-skills` hook catches a missing license or symlink.

Claude Code plugins enabled for the project in [`.claude/settings.json`](.claude/settings.json) are not vendored;
Claude Code downloads them from their source, under the source's license:

| Source | Plugin | License |
|---|---|---|
| [bloodfeast/atlas](https://github.com/bloodfeast/atlas) | atlas (local index and memory store, MCP server and hooks) | [Apache-2.0](https://github.com/bloodfeast/atlas/blob/main/LICENSE) |

<a id="en-ci"></a>

### CI and releases

- `ci.yml` – `cargo fmt`, `clippy` and `test` on Linux, Windows and macOS for every push and PR.
- `release.yaml` – when a `vX.Y.Z` tag is created, builds packages for Linux, Windows and macOS (Intel and Apple Silicon)
  and attaches them to the GitHub Release.

### Not yet ported from the template

- The mobile (`mobile/`) and web (`Trunk.toml`, `index.html`) parts – out of scope for the desktop version.
- The application icon (`build/` and `build.rs` for Windows) – added once the logo is ready.
- Real assets in `assets/audio` and `assets/textures`.

<a id="en-docs"></a>

### Documentation

Development documentation lives in [`docs/`](docs). Start with [`docs/CONCEPT.md`](docs/CONCEPT.md)
and navigate top-down through the `index.toml` files. SDK-specific docs are in [`sdk/docs/`](sdk/docs).

<a id="en-license"></a>

### License

GPL-3.0, see [LICENSE](LICENSE). Vendored agent skills and the atlas Claude Code plugin (Apache-2.0) have their
own licenses, see [Agentic development](#en-agents) and [`.agents/licenses/`](.agents/licenses).

<p align="right"><a href="#top">↑ Back to top</a></p>

---

<a id="cestina"></a>

## Čeština

<p align="center">
  <a href="#cs-architektura">Architektura</a> ·
  <a href="#cs-soucasti">Herní součásti</a> ·
  <a href="#cs-struktura">Struktura</a> ·
  <a href="#cs-sestaveni">Sestavení</a> ·
  <a href="#cs-hooky">Git hooky</a> ·
  <a href="#cs-agenti">Agentní vývoj</a> ·
  <a href="#cs-ci">CI a vydání</a> ·
  <a href="#cs-dokumentace">Dokumentace</a> ·
  <a href="#cs-licence">Licence</a>
</p>

Desktopová verze idle RPG **Idle Fantasy** napsaná v Rustu nad enginem [Bevy](https://bevy.org).
Cílí na **Windows, Linux a macOS**. Projektová struktura vychází z
[bevy_game_template](https://github.com/NiklasEi/bevy_game_template) (bez mobilní a webové části).

> **Stav:** kostra projektu. Aplikace se spustí, načte (prázdné) assety a zobrazí menu s tlačítkem *Play*.
> Herní logika zatím neexistuje – má vzniknout v SDK (viz níže).

<a id="cs-architektura"></a>

### Architektura

Projekt je rozdělen na dvě vrstvy:

| Vrstva | Kde | Za co odpovídá |
|---|---|---|
| **SDK** | [`sdk/`](sdk) (git submodule, [IdleFantasy-sdk](https://github.com/Donekulda/IdleFantasy-sdk)) | Herní pravidla a data: skilly, souboj, dungeony, questy, ekonomika, ukládání, offline postup. Bez závislosti na enginu. |
| **Desktop klient** | [`src/`](src) | Bevy aplikace: okno, UI, vstup, audio, stavy hry. Jen volá SDK a zobrazuje výsledky. |

Pravidlo: **žádná herní pravidla v `src/`**. Klient drží stav Bevy (menu, kamera, UI) a překládá
SDK události na obrazovku, aby šlo SDK sdílet i s jinými klienty (např. mobilním).

> **Poznámka k SDK:** submodul má zatím jen `fn main()` s „Hello, world!“ a žádný knihovní target.
> Závislost `sdk = { path = "sdk" }` je v [`Cargo.toml`](Cargo.toml) zakomentovaná, dokud SDK
> nevystaví `src/lib.rs`. Tabulka níže je **plán napojení**, ne popis existujícího API.

<a id="cs-soucasti"></a>

### Herní součásti a jejich napojení na SDK

Přehled systémů vychází z referenční [Android verze](inspiration/android) (submodul `inspiration/android`).
Pro každý systém SDK dodá logiku a data, klient obrazovku (Bevy plugin v `src/gameplay/`).

| Herní součást | Dodává SDK | Zobrazuje klient |
|---|---|---|
| **Skilly** (23: gathering, crafting, support, combat) | XP křivky, levely, rychlosti, dropy | Seznam skillů, progress bary |
| **Prestiž** (lvl 99 → reset za body) | Prestižní stromy, bonusy podle rasy | Obrazovka stromu |
| **Sessions a offline postup** | Výpočet výnosu za uplynulý čas (až 1 h) | Tlačítko *Collect*, shrnutí lootu |
| **Souboj a dungeony** (37, Melee/Ranged/Magic) | Simulace boje, obtížnost, porovnání výbavy | Živý combat view |
| **Raid bossové a žoldáci** | Rozdělení útoků na party, denní rotace žoldáků | Party HP, nábor |
| **Infinite Tower** | Škálování pater, milníkové odměny | Žebříček pater |
| **Expedice** | Nálezy lore poznámek, odemykání dungeonů | Mapa expedic |
| **Questy** (189, denní i dlouhodobé) | Sledování progresu, denní reset, odměny | Quest log |
| **Cechy** (20, ranky 1–10) | Reputace, denní požadavky, odměny | Obrazovka cechu |
| **Builder's Workshop a Housing** | Upgrady budov, plány pozemku a nábytku | Editor domu |
| **Obchod, Mercantile, Inn, Karneval** | Ceny, obchodní trasy, tikety, jídlo | Obchodní obrazovky |
| **Kostel a Slayer** | Blessingy (XP / Defense / Coins), slayer úkoly | Stavové ikony, task panel |
| **Mazlíčci** | Drop, pasivní bonusy | Kolekce |
| **Ukládání a lokalizace** | Serializace stavu, textové tabulky | Načtení/uložení, výběr jazyka |

Typický tok jedné herní smyčky:

```text
Bevy Update ──► sdk::tick(dt) ──► události (XP, loot, level-up, konec sessionu)
                                        │
                  Bevy systémy ◄────────┘  překlad na UI, zvuk, notifikace
```

<a id="cs-struktura"></a>

### Struktura repozitáře

```text
.
├── Cargo.toml            # závislosti, profily (dev / release / dist)
├── .cargo/config.toml    # aliasy a nastavení cargo (`cargo dev`)
├── src/
│   ├── main.rs           # vstupní bod: okno, DefaultPlugins, GamePlugin
│   ├── lib.rs            # GamePlugin, GameState (Loading → Menu → Playing)
│   ├── loading.rs        # načítání assetů (bevy_asset_loader) + audio
│   ├── menu.rs           # hlavní menu
│   └── gameplay/         # prezentace herních systémů nad SDK
├── assets/               # audio a textury
├── docs/                 # vývojová dokumentace (začni CONCEPT.md)
├── presentations/        # prezentace
├── sdk/                  # submodul: herní logika (IdleFantasy-sdk)
├── inspiration/android/  # submodul: referenční Android verze
├── AGENTS.md             # pravidla pro AI agenty (a lidi)
├── skills-lock.json      # zdroje a verze vendorovaných agentních skillů
├── .agents/              # skilly (skills/) a licence jejich zdrojů (licenses/)
├── .claude/, .hermes/    # subagenti a symlinky na .agents/skills
├── prek.toml             # git hooky (prek)
├── scripts/              # pomocné skripty (kontrola skillů)
└── .github/workflows/    # CI a release
```

<a id="cs-sestaveni"></a>

### Sestavení a spuštění

Požadavky: Rust (edice 2024, aktuální stable). Po klonování načti submoduly:

```bash
git clone --recurse-submodules <url>
# nebo v existujícím klonu:
git submodule update --init
```

```bash
cargo run                  # běžné spuštění
cargo run --features dev   # rychlejší inkrementální build (dynamické linkování Bevy)
cargo build --profile dist # optimalizovaný release build
```

Na Linuxu jsou potřeba systémové knihovny pro Bevy, na Debianu/Ubuntu:
`libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`
(viz [Bevy Linux dependencies](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md)).

<a id="cs-hooky"></a>

### Git hooky (prek)

Kontroly před commitem a pushem spouští [prek](https://prek.j178.dev) (rychlá náhrada `pre-commit`).
Konfigurace je v [`prek.toml`](prek.toml), SDK má vlastní `sdk/prek.toml` (submoduly prek do workspace nezahrnuje).

```bash
prek install --prepare-hooks   # jednou po klonování
prek run --all-files           # ruční spuštění všech hooků
```

- **pre-commit:** whitespace, konce souborů, TOML/YAML/JSON, symlinky, privátní klíče, `cargo fmt`
  a kontrola skillů (`scripts/check-skills.py`).
- **pre-push:** `cargo clippy -D warnings`.
- Vendorované skilly (`.agents/skills/`) a texty licencí jsou z hooků vyřazené – musí zůstat
  bajtově shodné s upstreamem.
- Markdown (`*.md`) se nekontroluje – dokumentace je hlavně pro lidi a formátovací hooky by v ní jen dělaly šum.

<a id="cs-agenti"></a>

### Agentní vývoj

Výbava pro AI agenty je součástí repozitáře, aby měl každý přispěvatel stejné prostředí:

- [`AGENTS.md`](AGENTS.md) – pravidla pro agenty; [`.claude/agents/`](.claude/agents) – projektoví subagenti.
- [`.agents/skills/`](.agents/skills) – skilly třetích stran, instalované CLI
  [`skills`](https://github.com/vercel-labs/skills) (`npx skills add …`). `.claude/skills/` a
  `.hermes/skills/` jsou jen symlinky do `.agents/skills/` (na Windows je potřeba `git config core.symlinks true`).
- [`skills-lock.json`](skills-lock.json) – **zdroj pravdy o původu**: repozitář, commit a cesta každého skillu.

Skilly nejsou naším dílem a nevztahuje se na ně GPL-3.0 projektu; platí licence jejich zdrojů.
Texty licencí (a NOTICE u Apache-2.0) jsou v [`.agents/licenses/`](.agents/licenses).
Přehled zdrojů a licencí je v [tabulce v anglické části](#en-agents).

Při přidání skillu ze nového zdroje ulož jeho licenci jako `.agents/licenses/<owner>_<repo>.txt`
a doplň řádek do tabulky; hook `check-skills` chybějící licenci nebo symlink odhalí.

Pluginy Claude Code zapnuté pro projekt v [`.claude/settings.json`](.claude/settings.json) vendorované nejsou;
Claude Code je stahuje z jejich zdroje a platí licence zdroje – atlas
([bloodfeast/atlas](https://github.com/bloodfeast/atlas), Apache-2.0), viz [tabulka v anglické části](#en-agents).

<a id="cs-ci"></a>

### CI a vydání

- `ci.yml` – `cargo fmt`, `clippy` a `test` na Linuxu, Windows a macOS při každém pushi a PR.
- `release.yaml` – po vytvoření tagu `vX.Y.Z` sestaví balíčky pro Linux, Windows a macOS (Intel i Apple Silicon)
  a přiloží je k GitHub Release.

### Co zatím chybí oproti šabloně

- Mobilní (`mobile/`) a webová (`Trunk.toml`, `index.html`) část – mimo rozsah desktopové verze.
- Ikona aplikace (`build/` a `build.rs` pro Windows) – přidá se, až bude hotové logo.
- Reálné assety v `assets/audio` a `assets/textures`.

<a id="cs-dokumentace"></a>

### Dokumentace

Vývojová dokumentace je v [`docs/`](docs) (převážně anglicky). Začni [`docs/CONCEPT.md`](docs/CONCEPT.md)
a pokračuj shora dolů přes soubory `index.toml`. Dokumentace SDK je v [`sdk/docs/`](sdk/docs).

<a id="cs-licence"></a>

### Licence

GPL-3.0, viz [LICENSE](LICENSE). Vendorované agentní skilly a plugin Claude Code atlas (Apache-2.0) mají vlastní
licence, viz [Agentní vývoj](#cs-agenti) a [`.agents/licenses/`](.agents/licenses).

<p align="right"><a href="#top">↑ Zpět nahoru</a> · <a href="#english">English</a></p>
