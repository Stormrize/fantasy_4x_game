use bevy::prelude::*;

use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Buffs, Debuff, Debuffs};
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::{
    CombatBasicStats, CurrentHp, HelperBasicStats, LevelAbilities, UnitLevel, UnitType,
};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn attack(unit_pos: IVec2, target_pos: IVec2, skill_type: u8) -> Action {
    Action::Attack {
        unit_pos,
        target_pos,
        skill_type,
    }
}

#[test]
fn basic_attack_damages_enemy() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);

    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    // Default attack 10, defense 5.
    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(95)
    );
}

#[test]
fn basic_attack_always_deals_at_least_one_damage() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    world
        .world
        .get_mut::<CombatBasicStats>(target)
        .unwrap()
        .defense = 100;

    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(99)
    );
}

#[test]
fn basic_attack_rejects_self_out_of_range_and_allies() {
    let mut world = TestWorld::new(7);
    let attacker =
        world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let ally = world.spawn_combat_unit(pos(3, 2), PLAYER_ID, human_race(), UnitType::Support);
    let far_enemy = world.spawn_combat_unit(pos(6, 6), ENEMY_ID, enemy_race(), UnitType::Support);

    world.run_action(attack(pos(2, 2), pos(2, 2), 0));
    world.run_action(attack(pos(2, 2), pos(6, 6), 0));
    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    assert_eq!(
        world.world.get::<CurrentHp>(attacker).map(|hp| hp.0),
        Some(100)
    );
    assert_eq!(world.world.get::<CurrentHp>(ally).map(|hp| hp.0), Some(100));
    assert_eq!(
        world.world.get::<CurrentHp>(far_enemy).map(|hp| hp.0),
        Some(100)
    );
}

#[test]
fn killing_enemy_removes_it_and_credits_kill() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    world.world.get_mut::<CurrentHp>(target).unwrap().0 = 5;

    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    assert_eq!(world.units_map().get(3, 2), None);
    assert!(!world.alive(target));
    assert_eq!(world.player(PLAYER_ID).kills_this_round, 1);
}

#[test]
fn skill_spends_mana_deals_damage_and_starts_cooldown() {
    let mut world = TestWorld::new(6);
    let attacker =
        world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    let mana_before = world.player(PLAYER_ID).current_mana;

    world.run_action(attack(pos(2, 2), pos(3, 2), 1));

    // Ability 0: 20 damage - 5 defense = 15; config cooldown = 2.
    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(85)
    );
    assert_eq!(
        world.player(PLAYER_ID).current_mana,
        mana_before - ABILITY_MANA_COST
    );
    let abilities = world
        .world
        .get::<LevelAbilities>(attacker)
        .expect("attacker abilities");
    assert_eq!(abilities.0[0].cool_down_turns, ABILITY_COOLDOWN);
}

#[test]
fn skill_is_locked_by_level_and_cooldown() {
    let mut world = TestWorld::new(6);
    let attacker = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::Skill);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    let mana_before = world.player(PLAYER_ID).current_mana;

    // Beginner has only ability 0 unlocked.
    world.run_action(attack(pos(2, 2), pos(3, 2), 2));
    assert_eq!(world.player(PLAYER_ID).current_mana, mana_before);
    assert_eq!(
        world.world.get::<LevelAbilities>(attacker).unwrap().0[1].cool_down_turns,
        0
    );

    // Master unlocks ability 1.
    *world.world.get_mut::<UnitLevel>(attacker).unwrap() = UnitLevel::Master;
    world.run_action(attack(pos(2, 2), pos(3, 2), 2));
    assert_eq!(
        world.player(PLAYER_ID).current_mana,
        mana_before - SECOND_ABILITY_MANA_COST
    );
    assert_eq!(
        world.world.get::<LevelAbilities>(attacker).unwrap().0[1].cool_down_turns,
        SECOND_ABILITY_COOLDOWN
    );

    // Ability 0 on cooldown: no mana, no damage.
    world.world.get_mut::<LevelAbilities>(attacker).unwrap().0[0].cool_down_turns = 1;
    let mana_after_cast = world.player(PLAYER_ID).current_mana;
    world.run_action(attack(pos(2, 2), pos(3, 2), 1));
    assert_eq!(world.player(PLAYER_ID).current_mana, mana_after_cast);
    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(100)
    );
}

#[test]
fn skill_requires_enough_mana() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    world.with_player_mut(PLAYER_ID, |p| p.current_mana = 0);

    world.run_action(attack(pos(2, 2), pos(3, 2), 1));

    assert_eq!(world.player(PLAYER_ID).current_mana, 0);
    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(100)
    );
}

#[test]
fn skill_ignore_defense_bypasses_target_defense() {
    let mut world = TestWorld::new(6);
    let ability = make_ability(
        "Pierce",
        20,
        5,
        0,
        2,
        Vec::new(),
        vec![Debuff::IgnoreDefense],
    );
    let data = TestWorld::combat_unit_data(UnitType::DamageDealer, LevelAbilities(vec![ability]));
    world.spawn_combat_unit_data(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        UnitLevel::Beginner,
        data,
    );
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    world
        .world
        .get_mut::<CombatBasicStats>(target)
        .unwrap()
        .defense = 100;

    world.run_action(attack(pos(2, 2), pos(3, 2), 1));

    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(80)
    );
}

#[test]
fn skill_heals_ally_instantly_without_storing_buff() {
    let mut world = TestWorld::new(6);
    let heal = make_ability(
        "Mend",
        0,
        5,
        0,
        2,
        vec![Buff::Heal {
            health: 20,
            duration: 0,
            turns_offset: 0,
        }],
        Vec::new(),
    );
    let data = TestWorld::combat_unit_data(UnitType::DamageDealer, LevelAbilities(vec![heal]));
    world.spawn_combat_unit_data(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        UnitLevel::Beginner,
        data,
    );
    let ally = world.spawn_combat_unit(pos(3, 2), PLAYER_ID, human_race(), UnitType::Support);
    world.world.get_mut::<CurrentHp>(ally).unwrap().0 = 50;

    world.run_action(attack(pos(2, 2), pos(3, 2), 1));

    assert_eq!(world.world.get::<CurrentHp>(ally).map(|hp| hp.0), Some(70));
    assert!(world.world.get::<Buffs>(ally).unwrap().0.is_empty());
}

#[test]
fn skill_buff_applies_immediately_and_is_stored_for_ally() {
    let mut world = TestWorld::new(6);
    let data = TestWorld::combat_unit_data(UnitType::Skill, fresh_abilities());
    let attacker =
        world.spawn_combat_unit_data(pos(2, 2), PLAYER_ID, human_race(), UnitLevel::Master, data);
    let ally = world.spawn_combat_unit(pos(3, 2), PLAYER_ID, human_race(), UnitType::Support);

    world.run_action(attack(pos(2, 2), pos(3, 2), 2));

    assert_eq!(
        world.world.get::<CombatBasicStats>(ally).map(|s| s.attack),
        Some(13)
    );
    assert_eq!(world.world.get::<Buffs>(ally).unwrap().0.len(), 1);
    assert_eq!(
        world.world.get::<LevelAbilities>(attacker).unwrap().0[1].cool_down_turns,
        SECOND_ABILITY_COOLDOWN
    );
}

#[test]
fn skill_debuff_applies_to_enemy_and_skips_ignore_defense_entry() {
    let mut world = TestWorld::new(6);
    let ability = make_ability(
        "Weaken",
        0,
        5,
        0,
        2,
        Vec::new(),
        vec![
            Debuff::IgnoreDefense,
            Debuff::DefenseDebuff {
                defense: 3,
                duration: 2,
                turns_offset: 0,
            },
        ],
    );
    let data = TestWorld::combat_unit_data(UnitType::DamageDealer, LevelAbilities(vec![ability]));
    world.spawn_combat_unit_data(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        UnitLevel::Beginner,
        data,
    );
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);

    world.run_action(attack(pos(2, 2), pos(3, 2), 1));

    assert_eq!(
        world
            .world
            .get::<CombatBasicStats>(target)
            .map(|s| s.defense),
        Some(2)
    );
    let debuffs = world.world.get::<Debuffs>(target).unwrap();
    assert_eq!(debuffs.0.len(), 1);
    assert!(matches!(&debuffs.0[0], Debuff::DefenseDebuff { .. }));
}

#[test]
fn beacon_aura_increases_attack() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::Beacon,
        BuildingLevel::Standard,
    );
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);

    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    // Attack 10 + beacon 1 - defense 5 = 6 damage.
    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(94)
    );
}

#[test]
fn protection_totem_aura_increases_defense() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let target = world.spawn_combat_unit(pos(3, 2), ENEMY_ID, enemy_race(), UnitType::Support);
    world.spawn_building(
        pos(3, 2),
        ENEMY_ID,
        enemy_race(),
        BuildingType::ProtectionTotem,
        BuildingLevel::Standard,
    );

    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    // Attack 10 - (defense 5 + totem 1) = 4 damage.
    assert_eq!(
        world.world.get::<CurrentHp>(target).map(|hp| hp.0),
        Some(96)
    );
}

#[test]
fn helper_can_be_attacked_and_killed() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), ENEMY_ID, enemy_race(), UnitType::DamageDealer);
    let helper = world.spawn_helper(pos(3, 2), PLAYER_ID, human_race(), 3);
    world
        .world
        .get_mut::<HelperBasicStats>(helper)
        .unwrap()
        .health = 5;

    world.run_action(attack(pos(2, 2), pos(3, 2), 0));

    assert_eq!(world.units_map().get(3, 2), None);
    assert!(!world.alive(helper));
    assert_eq!(world.player(ENEMY_ID).kills_this_round, 1);
}

#[test]
fn attack_without_targets_is_safe() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);

    world.run_action(attack(pos(2, 2), pos(4, 4), 0));
    world.run_action(attack(pos(-1, 0), pos(3, 2), 0));
    world.run_action(attack(pos(2, 2), pos(3, 2), 99));

    assert!(world.units_map().get(2, 2).is_some());
}
