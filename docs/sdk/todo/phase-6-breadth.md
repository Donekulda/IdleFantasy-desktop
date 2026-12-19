# Phase 6 - Breadth, one domain at a time

The rest of the game. Each domain starts with an audit of its Android ViewModel (hidden rules) and a proposal.

> Status: draft. Part of the [SDK ToDo](../todo.md); gate-driven, so the SDK stays testable.

## Inputs

- Proposals: one per domain under `sdk/docs/proposals/<domain>/`.
- Android sources: `inspiration/android/app/src/main/kotlin/com/fantasyidler/repository/*Repository.kt`, `ui/viewmodel/*ViewModel.kt`.
- Definition of done per domain: SDK rules, views, a Bevy screen, `rules.md` marked `stable`.
- Before porting any rule: proposal first (`sdk-port-proposer`), then tests, then code.

## Sessions and workers

- [ ] Queue (`QueuedSessionStarter`); ports `QueueLevelStampTest`, `IsleQueueGuardsTest`, `IsleQueueEndTimeTest`.
- [ ] Workers and mercenaries (`WorkerQueuedSessionStarter`, `MercenaryRepository`); port `WorkerDismissAshRefundTest`.

## Quests and achievements

- [ ] Daily (`DailyQuestPityTest`), weekly, long-term and guild quests.
- [ ] Main story (`MainStoryTest`) and hidden achievements (`HiddenAchievementsTest`, `HiddenAchievementFeasibilityTest`), titles.

## Economy

- [ ] Shop, marketplace, trade routes; `SellOldEquipmentTest`.
- [ ] Boosts (`BoostRepository`).

## Social and world

- [ ] Guilds (`GuildRepository`, hall, detail).
- [ ] Requirement state for guilds, entries and badges: `GameState`'s `RequirementState::guild_level`, `has_entry` and
  `badges` return 0 or false today, so content gated on them stays locked (`if-core/src/state/mod.rs`;
  `sdk/docs/domains/state/rules.md`).
- [ ] Town and housing (`TownRepository`, `HouseRepository`); ports `HouseBillTest`, `TownRepositoryDiscountTest`.
- [ ] Church, bone altar, slayer, blessings, monument; ports `IsleChurchCollectTest`, `AltarRecentActivityFlowTest`, `SlayerShopLabelsTest`.
- [ ] Farming (`FarmingRepository`).

## Pets and arena

- [ ] Pet ownership and arena (`PetArenaRepository`); port `PetArenaQueueTest`.

## Prestige flow

- [ ] Reset flow, heirlooms and prestige paths on top of the Phase 2 maths; `PrestigeViewModel` audit.
- [ ] Push prestige-boost terms into the modifier stack: `ModifierSource::Prestige` has a rank, but `PrestigeBoosts`
  produces no terms (`sdk/docs/domains/prestige/rules.md`; proposal `core/modifiers`, decision log "the sources").
- [ ] Settle the specs (base, bounds) of the modifier kinds `bonus_roll` and `blessing_duration`, marked provisional in
  `if-core/src/modifiers/kind.rs`, when the prestige and blessing sources are wired (proposal `core/modifiers`).

## Events and Elder Isle

- [ ] Seasonal events and calendar (`SeasonalCalendarTest`); decide built-in vs content-driven (open question 5).
- [ ] An "owns every item of a group" requirement for the Android ownership groups: the 8 Elder pieces unlock the Last
  Elder boss and quest IV.2; the Coastal and Grove armours complete quests (Android `ElderQuests.kt`,
  `CombatViewModel.kt`). It is a requirement, separate from equipment sets, which count worn pieces.
- [ ] Elder Isle quests, skills and dungeons; ports `ElderQuestsProgressTest`, `ElderDungeonLevelsTest`, `ElderXpPredictionTest`, `IsleDirectCombatDurationTest`.

## Per domain, always

- [ ] Unit and scenario tests, views, a Bevy screen, `rules.md` set to `stable`, proposal set to `implemented`.

## Gate

- [ ] Each domain's `rules.md` is `stable` and its Bevy screen exists.

## Navigation

- Previous: [phase-5-engine-slice](phase-5-engine-slice.md)
- Next: [phase-7-persistence-import](phase-7-persistence-import.md)
