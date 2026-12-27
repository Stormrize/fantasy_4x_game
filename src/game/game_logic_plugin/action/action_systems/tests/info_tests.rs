use bevy::prelude::*;

use crate::world::components::{PlayerRace, TileLayer};
use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::resource::CommonKind;
use crate::world::game_resources::data::unit::UnitType;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::{
    Category, Folder, GlossaryNode,
};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn info(pos: IVec2, layer: TileLayer) -> Action {
    Action::Info {
        entity_pos: pos,
        layer,
    }
}

#[test]
fn info_on_terrain_selects_entry_and_toggles_sidebar() {
    let mut world = TestWorld::new(5);

    world.run_action(info(pos(2, 2), TileLayer::Terrain));

    assert_eq!(world.glossary().inspected.map(|t| t.pos), Some(pos(2, 2)));
    assert!(world.hud_ui_state().sidebar_open);
    assert!(matches!(
        world.glossary().selected,
        Some(GlossaryNode::Terrain(Some(_), Some(BiomeType::SmallBiome)))
    ));

    world.run_action(info(pos(2, 2), TileLayer::Terrain));
    assert_eq!(world.glossary().inspected, None);
    assert!(!world.hud_ui_state().sidebar_open);
}

#[test]
fn info_on_unit_reveals_unit_entry() {
    let mut world = TestWorld::new(5);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Skill);

    world.run_action(info(pos(2, 2), TileLayer::Unit));

    assert!(matches!(
        world.glossary().selected,
        Some(GlossaryNode::Unit(PlayerRace(ref race), UnitType::Skill)) if race.as_str() == "Human"
    ));
}

#[test]
fn info_on_building_reveals_building_entry() {
    let mut world = TestWorld::new(5);
    world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::ResearchCenter,
        BuildingLevel::Standard,
    );

    world.run_action(info(pos(2, 2), TileLayer::Building));

    assert!(matches!(
        world.glossary().selected,
        Some(GlossaryNode::Building(_, BuildingType::ResearchCenter))
    ));
}

#[test]
fn info_on_common_resource_reveals_matching_entry() {
    let mut world = TestWorld::new(5);
    world.put_common_resource(
        pos(1, 1),
        CommonKind::Gold,
        5,
        Some(PLAYER_ID),
        human_race(),
    );

    world.run_action(info(pos(1, 1), TileLayer::Resource));
    assert!(matches!(
        world.glossary().selected,
        Some(GlossaryNode::CommonResource(_, CommonKind::Gold))
    ));
}

#[test]
fn info_on_fog_layer_toggles_selection_without_node() {
    let mut world = TestWorld::new(5);

    world.run_action(info(pos(1, 1), TileLayer::Fog));

    assert!(world.glossary().inspected.is_some());
    assert_eq!(world.glossary().selected, None);
    assert!(world.hud_ui_state().sidebar_open);

    world.run_action(info(pos(1, 1), TileLayer::Fog));
    assert_eq!(world.glossary().inspected, None);
    assert!(!world.hud_ui_state().sidebar_open);
}

#[test]
fn info_on_boss_layer_reveals_boss_entry() {
    let mut world = TestWorld::new(5);
    world.spawn_boss(pos(2, 2), PLAYER_ID, human_race(), BossType::Attacker);

    world.run_action(info(pos(2, 2), TileLayer::Boss));

    assert!(matches!(
        world.glossary().selected,
        Some(GlossaryNode::Boss(PlayerRace(ref race), BossType::Attacker))
            if race.as_str() == "Human"
    ));
    assert!(
        world
            .glossary()
            .is_expanded(&Folder::Category(human_race(), Category::Bosses))
    );
    assert!(world.hud_ui_state().sidebar_open);

    world.run_action(info(pos(2, 2), TileLayer::Boss));
    assert_eq!(world.glossary().inspected, None);
    assert!(!world.hud_ui_state().sidebar_open);
}

#[test]
fn info_on_boss_layer_without_boss_toggles_selection_without_node() {
    let mut world = TestWorld::new(5);

    world.run_action(info(pos(2, 2), TileLayer::Boss));

    assert!(world.glossary().inspected.is_some());
    assert_eq!(world.glossary().selected, None);
    assert!(world.hud_ui_state().sidebar_open);
}

#[test]
fn info_on_empty_or_out_of_bounds_cell_is_safe() {
    let mut world = TestWorld::new(5);

    world.run_action(info(pos(2, 2), TileLayer::Unit));
    assert_eq!(world.glossary().selected, None);
    // Empty unit tile actually selects an inspected cell, but no glossary node.
    assert!(world.glossary().inspected.is_some());

    world.run_action(info(pos(-1, 0), TileLayer::Terrain));
    world.run_action(info(pos(20, 20), TileLayer::Terrain));
    assert_eq!(world.glossary().inspected.map(|t| t.pos), Some(pos(2, 2)));
}
