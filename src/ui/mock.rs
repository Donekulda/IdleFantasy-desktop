//! Hard-coded game data shaped like the future SDK view DTOs (`Engine::view()`), so the screens can be
//! laid out before the SDK exists. Replace with the SDK views; nothing here is a game rule. The gathering
//! activities and their locks already come from the SDK content (`content_activities`).

use bevy::prelude::*;
use sdk::Content;
use sdk::content::{GuildId, Requirement, RequirementState, SkillId, Table};
use sdk::skills::prestige::points_for_xp;
use sdk::skills::xp::{level_for_xp, next_level_threshold, progress_fraction};

use crate::content::GameContent;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Bronze,
    Iron,
    Steel,
    Mithril,
    Adamant,
    Rune,
    Dragon,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkillCategory {
    Gathering,
    Crafting,
    Support,
}

impl SkillCategory {
    pub const ALL: [SkillCategory; 3] = [Self::Gathering, Self::Crafting, Self::Support];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gathering => "GATHERING",
            Self::Crafting => "CRAFTING",
            Self::Support => "SUPPORT",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerView {
    pub name: &'static str,
    pub title: &'static str,
    pub combat_level: u32,
    pub total_level: u32,
    pub coins: u64,
}

#[derive(Clone, Debug)]
pub struct ActivityView {
    pub name: &'static str,
    pub level_required: u32,
    pub xp_per_hour: u64,
    /// The SDK gate of the content entry; mock activities fall back to `level_required` of their skill.
    pub requires: Option<&'static Requirement>,
}

impl ActivityView {
    /// Why the activity is locked for `skill`'s player (`None` when it is available).
    pub fn locked(&self, game: &MockGame, skill: &SkillView) -> Option<String> {
        match self.requires {
            Some(requires) => {
                let state = PlayerLevels(game);
                (!requires.evaluate(&state)).then(|| {
                    let mut missing = Vec::new();
                    unmet(requires, &state, &mut missing);
                    missing.join(", ")
                })
            }
            None => (skill.level() < self.level_required)
                .then(|| format!("{} {}", skill.name, self.level_required)),
        }
    }
}

/// The player levels of the mock, as the SDK requirement evaluator sees them. Skills are matched by
/// key (`mining`); skills the mock does not list count as level 1.
pub struct PlayerLevels<'a>(pub &'a MockGame);

impl RequirementState for PlayerLevels<'_> {
    fn skill_level(&self, skill: &SkillId) -> u32 {
        self.0
            .skills
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(skill.as_str()))
            .map_or(1, SkillView::level)
    }
    fn total_level(&self) -> u32 {
        self.0.player.total_level
    }
    fn combat_level(&self) -> u32 {
        self.0.player.combat_level
    }
    fn guild_level(&self, _guild: &GuildId) -> u32 {
        0
    }
    fn has_flag(&self, _flag: &str) -> bool {
        false
    }
    fn has_entry(&self, _table: Table, _key: &str) -> bool {
        false
    }
    fn badges(&self) -> u32 {
        0
    }
}

/// Player-facing names of the unmet leaves of a failed requirement (`Mining 85`, `Total level 500`).
fn unmet(r: &Requirement, state: &PlayerLevels, out: &mut Vec<String>) {
    if r.evaluate(state) {
        return;
    }
    match r {
        Requirement::And(list) => list.iter().for_each(|r| unmet(r, state, out)),
        Requirement::SkillLevel { skill, level } => {
            out.push(format!("{} {level}", title(skill.as_str())))
        }
        Requirement::TotalLevel(n) => out.push(format!("Total level {n}")),
        Requirement::CombatLevel(n) => out.push(format!("Combat {n}")),
        Requirement::GuildLevel { guild, level } => {
            out.push(format!("{} guild {level}", title(guild.as_str())))
        }
        Requirement::Badges(n) => out.push(format!("{n} badges")),
        Requirement::Flag(flag) => out.push(title(flag)),
        Requirement::Entry { table, key } => out.push(format!("{} ({table})", title(key))),
        _ => out.push("Requirements not met".to_owned()),
    }
}

/// `rune_essence` → `Rune essence`. Stands in for the text tables (`if-text`) until they exist.
fn title(key: &str) -> String {
    let text = key.replace('_', " ");
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// Gathering activities of `skill` read from the SDK content, cheapest first (the SDK defines no order;
/// the client sorts). `None` for skills whose tables the screen does not use yet. Times are taken as
/// seconds per action until the session domain defines them.
fn content_activities(content: &'static Content, skill: &str) -> Option<Vec<ActivityView>> {
    fn view(
        name: &'static str,
        level_required: u32,
        xp: u32,
        secs: u32,
        requires: &'static Requirement,
    ) -> ActivityView {
        ActivityView {
            name,
            level_required,
            xp_per_hour: u64::from(xp) * 3_600 / u64::from(secs.max(1)),
            requires: Some(requires),
        }
    }
    let mut list: Vec<ActivityView> = match skill {
        "Mining" => content
            .ores
            .values()
            .map(|o| {
                view(
                    &o.display_name,
                    o.level_required,
                    o.xp_per_ore,
                    o.time_per_ore,
                    &o.requires,
                )
            })
            .collect(),
        "Woodcutting" => content
            .trees
            .values()
            .map(|t| {
                view(
                    &t.display_name,
                    t.level_required,
                    t.xp_per_log,
                    t.time_per_log,
                    &t.requires,
                )
            })
            .collect(),
        "Fishing" => content
            .fish
            .values()
            .map(|f| {
                view(
                    &f.display_name,
                    f.level_required,
                    f.xp_per_catch,
                    f.time_per_catch,
                    &f.requires,
                )
            })
            .collect(),
        _ => return None,
    };
    list.sort_by(|a, b| (a.level_required, a.name).cmp(&(b.level_required, b.name)));
    Some(list)
}

#[derive(Clone, Debug)]
pub struct SkillView {
    pub name: &'static str,
    pub category: SkillCategory,
    /// Total XP; the level, its thresholds and the progress are derived from it by the SDK XP table.
    pub xp: u64,
    pub bonus: &'static str,
    pub activities: Vec<ActivityView>,
}

impl SkillView {
    pub fn level(&self) -> u32 {
        level_for_xp(self.xp).into()
    }

    /// XP at which the next level begins (the cap's own threshold at the cap).
    pub fn next_level_xp(&self) -> u64 {
        next_level_threshold(self.xp)
    }

    pub fn progress(&self) -> f32 {
        progress_fraction(self.xp)
    }

    /// Prestige points prestiging this skill would award now (0 below the level cap), from the SDK rule.
    pub fn prestige_points(&self) -> u32 {
        points_for_xp(self.xp)
    }
}

/// The running session. `started_at` is in seconds of `Time::elapsed`, standing in for the end time the
/// SDK session view will carry.
#[derive(Clone, Debug)]
pub struct SessionView {
    pub skill: &'static str,
    pub activity: &'static str,
    pub started_at: f64,
    pub duration: f64,
    pub xp: u64,
}

impl SessionView {
    pub fn progress(&self, now: f64) -> f32 {
        ((now - self.started_at) / self.duration).clamp(0.0, 1.0) as f32
    }

    pub fn remaining(&self, now: f64) -> f64 {
        (self.started_at + self.duration - now).max(0.0)
    }
}

#[derive(Clone, Debug)]
pub struct QueuedSessionView {
    pub skill: &'static str,
    pub activity: &'static str,
    pub duration: &'static str,
}

#[derive(Clone, Debug)]
pub struct WorkerView {
    pub name: &'static str,
    pub skill: &'static str,
    pub activity: &'static str,
}

#[derive(Clone, Debug)]
pub struct BoostView {
    pub name: &'static str,
    pub remaining_secs: f64,
}

#[derive(Clone, Debug)]
pub struct QuestView {
    pub title: &'static str,
    pub goal: &'static str,
    pub progress: u32,
    pub target: u32,
    pub reward: &'static str,
    pub claimed: bool,
}

impl QuestView {
    pub fn claimable(&self) -> bool {
        !self.claimed && self.progress >= self.target
    }
}

#[derive(Clone, Debug)]
pub struct QuestGroupView {
    pub name: &'static str,
    pub quests: Vec<QuestView>,
}

impl QuestGroupView {
    pub fn claimable(&self) -> usize {
        self.quests.iter().filter(|q| q.claimable()).count()
    }
}

#[derive(Clone, Debug)]
pub struct ItemStackView {
    pub name: &'static str,
    pub quantity: u64,
    pub tier: Option<Tier>,
}

#[derive(Clone, Debug)]
pub struct GearSlotView {
    pub slot: &'static str,
    pub item: Option<(&'static str, Tier, &'static str)>,
}

#[derive(Clone, Debug)]
pub struct DungeonView {
    pub name: &'static str,
    pub level: u32,
    pub runs: u32,
    pub last_result: &'static str,
    pub monsters: Vec<&'static str>,
    pub drops: Vec<&'static str>,
}

#[derive(Clone, Debug)]
pub struct ShopItemView {
    pub name: &'static str,
    pub category: &'static str,
    pub owned: u64,
    pub price: u64,
}

#[derive(Clone, Debug)]
pub struct RecentSessionView {
    pub skill: &'static str,
    pub activity: &'static str,
    pub result: &'static str,
}

#[derive(Clone, Debug)]
pub struct TownEntryView {
    pub name: &'static str,
    pub locked: Option<&'static str>,
}

/// All mock data in one resource, standing in for the SDK engine.
#[derive(Resource, Clone, Debug)]
pub struct MockGame {
    pub player: PlayerView,
    pub skills: Vec<SkillView>,
    pub session: Option<SessionView>,
    pub queue: Vec<QueuedSessionView>,
    pub workers: Vec<WorkerView>,
    pub boosts: Vec<BoostView>,
    pub quest_groups: Vec<QuestGroupView>,
    pub inventory: Vec<ItemStackView>,
    pub gear: Vec<GearSlotView>,
    pub dungeons: Vec<DungeonView>,
    pub shop: Vec<ShopItemView>,
    pub combat_log: Vec<&'static str>,
    pub recent_sessions: Vec<RecentSessionView>,
    pub locked_town: Vec<TownEntryView>,
    pub events: Vec<String>,
}

impl MockGame {
    pub fn claimable_quests(&self) -> usize {
        self.quest_groups
            .iter()
            .map(QuestGroupView::claimable)
            .sum()
    }

    pub fn skill_mut(&mut self, name: &str) -> Option<&mut SkillView> {
        self.skills.iter_mut().find(|s| s.name == name)
    }

    /// Collects the running session: grants the XP earned so far, logs a toast and restarts it.
    pub fn collect(&mut self, now: f64) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let xp = (session.xp as f64 * session.progress(now) as f64) as u64;
        let (skill_name, activity) = (session.skill, session.activity);
        session.started_at = now;
        let mut level_up = None;
        if let Some(skill) = self.skill_mut(skill_name) {
            let before = skill.level();
            skill.xp += xp;
            level_up = (skill.level() > before).then(|| skill.level());
        }
        let mut event = format!("Collected {activity} | +{} {skill_name} XP", fmt_count(xp));
        if let Some(level) = level_up {
            event.push_str(&format!(" | Level up: {skill_name} {level}"));
        }
        self.events.push(event);
    }

    pub fn stop(&mut self) {
        if let Some(session) = self.session.take() {
            self.events
                .push(format!("Stopped {} ({})", session.activity, session.skill));
        }
    }

    pub fn start(&mut self, skill: &'static str, activity: &ActivityView, secs: f64, now: f64) {
        self.session = Some(SessionView {
            skill,
            activity: activity.name,
            started_at: now,
            duration: secs,
            xp: (activity.xp_per_hour as f64 * secs / 3600.0) as u64,
        });
        self.events.push(format!(
            "Started {} ({skill}) for {}",
            activity.name,
            fmt_duration(secs)
        ));
    }
}

/// `19_000_000` → `19.0M`, `21_270` → `21,270`.
pub fn fmt_compact(n: u64) -> String {
    match n {
        0..100_000 => fmt_count(n),
        100_000..1_000_000 => format!("{:.0}k", n as f64 / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1}M", n as f64 / 1e6),
        _ => format!("{:.1}B", n as f64 / 1e9),
    }
}

/// `21270` → `21,270`.
pub fn fmt_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `1678.0` → `27m 58s`, `324840.0` → `90h 14m`.
pub fn fmt_duration(secs: f64) -> String {
    let secs = secs.max(0.0) as u64;
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    match (h, m) {
        (0, 0) => format!("{s}s"),
        (0, _) => format!("{m}m {s:02}s"),
        _ => format!("{h}h {m:02}m"),
    }
}

fn activity(name: &'static str, level_required: u32, xp_per_hour: u64) -> ActivityView {
    ActivityView {
        name,
        level_required,
        xp_per_hour,
        requires: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn skill(
    name: &'static str,
    category: SkillCategory,
    xp: u64,
    bonus: &'static str,
    activities: Vec<ActivityView>,
) -> SkillView {
    SkillView {
        name,
        category,
        xp,
        bonus,
        activities,
    }
}

fn quest(
    title: &'static str,
    goal: &'static str,
    progress: u32,
    target: u32,
    reward: &'static str,
    claimed: bool,
) -> QuestView {
    QuestView {
        title,
        goal,
        progress,
        target,
        reward,
        claimed,
    }
}

impl FromWorld for MockGame {
    /// The mock, with the activities of the skills the SDK content covers taken from it.
    fn from_world(world: &mut World) -> Self {
        let mut game = Self::mock();
        if let Some(loaded) = world.get_resource::<GameContent>() {
            for skill in &mut game.skills {
                if let Some(list) = content_activities(loaded.content, skill.name) {
                    skill.activities = list;
                }
            }
            game.events.extend(loaded.notices.iter().cloned());
        }
        game
    }
}

impl MockGame {
    /// The hard-coded mock data, without SDK content.
    pub fn mock() -> Self {
        use SkillCategory::*;
        let ores = vec![
            activity("Copper ore", 1, 4_000),
            activity("Iron ore", 15, 9_500),
            activity("Coal", 30, 14_000),
            activity("Mithril ore", 55, 22_000),
            activity("Adamantite ore", 70, 27_500),
            activity("Runite ore", 85, 31_000),
        ];
        let skills = vec![
            skill("Mining", Gathering, 2_210_000, "x2.00 tool bonus", ores),
            skill(
                "Fishing",
                Gathering,
                10_400_000,
                "+15% double catch",
                vec![
                    activity("Shrimp", 1, 3_500),
                    activity("Lobster", 40, 16_000),
                    activity("Swordfish", 50, 19_500),
                    activity("Shark", 76, 28_000),
                    activity("Anglerfish", 82, 30_500),
                ],
            ),
            skill(
                "Woodcutting",
                Gathering,
                4_540_000,
                "x1.75 axe bonus",
                vec![
                    activity("Oak", 15, 7_000),
                    activity("Willow", 30, 12_000),
                    activity("Yew", 60, 23_000),
                    activity("Magic", 75, 29_000),
                    activity("Redwood", 90, 34_000),
                ],
            ),
            skill(
                "Farming",
                Gathering,
                640_000,
                "4 plots",
                vec![
                    activity("Potatoes", 1, 2_500),
                    activity("Ranarr", 32, 11_000),
                    activity("Snapdragon", 62, 21_000),
                ],
            ),
            skill(
                "Fletching",
                Crafting,
                7_100_000,
                "+10% speed (Guild)",
                vec![
                    activity("Arrow shafts", 1, 3_000),
                    activity("Yew longbow", 70, 24_000),
                    activity("Magic longbow", 85, 30_000),
                ],
            ),
            skill(
                "Smithing",
                Crafting,
                1_510_000,
                "Gold gauntlets off",
                vec![
                    activity("Bronze bar", 1, 3_200),
                    activity("Steel platebody", 48, 15_000),
                    activity("Rune platebody", 99, 40_000),
                ],
            ),
            skill(
                "Cooking",
                Crafting,
                13_100_000,
                "Max level",
                vec![
                    activity("Lobster", 40, 18_000),
                    activity("Shark", 80, 32_000),
                ],
            ),
            skill(
                "Crafting",
                Crafting,
                740_000,
                "",
                vec![
                    activity("Leather gloves", 1, 2_800),
                    activity("Dragonhide body", 63, 26_000),
                ],
            ),
            skill(
                "Agility",
                Support,
                900_000,
                "Graceful set",
                vec![
                    activity("Gnome course", 1, 6_000),
                    activity("Rooftop course", 60, 22_000),
                ],
            ),
            skill(
                "Prayer",
                Support,
                1_230_000,
                "Bone Altar",
                vec![
                    activity("Big bones", 1, 5_000),
                    activity("Dragon bones", 50, 30_000),
                ],
            ),
            skill(
                "Thieving",
                Support,
                610_000,
                "",
                vec![
                    activity("Man", 1, 2_000),
                    activity("Master farmer", 38, 14_000),
                    activity("Elf", 90, 36_000),
                ],
            ),
        ];

        // 7000 s total with 27m 58s left, as in the ui.md mock-up.
        let duration = 7_000.0;
        let session = SessionView {
            skill: "Fletching",
            activity: "Magic longbow",
            started_at: 1_678.0 - duration,
            duration,
            xp: 88_600,
        };

        Self {
            player: PlayerView {
                name: "Adventurer",
                title: "the Runemaster",
                combat_level: 110,
                total_level: 2130,
                coins: 19_000_000,
            },
            skills,
            session: Some(session),
            queue: vec![
                QueuedSessionView {
                    skill: "Mining",
                    activity: "Runite ore",
                    duration: "4h",
                },
                QueuedSessionView {
                    skill: "Smithing",
                    activity: "Rune platebody",
                    duration: "1h",
                },
            ],
            workers: vec![WorkerView {
                name: "Bertram",
                skill: "Woodcutting",
                activity: "Yew",
            }],
            boosts: vec![
                BoostView {
                    name: "2x XP",
                    remaining_secs: 90.0 * 3600.0 + 14.0 * 60.0,
                },
                BoostView {
                    name: "Blessing of Saradomin",
                    remaining_secs: 2.0 * 3600.0 + 5.0 * 60.0,
                },
            ],
            quest_groups: vec![
                QuestGroupView {
                    name: "Timed",
                    quests: vec![
                        quest("Daily miner", "Mine 500 ores", 500, 500, "25k coins", false),
                        quest("Daily chef", "Cook 300 fish", 120, 300, "15k coins", false),
                        quest(
                            "Weekly slayer",
                            "Complete 20 tasks",
                            20,
                            20,
                            "Slayer lamp",
                            true,
                        ),
                    ],
                },
                QuestGroupView {
                    name: "Gathering",
                    quests: vec![
                        quest(
                            "Runite rush",
                            "Mine 100 Runite ore",
                            100,
                            100,
                            "Mining lamp",
                            false,
                        ),
                        quest(
                            "Big catch",
                            "Catch 50 sharks",
                            31,
                            50,
                            "Fishing outfit",
                            false,
                        ),
                    ],
                },
                QuestGroupView {
                    name: "Crafting",
                    quests: vec![
                        quest(
                            "Fletcher",
                            "Fletch 200 magic longbows",
                            200,
                            200,
                            "40k coins",
                            false,
                        ),
                        quest(
                            "Smith of renown",
                            "Smith 10 rune platebodies",
                            4,
                            10,
                            "Smithing lamp",
                            false,
                        ),
                    ],
                },
                QuestGroupView {
                    name: "Combat",
                    quests: vec![quest(
                        "Dragon slayer",
                        "Defeat 25 green dragons",
                        25,
                        25,
                        "Dragon boots",
                        true,
                    )],
                },
                QuestGroupView {
                    name: "Special",
                    quests: vec![quest(
                        "Monument builder",
                        "Donate 1M coins to the Monument",
                        650_000,
                        1_000_000,
                        "Title: the Generous",
                        false,
                    )],
                },
                QuestGroupView {
                    name: "Story",
                    quests: vec![quest(
                        "Chapter 4: The Elder Isle",
                        "Reach total level 2200",
                        2130,
                        2200,
                        "Unlock Elder Isle",
                        false,
                    )],
                },
            ],
            inventory: vec![
                ItemStackView {
                    name: "Runite ore",
                    quantity: 412,
                    tier: Some(Tier::Rune),
                },
                ItemStackView {
                    name: "Coal",
                    quantity: 8_420,
                    tier: None,
                },
                ItemStackView {
                    name: "Magic logs",
                    quantity: 1_204,
                    tier: None,
                },
                ItemStackView {
                    name: "Shark",
                    quantity: 356,
                    tier: None,
                },
                ItemStackView {
                    name: "Rune bar",
                    quantity: 88,
                    tier: Some(Tier::Rune),
                },
                ItemStackView {
                    name: "Adamant bar",
                    quantity: 140,
                    tier: Some(Tier::Adamant),
                },
                ItemStackView {
                    name: "Dragon bones",
                    quantity: 64,
                    tier: Some(Tier::Dragon),
                },
                ItemStackView {
                    name: "Mithril bar",
                    quantity: 302,
                    tier: Some(Tier::Mithril),
                },
                ItemStackView {
                    name: "Prayer potion",
                    quantity: 45,
                    tier: None,
                },
                ItemStackView {
                    name: "Magic longbow",
                    quantity: 210,
                    tier: None,
                },
                ItemStackView {
                    name: "Steel arrows",
                    quantity: 3_000,
                    tier: Some(Tier::Steel),
                },
                ItemStackView {
                    name: "Iron bar",
                    quantity: 520,
                    tier: Some(Tier::Iron),
                },
                ItemStackView {
                    name: "Bronze dagger",
                    quantity: 1,
                    tier: Some(Tier::Bronze),
                },
            ],
            gear: vec![
                GearSlotView {
                    slot: "Head",
                    item: Some(("Rune full helm", Tier::Rune, "+30 def")),
                },
                GearSlotView {
                    slot: "Body",
                    item: Some(("Dragon chainbody", Tier::Dragon, "+81 def")),
                },
                GearSlotView {
                    slot: "Legs",
                    item: Some(("Rune platelegs", Tier::Rune, "+51 def")),
                },
                GearSlotView {
                    slot: "Weapon",
                    item: Some(("Dragon scimitar", Tier::Dragon, "+67 str")),
                },
                GearSlotView {
                    slot: "Shield",
                    item: Some(("Adamant kiteshield", Tier::Adamant, "+38 def")),
                },
                GearSlotView {
                    slot: "Gloves",
                    item: Some(("Mithril gloves", Tier::Mithril, "+8 def")),
                },
                GearSlotView {
                    slot: "Boots",
                    item: None,
                },
                GearSlotView {
                    slot: "Ring",
                    item: None,
                },
            ],
            dungeons: vec![
                DungeonView {
                    name: "Goblin Caves",
                    level: 10,
                    runs: 142,
                    last_result: "Cleared",
                    monsters: vec!["Goblin", "Hobgoblin", "Goblin chief"],
                    drops: vec!["Bronze dagger", "Coins", "Goblin mail"],
                },
                DungeonView {
                    name: "Taverley Dungeon",
                    level: 45,
                    runs: 61,
                    last_result: "Cleared",
                    monsters: vec!["Black knight", "Blue dragon", "Hellhound"],
                    drops: vec!["Blue dragonhide", "Dragon bones", "Rune med helm"],
                },
                DungeonView {
                    name: "Brimhaven Depths",
                    level: 80,
                    runs: 12,
                    last_result: "Fled at wave 4",
                    monsters: vec!["Steel dragon", "Black demon", "Greater demon"],
                    drops: vec!["Steel bar", "Dragon bones", "Rune longsword"],
                },
                DungeonView {
                    name: "Dragon's Lair",
                    level: 110,
                    runs: 0,
                    last_result: "Never entered",
                    monsters: vec!["Elder dragon", "Dragon whelp"],
                    drops: vec!["Dragon platebody", "Draconic visage"],
                },
            ],
            shop: vec![
                ShopItemView {
                    name: "Bronze pickaxe",
                    category: "Tools",
                    owned: 1,
                    price: 50,
                },
                ShopItemView {
                    name: "Rune pickaxe",
                    category: "Tools",
                    owned: 1,
                    price: 32_000,
                },
                ShopItemView {
                    name: "Dragon axe",
                    category: "Tools",
                    owned: 0,
                    price: 560_000,
                },
                ShopItemView {
                    name: "Shark",
                    category: "Food",
                    owned: 356,
                    price: 1_100,
                },
                ShopItemView {
                    name: "Lobster",
                    category: "Food",
                    owned: 40,
                    price: 300,
                },
                ShopItemView {
                    name: "Prayer potion",
                    category: "Potions",
                    owned: 45,
                    price: 9_800,
                },
                ShopItemView {
                    name: "Super attack",
                    category: "Potions",
                    owned: 12,
                    price: 2_400,
                },
                ShopItemView {
                    name: "Feather",
                    category: "Supplies",
                    owned: 2_400,
                    price: 4,
                },
                ShopItemView {
                    name: "Bow string",
                    category: "Supplies",
                    owned: 900,
                    price: 150,
                },
            ],
            combat_log: vec![
                "Taverley Dungeon | wave 3/3 cleared",
                "Defeated Blue dragon | +1,240 XP | Dragon bones",
                "Defeated Hellhound | +980 XP",
                "Ate Shark (+20 HP)",
                "Defeated Black knight | +540 XP | Coins x312",
            ],
            recent_sessions: vec![
                RecentSessionView {
                    skill: "Mining",
                    activity: "Runite ore",
                    result: "412 ore | +31,120 XP",
                },
                RecentSessionView {
                    skill: "Fishing",
                    activity: "Shark",
                    result: "286 sharks | +28,040 XP",
                },
                RecentSessionView {
                    skill: "Combat",
                    activity: "Taverley Dungeon",
                    result: "Cleared | 3 drops",
                },
            ],
            locked_town: vec![TownEntryView {
                name: "Monument",
                locked: Some("Requires Construction 50"),
            }],
            events: vec!["Collected 412 Runite ore | Level up: Mining 81".to_string()],
        }
    }
}

#[cfg(test)]
mod tests {
    use sdk::skills::xp::xp_for_level;

    use super::*;

    #[test]
    fn mock_levels_come_from_the_sdk_xp_table() {
        let game = MockGame::mock();
        let levels: Vec<(&str, u32)> = game.skills.iter().map(|s| (s.name, s.level())).collect();
        assert_eq!(
            levels,
            [
                ("Mining", 81),
                ("Fishing", 96),
                ("Woodcutting", 88),
                ("Farming", 68), // the old hand-written 64 did not match its XP
                ("Fletching", 92),
                ("Smithing", 77),
                ("Cooking", 99),
                ("Crafting", 70),
                ("Agility", 72),
                ("Prayer", 75),
                ("Thieving", 68),
            ]
        );
        assert!(
            game.skills
                .iter()
                .all(|s| (0.0..=1.0).contains(&s.progress()))
        );
    }

    #[test]
    fn collecting_levels_up_on_the_real_curve() {
        let mut game = MockGame::mock();
        let mining = game.skills.iter().position(|s| s.name == "Mining").unwrap();
        game.skills[mining].xp = xp_for_level(sdk::skills::Level::new(82)) - 1;
        game.session = Some(SessionView {
            skill: "Mining",
            activity: "Runite ore",
            started_at: 0.0,
            duration: 10.0,
            xp: 100,
        });
        game.collect(10.0);
        assert_eq!(game.skills[mining].level(), 82);
        assert!(game.events.last().unwrap().contains("Level up: Mining 82"));
    }

    #[test]
    fn prestige_points_come_from_the_sdk_rule() {
        let mut game = MockGame::mock();
        game.skills[0].xp = xp_for_level(sdk::skills::Level::MAX) - 1;
        assert_eq!(game.skills[0].prestige_points(), 0);
        game.skills[0].xp = xp_for_level(sdk::skills::Level::MAX);
        assert_eq!(game.skills[0].prestige_points(), 3);
    }
}
