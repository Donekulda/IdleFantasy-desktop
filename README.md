# Idle Fantasy – Desktop (Rust)

Desktopová verze idle RPG **Idle Fantasy** napsaná v Rustu nad enginem [Bevy](https://bevy.org).
Cílí na **Windows, Linux a macOS**. Projektová struktura vychází z
[bevy_game_template](https://github.com/NiklasEi/bevy_game_template) (bez mobilní a webové části).

> **Stav:** kostra projektu. Aplikace se spustí, načte (prázdné) assety a zobrazí menu s tlačítkem *Play*.
> Herní logika zatím neexistuje – má vzniknout v SDK (viz níže).

## Architektura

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

## Herní součásti a jejich napojení na SDK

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

## Struktura repozitáře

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

## Sestavení a spuštění

Požadavky: Rust (edice 2024, aktuální stable). Po klonování načti submoduly:

```bash
git clone --recurse-submodules <url>
# nebo v existujícím klonu:
git submodule update --init
```

```bash
cargo run              # běžné spuštění
cargo run --features dev   # rychlejší inkrementální build (dynamické linkování Bevy)
cargo build --profile dist # optimalizovaný release build
```

Na Linuxu jsou potřeba systémové knihovny pro Bevy, na Debianu/Ubuntu:
`libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`
(viz [Bevy Linux dependencies](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md)).

## Git hooky (prek)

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

## Agentní vývoj

Výbava pro AI agenty je součástí repozitáře, aby měl každý přispěvatel stejné prostředí:

- [`AGENTS.md`](AGENTS.md) – pravidla pro agenty; [`.claude/agents/`](.claude/agents) – projektoví subagenti.
- [`.agents/skills/`](.agents/skills) – skilly třetích stran, instalované CLI
  [`skills`](https://github.com/vercel-labs/skills) (`npx skills add …`). `.claude/skills/` a
  `.hermes/skills/` jsou jen symlinky do `.agents/skills/` (na Windows je potřeba `git config core.symlinks true`).
- [`skills-lock.json`](skills-lock.json) – **zdroj pravdy o původu**: repozitář, commit a cesta každého skillu.

Skilly nejsou naším dílem a nevztahuje se na ně GPL-3.0 projektu; platí licence jejich zdrojů.
Texty licencí (a NOTICE u Apache-2.0) jsou v [`.agents/licenses/`](.agents/licenses):

| Zdroj | Skilly | Licence |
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

Při přidání skillu ze nového zdroje ulož jeho licenci jako `.agents/licenses/<owner>_<repo>.txt`
a doplň řádek do tabulky; hook `check-skills` chybějící licenci nebo symlink odhalí.

## CI a vydání

- `ci.yml` – `cargo fmt`, `clippy` a `test` na Linuxu, Windows a macOS při každém pushi a PR.
- `release.yaml` – po vytvoření tagu `vX.Y.Z` sestaví balíčky pro Linux, Windows a macOS (Intel i Apple Silicon)
  a přiloží je k GitHub Release.

## Co zatím chybí oproti šabloně

- Mobilní (`mobile/`) a webová (`Trunk.toml`, `index.html`) část – mimo rozsah desktopové verze.
- Ikona aplikace (`build/` a `build.rs` pro Windows) – přidá se, až bude hotové logo.
- Reálné assety v `assets/audio` a `assets/textures`.

## Licence

GPL-3.0, viz [LICENSE](LICENSE). Vendorované agentní skilly mají vlastní licence,
viz [Agentní vývoj](#agentní-vývoj) a [`.agents/licenses/`](.agents/licenses).
