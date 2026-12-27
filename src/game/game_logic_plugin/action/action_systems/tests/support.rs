use bevy::ecs::message::Messages;
use bevy::ecs::system::RunSystemOnce;
use bevy::math::IVec2;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use smol_str::SmolStr;

use crate::game::game_logic_plugin::action::action_systems::action_router;
use crate::game::game_logic_plugin::action::rules::move_rules::MovementCostGrid;
use crate::world::components::{
    AiDifficulty, Cost, GameMode, Id, MapShape, PlayerRace, PlayerType,
};
use crate::world::events::action_messages::{Action, Clear};
use crate::world::events::render_action_messages::{
    RenderAttackEntity, RenderBuildEntity, RenderGatherEntity, RenderMoveEntity,
};
use crate::world::game_configs::{GameLogicConfig, Player, PlayerData, Players};
use crate::world::game_resources::boss_map::BossMap;
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::biome::{Biome, BiomeType};
use crate::world::game_resources::data::boss::{Boss, BossType};
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Buffs, Debuff, Debuffs};
use crate::world::game_resources::data::building::{
    Building, BuildingData, BuildingLevel, BuildingType,
};
use crate::world::game_resources::data::resource::{CommonKind, CommonResource};
use crate::world::game_resources::data::unit::{
    CombatBasicStats, CombatUnit, CombatUnitData, CurrentHp, FieldOfView, HELPER, Helper,
    HelperBasicStats, HelperData, LevelAbilities, LevelCost, MovementPoints, MovementPointsMax,
    UniqueLevelAbility, UnitLevel, UnitType,
};
use crate::world::game_resources::fog_map::{Fog, FogMap};
use crate::world::game_resources::resource_map::ResourceMap;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::turn_manager::{TurnManager, TurnPhase};
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudUiState;

pub const PLAYER_ID: Id = Id(0);
pub const ENEMY_ID: Id = Id(1);

pub const ABILITY_MANA_COST: u16 = 5;
pub const ABILITY_DAMAGE: u16 = 20;
pub const ABILITY_COOLDOWN: u16 = 2;
pub const SECOND_ABILITY_MANA_COST: u16 = 4;
pub const SECOND_ABILITY_COOLDOWN: u16 = 1;

pub fn human_race() -> PlayerRace {
    PlayerRace::new(SmolStr::from("Human"))
}

pub fn enemy_race() -> PlayerRace {
    PlayerRace::new(SmolStr::from("Enemy"))
}

pub fn ai_race() -> PlayerRace {
    PlayerRace::new(SmolStr::from("Ai"))
}

pub fn biome(kind: BiomeType, owner: Id, owner_race: PlayerRace) -> Biome {
    Biome {
        biome_type: kind,
        id: owner,
        owner_race,
    }
}

pub fn land_biome(owner: Id, owner_race: PlayerRace) -> Biome {
    biome(BiomeType::SmallBiome, owner, owner_race)
}

pub fn make_ability(
    name: &str,
    damage: u16,
    mana: u16,
    cooldown: u16,
    range: u8,
    buffs: Vec<Buff>,
    debuffs: Vec<Debuff>,
) -> UniqueLevelAbility {
    UniqueLevelAbility {
        name: SmolStr::from(name),
        buffs: Buffs(buffs),
        debuffs: Debuffs(debuffs),
        mana_amount_needs: mana,
        damage,
        cool_down_turns: cooldown,
        range,
        area: 0,
    }
}

pub fn configured_abilities() -> LevelAbilities {
    LevelAbilities(vec![
        make_ability(
            "Strike",
            ABILITY_DAMAGE,
            ABILITY_MANA_COST,
            ABILITY_COOLDOWN,
            2,
            Vec::new(),
            Vec::new(),
        ),
        make_ability(
            "Bless",
            0,
            SECOND_ABILITY_MANA_COST,
            SECOND_ABILITY_COOLDOWN,
            2,
            vec![Buff::DamageBuff {
                damage: 3,
                duration: 2,
                turns_offset: 0,
            }],
            Vec::new(),
        ),
    ])
}

/// Live copy of the configured abilities: freshly spawned units have no
/// cooldown left, while the static config still holds the configured length.
pub fn fresh_abilities() -> LevelAbilities {
    let mut abilities = configured_abilities();
    for ability in &mut abilities.0 {
        ability.cool_down_turns = 0;
    }
    abilities
}

fn units_data_with(
    abilities: LevelAbilities,
) -> crate::world::game_resources::data::unit::UnitsData {
    let make = |unit_type| CombatUnitData {
        unit_type,
        level_economy: LevelCost(vec![
            Cost {
                new_level_cost: 10,
                maintenance: 0,
            },
            Cost {
                new_level_cost: 20,
                maintenance: 0,
            },
            Cost {
                new_level_cost: 40,
                maintenance: 0,
            },
        ]),
        current_hp: CurrentHp(100),
        basic_stats: CombatBasicStats {
            health: 100,
            defense: 5,
            attack: 10,
            range: 2,
        },
        movement_points: MovementPoints(2),
        field_of_view: FieldOfView(2),
        unique_level_abilities: abilities.clone(),
    };

    crate::world::game_resources::data::unit::UnitsData([
        make(UnitType::DamageDealer),
        make(UnitType::Support),
        make(UnitType::Skill),
    ])
}

pub fn test_units_data() -> crate::world::game_resources::data::unit::UnitsData {
    units_data_with(configured_abilities())
}

pub fn test_player(id: Id, race: PlayerRace) -> PlayerData {
    let mut player = PlayerData::new(id, race);
    player.gold = 1000;
    player.food = 100;
    player.science = 100;
    player.current_mana = 100;
    player.maximum_mana = 100;
    player.base_maximum_mana = 100;
    // Generic action tests assume everything is already researched; unlock
    // tests reset this state explicitly.
    for building in BuildingType::ALL {
        player.unlocked_buildings.insert(building);
    }
    for unit_type in UnitType::ALL {
        player.unlocked_units.insert(unit_type, UnitLevel::Holy);
    }
    player
}

pub struct TestWorld {
    pub world: World,
    pub size: usize,
}

impl TestWorld {
    pub fn new(size: usize) -> Self {
        assert!(size > 0);
        let human = human_race();
        let enemy = enemy_race();

        let terrain = TerrainMap {
            map: vec![Some(land_biome(PLAYER_ID, human.clone())); size * size],
            size,
        };
        let cost_grid = MovementCostGrid::from_terrain(&terrain);
        let units = UnitsMap {
            map: vec![None; size * size],
            size,
        };
        let buildings = BuildingMap {
            map: vec![None; size * size],
            size,
        };
        let bosses = BossMap {
            map: vec![None; size * size],
            size,
        };
        let resources = ResourceMap {
            map: vec![None; size * size],
            size,
        };
        let fog_tile = Fog::new(
            true,
            vec![(ENEMY_ID, false)],
            false,
            vec![(ENEMY_ID, false)],
        );
        let fog = FogMap {
            map: vec![fog_tile; size * size],
            size,
            debug_full_visibility: false,
        };

        let mut units_data = HashMap::new();
        units_data.insert(human.clone(), test_units_data());
        units_data.insert(enemy.clone(), test_units_data());
        units_data.insert(ai_race(), test_units_data());

        let config = GameLogicConfig {
            units_data,
            players: vec![Player::new(ENEMY_ID, PlayerType::Bot)],
            terrain_size: size,
            ai_difficulty: Some(AiDifficulty::Normal),
            map_shape: MapShape::Jagged,
            player: Player::new(PLAYER_ID, PlayerType::Human),
        };

        let mut world = World::new();
        world.insert_resource(terrain);
        world.insert_resource(cost_grid);
        world.insert_resource(units);
        world.insert_resource(buildings);
        world.insert_resource(bosses);
        world.insert_resource(resources);
        world.insert_resource(fog);
        world.insert_resource(config);
        world.insert_resource(Players(vec![
            test_player(PLAYER_ID, human),
            test_player(ENEMY_ID, enemy),
            test_player(Id(100), ai_race()),
        ]));
        world.insert_resource(TurnManager::new(
            PLAYER_ID,
            PlayerType::Human,
            2,
            2,
            GameMode::Offline,
        ));
        world.insert_resource(GlossaryState::default());
        world.insert_resource(HudUiState::default());

        world.init_resource::<Messages<Action>>();
        world.init_resource::<Messages<Clear>>();
        world.init_resource::<Messages<RenderAttackEntity>>();
        world.init_resource::<Messages<RenderBuildEntity>>();
        world.init_resource::<Messages<RenderGatherEntity>>();
        world.init_resource::<Messages<RenderMoveEntity>>();

        Self { world, size }
    }

    pub fn run_action(&mut self, action: Action) {
        self.run_actions([action]);
    }

    pub fn run_actions(&mut self, actions: impl IntoIterator<Item = Action>) {
        // Each call is an isolated router run: fresh cursor and only these actions.
        self.world.insert_resource(Messages::<Action>::default());
        for action in actions {
            self.world.write_message(action);
        }
        self.world
            .run_system_once(action_router)
            .expect("action_router failed");
    }

    pub fn idx(&self, pos: IVec2) -> usize {
        assert!(pos.x >= 0 && pos.y >= 0);
        pos.x as usize * self.size + pos.y as usize
    }

    pub fn set_biome(&mut self, pos: IVec2, value: Option<Biome>) {
        let idx = self.idx(pos);
        self.world.resource_mut::<TerrainMap>().map[idx] = value;
        let grid = MovementCostGrid::from_terrain(self.world.resource::<TerrainMap>());
        self.world.insert_resource(grid);
    }

    pub fn units_map(&self) -> &UnitsMap {
        self.world.resource()
    }

    pub fn buildings_map(&self) -> &BuildingMap {
        self.world.resource()
    }

    pub fn resource_map(&self) -> &ResourceMap {
        self.world.resource()
    }

    pub fn fog_map(&self) -> &FogMap {
        self.world.resource()
    }

    pub fn fog_map_mut(&mut self) -> Mut<'_, FogMap> {
        self.world.resource_mut()
    }

    pub fn turn_manager(&self) -> &TurnManager {
        self.world.resource()
    }

    pub fn turn_manager_mut(&mut self) -> Mut<'_, TurnManager> {
        self.world.resource_mut()
    }

    pub fn config_mut(&mut self) -> Mut<'_, GameLogicConfig> {
        self.world.resource_mut()
    }

    pub fn glossary(&self) -> &GlossaryState {
        self.world.resource()
    }

    pub fn hud_ui_state(&self) -> &HudUiState {
        self.world.resource()
    }

    pub fn player(&self, id: Id) -> &PlayerData {
        self.world
            .resource::<Players>()
            .0
            .iter()
            .find(|p| p.id == id)
            .expect("player not found")
    }

    pub fn with_player_mut<R>(&mut self, id: Id, f: impl FnOnce(&mut PlayerData) -> R) -> R {
        let mut players = self.world.resource_mut::<Players>();
        let player = players
            .0
            .iter_mut()
            .find(|p| p.id == id)
            .expect("player not found");
        f(player)
    }

    pub fn set_phase(&mut self, phase: TurnPhase) {
        self.turn_manager_mut().phase = phase;
    }

    pub fn clear_fog(&mut self) {
        let fog = Fog::new(
            false,
            vec![(ENEMY_ID, false)],
            false,
            vec![(ENEMY_ID, false)],
        );
        let size = self.size;
        self.world.insert_resource(FogMap {
            map: vec![fog; size * size],
            size,
            debug_full_visibility: false,
        });
    }

    pub fn spawn_helper(&mut self, pos: IVec2, id: Id, race: PlayerRace, charges: u8) -> Entity {
        let unit_data = HelperData {
            unit_type: UnitType::Helper,
            basic_stats: HelperBasicStats {
                health: 10,
                defense: 1,
                build_gather_points: charges,
            },
            movement_points: MovementPoints(2),
            field_of_view: FieldOfView(2),
            unit_cost: HELPER.unit_cost,
        };
        let entity = self
            .world
            .spawn((
                Helper {
                    player_id: id,
                    player_race: race,
                    unit_data,
                    active_buffs: Buffs::default(),
                    active_debuffs: Debuffs::default(),
                },
                MovementPointsMax(2),
            ))
            .id();
        let idx = self.idx(pos);
        self.world.resource_mut::<UnitsMap>().map[idx] = Some(entity);
        entity
    }

    pub fn combat_unit_data(unit_type: UnitType, abilities: LevelAbilities) -> CombatUnitData {
        CombatUnitData {
            unit_type,
            level_economy: LevelCost(vec![
                Cost {
                    new_level_cost: 10,
                    maintenance: 0,
                },
                Cost {
                    new_level_cost: 20,
                    maintenance: 0,
                },
                Cost {
                    new_level_cost: 40,
                    maintenance: 0,
                },
            ]),
            current_hp: CurrentHp(100),
            basic_stats: CombatBasicStats {
                health: 100,
                defense: 5,
                attack: 10,
                range: 2,
            },
            movement_points: MovementPoints(2),
            field_of_view: FieldOfView(2),
            unique_level_abilities: abilities,
        }
    }

    pub fn spawn_combat_unit(
        &mut self,
        pos: IVec2,
        id: Id,
        race: PlayerRace,
        unit_type: UnitType,
    ) -> Entity {
        let data = Self::combat_unit_data(unit_type, fresh_abilities());
        self.spawn_combat_unit_data(pos, id, race, UnitLevel::Beginner, data)
    }

    pub fn spawn_combat_unit_data(
        &mut self,
        pos: IVec2,
        id: Id,
        race: PlayerRace,
        level: UnitLevel,
        data: CombatUnitData,
    ) -> Entity {
        let max_mp = data.movement_points.0;
        let entity = self
            .world
            .spawn((
                CombatUnit {
                    player_id: id,
                    player_race: race,
                    level,
                    unit_data: data,
                    active_buffs: Buffs::default(),
                    active_debuffs: Debuffs::default(),
                },
                MovementPointsMax(max_mp),
            ))
            .id();
        let idx = self.idx(pos);
        self.world.resource_mut::<UnitsMap>().map[idx] = Some(entity);
        entity
    }

    pub fn spawn_building(
        &mut self,
        pos: IVec2,
        id: Id,
        race: PlayerRace,
        building_type: BuildingType,
        level: BuildingLevel,
    ) -> Entity {
        let data = BuildingData::from_type(building_type)
            .expect("building type has no static BuildingData");
        let entity = self
            .world
            .spawn(Building {
                id,
                player_race: race,
                level,
                building_data: data,
                active_buffs: Buffs::default(),
                active_debuffs: Debuffs::default(),
            })
            .id();
        let idx = self.idx(pos);
        self.world.resource_mut::<BuildingMap>().map[idx] = Some(entity);
        entity
    }

    pub fn spawn_boss(
        &mut self,
        pos: IVec2,
        id: Id,
        race: PlayerRace,
        boss_type: BossType,
    ) -> Entity {
        let entity = self.world.spawn(Boss::new(id, race, boss_type)).id();
        let idx = self.idx(pos);
        self.world.resource_mut::<BossMap>().map[idx] = Some(entity);
        entity
    }

    pub fn put_common_resource(
        &mut self,
        pos: IVec2,
        kind: CommonKind,
        amount: u32,
        owner_id: Option<Id>,
        owner_race: PlayerRace,
    ) {
        let idx = self.idx(pos);
        self.world.resource_mut::<ResourceMap>().map[idx] = Some(CommonResource {
            kind,
            amount,
            owner_id,
            owner_race,
        });
    }

    pub fn alive(&self, entity: Entity) -> bool {
        self.world.get::<Id>(entity).is_some()
    }
}
