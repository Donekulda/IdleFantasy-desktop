# State model

How the SDK represents the player's persistent state and how it differs from the Android `Player` + `PlayerFlags`.

> Status: draft.

## Android baseline

Persistent state on Android is spread over Room tables:

| Table | Content |
|---|---|
| `players` (one row) | `skill_levels`, `skill_xp`, `inventory`, `equipped`, `flags`, `pets` as JSON strings, `coins` |
| `skill_sessions` | one row per session; `data` holds 60 serialized frames |
| `quest_progress` | `quest_id`, `progress`, `completed`, `completed_at` |
| `farming_patches` | `patch_number`, `crop_type`, `planted_at` |
| `global_state` | key/value (`hole_depth`, `onboarding_complete`, `active_save_slot`, ...) |
| `arena_records`, `themes` | pet arena records, custom UI themes |

`PlayerFlags` carries nearly everything else: daily/weekly/guild quest state, blessings, Slayer task, workers and
mercenaries, house, pity counters, seasonal event state, Elder Isle state, heirloom XP, plus UI preferences.

## SDK state

One typed, serializable root. Derived data (levels, combat level) is computed, not stored, unless a rule needs
the value *frozen* (for example `level_at_start`).

```rust
pub struct GameState {
    pub version: SaveVersion,
    pub character: Character,         // name, race, appearance, created_at
    pub active: ActiveSet,            // spheres (game mode e.g. ironman, realm, events) and effects (blessing,
                                      // XP boost, potions) with start, end and parameter (decided 2026-12-08)
    pub skills: Skills,               // xp per SkillId (levels derived); elder skills separate
    pub prestige: Prestige,           // points, unlocked nodes per skill
    pub inventory: Inventory,         // BTreeMap<ItemId, u32> + locks + "seen" set
    pub equipment: Equipment,         // slot -> ItemId, active weapon slot, per-style loadouts, pouch contents
    pub coins: u64,
    pub combat: CombatPrefs,          // food, ammo, rune, spell, eat threshold/order (gameplay, not UI)
    pub sessions: SessionBook,        // active, completed-uncollected, queue, workers, repeat runs
    pub quests: QuestBook,            // daily, weekly, long-term, guild dailies, story, achievements
    pub guilds: GuildBook,            // reputation, ranks, quest resets
    pub town: Town,                   // building tiers, monument, Builder's Workshop
    pub housing: Housing,             // house, draft, blueprints
    pub church: Church,               // church progress; the active blessing is an effect in `active`
    pub slayer: Slayer,               // task, points
    pub pets: Pets,                   // owned pets, arena state, team, records
    pub farming: Farming,             // patches
    pub economy: EconomyState,        // mercenaries, inn, carnival tickets, mercantile (XP boost: an effect)
    pub seasonal: SeasonalState,
    pub elder_isle: ElderIsle,        // separate skill pool, quests, sigils
    pub resets: ResetClock,           // frozen next resets per category, each on its clock kind (game or real, 2026-12-10)
    pub stamps: SaveStamps,           // real time of the previous and the current save (2026-12-10)
    pub rng: RngState,                // chance_scale, master_seed, stream_counter; world seed override from the host
    pub stats: Stats,                 // lifetime counters feeding hidden achievements
    pub pending: Vec<PendingNotice>,  // e.g. "capes awarded", unseen whats-new
}
```

Principles:

1. **Game state vs UI preferences.** `font_scale`, `theme_preference`, `collapsible_town_grid`,
   `town_grid_expanded`, `show_monument_touch_indicator`, `hide_completed_quests`, `battery_prompt_shown`,
   `last_seen_version_code`, `custom themes` are **client settings**, stored by the client next to (not inside)
   the save. Rule of thumb: if it can change without the game rules noticing, it is not SDK state. The import
   path ([persistence](persistence.md)) hands these legacy values back to the client as a `LegacyUiPrefs` struct.
2. **Typed IDs.** `SkillId`, `ItemId`, `EnemyId`, `DungeonId`, `QuestId`, ... are newtypes over a private
   `Arc<str>` key (decided 2026-12-08, SDK ADR 0006; interning stays possible) that equals the JSON key (`"iron_ore"`). Keys stay human-readable in saves; typos fail at
   content validation, not at runtime. Closed sets are enums: `ActivityKind` (`Gather`, `Craft`, `Dungeon`,
   `Boss`, `Raid`, `Tower`, `Expedition`, `Farming`, `PetArena`, `Mercantile`, `Carnival`, ...), `CombatStyle`,
   `EquipSlot`, `WorkerTier`.
3. **Frozen resets.** Android already freezes `*_next_reset_at` at generation time so a timezone change cannot
   shift a reset. The SDK keeps this in `ResetClock` and never reads the system timezone directly
   ([sessions and time](sessions-and-time.md)). Decided 2026-12-10: each category of reset or limit follows its own
   clock kind (game or real, default real).
4. **Pity and counters are state, not UI.** `divine_pity_misses`, `dwarven_pity_claims`, `dungeon_runs`,
   boss coin soft caps move into the owning sub-state (`quests`, `stats`, `sessions`).
5. **Elder Isle is a parallel pool.** Android routes XP into `elderSkillXp` via `is_elder_session` and
   guards with "walled off from mainland bonuses". Model it as a separate `SkillPool` selected by a session's
   `Realm::{Mainland, ElderIsle}`, so the guard is a type, not a convention. Decided 2026-12-08: the realm is the
   realm sphere in the active set, and the separate pool is a trait of the Elder Isle sphere.
6. **Mutation only through the engine.** Sub-states expose read accessors; mutating methods are `pub(crate)`.
   Clients cannot construct invalid states, and cross-cutting invariants (cape awards, quest hooks, heirloom
   mirroring) cannot be skipped.

## Invariants the SDK enforces

Taken from Android behaviour and its regression tests:

- Levels are always `XpTable::level_for_xp(xp)`; capped at 99 with XP banked above 99 (prestige gives no extra for it).
- A skill cape is granted exactly once on the first crossing of 99.
- Heirloom items never stack past one and their XP is capped at the level-99 threshold.
- Food already simulated but not yet collected is *reserved*: every new combat simulation subtracts it
  (`FoodReservation`, issue #1960 on Android). The SDK computes reservations from `SessionBook`, so a client cannot forget.
- Items and coins never go negative; every spend is validated and atomic with the thing it buys.
- Ironman characters have no XP boosts or pet boosts (`ironman-inert` in `BoostRepository`).
