//! Single entry point for all player / AI actions.
pub mod affect;
pub mod build_entity;
pub mod delete;
pub mod effects;
pub mod end_turn;
pub mod fog_update;
pub mod gather_entity;
pub mod info;
pub mod move_entity;
pub mod spawn_unit;
pub mod unlock;
pub mod update_world;
pub mod upgrade_entity;

#[cfg(test)]
mod tests;

use crate::game::game_logic_plugin::action::action_systems::affect::apply_attack;
use crate::game::game_logic_plugin::action::action_systems::build_entity::build_entity;
use crate::game::game_logic_plugin::action::action_systems::delete::delete_entity;
use crate::game::game_logic_plugin::action::action_systems::end_turn::end_turn;
use crate::game::game_logic_plugin::action::action_systems::fog_update::{
    apply_debug_visibility, fog_update,
};
use crate::game::game_logic_plugin::action::action_systems::gather_entity::gather_entity;
use crate::game::game_logic_plugin::action::action_systems::info::info_entity;
use crate::game::game_logic_plugin::action::action_systems::move_entity::move_entity;
use crate::game::game_logic_plugin::action::action_systems::spawn_unit::spawn_unit;
use crate::game::game_logic_plugin::action::action_systems::unlock::unlock_target;
use crate::game::game_logic_plugin::action::action_systems::update_world::update_world;
use crate::game::game_logic_plugin::action::action_systems::upgrade_entity::upgrade_entity;
use crate::game::game_logic_plugin::action::rules::move_rules::MovementCostGrid;
use crate::world::events::action_messages::{Action, Clear};
use crate::world::events::render_action_messages::{
    RenderAttackEntity, RenderBuildEntity, RenderGatherEntity, RenderMoveEntity,
};

use crate::world::components::{Id, PlayerRace};
use crate::world::game_configs::{GameLogicConfig, Players};
use crate::world::game_resources::boss_map::BossMap;
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::data::buffs_and_debuffs::{Buffs, Debuffs};
use crate::world::game_resources::data::building::{
    BuildingLevel, BuildingType, Fortified, Levels,
};
use crate::world::game_resources::data::unit::{
    CombatBasicStats, CurrentHp, FieldOfView, HelperBasicStats, LevelAbilities, LevelCost,
    MovementPoints, MovementPointsMax, UnitLevel, UnitType,
};
use crate::world::game_resources::fog_map::FogMap;
use crate::world::game_resources::resource_map::ResourceMap;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::turn_manager::TurnManager;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudUiState;
use bevy::ecs::query::With;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, Res, ResMut};

/// Everything action handlers may touch, bundled into one `SystemParam`.
/// Handlers are plain functions that take `&mut ActionCtx`.
///
/// Queries are merged per component set so they never conflict
/// (e.g. `HelperBasicStats` is `&mut` in build but `&` in gather,
/// `BuildingLevel` is `&mut` in upgrade but `&` in spawn).
#[derive(SystemParam)]
pub struct ActionCtx<'w, 's> {
    // read-only resources
    pub config: Res<'w, GameLogicConfig>,
    pub terrain: Res<'w, TerrainMap>,
    pub cost_grid: Res<'w, MovementCostGrid>,
    pub bosses_map: Res<'w, BossMap>,
    // mutable resources
    pub turn_manager: ResMut<'w, TurnManager>,
    pub players: ResMut<'w, Players>,
    pub units_map: ResMut<'w, UnitsMap>,
    pub buildings_map: ResMut<'w, BuildingMap>,
    pub resource_map: ResMut<'w, ResourceMap>,
    pub fog_map: ResMut<'w, FogMap>,
    //ui
    pub glossary: ResMut<'w, GlossaryState>,
    pub hud_ui_state: ResMut<'w, HudUiState>,
    // queries
    pub all_units: Query<'w, 's, &'static Id, With<UnitType>>,
    pub boss_meta: Query<'w, 's, (&'static PlayerRace, &'static BossType)>,
    pub helpers: Query<
        'w,
        's,
        (
            &'static Id,
            &'static PlayerRace,
            &'static mut HelperBasicStats,
        ),
    >,
    pub movers: Query<
        'w,
        's,
        (
            Entity,
            &'static Id,
            &'static MovementPointsMax,
            &'static mut MovementPoints,
        ),
    >,
    pub buildings: Query<
        'w,
        's,
        (
            &'static Id,
            &'static PlayerRace,
            &'static BuildingType,
            &'static mut BuildingLevel,
            &'static Levels,
        ),
    >,
    /// Buildings already strengthened by Fortification.
    pub fortified: Query<'w, 's, &'static Fortified>,
    /// Combat units with every characteristic the attack/effect systems touch.
    /// `UnitLevel` and `LevelAbilities` are mutable: level upgrades and ability
    /// cooldowns both change them at runtime. `LevelAbilities` itself keeps the
    /// static ability definitions, while its `cool_down_turns` field holds the
    /// remaining cooldown of that ability on this unit.
    pub combat_units: Query<
        'w,
        's,
        (
            Entity,
            &'static Id,
            &'static mut UnitLevel,
            &'static mut CombatBasicStats,
            &'static mut CurrentHp,
            &'static mut LevelAbilities,
            &'static mut Buffs,
            &'static mut Debuffs,
            &'static LevelCost,
        ),
    >,
    /// Race and type of a unit, used to read the static ability definitions
    /// (e.g. the configured cooldown length) from `GameLogicConfig::units_data`.
    pub unit_meta: Query<'w, 's, (&'static PlayerRace, &'static UnitType)>,
    pub sight: Query<'w, 's, (&'static Id, &'static FieldOfView)>,
    // output
    pub commands: Commands<'w, 's>,
    pub render_attack: MessageWriter<'w, RenderAttackEntity>,
    pub render_build: MessageWriter<'w, RenderBuildEntity>,
    pub render_gather: MessageWriter<'w, RenderGatherEntity>,
    pub render_move: MessageWriter<'w, RenderMoveEntity>,
    pub clear: MessageWriter<'w, Clear>,
}

/// Reads every `Action` once, in the order they were sent, and dispatches it.
pub fn action_router(mut actions: MessageReader<Action>, mut ctx: ActionCtx) {
    for action in actions.read().copied() {
        match action {
            Action::Move {
                unit_pos,
                target_pos,
            } => move_entity(&mut ctx, unit_pos, target_pos),
            Action::Gather { resource_pos } => gather_entity(&mut ctx, resource_pos),
            Action::Build {
                builder_pos,
                building_pos,
                building_type,
            } => build_entity(&mut ctx, builder_pos, building_pos, building_type),
            Action::Upgrade { entity_pos, layer } => upgrade_entity(&mut ctx, entity_pos, layer),
            Action::SpawnUnit {
                city_pos,
                unit_type,
            } => spawn_unit(&mut ctx, city_pos, unit_type),
            Action::Unlock { target } => unlock_target(&mut ctx, target),
            Action::RevealMap {
                center,
                reveal_source,
                full,
            } => fog_update(&mut ctx, center, reveal_source, full),
            Action::Delete { entity_pos, layer } => delete_entity(&mut ctx, entity_pos, layer),
            Action::Info { entity_pos, layer } => info_entity(&mut ctx, entity_pos, layer),
            Action::EndTurn { player } => end_turn(&mut ctx, player),
            Action::Attack {
                unit_pos,
                target_pos,
                skill_type,
            } => apply_attack(&mut ctx, unit_pos, target_pos, skill_type),
            Action::UpdateWorld => update_world(&mut ctx),
        }
    }

    // Debug override goes last, after all reveals of this frame.
    apply_debug_visibility(&mut ctx);
}
