//! Human-readable names, localization keys and colours for codex entries.

use bevy::prelude::Color;

use crate::game::game_logic_plugin::action::rules::movement::biome_cost;
use crate::ui::in_game_ui::theme;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff};
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::resource::{CommonKind, RareKind};
use crate::world::game_resources::data::unit::{UnitLevel, UnitType};
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::{Category, SubCategory};

// ---------------------------------------------------------------------------
// Races
// ---------------------------------------------------------------------------

/// `FireMages` / `fire_mages` -> `Fire Mages`.
pub fn race_display_name(id: &str) -> String {
    theme::race_display_name(id)
}

pub fn race_color(id: &str) -> Color {
    theme::race_color(id)
}

// ---------------------------------------------------------------------------
// Categories
// ---------------------------------------------------------------------------

pub fn category_key(category: Category) -> &'static str {
    match category {
        Category::Buildings => "buildings",
        Category::Skills => "cat_skills",
        Category::Effects => "cat_effects",
        Category::Resources => "resources",
        Category::Terrain => "terrain",
        Category::Units => "units",
    }
}

pub fn category_accent(category: Category) -> Color {
    match category {
        Category::Buildings => theme::RES_GOLD,
        Category::Skills => theme::MANA,
        Category::Effects => Color::srgb(0.647, 0.478, 0.867),
        Category::Resources => theme::RES_FOOD,
        Category::Terrain => Color::srgb(0.478, 0.690, 0.400),
        Category::Units => theme::ENEMY,
    }
}

pub fn sub_key(sub: SubCategory) -> &'static str {
    match sub {
        SubCategory::Buffs => "cat_buffs",
        SubCategory::Debuffs => "cat_debuffs",
        SubCategory::Common => "cat_common",
        SubCategory::Rare => "cat_rare",
    }
}

pub fn sub_accent(sub: SubCategory) -> Color {
    match sub {
        SubCategory::Buffs => Color::srgb(0.353, 0.741, 0.510),
        SubCategory::Debuffs => theme::ENEMY,
        SubCategory::Common => theme::RES_FOOD,
        SubCategory::Rare => theme::GOLD_TEXT,
    }
}

// ---------------------------------------------------------------------------
// Units
// ---------------------------------------------------------------------------

pub fn unit_key(unit: UnitType) -> &'static str {
    match unit {
        UnitType::DamageDealer => "unit_damage",
        UnitType::Support => "unit_support",
        UnitType::Skill => "unit_skill",
        UnitType::Helper => "unit_builder",
    }
}

pub fn unit_desc_key(unit: UnitType) -> &'static str {
    match unit {
        UnitType::DamageDealer => "unit_damage_desc",
        UnitType::Support => "unit_support_desc",
        UnitType::Skill => "unit_skill_desc",
        UnitType::Helper => "unit_builder_desc",
    }
}

pub fn unit_accent(unit: UnitType) -> Color {
    match unit {
        UnitType::DamageDealer => theme::ENEMY,
        UnitType::Support => Color::srgb(0.482, 0.773, 0.443),
        UnitType::Skill => theme::RES_SCIENCE,
        UnitType::Helper => theme::RES_GOLD,
    }
}

pub fn unit_level_roman(level: UnitLevel) -> &'static str {
    match level {
        UnitLevel::Beginner => "I",
        UnitLevel::Master => "II",
        UnitLevel::Holy => "III",
    }
}

// ---------------------------------------------------------------------------
// Buildings
// ---------------------------------------------------------------------------

pub fn building_key(building: BuildingType) -> &'static str {
    match building {
        BuildingType::Capital => "building_capital",
        BuildingType::CapturedCity => "building_captured_city",
        BuildingType::BarbarianCity => "building_barbarian_city",
        BuildingType::House => "building_house",
        BuildingType::MediumBuilding => "building_medium",
        BuildingType::LargeBuilding => "building_large",
        BuildingType::ResearchCenter => "building_research",
        BuildingType::UniqueRaceBuilding => "building_unique",
        BuildingType::Watchtower => "building_watchtower",
        BuildingType::Beacon => "building_beacon",
        BuildingType::DarkIdol => "building_dark_idol",
        BuildingType::ProtectionTotem => "building_protection_totem",
        BuildingType::Ward => "building_ward",
        BuildingType::Road => "building_road",
        BuildingType::Bridge => "building_bridge",
        BuildingType::TeleportGate => "building_teleport_gate",
        BuildingType::Fortification => "building_fortification",
        BuildingType::Wall => "building_wall",
        BuildingType::FieldCamp => "building_field_camp",
        BuildingType::Mine => "building_mine",
        BuildingType::RallyPoint => "building_rally_point",
        BuildingType::Forge => "building_forge",
        BuildingType::ManaSource => "building_mana_source",
        BuildingType::ManaAccumulator => "building_mana_accumulator",
        BuildingType::SoulCollector => "building_soul_collector",
        BuildingType::Infirmary => "building_infirmary",
        BuildingType::ManaShield => "building_mana_shield",
    }
}

pub fn building_desc_key(building: BuildingType) -> &'static str {
    match building {
        BuildingType::Capital => "building_capital_desc",
        BuildingType::CapturedCity => "building_captured_city_desc",
        BuildingType::BarbarianCity => "building_barbarian_city_desc",
        BuildingType::House => "building_house_desc",
        BuildingType::MediumBuilding => "building_medium_desc",
        BuildingType::LargeBuilding => "building_large_desc",
        BuildingType::ResearchCenter => "building_research_desc",
        BuildingType::UniqueRaceBuilding => "building_unique_desc",
        BuildingType::Watchtower => "building_watchtower_desc",
        BuildingType::Beacon => "building_beacon_desc",
        BuildingType::DarkIdol => "building_dark_idol_desc",
        BuildingType::ProtectionTotem => "building_protection_totem_desc",
        BuildingType::Ward => "building_ward_desc",
        BuildingType::Road => "building_road_desc",
        BuildingType::Bridge => "building_bridge_desc",
        BuildingType::TeleportGate => "building_teleport_gate_desc",
        BuildingType::Fortification => "building_fortification_desc",
        BuildingType::Wall => "building_wall_desc",
        BuildingType::FieldCamp => "building_field_camp_desc",
        BuildingType::Mine => "building_mine_desc",
        BuildingType::RallyPoint => "building_rally_point_desc",
        BuildingType::Forge => "building_forge_desc",
        BuildingType::ManaSource => "building_mana_source_desc",
        BuildingType::ManaAccumulator => "building_mana_accumulator_desc",
        BuildingType::SoulCollector => "building_soul_collector_desc",
        BuildingType::Infirmary => "building_infirmary_desc",
        BuildingType::ManaShield => "building_mana_shield_desc",
    }
}

pub fn building_level_roman(level: BuildingLevel) -> &'static str {
    match level {
        BuildingLevel::Standard => "I",
        BuildingLevel::Advanced => "II",
        BuildingLevel::Complex => "III",
    }
}

// ---------------------------------------------------------------------------
// Resources
// ---------------------------------------------------------------------------

pub fn common_key(kind: CommonKind) -> &'static str {
    match kind {
        CommonKind::Food => "resource_food",
        CommonKind::Gold => "resource_gold",
        CommonKind::Science => "resource_science",
    }
}

pub fn common_desc_key(kind: CommonKind) -> &'static str {
    match kind {
        CommonKind::Food => "resource_food_desc",
        CommonKind::Gold => "resource_gold_desc",
        CommonKind::Science => "resource_science_desc",
    }
}

pub fn common_color(kind: CommonKind) -> Color {
    match kind {
        CommonKind::Food => theme::RES_FOOD,
        CommonKind::Gold => theme::RES_GOLD,
        CommonKind::Science => theme::RES_SCIENCE,
    }
}

pub fn rare_key(kind: RareKind) -> &'static str {
    match kind {
        RareKind::ManaScroll => "rare_mana_scroll",
        RareKind::HealScroll => "rare_heal_scroll",
        RareKind::AttackScroll => "rare_attack_scroll",
        RareKind::RevealScroll => "rare_reveal_scroll",
    }
}

pub fn rare_desc_key(kind: RareKind) -> &'static str {
    match kind {
        RareKind::ManaScroll => "rare_mana_scroll_desc",
        RareKind::HealScroll => "rare_heal_scroll_desc",
        RareKind::AttackScroll => "rare_attack_scroll_desc",
        RareKind::RevealScroll => "rare_reveal_scroll_desc",
    }
}

// ---------------------------------------------------------------------------
// Terrain
// ---------------------------------------------------------------------------

pub fn terrain_key(terrain: Option<BiomeType>) -> &'static str {
    match terrain.and_then(BiomeType::terrain_entry) {
        Some(BiomeType::SmallBiome) => "biome_small",
        Some(BiomeType::MediumBiome) => "biome_medium",
        Some(BiomeType::LargeBiome) => "biome_large",
        _ => "biome_void",
    }
}

pub fn terrain_desc_key(terrain: Option<BiomeType>) -> &'static str {
    match terrain.and_then(BiomeType::terrain_entry) {
        Some(BiomeType::SmallBiome) => "biome_small_desc",
        Some(BiomeType::MediumBiome) => "biome_medium_desc",
        Some(BiomeType::LargeBiome) => "biome_large_desc",
        _ => "biome_void_desc",
    }
}

pub fn terrain_color(terrain: Option<BiomeType>) -> Color {
    match terrain.and_then(BiomeType::terrain_entry) {
        Some(BiomeType::SmallBiome) => theme::RES_FOOD,
        Some(BiomeType::MediumBiome) => theme::RES_GOLD,
        Some(BiomeType::LargeBiome) => theme::RES_SCIENCE,
        _ => theme::MANA,
    }
}

/// Movement cost of a terrain type. `None` means it cannot be entered.
pub fn terrain_move_cost(terrain: Option<BiomeType>) -> Option<u8> {
    let cost = biome_cost(terrain.and_then(BiomeType::terrain_entry));
    (cost > 0).then_some(cost)
}

// ---------------------------------------------------------------------------
// Effects
// ---------------------------------------------------------------------------

pub fn buff_key(buff: &Buff) -> &'static str {
    match buff {
        Buff::Heal { .. } => "buff_heal",
        Buff::Cleanse => "buff_cleanse",
        Buff::DamageBuff { .. } => "buff_damage",
        Buff::DefenseBuff { .. } => "buff_defense",
        Buff::HealthBuff { .. } => "buff_health",
        Buff::MovementBuff { .. } => "buff_movement",
        Buff::DamageReflection { .. } => "buff_damage_reflection",
        Buff::Summon { .. } => "buff_summon",
        Buff::VulnerabilityBuff { .. } => "buff_vulnerability",
    }
}

pub fn buff_desc_key(buff: &Buff) -> &'static str {
    match buff {
        Buff::Heal { .. } => "buff_heal_desc",
        Buff::Cleanse => "buff_cleanse_desc",
        Buff::DamageBuff { .. } => "buff_damage_desc",
        Buff::DefenseBuff { .. } => "buff_defense_desc",
        Buff::HealthBuff { .. } => "buff_health_desc",
        Buff::MovementBuff { .. } => "buff_movement_desc",
        Buff::DamageReflection { .. } => "buff_damage_reflection_desc",
        Buff::Summon { .. } => "buff_summon_desc",
        Buff::VulnerabilityBuff { .. } => "buff_vulnerability_desc",
    }
}

pub fn buff_accent(buff: &Buff) -> Color {
    match buff {
        Buff::DamageBuff { .. } => theme::ENEMY,
        Buff::DefenseBuff { .. } | Buff::DamageReflection { .. } => {
            Color::srgb(0.706, 0.733, 0.780)
        }
        Buff::Heal { .. } | Buff::HealthBuff { .. } => Color::srgb(0.404, 0.729, 0.365),
        Buff::MovementBuff { .. } => theme::MOVE_POINT,
        Buff::Summon { .. } => Color::srgb(0.647, 0.478, 0.867),
        Buff::Cleanse | Buff::VulnerabilityBuff { .. } => theme::RES_SCIENCE,
    }
}

pub fn debuff_key(debuff: &Debuff) -> &'static str {
    match debuff {
        Debuff::SustainedDamage { .. } => "debuff_sustained_damage",
        Debuff::Stun { .. } => "debuff_stun",
        Debuff::Freeze { .. } => "debuff_freeze",
        Debuff::Root { .. } => "debuff_root",
        Debuff::Silence { .. } => "debuff_silence",
        Debuff::Parasite { .. } => "debuff_parasite",
        Debuff::DamageDebuff { .. } => "debuff_damage",
        Debuff::DefenseDebuff { .. } => "debuff_defense",
        Debuff::IgnoreDefense => "debuff_ignore_defense",
        Debuff::HealthDebuff { .. } => "debuff_health",
        Debuff::Slowdown { .. } => "debuff_slowdown",
        Debuff::RangeDebuff { .. } => "debuff_range",
    }
}

pub fn debuff_desc_key(debuff: &Debuff) -> &'static str {
    match debuff {
        Debuff::SustainedDamage { .. } => "debuff_sustained_damage_desc",
        Debuff::Stun { .. } => "debuff_stun_desc",
        Debuff::Freeze { .. } => "debuff_freeze_desc",
        Debuff::Root { .. } => "debuff_root_desc",
        Debuff::Silence { .. } => "debuff_silence_desc",
        Debuff::Parasite { .. } => "debuff_parasite_desc",
        Debuff::DamageDebuff { .. } => "debuff_damage_desc",
        Debuff::DefenseDebuff { .. } => "debuff_defense_desc",
        Debuff::IgnoreDefense => "debuff_ignore_defense_desc",
        Debuff::HealthDebuff { .. } => "debuff_health_desc",
        Debuff::Slowdown { .. } => "debuff_slowdown_desc",
        Debuff::RangeDebuff { .. } => "debuff_range_desc",
    }
}

pub fn debuff_accent(debuff: &Debuff) -> Color {
    match debuff {
        Debuff::Stun { .. }
        | Debuff::Freeze { .. }
        | Debuff::Root { .. }
        | Debuff::Silence { .. } => theme::MANA,
        Debuff::IgnoreDefense => Color::srgb(0.878, 0.420, 0.353),
        _ => theme::ENEMY,
    }
}

// ---------------------------------------------------------------------------
// Effect instance values
// ---------------------------------------------------------------------------

/// Numeric values of one buff instance as `(label key, value)` pairs.
pub fn buff_values(buff: &Buff) -> Vec<(&'static str, u16)> {
    match buff {
        Buff::Heal {
            health,
            duration,
            turns_offset,
        } => vec![
            ("health", *health),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Buff::Cleanse => Vec::new(),
        Buff::DamageBuff {
            damage,
            duration,
            turns_offset,
        } => vec![
            ("damage", *damage),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Buff::DefenseBuff {
            defense,
            duration,
            turns_offset,
        } => vec![
            ("stat_defense", *defense),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Buff::HealthBuff {
            health,
            duration,
            turns_offset,
        } => vec![
            ("health", *health),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Buff::MovementBuff {
            movement_points,
            duration,
            turns_offset,
        } => vec![
            ("move_points", *movement_points),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Buff::DamageReflection {
            damage,
            duration,
            turns_offset,
        } => vec![
            ("damage", *damage),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Buff::Summon {
            attack,
            defense,
            health,
            range,
            movement_points,
            duration,
        } => vec![
            ("stat_attack", *attack as u16),
            ("stat_defense", *defense as u16),
            ("health", *health as u16),
            ("range", *range as u16),
            ("move_points", *movement_points as u16),
            ("stat_duration", *duration as u16),
        ],
        Buff::VulnerabilityBuff {
            duration,
            turns_offset,
        } => vec![
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
    }
}

/// Numeric values of one debuff instance as `(label key, value)` pairs.
pub fn debuff_values(debuff: &Debuff) -> Vec<(&'static str, u16)> {
    match debuff {
        Debuff::SustainedDamage {
            damage,
            duration,
            turns_offset,
        } => vec![
            ("damage", *damage),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::Stun {
            duration,
            turns_offset,
        }
        | Debuff::Freeze {
            duration,
            turns_offset,
        }
        | Debuff::Root {
            duration,
            turns_offset,
        }
        | Debuff::Silence {
            duration,
            turns_offset,
        } => vec![
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::Parasite {
            health,
            duration,
            turns_offset,
        } => vec![
            ("health", *health),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::DamageDebuff {
            attack,
            duration,
            turns_offset,
        } => vec![
            ("stat_attack", *attack),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::DefenseDebuff {
            defense,
            duration,
            turns_offset,
        } => vec![
            ("stat_defense", *defense),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::IgnoreDefense => Vec::new(),
        Debuff::HealthDebuff {
            health,
            duration,
            turns_offset,
        } => vec![
            ("health", *health),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::Slowdown {
            movement_points,
            duration,
            turns_offset,
        } => vec![
            ("move_points", *movement_points),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
        Debuff::RangeDebuff {
            range,
            duration,
            turns_offset,
        } => vec![
            ("range", *range),
            ("stat_duration", *duration),
            ("stat_turns_offset", *turns_offset),
        ],
    }
}
