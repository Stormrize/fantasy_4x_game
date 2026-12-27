use bevy::prelude::*;

use crate::world::components::{AiDifficulty, Id, PlayerType};
use crate::world::events::action_messages::Action;
use crate::world::game_configs::Player;
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Buffs, Debuff, Debuffs};
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::{
    CurrentHp, LevelAbilities, MovementPoints, UnitLevel, UnitType,
};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn update_world() -> Action {
    Action::UpdateWorld
}

fn reset_economy(world: &mut TestWorld, id: Id) {
    world.with_player_mut(id, |p| {
        p.gold = 0;
        p.food = 0;
        p.science = 0;
        p.current_mana = 0;
        p.maximum_mana = 40;
        p.base_maximum_mana = 40;
        p.kills_this_round = 0;
    });
}

#[test]
fn resets_movement_points_and_applies_active_movement_effects() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Support);
    world.world.get_mut::<MovementPoints>(unit).unwrap().0 = 0;
    world
        .world
        .get_mut::<Buffs>(unit)
        .unwrap()
        .0
        .push(Buff::MovementBuff {
            movement_points: 2,
            duration: 2,
            turns_offset: 0,
        });
    world
        .world
        .get_mut::<Debuffs>(unit)
        .unwrap()
        .0
        .push(Debuff::Slowdown {
            movement_points: 1,
            duration: 2,
            turns_offset: 0,
        });

    world.run_action(update_world());

    // Max 2 + buff 2 - slowdown 1 = 3.
    assert_eq!(
        world.world.get::<MovementPoints>(unit).map(|p| p.0),
        Some(3)
    );
}

#[test]
fn expired_movement_effect_does_not_apply_after_this_round() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Support);
    world.world.get_mut::<MovementPoints>(unit).unwrap().0 = 0;
    world
        .world
        .get_mut::<Buffs>(unit)
        .unwrap()
        .0
        .push(Buff::MovementBuff {
            movement_points: 5,
            duration: 1,
            turns_offset: 0,
        });

    world.run_action(update_world());

    assert_eq!(
        world.world.get::<MovementPoints>(unit).map(|p| p.0),
        Some(2)
    );
    assert!(world.world.get::<Buffs>(unit).unwrap().0.is_empty());
}

#[test]
fn road_grants_bonus_to_owner_only() {
    let mut world = TestWorld::new(6);
    let player_unit =
        world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Support);
    let enemy_unit = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    world
        .world
        .get_mut::<MovementPoints>(player_unit)
        .unwrap()
        .0 = 0;
    world.world.get_mut::<MovementPoints>(enemy_unit).unwrap().0 = 0;
    world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::Road,
        BuildingLevel::Standard,
    );

    world.run_action(update_world());

    assert_eq!(
        world.world.get::<MovementPoints>(player_unit).map(|p| p.0),
        Some(3)
    );
    // The enemy unit is not standing on the player's road.
    assert_eq!(
        world.world.get::<MovementPoints>(enemy_unit).map(|p| p.0),
        Some(2)
    );
}

#[test]
fn cooldowns_tick_down_to_zero() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Skill);
    let mut abilities = world.world.get_mut::<LevelAbilities>(unit).unwrap();
    abilities.0[0].cool_down_turns = 2;
    abilities.0[1].cool_down_turns = 0;

    world.run_action(update_world());

    let abilities = world.world.get::<LevelAbilities>(unit).unwrap();
    assert_eq!(abilities.0[0].cool_down_turns, 1);
    assert_eq!(abilities.0[1].cool_down_turns, 0);
}

#[test]
fn periodic_debuff_damages_and_expires_over_two_rounds() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Support);
    world
        .world
        .get_mut::<Debuffs>(unit)
        .unwrap()
        .0
        .push(Debuff::SustainedDamage {
            damage: 10,
            duration: 2,
            turns_offset: 0,
        });

    world.run_action(update_world());
    assert_eq!(world.world.get::<CurrentHp>(unit).map(|hp| hp.0), Some(90));
    assert_eq!(world.world.get::<Debuffs>(unit).unwrap().0.len(), 1);

    world.run_action(update_world());
    assert_eq!(world.world.get::<CurrentHp>(unit).map(|hp| hp.0), Some(80));
    assert!(world.world.get::<Debuffs>(unit).unwrap().0.is_empty());
}

#[test]
fn damage_over_time_can_kill_unit_and_clear_map() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Support);
    world.world.get_mut::<CurrentHp>(unit).unwrap().0 = 5;
    world
        .world
        .get_mut::<Debuffs>(unit)
        .unwrap()
        .0
        .push(Debuff::SustainedDamage {
            damage: 10,
            duration: 2,
            turns_offset: 0,
        });

    world.run_action(update_world());

    assert_eq!(world.units_map().get(2, 2), None);
    assert!(!world.alive(unit));
}

#[test]
fn collects_building_income_and_mana_regeneration() {
    let mut world = TestWorld::new(6);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    reset_economy(&mut world, PLAYER_ID);

    world.run_action(update_world());

    let player = world.player(PLAYER_ID);
    // Capital Standard: 10 gold, 10 food, 0 science, 0 maintenance.
    assert_eq!(player.gold, 10);
    assert_eq!(player.food, 10);
    assert_eq!(player.science, 0);
    // Base mana regen 10, capped at max 40.
    assert_eq!(player.current_mana, 10);
    assert_eq!(player.maximum_mana, 40);
}

#[test]
fn research_center_is_the_only_science_income() {
    let mut world = TestWorld::new(6);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::ResearchCenter,
        BuildingLevel::Standard,
    );
    reset_economy(&mut world, PLAYER_ID);

    world.run_action(update_world());

    let player = world.player(PLAYER_ID);
    // Capital gives no science; Research Center Standard gives 3.
    assert_eq!(player.science, 3);
    // 10 gold from capital minus 3 maintenance of the Research Center.
    assert_eq!(player.gold, 7);
}

#[test]
fn unit_upkeep_is_paid_from_food() {
    let mut world = TestWorld::new(6);
    let mut data = TestWorld::combat_unit_data(UnitType::DamageDealer, fresh_abilities());
    data.level_economy.0[0].maintenance = 4;
    world.spawn_combat_unit_data(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        UnitLevel::Beginner,
        data,
    );
    world.with_player_mut(PLAYER_ID, |p| {
        p.gold = 0;
        p.food = 10;
        p.science = 0;
        p.current_mana = 0;
    });

    world.run_action(update_world());

    assert_eq!(world.player(PLAYER_ID).food, 6);
}

#[test]
fn unit_upkeep_clamps_food_at_zero() {
    let mut world = TestWorld::new(6);
    let mut data = TestWorld::combat_unit_data(UnitType::DamageDealer, fresh_abilities());
    data.level_economy.0[0].maintenance = 5;
    world.spawn_combat_unit_data(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        UnitLevel::Beginner,
        data,
    );
    world.with_player_mut(PLAYER_ID, |p| {
        p.gold = 0;
        p.food = 2;
        p.science = 0;
        p.current_mana = 0;
    });

    world.run_action(update_world());

    assert_eq!(world.player(PLAYER_ID).food, 0);
}

#[test]
fn helper_upkeep_is_paid_from_food() {
    let mut world = TestWorld::new(6);
    world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.with_player_mut(PLAYER_ID, |p| {
        p.gold = 0;
        p.food = 10;
        p.science = 0;
        p.current_mana = 0;
    });

    world.run_action(update_world());

    assert_eq!(world.player(PLAYER_ID).food, 5);
}

#[test]
fn maintenance_subtracts_gold_but_never_goes_negative() {
    let mut world = TestWorld::new(6);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    reset_economy(&mut world, PLAYER_ID);

    world.run_action(update_world());

    assert_eq!(world.player(PLAYER_ID).gold, 0);
}

#[test]
fn mana_buildings_change_max_and_regeneration() {
    let mut world = TestWorld::new(6);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::ManaSource,
        BuildingLevel::Standard,
    );
    world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::ManaAccumulator,
        BuildingLevel::Standard,
    );
    reset_economy(&mut world, PLAYER_ID);

    world.run_action(update_world());

    let player = world.player(PLAYER_ID);
    // Base 40 + ManaSource 20 = 60; regen 10 + Accumulator 3 = 13.
    assert_eq!(player.maximum_mana, 60);
    assert_eq!(player.current_mana, 13);
}

#[test]
fn soul_collector_converts_kills_and_resets_counter() {
    let mut world = TestWorld::new(6);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::SoulCollector,
        BuildingLevel::Standard,
    );
    reset_economy(&mut world, PLAYER_ID);
    world.with_player_mut(PLAYER_ID, |p| p.kills_this_round = 3);

    world.run_action(update_world());

    // Base 10 + 3 kills * 2 mana = 16.
    assert_eq!(world.player(PLAYER_ID).current_mana, 16);
    assert_eq!(world.player(PLAYER_ID).kills_this_round, 0);
}

#[test]
fn crazy_bot_gets_income_multiplier() {
    let mut world = TestWorld::new(6);
    let bot_id = Id(100);
    world
        .config_mut()
        .players
        .push(Player::new(bot_id, PlayerType::Bot));
    world.config_mut().ai_difficulty = Some(AiDifficulty::Crazy);
    world.spawn_building(
        pos(1, 1),
        bot_id,
        ai_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    reset_economy(&mut world, bot_id);

    world.run_action(update_world());

    // 10 gold * 1.2 = 12.
    assert_eq!(world.player(bot_id).gold, 12);
}

#[test]
fn infirmary_heals_only_owner_units_up_to_max_health() {
    let mut world = TestWorld::new(6);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::Infirmary,
        BuildingLevel::Standard,
    );
    let player_unit =
        world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Support);
    let enemy_unit = world.spawn_combat_unit(pos(3, 3), ENEMY_ID, enemy_race(), UnitType::Support);
    world.world.get_mut::<CurrentHp>(player_unit).unwrap().0 = 10;
    world.world.get_mut::<CurrentHp>(enemy_unit).unwrap().0 = 10;

    world.run_action(update_world());

    // Infirmary Standard heals 5.
    assert_eq!(
        world.world.get::<CurrentHp>(player_unit).map(|hp| hp.0),
        Some(15)
    );
    assert_eq!(
        world.world.get::<CurrentHp>(enemy_unit).map(|hp| hp.0),
        Some(10)
    );
}
