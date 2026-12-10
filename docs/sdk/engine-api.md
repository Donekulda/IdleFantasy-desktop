# Engine API

The public surface of the SDK: one `Engine`, commands in, events and views out, three injected ports.

> Status: draft. Signatures are illustrative; the shape is the decision.

## Engine

```rust
pub struct Engine { /* GameState, Arc<Content>, Ports, event buffer, dirty flag */ }

impl Engine {
    pub fn new_game(content: Arc<Content>, ports: Ports, setup: NewGame) -> Self;
    pub fn load(content: Arc<Content>, ports: Ports, snapshot: &[u8]) -> Result<Loaded, LoadError>;
    pub fn snapshot(&self) -> Result<Vec<u8>, SaveError>;          // versioned, see persistence.md

    /// Bring the world up to `clock.now()`: complete overdue sessions, start queued ones,
    /// roll daily/weekly resets, expire blessings/boosts/contracts. Cheap when nothing is due.
    pub fn advance(&mut self) -> Vec<Event>;
    /// Earliest wall-clock moment at which `advance` will have something to do.
    pub fn next_wakeup(&self) -> Option<Timestamp>;

    pub fn execute(&mut self, cmd: Command) -> Result<Outcome, CommandError>;
    pub fn view(&self) -> Views<'_>;                                // read-only queries
    pub fn is_dirty(&self) -> bool;                                 // state changed since last snapshot
}
```

`Engine` is `Send` but not `Sync`; it is single-owner and fully synchronous. The only blocking work is
simulating a session (up to 60 frames, microseconds to low milliseconds) and a bounded catch-up of the session
queue (3 slots plus town-building and Monument bonuses, see [sessions and time](sessions-and-time.md)). Hosts that need concurrency wrap it in a
`Mutex` ([bindings](bindings.md)).

## Commands

A command is a user intent expressed in domain terms. Validation, costs, side effects and quest hooks all happen
inside the SDK; the client does not pre-check beyond enabling/disabling buttons from views.

```rust
pub enum Command {
    // sessions
    StartSession(StartSession),          // activity + loadout snapshot + qty/repeat + optional catalyst/potion
    Collect { slot: SessionSlot },       // settle a completed session (replaces HomeViewModel.collect*)
    Abandon { slot: SessionSlot },
    Enqueue(QueuedAction), Dequeue { index: usize }, ReorderQueue { from: usize, to: usize },
    HireWorker { slot: u8, tier: WorkerTier }, HireMercenary { id: MercenaryId },
    // character and gear
    Equip { slot: EquipSlot, item: Option<ItemId> }, ApplyLoadout(CombatStyle), SetCombatPrefs(CombatPrefs),
    CreateCharacter(CharacterProfile), ChangeRace { race: Race, use_token: bool },
    // progression
    Prestige { skill: SkillId }, BuyPrestigeNode { skill: SkillId, node: NodeId }, RespecPrestige { skill: SkillId },
    // economy
    Buy { item: ItemId, qty: u32 }, Sell { items: Vec<(ItemId, u32)> }, BuryBones { bone: ItemId, qty: u32 },
    // meta-systems: claims, church, slayer, guilds, town, housing, pets, carnival, seasonal, ...
    ClaimDaily { id: QuestId }, ActivateBlessing { key: BlessingId, replace: Option<BlessingId> },  // at the blessing limit refused unless `replace` names one (2026-12-10) AcceptSlayerTask { .. }, /* … */
}
pub struct Outcome { pub events: Vec<Event>, pub summary: Option<Summary> } // e.g. CollectSummary
```

Rules:

- A command either fully applies or returns `CommandError` with the state untouched (validate first, then mutate;
  no partial writes such as Android's multi-step repository calls that rely on the mutex for atomicity).
- Errors are typed and carry what the UI needs (`NotEnough { part, need, have }` for any currency or item part of a
  cost, `LevelTooLow { need, have }`, `QuoteChanged`, `SlotBusy`, `QueueFull`), never display strings.
- Commands are plain data: serializable, so they can be logged, replayed in tests, or crossed over FFI as-is.

## Events

Events are the SDK's only push channel. They describe *what happened*, in order, so the client can animate, play
sounds and raise notifications without diffing state.

```rust
pub enum Event {
    SessionStarted { slot, activity, ends_at }, SessionCompleted { slot, died: bool },
    SessionCollected { slot }, QueueAdvanced { started: ActivityRef },
    LevelUp { skill, from: u8, to: u8 }, CapeAwarded { item }, LootGranted { items }, PetDropped { pet },
    QuestProgressed { id }, QuestCompleted { id }, DailyReset, WeeklyReset,
    BlessingExpired { .. }, WorkerFinished { slot }, SeasonalEventStarted { id }, /* … */
    Notice(Notice),                      // everything that Android surfaces as a toast or banner
}
```

Events are returned from `execute` / `advance`; clients that prefer a stream can also call `drain_events()`.
They are **not** persisted; anything that must survive a restart lives in `GameState` (`pending`).

## Views (queries)

```rust
let v = engine.view();
v.skills();                              // SkillView { id, level, xp, progress_fraction, prestige, … }
v.activity_list(Skill::Mining);          // ActivityView { id, locked: Option<LockReason>, xp_rate, … }
v.preview_session(&StartSession);        // PreviewView { duration, est_xp, est_loot, survival, food_needed }
v.session(slot);                         // SessionView { state, progress(now), current_frame, next_frame_at }
v.combat_gear_comparison(dungeon);       // "how does my gear stack up" (CombatSimulator.estimateSurvival)
v.inventory(filter); v.shop(); v.quest_log(); v.guild(id); v.house(); …
```

### Lists: one generic view query

Every list view (inventory, shop offers, loot of a collect, sockets, quest log, …) takes the same query, so a client can offer
the player the ordering and filtering they want without writing rules:

```rust
v.inventory(&ViewQuery { sort: vec![(SortKey::Value, Direction::Desc), (SortKey::Name, Direction::Asc)],
                         filter: vec![Filter::Category("food")] });
```

- Each list declares the sort keys and filters it supports (name, quantity, value, category, source of a bonus, …); the SDK owns
  their meaning (a value or a category is game data), the client only passes the choice.
- The player's choice is **client state** (settings): it is never part of a save and never changes game state.
- This is unrelated to the **canonical RNG draw order** of a settlement (sorted by item id, fixed): presentation order is the
  player's, simulation order is deterministic. Decided 2026-12-07; built with the first views in Phase 5.

### Prices: quotes

Prices are never computed by the client. `v.shop()` and `v.quote(&offer)` return a `Quote` (the final costs and grants after price
modifiers, rounding, floors and the "sell price is below the buy price" clamp); the `Buy`/`Sell` command carries the quote it
expects and the engine recomputes it, failing with `QuoteChanged` if anything moved, so the screen can never show one price and
charge another. A limited offer or grant (daily boss tokens, weekly XP boost, stock) shows `LimitStatus { used, count, resets_at }`.
Design: `sdk/docs/proposals/core/currencies.md`.

Views exist so the **client never recomputes rules**: progress fractions, "can start" gating, estimated XP with
all boosts baked in (Android's `estimatedXpGain` + `xp_boost_mult_at_queue` workaround disappears because the
SDK recomputes on demand), unlock conditions, and the current frame of a running session. Views borrow from
the engine and allocate only what they return.

## Ports

Everything impure is injected, which is what makes the SDK testable and bindable.

```rust
pub trait Clock {
    fn now(&self) -> Timestamp;                       // wall clock, epoch ms
    fn monotonic(&self) -> Option<Monotonic>;         // ms since boot, if the platform has it
    fn boot_id(&self) -> Option<u64>;                 // Android: Settings.Global.BOOT_COUNT
    fn utc_offset_at(&self, t: Timestamp) -> i32;     // seconds; for daily reset hour only
}
pub trait RngSource { fn session_seed(&mut self) -> u64; }   // default: OS entropy; tests: fixed
pub struct Ports { pub clock: Box<dyn Clock + Send>, pub rng: Box<dyn RngSource + Send> }
```

There is **no storage port**: the SDK produces and consumes byte snapshots and the client decides where they
live (Room, a file, SQLite). This keeps persistence policy (when to save, backups, cloud) out of the rules.
`if-save` offers an optional file-based helper behind a feature for the desktop client.

## Determinism

- All randomness flows from a per-session seed drawn from `RngSource` and stored in the session. A simulator is
  `fn(&Input, seed) -> SessionPlan`: same input and seed yield the same frames. Android already does this for
  Pet Arena (`pet_seed`) to replay fights; the SDK generalizes it.
- Day generation (daily quests, guild, inn, mercenaries) forks from a **world seed** that defaults to the save's own seed
  (decided 2026-12-10, per save instead of Android's shared day seed). The host may supply a shared world seed and the day
  boundary (for a future multiplayer server or global events); the SDK does no networking itself. A set already generated
  stays until its reset. Imported pet battles keep their frames only (`replay: frames_only`).
- No `HashMap` iteration order in rules: use `BTreeMap` (or sorted iteration) wherever iteration affects outcomes,
  e.g. Android's per-gem drop loop over `gems` in `simulateMining`.
- Floating point: simulators use `f32`/`f64` exactly where Kotlin does (`Float` accumulators like `oreAccumulator`)
  so rounding matches; see parity testing in [roadmap](roadmap.md).
- The RNG algorithm is fixed and versioned (`rand_pcg::Pcg64Mcg`); a seed is only meaningful with its
  `sim_version`, stored with the session, so content or algorithm changes never reinterpret an old plan.

## Error handling and logging

`thiserror` enums per module, folded into `CommandError`; no `unwrap` on content or state lookups (content is
validated at load, state is validated at snapshot load, then lookups use `expect` with an invariant message only
where validation guarantees presence). Logging uses the `log` facade; hosts attach their own sink.
