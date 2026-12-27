use bevy::prelude::{Bundle, Component};
use serde::Deserialize;

use crate::world::components::{Cost, Food, Gold, Id, PlayerRace, Science};
use crate::world::game_resources::data::buffs_and_debuffs::{Buffs, Debuffs};

pub const BUILDING_LEVELS: usize = 3;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingLevel {
    Standard = 0,
    Advanced = 1,
    Complex = 2,
}

impl BuildingLevel {
    pub const ALL: [BuildingLevel; BUILDING_LEVELS] = [
        BuildingLevel::Standard,
        BuildingLevel::Advanced,
        BuildingLevel::Complex,
    ];

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Standard => Some(Self::Advanced),
            Self::Advanced => Some(Self::Complex),
            Self::Complex => None,
        }
    }
}

/// Tree branch the building belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingBranch {
    /// Cities and capitals.
    Core,
    /// Legacy economic / biome buildings.
    Economy,
    /// Eye and Will — situational border buildings.
    EyeAndWill,
    /// Paths — roads, bridges, gates, walls. No upgrades.
    Paths,
    /// War — field buildings.
    War,
    /// Support — mana, healing, shields.
    Support,
}

/// Where a building can be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingPlacement {
    SmallBiome,
    MediumBiome,
    LargeBiome,
    /// Any biome owned by the player.
    AnyOwnedBiome,
    /// Void. Used for the bridge.
    Void,
    /// Not a separate building, but an enhancement of an existing one.
    ExistingOwnBuilding,
}

/// Building effect at a level. Numbers scale with the level.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BuildingEffect {
    #[default]
    None,
    /// Aura for allied units within `radius` (in tiles).
    Aura {
        attack: u16,
        defense: u16,
        radius: u16,
    },
    /// Pulls adjacent foreign/neutral tiles over `turns` turns.
    Claim { radius: u16, turns: u16 },
    /// Blocks / rolls back foreign claim within `radius`.
    Ward { radius: u16 },
    /// Extra movement points on a road tile.
    Road { movement_bonus: u16 },
    /// Passage over the void.
    Bridge,
    /// Teleport point; works in a pair with the other gate.
    Teleport,
    /// Enhancement of an existing building.
    Fortify { health: u16, defense: u16 },
    /// Tile is impassable.
    Wall,
    /// Camp: allows building, gathering and hauling resources.
    FieldCamp,
    /// One-shot trap for the enemy.
    Trap { damage: u16 },
    /// Unit hire discount in percent.
    SpawnDiscount { percent: u16 },
    /// Increases the owner's maximum mana.
    MaxMana { amount: u16 },
    /// Increases mana regeneration per turn.
    ManaRegen { amount: u16 },
    /// Adds mana for every enemy killed.
    SoulCollector { mana_per_kill: u16 },
    /// Heals allied units between turns.
    Heal { health: u16 },
    /// Applies a shield to allied units.
    ManaShield { health: u16 },
}

#[derive(Component, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingType {
    // --- Existing cities and economy ---
    Capital,
    CapturedCity,
    BarbarianCity,
    House,
    MediumBuilding,
    LargeBuilding,
    ResearchCenter,

    // --- Eye and Will ---
    Watchtower,
    Beacon,
    DarkIdol,
    ProtectionTotem,
    Ward,

    // --- Paths (no upgrades) ---
    Road,
    Bridge,
    TeleportGate,
    Fortification,
    Wall,

    // --- War ---
    FieldCamp,
    Mine,
    RallyPoint,
    Forge,

    // --- Support ---
    ManaSource,
    ManaAccumulator,
    SoulCollector,
    Infirmary,
    ManaShield,
}

impl BuildingType {
    /// Every building type in declaration order.
    pub const ALL: [BuildingType; 26] = [
        BuildingType::Capital,
        BuildingType::CapturedCity,
        BuildingType::BarbarianCity,
        BuildingType::House,
        BuildingType::MediumBuilding,
        BuildingType::LargeBuilding,
        BuildingType::ResearchCenter,
        BuildingType::Watchtower,
        BuildingType::Beacon,
        BuildingType::DarkIdol,
        BuildingType::ProtectionTotem,
        BuildingType::Ward,
        BuildingType::Road,
        BuildingType::Bridge,
        BuildingType::TeleportGate,
        BuildingType::Fortification,
        BuildingType::Wall,
        BuildingType::FieldCamp,
        BuildingType::Mine,
        BuildingType::RallyPoint,
        BuildingType::Forge,
        BuildingType::ManaSource,
        BuildingType::ManaAccumulator,
        BuildingType::SoulCollector,
        BuildingType::Infirmary,
        BuildingType::ManaShield,
    ];
}

pub const ECONOMY_BUILDINGS: [BuildingType; 4] = [
    BuildingType::House,
    BuildingType::MediumBuilding,
    BuildingType::LargeBuilding,
    BuildingType::ResearchCenter,
];

pub const EYE_AND_WILL_BUILDINGS: [BuildingType; 5] = [
    BuildingType::Watchtower,
    BuildingType::Beacon,
    BuildingType::DarkIdol,
    BuildingType::ProtectionTotem,
    BuildingType::Ward,
];

pub const PATH_BUILDINGS: [BuildingType; 5] = [
    BuildingType::Road,
    BuildingType::Bridge,
    BuildingType::TeleportGate,
    BuildingType::Fortification,
    BuildingType::Wall,
];

pub const WAR_BUILDINGS: [BuildingType; 4] = [
    BuildingType::FieldCamp,
    BuildingType::Mine,
    BuildingType::RallyPoint,
    BuildingType::Forge,
];

pub const SUPPORT_BUILDINGS: [BuildingType; 5] = [
    BuildingType::ManaSource,
    BuildingType::ManaAccumulator,
    BuildingType::SoulCollector,
    BuildingType::Infirmary,
    BuildingType::ManaShield,
];

impl BuildingBranch {
    /// Branches shown in the helper building-tree panel, in display order.
    pub const TREE_BRANCHES: [BuildingBranch; 5] = [
        BuildingBranch::Economy,
        BuildingBranch::EyeAndWill,
        BuildingBranch::Paths,
        BuildingBranch::War,
        BuildingBranch::Support,
    ];

    /// Buildings of this branch in display order. `Core` has no tree panel.
    pub fn buildings(self) -> &'static [BuildingType] {
        use BuildingBranch::*;
        match self {
            Core => &[],
            Economy => &ECONOMY_BUILDINGS,
            EyeAndWill => &EYE_AND_WILL_BUILDINGS,
            Paths => &PATH_BUILDINGS,
            War => &WAR_BUILDINGS,
            Support => &SUPPORT_BUILDINGS,
        }
    }

    /// Shared icon path for the tree panel, relative to `assets/`.
    /// `Core` (cities) has no branch icon.
    pub fn icon_path(self) -> Option<&'static str> {
        use BuildingBranch::*;
        Some(match self {
            Core => return None,
            Economy => "core/shared/icons/branches/economy.png",
            EyeAndWill => "core/shared/icons/branches/eye_and_will.png",
            Paths => "core/shared/icons/branches/paths.png",
            War => "core/shared/icons/branches/war.png",
            Support => "core/shared/icons/branches/support.png",
        })
    }
}

impl BuildingType {
    /// Model path for buildings shared by every race, relative to `assets/`.
    /// `Capital` and `CapturedCity` are race-specific and return `None`.
    pub fn shared_model_path(&self) -> Option<&'static str> {
        use BuildingType::*;
        Some(match self {
            Capital | CapturedCity => return None,
            BarbarianCity => "models/barbarian_city.glb#Scene0",
            House => "models/house.glb#Scene0",
            MediumBuilding => "models/medium_building.glb#Scene0",
            LargeBuilding => "models/large_building.glb#Scene0",
            ResearchCenter => "models/research_center.glb#Scene0",
            Watchtower => "models/watchtower.glb#Scene0",
            Beacon => "models/beacon.glb#Scene0",
            DarkIdol => "models/dark_idol.glb#Scene0",
            ProtectionTotem => "models/protection_totem.glb#Scene0",
            Ward => "models/ward.glb#Scene0",
            Road => "models/road.glb#Scene0",
            Bridge => "models/bridge.glb#Scene0",
            TeleportGate => "models/teleport_gate.glb#Scene0",
            Fortification => "models/fortification.glb#Scene0",
            Wall => "models/wall.glb#Scene0",
            FieldCamp => "models/field_camp.glb#Scene0",
            Mine => "models/mine.glb#Scene0",
            RallyPoint => "models/rally_point.glb#Scene0",
            Forge => "models/forge.glb#Scene0",
            ManaSource => "models/mana_source.glb#Scene0",
            ManaAccumulator => "models/mana_accumulator.glb#Scene0",
            SoulCollector => "models/soul_collector.glb#Scene0",
            Infirmary => "models/infirmary.glb#Scene0",
            ManaShield => "models/mana_shield.glb#Scene0",
        })
    }

    /// Icon path for shared building icons, relative to `assets/`.
    /// `Capital` and `CapturedCity` icons are race-specific and return `None`.
    pub fn icon_path(&self) -> Option<&'static str> {
        use BuildingType::*;
        Some(match self {
            Capital | CapturedCity => return None,
            BarbarianCity => "models/previews/barbarian_city.png",
            House => "models/previews/house.png",
            MediumBuilding => "models/previews/medium_building.png",
            LargeBuilding => "models/previews/large_building.png",
            ResearchCenter => "models/previews/research_center.png",
            Watchtower => "models/previews/watchtower.png",
            Beacon => "models/previews/beacon.png",
            DarkIdol => "models/previews/dark_idol.png",
            ProtectionTotem => "models/previews/protection_totem.png",
            Ward => "models/previews/ward.png",
            Road => "models/previews/road.png",
            Bridge => "models/previews/bridge.png",
            TeleportGate => "models/previews/teleport_gate.png",
            Fortification => "models/previews/fortification.png",
            Wall => "models/previews/wall.png",
            FieldCamp => "models/previews/field_camp.png",
            Mine => "models/previews/mine.png",
            RallyPoint => "models/previews/rally_point.png",
            Forge => "models/previews/forge.png",
            ManaSource => "models/previews/mana_source.png",
            ManaAccumulator => "models/previews/mana_accumulator.png",
            SoulCollector => "models/previews/soul_collector.png",
            Infirmary => "models/previews/infirmary.png",
            ManaShield => "models/previews/mana_shield.png",
        })
    }

    pub fn branch(&self) -> BuildingBranch {
        use BuildingType::*;
        match self {
            Capital | CapturedCity | BarbarianCity => BuildingBranch::Core,
            House | MediumBuilding | LargeBuilding | ResearchCenter => BuildingBranch::Economy,
            Watchtower | Beacon | DarkIdol | ProtectionTotem | Ward => BuildingBranch::EyeAndWill,
            Road | Bridge | TeleportGate | Fortification | Wall => BuildingBranch::Paths,
            FieldCamp | Mine | RallyPoint | Forge => BuildingBranch::War,
            ManaSource | ManaAccumulator | SoulCollector | Infirmary | ManaShield => {
                BuildingBranch::Support
            }
        }
    }

    pub fn placement(&self) -> BuildingPlacement {
        use BuildingType::*;
        match self {
            House | ResearchCenter => BuildingPlacement::SmallBiome,
            MediumBuilding => BuildingPlacement::MediumBiome,
            LargeBuilding => BuildingPlacement::LargeBiome,
            Bridge => BuildingPlacement::Void,
            Fortification => BuildingPlacement::ExistingOwnBuilding,
            // New branches are not tied to a biome size, but require an owned biome.
            Watchtower | Beacon | DarkIdol | ProtectionTotem | Ward | Road | TeleportGate
            | Wall | FieldCamp | Mine | RallyPoint | Forge | ManaSource | ManaAccumulator
            | SoulCollector | Infirmary | ManaShield => BuildingPlacement::AnyOwnedBiome,
            Capital | CapturedCity | BarbarianCity => BuildingPlacement::AnyOwnedBiome,
        }
    }

    /// All branches except Paths have upgrades.
    pub fn has_upgrades(&self) -> bool {
        !matches!(self.branch(), BuildingBranch::Paths)
    }

    pub fn is_teleport_gate(&self) -> bool {
        matches!(self, BuildingType::TeleportGate)
    }

    pub fn is_wall(&self) -> bool {
        matches!(self, BuildingType::Wall)
    }

    pub fn is_mine(&self) -> bool {
        matches!(self, BuildingType::Mine)
    }

    /// Science needed to unlock this building. Cities and economy buildings
    /// cost `0` and are available from the start; tree buildings cost science.
    /// Roots (20) -> second tier (40) -> third tier (80) pace the tree so that
    /// the first roots appear after the opening expansion turns.
    pub fn unlock_science(&self) -> Science {
        use BuildingType::*;
        match self {
            // Cities and economy buildings are always available.
            Capital | CapturedCity | BarbarianCity | House | MediumBuilding | LargeBuilding
            | ResearchCenter => 0,
            // Eye and Will
            Watchtower | Road | FieldCamp | ManaSource => 20,
            Beacon | ProtectionTotem | Bridge | Fortification | Mine | RallyPoint
            | ManaAccumulator | Infirmary => 40,
            DarkIdol | Ward | TeleportGate | Wall | Forge | SoulCollector | ManaShield => 80,
        }
    }

    /// Parent of this building in the building tree. Roots and buildings
    /// outside the tree have no parent.
    pub fn tree_parent(&self) -> Option<BuildingType> {
        use BuildingType::*;
        Some(match self {
            Watchtower | Road | FieldCamp | ManaSource => return None,
            Beacon | ProtectionTotem => Watchtower,
            DarkIdol => Beacon,
            Ward => ProtectionTotem,
            Bridge | Fortification => Road,
            TeleportGate => Bridge,
            Wall => Fortification,
            Mine | RallyPoint => FieldCamp,
            Forge => RallyPoint,
            ManaAccumulator | Infirmary => ManaSource,
            SoulCollector => ManaAccumulator,
            ManaShield => Infirmary,
            Capital | CapturedCity | BarbarianCity | House | MediumBuilding | LargeBuilding
            | ResearchCenter => return None,
        })
    }
}

#[derive(Component, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingStats {
    pub health: u16,
    pub defense: u16,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Yields {
    pub gold: Gold,
    pub food: Food,
    pub science: Science,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingUtility {
    /// Population / housing capacity.
    pub housing: u16,

    /// How many units can spawn simultaneously
    /// or how much spawn capacity the building provides.
    pub spawn_capacity: u16,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfluenceRadius {
    control_radius: u16,
    see_radius: u16,
}

#[derive(Deserialize, Debug, Clone, Copy)]
pub struct BuildingLevelStats {
    influence_radius: InfluenceRadius, // 32
    combat_stats: BuildingStats,       // 32
    yields: Yields,                    // 64
    economy: Cost,                     // 32
    building_utility: BuildingUtility, // 32
    #[serde(default)]
    effect: BuildingEffect,
}

impl BuildingLevelStats {
    pub fn health(&self) -> u16 {
        self.combat_stats.health
    }
    pub fn defense(&self) -> u16 {
        self.combat_stats.defense
    }
    pub fn upgrade_cost(&self) -> Gold {
        self.economy.new_level_cost
    }
    pub fn maintenance(&self) -> Gold {
        self.economy.maintenance
    }
    pub fn housing(&self) -> u16 {
        self.building_utility.housing
    }
    pub fn spawn_capacity(&self) -> u16 {
        self.building_utility.spawn_capacity
    }
    pub fn gold(&self) -> Gold {
        self.yields.gold
    }
    pub fn food(&self) -> Food {
        self.yields.food
    }
    pub fn science(&self) -> Science {
        self.yields.science
    }
    pub fn control_radius(&self) -> u16 {
        self.influence_radius.control_radius
    }
    pub fn see_radius(&self) -> u16 {
        self.influence_radius.see_radius
    }
    pub fn effect(&self) -> BuildingEffect {
        self.effect
    }
}

#[derive(Component, Deserialize, Debug, Clone)]
pub struct Levels(pub [BuildingLevelStats; BUILDING_LEVELS]);

impl Levels {
    pub fn stats(&self, level: BuildingLevel) -> &BuildingLevelStats {
        &self.0[level as usize]
    }
    /// Building levels. For buildings without upgrades, only Standard is shown.
    pub fn available_levels(&self, upgradable: bool) -> &[BuildingLevelStats] {
        if upgradable { &self.0 } else { &self.0[..1] }
    }

    /// Gold needed to move from `level` to the next level (the next level's
    /// `new_level_cost`), or `None` when the building is already at max level.
    pub fn next_upgrade_cost(&self, level: BuildingLevel) -> Option<Gold> {
        level.next().map(|next| self.stats(next).upgrade_cost())
    }
}

#[derive(Bundle, Deserialize, Debug, Clone)]
pub struct BuildingData {
    pub building_type: BuildingType,
    pub levels: Levels,
}

impl BuildingData {
    pub fn stats(&self, level: BuildingLevel) -> &BuildingLevelStats {
        &self.levels.0[level as usize]
    }

    /// Build cost — the Standard level cost.
    pub fn build_cost(&self) -> Gold {
        self.stats(BuildingLevel::Standard).upgrade_cost()
    }

    pub fn upgradable(&self) -> bool {
        self.building_type.has_upgrades()
    }

    /// Building data by its type.
    pub fn from_type(building_type: BuildingType) -> Option<Self> {
        Some(match building_type {
            BuildingType::Capital => CAPITAL,
            BuildingType::CapturedCity => CAPTURED_CITY,
            BuildingType::BarbarianCity => BARBARIAN_CITY,

            BuildingType::House => HOUSE,
            BuildingType::MediumBuilding => MEDIUM_BUILDING,
            BuildingType::LargeBuilding => LARGE_BUILDING,
            BuildingType::ResearchCenter => RESEARCH_CENTER,
            BuildingType::Watchtower => WATCHTOWER,
            BuildingType::Beacon => BEACON,
            BuildingType::DarkIdol => DARK_IDOL,
            BuildingType::ProtectionTotem => PROTECTION_TOTEM,
            BuildingType::Ward => WARD,
            BuildingType::Road => ROAD,
            BuildingType::Bridge => BRIDGE,
            BuildingType::TeleportGate => TELEPORT_GATE,
            BuildingType::Fortification => FORTIFICATION,
            BuildingType::Wall => WALL,
            BuildingType::FieldCamp => FIELD_CAMP,
            BuildingType::Mine => MINE,
            BuildingType::RallyPoint => RALLY_POINT,
            BuildingType::Forge => FORGE,
            BuildingType::ManaSource => MANA_SOURCE,
            BuildingType::ManaAccumulator => MANA_ACCUMULATOR,
            BuildingType::SoulCollector => SOUL_COLLECTOR,
            BuildingType::Infirmary => INFIRMARY,
            BuildingType::ManaShield => MANA_SHIELD,
        })
    }
}

/// Enhancement applied to an existing building (e.g. by Fortification).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fortified {
    pub health_bonus: u16,
    pub defense_bonus: u16,
}

#[allow(clippy::too_many_arguments)]
const fn level(
    control_radius: u16,
    see_radius: u16,
    health: u16,
    defense: u16,
    gold: Gold,
    food: Food,
    science: Science,
    new_level_cost: Gold,
    maintenance: Gold,
    housing: u16,
    spawn_capacity: u16,
) -> BuildingLevelStats {
    level_with(
        control_radius,
        see_radius,
        health,
        defense,
        gold,
        food,
        science,
        new_level_cost,
        maintenance,
        housing,
        spawn_capacity,
        BuildingEffect::None,
    )
}

#[allow(clippy::too_many_arguments)]
const fn level_with(
    control_radius: u16,
    see_radius: u16,
    health: u16,
    defense: u16,
    gold: Gold,
    food: Food,
    science: Science,
    new_level_cost: Gold,
    maintenance: Gold,
    housing: u16,
    spawn_capacity: u16,
    effect: BuildingEffect,
) -> BuildingLevelStats {
    BuildingLevelStats {
        influence_radius: InfluenceRadius {
            control_radius,
            see_radius,
        },
        combat_stats: BuildingStats { health, defense },
        yields: Yields {
            gold,
            food,
            science,
        },
        economy: Cost {
            new_level_cost,
            maintenance,
        },
        building_utility: BuildingUtility {
            housing,
            spawn_capacity,
        },
        effect,
    }
}

/// A building without upgrades: all levels in `Levels` are filled with the same set
/// of stats, but `upgrade_entity` and UI do not allow upgrading it.
#[allow(clippy::too_many_arguments)]
const fn single_level(
    control_radius: u16,
    see_radius: u16,
    health: u16,
    defense: u16,
    gold: Gold,
    food: Food,
    science: Science,
    build_cost: Gold,
    maintenance: Gold,
    housing: u16,
    spawn_capacity: u16,
    effect: BuildingEffect,
) -> Levels {
    let stats = level_with(
        control_radius,
        see_radius,
        health,
        defense,
        gold,
        food,
        science,
        build_cost,
        maintenance,
        housing,
        spawn_capacity,
        effect,
    );
    Levels([stats, stats, stats])
}

#[derive(Bundle, Debug, Clone)]
pub struct Building {
    pub id: Id,
    pub player_race: PlayerRace,
    pub level: BuildingLevel,
    pub building_data: BuildingData,
    pub active_buffs: Buffs,
    pub active_debuffs: Debuffs,
}

//---------------------------------------------------------------------------------------------------------------------------//
// Existing buildings

pub const CAPITAL: BuildingData = BuildingData {
    building_type: BuildingType::Capital,
    levels: Levels([
        level(1, 2, 400, 100, 10, 10, 0, 50, 0, 5, 1),
        level(2, 3, 650, 250, 20, 12, 0, 75, 0, 10, 2),
        level(3, 4, 1000, 450, 32, 15, 0, 120, 0, 20, 3),
    ]),
};

pub const CAPTURED_CITY: BuildingData = BuildingData {
    building_type: BuildingType::CapturedCity,
    levels: Levels([
        level(1, 2, 250, 50, 4, 2, 0, 35, 0, 2, 0),
        level(2, 3, 450, 140, 10, 6, 0, 60, 0, 5, 0),
        level(3, 4, 700, 260, 20, 12, 0, 90, 0, 10, 0),
    ]),
};

pub const BARBARIAN_CITY: BuildingData = BuildingData {
    building_type: BuildingType::BarbarianCity,
    levels: Levels([
        level(1, 2, 300, 60, 5, 0, 0, 35, 0, 0, 0),
        level(2, 3, 450, 150, 15, 0, 0, 60, 0, 0, 0),
        level(3, 4, 600, 230, 30, 0, 0, 90, 0, 0, 0),
    ]),
};

// spawns only on small biome
pub const HOUSE: BuildingData = BuildingData {
    building_type: BuildingType::House,
    levels: Levels([
        level(0, 0, 80, 10, 0, 0, 0, 10, 0, 5, 0),
        level(0, 0, 160, 30, 0, 0, 0, 25, 0, 12, 0),
        level(0, 0, 300, 60, 0, 0, 0, 50, 0, 20, 0),
    ]),
};

// spawns only on medium biome
pub const MEDIUM_BUILDING: BuildingData = BuildingData {
    building_type: BuildingType::MediumBuilding,
    levels: Levels([
        level(0, 0, 120, 25, 5, 15, 0, 20, 2, 0, 0),
        level(0, 0, 250, 70, 10, 25, 0, 20, 4, 0, 0),
        level(0, 0, 450, 140, 16, 40, 0, 40, 6, 0, 0),
    ]),
};

// spawns only on large biome
pub const LARGE_BUILDING: BuildingData = BuildingData {
    building_type: BuildingType::LargeBuilding,
    levels: Levels([
        level(0, 0, 200, 40, 10, 0, 0, 40, 4, 0, 0),
        level(0, 0, 400, 100, 18, 0, 0, 40, 7, 0, 0),
        level(0, 0, 700, 180, 28, 0, 0, 70, 11, 0, 0),
    ]),
};

// spawns only on small biome, may later add a bonus for adjacency to large biome
pub const RESEARCH_CENTER: BuildingData = BuildingData {
    building_type: BuildingType::ResearchCenter,
    levels: Levels([
        level(0, 0, 100, 20, 0, 0, 3, 40, 3, 0, 0),
        level(0, 0, 220, 60, 0, 0, 6, 45, 5, 0, 0),
        level(0, 0, 400, 120, 0, 0, 10, 80, 8, 0, 0),
    ]),
};

//---------------------------------------------------------------------------------------------------------------------------//
// Eye and Will

// Root: large vision, no income, fragile.
pub const WATCHTOWER: BuildingData = BuildingData {
    building_type: BuildingType::Watchtower,
    levels: Levels([
        level(1, 5, 70, 10, 0, 0, 0, 15, 1, 0, 0),
        level(1, 6, 120, 20, 0, 0, 0, 25, 2, 0, 0),
        level(1, 7, 180, 35, 0, 0, 0, 40, 3, 0, 0),
    ]),
};

// Aura: +attack to friendly units within radius.
pub const BEACON: BuildingData = BuildingData {
    building_type: BuildingType::Beacon,
    levels: Levels([
        level_with(
            1,
            2,
            80,
            15,
            0,
            0,
            0,
            25,
            2,
            0,
            0,
            BuildingEffect::Aura {
                attack: 1,
                defense: 0,
                radius: 2,
            },
        ),
        level_with(
            1,
            3,
            150,
            30,
            0,
            0,
            0,
            45,
            4,
            0,
            0,
            BuildingEffect::Aura {
                attack: 2,
                defense: 0,
                radius: 2,
            },
        ),
        level_with(
            2,
            3,
            230,
            50,
            0,
            0,
            0,
            75,
            6,
            0,
            0,
            BuildingEffect::Aura {
                attack: 3,
                defense: 0,
                radius: 3,
            },
        ),
    ]),
};

// Claim: pulls adjacent foreign/neutral tiles over N turns.
pub const DARK_IDOL: BuildingData = BuildingData {
    building_type: BuildingType::DarkIdol,
    levels: Levels([
        level_with(
            2,
            2,
            60,
            5,
            0,
            0,
            0,
            40,
            3,
            0,
            0,
            BuildingEffect::Claim {
                radius: 1,
                turns: 3,
            },
        ),
        level_with(
            2,
            2,
            100,
            10,
            0,
            0,
            0,
            70,
            5,
            0,
            0,
            BuildingEffect::Claim {
                radius: 2,
                turns: 2,
            },
        ),
        level_with(
            3,
            3,
            150,
            20,
            0,
            0,
            0,
            110,
            8,
            0,
            0,
            BuildingEffect::Claim {
                radius: 2,
                turns: 1,
            },
        ),
    ]),
};

// Aura: +defense to friendly units within radius.
pub const PROTECTION_TOTEM: BuildingData = BuildingData {
    building_type: BuildingType::ProtectionTotem,
    levels: Levels([
        level_with(
            1,
            2,
            90,
            20,
            0,
            0,
            0,
            25,
            2,
            0,
            0,
            BuildingEffect::Aura {
                attack: 0,
                defense: 1,
                radius: 2,
            },
        ),
        level_with(
            1,
            3,
            160,
            35,
            0,
            0,
            0,
            45,
            4,
            0,
            0,
            BuildingEffect::Aura {
                attack: 0,
                defense: 2,
                radius: 2,
            },
        ),
        level_with(
            2,
            3,
            250,
            60,
            0,
            0,
            0,
            75,
            6,
            0,
            0,
            BuildingEffect::Aura {
                attack: 0,
                defense: 3,
                radius: 3,
            },
        ),
    ]),
};

// Ward: blocks/rolls back claim within radius. Expensive, a siege target.
pub const WARD: BuildingData = BuildingData {
    building_type: BuildingType::Ward,
    levels: Levels([
        level_with(
            2,
            2,
            150,
            40,
            0,
            0,
            0,
            60,
            4,
            0,
            0,
            BuildingEffect::Ward { radius: 2 },
        ),
        level_with(
            3,
            3,
            260,
            70,
            0,
            0,
            0,
            100,
            7,
            0,
            0,
            BuildingEffect::Ward { radius: 3 },
        ),
        level_with(
            4,
            4,
            400,
            110,
            0,
            0,
            0,
            150,
            10,
            0,
            0,
            BuildingEffect::Ward { radius: 4 },
        ),
    ]),
};

//---------------------------------------------------------------------------------------------------------------------------//
// Paths (no upgrades)

// Road tile: +1 movement, connects buildings.
pub const ROAD: BuildingData = BuildingData {
    building_type: BuildingType::Road,
    levels: single_level(
        0,
        0,
        40,
        0,
        0,
        0,
        0,
        5,
        0,
        0,
        0,
        BuildingEffect::Road { movement_bonus: 1 },
    ),
};

// Bridge over the void.
pub const BRIDGE: BuildingData = BuildingData {
    building_type: BuildingType::Bridge,
    levels: single_level(0, 0, 60, 0, 0, 0, 0, 12, 0, 0, 0, BuildingEffect::Bridge),
};

// Gate: links two owned nodes; requires a pair (entry and exit).
pub const TELEPORT_GATE: BuildingData = BuildingData {
    building_type: BuildingType::TeleportGate,
    levels: single_level(
        1,
        1,
        150,
        30,
        0,
        0,
        0,
        100,
        5,
        0,
        0,
        BuildingEffect::Teleport,
    ),
};

// Fortification: strengthens an existing building.
pub const FORTIFICATION: BuildingData = BuildingData {
    building_type: BuildingType::Fortification,
    levels: single_level(
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        30,
        0,
        0,
        0,
        BuildingEffect::Fortify {
            health: 100,
            defense: 25,
        },
    ),
};

// Wall: blocks passage through the tile; can be destroyed.
pub const WALL: BuildingData = BuildingData {
    building_type: BuildingType::Wall,
    levels: single_level(0, 0, 100, 20, 0, 0, 0, 15, 0, 0, 0, BuildingEffect::Wall),
};

//---------------------------------------------------------------------------------------------------------------------------//
// War

// Field camp: allows building, gathering and hauling resources by roads.
pub const FIELD_CAMP: BuildingData = BuildingData {
    building_type: BuildingType::FieldCamp,
    levels: Levels([
        level_with(
            2,
            2,
            180,
            20,
            0,
            0,
            0,
            15,
            1,
            0,
            0,
            BuildingEffect::FieldCamp,
        ),
        level_with(
            3,
            3,
            320,
            40,
            0,
            0,
            0,
            60,
            3,
            0,
            0,
            BuildingEffect::FieldCamp,
        ),
        level_with(
            4,
            4,
            500,
            70,
            0,
            0,
            0,
            95,
            5,
            0,
            0,
            BuildingEffect::FieldCamp,
        ),
    ]),
};

// Mine: hidden one-shot trap.
pub const MINE: BuildingData = BuildingData {
    building_type: BuildingType::Mine,
    levels: Levels([
        level_with(
            0,
            0,
            30,
            0,
            0,
            0,
            0,
            15,
            1,
            0,
            0,
            BuildingEffect::Trap { damage: 15 },
        ),
        level_with(
            0,
            1,
            50,
            5,
            0,
            0,
            0,
            25,
            1,
            0,
            0,
            BuildingEffect::Trap { damage: 25 },
        ),
        level_with(
            0,
            1,
            80,
            10,
            0,
            0,
            0,
            40,
            2,
            0,
            0,
            BuildingEffect::Trap { damage: 40 },
        ),
    ]),
};

// Rally point: unit spawner.
pub const RALLY_POINT: BuildingData = BuildingData {
    building_type: BuildingType::RallyPoint,
    levels: Levels([
        level(1, 1, 120, 20, 0, 0, 0, 25, 4, 0, 2),
        level(1, 2, 240, 50, 0, 0, 0, 45, 7, 0, 4),
        level(2, 3, 400, 90, 0, 0, 0, 75, 10, 0, 6),
    ]),
};

// Forge: unit spawns are cheaper.
pub const FORGE: BuildingData = BuildingData {
    building_type: BuildingType::Forge,
    levels: Levels([
        level_with(
            1,
            1,
            150,
            25,
            0,
            0,
            0,
            35,
            4,
            0,
            0,
            BuildingEffect::SpawnDiscount { percent: 10 },
        ),
        level_with(
            1,
            2,
            280,
            55,
            0,
            0,
            0,
            60,
            6,
            0,
            0,
            BuildingEffect::SpawnDiscount { percent: 20 },
        ),
        level_with(
            2,
            2,
            450,
            95,
            0,
            0,
            0,
            95,
            9,
            0,
            0,
            BuildingEffect::SpawnDiscount { percent: 30 },
        ),
    ]),
};

//---------------------------------------------------------------------------------------------------------------------------//
// Support

// Mana source: +max mana.
pub const MANA_SOURCE: BuildingData = BuildingData {
    building_type: BuildingType::ManaSource,
    levels: Levels([
        level_with(
            1,
            1,
            120,
            15,
            0,
            0,
            0,
            15,
            1,
            0,
            0,
            BuildingEffect::MaxMana { amount: 20 },
        ),
        level_with(
            1,
            2,
            220,
            30,
            0,
            0,
            0,
            55,
            4,
            0,
            0,
            BuildingEffect::MaxMana { amount: 35 },
        ),
        level_with(
            2,
            2,
            350,
            50,
            0,
            0,
            0,
            90,
            6,
            0,
            0,
            BuildingEffect::MaxMana { amount: 60 },
        ),
    ]),
};

// Accumulator: +mana regen.
pub const MANA_ACCUMULATOR: BuildingData = BuildingData {
    building_type: BuildingType::ManaAccumulator,
    levels: Levels([
        level_with(
            1,
            1,
            100,
            10,
            0,
            0,
            0,
            25,
            2,
            0,
            0,
            BuildingEffect::ManaRegen { amount: 3 },
        ),
        level_with(
            1,
            1,
            180,
            25,
            0,
            0,
            0,
            45,
            3,
            0,
            0,
            BuildingEffect::ManaRegen { amount: 6 },
        ),
        level_with(
            2,
            2,
            300,
            45,
            0,
            0,
            0,
            75,
            5,
            0,
            0,
            BuildingEffect::ManaRegen { amount: 10 },
        ),
    ]),
};

// Soul collector: +mana regen for each enemy killed.
pub const SOUL_COLLECTOR: BuildingData = BuildingData {
    building_type: BuildingType::SoulCollector,
    levels: Levels([
        level_with(
            1,
            1,
            90,
            10,
            0,
            0,
            0,
            35,
            3,
            0,
            0,
            BuildingEffect::SoulCollector { mana_per_kill: 2 },
        ),
        level_with(
            1,
            1,
            160,
            20,
            0,
            0,
            0,
            60,
            5,
            0,
            0,
            BuildingEffect::SoulCollector { mana_per_kill: 4 },
        ),
        level_with(
            2,
            2,
            260,
            35,
            0,
            0,
            0,
            100,
            8,
            0,
            0,
            BuildingEffect::SoulCollector { mana_per_kill: 7 },
        ),
    ]),
};

// Infirmary: heals units between turns.
pub const INFIRMARY: BuildingData = BuildingData {
    building_type: BuildingType::Infirmary,
    levels: Levels([
        level_with(
            1,
            1,
            150,
            20,
            0,
            0,
            0,
            35,
            3,
            0,
            0,
            BuildingEffect::Heal { health: 5 },
        ),
        level_with(
            2,
            2,
            270,
            40,
            0,
            0,
            0,
            60,
            5,
            0,
            0,
            BuildingEffect::Heal { health: 10 },
        ),
        level_with(
            2,
            2,
            430,
            70,
            0,
            0,
            0,
            95,
            8,
            0,
            0,
            BuildingEffect::Heal { health: 20 },
        ),
    ]),
};

// Mana shield: separate building, shields units.
pub const MANA_SHIELD: BuildingData = BuildingData {
    building_type: BuildingType::ManaShield,
    levels: Levels([
        level_with(
            1,
            1,
            140,
            25,
            0,
            0,
            0,
            45,
            4,
            0,
            0,
            BuildingEffect::ManaShield { health: 10 },
        ),
        level_with(
            1,
            2,
            250,
            45,
            0,
            0,
            0,
            75,
            7,
            0,
            0,
            BuildingEffect::ManaShield { health: 20 },
        ),
        level_with(
            2,
            2,
            400,
            75,
            0,
            0,
            0,
            120,
            11,
            0,
            0,
            BuildingEffect::ManaShield { health: 35 },
        ),
    ]),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_common_type_has_data() {
        for building_type in BuildingType::ALL {
            let data = BuildingData::from_type(building_type)
                .unwrap_or_else(|| panic!("missing data for {building_type:?}"));
            assert_eq!(data.building_type, building_type);
            assert!(data.build_cost() > 0 || building_type == BuildingType::Capital);
        }
    }

    #[test]
    fn shared_assets_cover_non_city_buildings() {
        for building_type in BuildingType::ALL {
            let is_city = matches!(
                building_type,
                BuildingType::Capital | BuildingType::CapturedCity
            );
            assert_eq!(
                building_type.shared_model_path().is_some(),
                !is_city,
                "model path for {building_type:?}"
            );
            assert_eq!(
                building_type.icon_path().is_some(),
                !is_city,
                "icon path for {building_type:?}"
            );
        }
    }

    #[test]
    fn paths_have_no_upgrades() {
        for building_type in PATH_BUILDINGS {
            assert!(!building_type.has_upgrades(), "{building_type:?}");
            let data = BuildingData::from_type(building_type).unwrap();
            assert!(!data.upgradable());
            assert_eq!(data.levels.available_levels(false).len(), 1);
        }
        for building_type in [
            BuildingType::Watchtower,
            BuildingType::Beacon,
            BuildingType::FieldCamp,
            BuildingType::ManaSource,
        ] {
            assert!(building_type.has_upgrades(), "{building_type:?}");
        }
    }

    #[test]
    fn tree_branches_cover_all_non_city_buildings() {
        let mut from_branches = Vec::new();
        for branch in BuildingBranch::TREE_BRANCHES {
            assert!(branch.icon_path().is_some(), "icon path for {branch:?}");
            for building in branch.buildings() {
                assert_eq!(building.branch(), branch, "{building:?}");
                from_branches.push(*building);
            }
        }
        from_branches.sort_by_key(|building| *building as usize);

        let mut expected: Vec<_> = BuildingType::ALL
            .into_iter()
            .filter(|building| building.branch() != BuildingBranch::Core)
            .collect();
        expected.sort_by_key(|building| *building as usize);

        assert_eq!(from_branches, expected);
        assert!(BuildingBranch::Core.icon_path().is_none());
        assert!(BuildingBranch::Core.buildings().is_empty());
    }

    #[test]
    fn spawned_building_levels_match_types() {
        assert_eq!(
            RALLY_POINT.levels.available_levels(true).len(),
            BUILDING_LEVELS
        );
        assert_eq!(
            ROAD.levels.stats(BuildingLevel::Standard).effect(),
            BuildingEffect::Road { movement_bonus: 1 }
        );
    }

    #[test]
    fn cities_and_rally_points_have_spawn_capacity() {
        for level in BuildingLevel::ALL {
            assert!(CAPITAL.stats(level).spawn_capacity() > 0);
            assert!(RALLY_POINT.stats(level).spawn_capacity() > 0);
        }
        assert_eq!(CAPITAL.stats(BuildingLevel::Standard).spawn_capacity(), 1);
        assert_eq!(CAPITAL.stats(BuildingLevel::Complex).spawn_capacity(), 3);
        assert_eq!(
            RALLY_POINT.stats(BuildingLevel::Standard).spawn_capacity(),
            2
        );
        assert_eq!(
            RALLY_POINT.stats(BuildingLevel::Complex).spawn_capacity(),
            6
        );
    }

    #[test]
    fn medium_building_level_three_gold_is_sane() {
        assert_eq!(MEDIUM_BUILDING.stats(BuildingLevel::Complex).gold(), 16);
        for building in ECONOMY_BUILDINGS {
            let data = BuildingData::from_type(building).expect("economy building data");
            for level in BuildingLevel::ALL {
                assert!(
                    data.stats(level).gold() <= 30,
                    "{building:?} {level:?} gold yield is too high"
                );
            }
        }
    }

    #[test]
    fn upgrade_cost_is_the_next_level_cost() {
        assert_eq!(
            HOUSE.levels.next_upgrade_cost(BuildingLevel::Standard),
            Some(25)
        );
        assert_eq!(
            HOUSE.levels.next_upgrade_cost(BuildingLevel::Advanced),
            Some(50)
        );
        assert_eq!(HOUSE.levels.next_upgrade_cost(BuildingLevel::Complex), None);
    }

    #[test]
    fn tree_unlock_science_is_tiered() {
        for root in [
            BuildingType::Watchtower,
            BuildingType::Road,
            BuildingType::FieldCamp,
            BuildingType::ManaSource,
        ] {
            assert_eq!(root.unlock_science(), 20, "root {root:?}");
        }
        for second in [
            BuildingType::Beacon,
            BuildingType::ProtectionTotem,
            BuildingType::Bridge,
            BuildingType::Fortification,
            BuildingType::Mine,
            BuildingType::RallyPoint,
            BuildingType::ManaAccumulator,
            BuildingType::Infirmary,
        ] {
            assert_eq!(second.unlock_science(), 40, "second tier {second:?}");
        }
        for third in [
            BuildingType::DarkIdol,
            BuildingType::Ward,
            BuildingType::TeleportGate,
            BuildingType::Wall,
            BuildingType::Forge,
            BuildingType::SoulCollector,
            BuildingType::ManaShield,
        ] {
            assert_eq!(third.unlock_science(), 80, "third tier {third:?}");
        }
    }

    #[test]
    fn only_research_center_generates_science() {
        for building in BuildingType::ALL {
            let data = BuildingData::from_type(building).expect("building data");
            for level in BuildingLevel::ALL {
                let science = data.stats(level).science();
                if building == BuildingType::ResearchCenter {
                    assert!(science > 0, "{building:?} {level:?}");
                } else {
                    assert_eq!(science, 0, "{building:?} {level:?}");
                }
            }
        }
    }

    #[test]
    fn root_build_costs_stay_low() {
        for root in [
            BuildingType::Watchtower,
            BuildingType::Road,
            BuildingType::FieldCamp,
            BuildingType::ManaSource,
        ] {
            assert!(
                (BuildingData::from_type(root)
                    .expect("root data")
                    .build_cost())
                    <= 15,
                "root {root:?} must be affordable early"
            );
        }
    }

    #[test]
    fn tree_buildings_cost_science_and_non_tree_buildings_are_free() {
        let roots = [
            BuildingType::Watchtower,
            BuildingType::Road,
            BuildingType::FieldCamp,
            BuildingType::ManaSource,
        ];
        for building in BuildingType::ALL {
            let is_tree = building.branch() != BuildingBranch::Core
                && building.branch() != BuildingBranch::Economy;
            assert_eq!(
                building.unlock_science() > 0,
                is_tree,
                "unlock science for {building:?}"
            );
            if !is_tree {
                assert!(building.tree_parent().is_none(), "non-tree {building:?}");
            } else if roots.contains(&building) {
                assert!(building.tree_parent().is_none(), "root {building:?}");
            } else {
                let parent = building.tree_parent();
                assert!(parent.is_some(), "child {building:?} needs a parent");
                assert!(
                    parent.is_some_and(|parent| parent.branch() == building.branch()),
                    "parent of {building:?} must stay in the same branch"
                );
            }
        }
    }
}
