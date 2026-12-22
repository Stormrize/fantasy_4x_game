//! Round ordering: decides *who acts when*, nothing else.
//!
//! The resolver does not calculate damage, mana, buffs or debuffs. It only:
//!
//! 1. drops invalid/duplicate commands;
//! 2. pairs mutual attacks so they can be applied "simultaneously";
//! 3. orders the rest as `Support → Skill → DamageDealer`, alternating players.
//!
//! The returned flat `Vec<CombatCommand>` is what `combat::poll_combat` turns
//! into `Action::Attack` messages. All real stat changes happen in `affect`.

use super::model::Combatant;
use crate::world::combat::CombatCommand;
use crate::world::components::Id;
use crate::world::game_resources::data::unit::UnitType;
use bevy::math::IVec2;
use std::collections::{HashMap, HashSet, VecDeque};

/// Resolves action conflicts and returns the commands in execution order.
pub fn simulate(combatants: &[Combatant], commands: &[CombatCommand]) -> Vec<CombatCommand> {
    let mut handled = vec![false; commands.len()];
    let mut seen_attackers: HashSet<(i32, i32)> = HashSet::new();

    // Reject commands that reference missing units, attack themselves, or try
    // to give the same unit more than one order. These never reach `affect`.
    for (index, command) in commands.iter().enumerate() {
        let units_exist = attacker_owner(combatants, command.attacker_pos).is_some()
            && attacker_owner(combatants, command.target_pos).is_some();
        let not_self = command.attacker_pos != command.target_pos;
        let unique = seen_attackers.insert((command.attacker_pos.x, command.attacker_pos.y));
        if !units_exist || !not_self || !unique {
            handled[index] = true;
        }
    }

    let mut plan = Vec::with_capacity(commands.len());

    // 1. Mutual attacks are resolved simultaneously: keep them adjacent so the
    //    application layer can treat them as one exchange.
    for i in 0..commands.len() {
        if handled[i] {
            continue;
        }
        for j in (i + 1)..commands.len() {
            if handled[j] {
                continue;
            }
            if commands[i].attacker_pos == commands[j].target_pos
                && commands[i].target_pos == commands[j].attacker_pos
            {
                plan.push(commands[i]);
                plan.push(commands[j]);
                handled[i] = true;
                handled[j] = true;
                break;
            }
        }
    }

    // 2. The rest: Support → Skill → DamageDealer, round-robin by owner.
    for category in [UnitType::Support, UnitType::Skill, UnitType::DamageDealer] {
        let mut indices: Vec<usize> = (0..commands.len())
            .filter(|&i| {
                !handled[i] && attacker_type(combatants, commands[i].attacker_pos) == Some(category)
            })
            .collect();

        sort_indices(commands, &mut indices, category);
        resolve_round_robin(combatants, commands, &indices, &mut plan);

        for &i in &indices {
            handled[i] = true;
        }
    }

    plan
}

fn attacker_type(combatants: &[Combatant], pos: IVec2) -> Option<UnitType> {
    combatants
        .iter()
        .find(|c| c.pos == pos)
        .map(|c| c.unit_type)
}

fn attacker_owner(combatants: &[Combatant], pos: IVec2) -> Option<Id> {
    combatants.iter().find(|c| c.pos == pos).map(|c| c.owner)
}

/// Deterministic order inside a category. This is not a power estimate: it just
/// makes the outcome reproducible (abilities before basic attacks for supports).
fn sort_indices(commands: &[CombatCommand], indices: &mut [usize], category: UnitType) {
    match category {
        UnitType::Support => indices.sort_by_key(|&i| {
            (
                commands[i].skill_type == 0,
                commands[i].target_pos.x,
                commands[i].target_pos.y,
            )
        }),
        UnitType::Skill | UnitType::DamageDealer => {
            indices.sort_by_key(|&i| (commands[i].attacker_pos.x, commands[i].attacker_pos.y))
        }
        UnitType::Helper => {}
    }
}

/// Alternates owners one command at a time until every queue is empty.
fn resolve_round_robin(
    combatants: &[Combatant],
    commands: &[CombatCommand],
    indices: &[usize],
    plan: &mut Vec<CombatCommand>,
) {
    let mut owners: Vec<Id> = indices
        .iter()
        .filter_map(|&i| attacker_owner(combatants, commands[i].attacker_pos))
        .collect();
    owners.sort_by_key(|id| id.0);
    owners.dedup();

    let mut queues: HashMap<u16, VecDeque<usize>> = HashMap::new();
    for &i in indices {
        if let Some(owner) = attacker_owner(combatants, commands[i].attacker_pos) {
            queues.entry(owner.0).or_default().push_back(i);
        }
    }

    loop {
        let mut progressed = false;
        for owner in &owners {
            if let Some(queue) = queues.get_mut(&owner.0) {
                if let Some(i) = queue.pop_front() {
                    plan.push(commands[i]);
                    progressed = true;
                }
            }
        }
        if !progressed {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::game_resources::data::unit::{CombatBasicStats, UnitLevel};

    fn combatant(owner: u16, pos: (i32, i32), unit_type: UnitType) -> Combatant {
        Combatant::new(
            Id(owner),
            IVec2::new(pos.0, pos.1),
            unit_type,
            UnitLevel::Beginner,
            CombatBasicStats {
                health: 100,
                defense: 0,
                attack: 10,
                range: 3,
            },
            vec![],
        )
    }

    fn cmd(attacker: (i32, i32), target: (i32, i32), skill_type: u8) -> CombatCommand {
        CombatCommand {
            attacker_pos: IVec2::new(attacker.0, attacker.1),
            target_pos: IVec2::new(target.0, target.1),
            skill_type,
        }
    }

    #[test]
    fn empty_plan_for_no_commands() {
        assert!(simulate(&[], &[]).is_empty());
    }

    #[test]
    fn drops_unknown_and_self_commands() {
        let units = vec![
            combatant(1, (0, 0), UnitType::DamageDealer),
            combatant(2, (1, 0), UnitType::DamageDealer),
        ];
        let commands = vec![
            cmd((9, 9), (1, 0), 0), // no attacker
            cmd((0, 0), (9, 9), 0), // no target
            cmd((0, 0), (0, 0), 0), // self attack
        ];

        assert!(simulate(&units, &commands).is_empty());
    }

    #[test]
    fn duplicate_attackers_keep_one_command() {
        let units = vec![
            combatant(1, (0, 0), UnitType::DamageDealer),
            combatant(2, (1, 0), UnitType::DamageDealer),
        ];
        let commands = vec![cmd((0, 0), (1, 0), 0), cmd((0, 0), (1, 0), 1)];

        let plan = simulate(&units, &commands);
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].skill_type, 0);
    }

    #[test]
    fn mutual_attacks_are_adjacent() {
        let units = vec![
            combatant(1, (0, 0), UnitType::DamageDealer),
            combatant(2, (1, 0), UnitType::DamageDealer),
        ];
        let commands = vec![cmd((0, 0), (1, 0), 0), cmd((1, 0), (0, 0), 0)];

        let plan = simulate(&units, &commands);
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[0].attacker_pos, IVec2::new(0, 0));
        assert_eq!(plan[1].attacker_pos, IVec2::new(1, 0));
    }

    #[test]
    fn categories_resolve_in_order() {
        let units = vec![
            combatant(1, (0, 0), UnitType::Support),
            combatant(1, (0, 1), UnitType::Skill),
            combatant(1, (0, 2), UnitType::DamageDealer),
            combatant(2, (1, 1), UnitType::DamageDealer),
        ];
        let commands = vec![
            cmd((0, 2), (1, 1), 0),
            cmd((0, 0), (1, 1), 1),
            cmd((0, 1), (1, 1), 1),
        ];

        let plan = simulate(&units, &commands);
        let order: Vec<UnitType> = plan
            .iter()
            .map(|c| attacker_type(&units, c.attacker_pos).unwrap())
            .collect();
        assert_eq!(
            order,
            vec![UnitType::Support, UnitType::Skill, UnitType::DamageDealer]
        );
    }

    #[test]
    fn round_robin_alternates_owners() {
        let units = vec![
            combatant(1, (0, 0), UnitType::DamageDealer),
            combatant(1, (0, 1), UnitType::DamageDealer),
            combatant(2, (1, 0), UnitType::DamageDealer),
            combatant(2, (1, 1), UnitType::DamageDealer),
            combatant(3, (2, 2), UnitType::DamageDealer),
        ];
        let commands = vec![
            cmd((0, 0), (2, 2), 0),
            cmd((0, 1), (2, 2), 0),
            cmd((1, 0), (2, 2), 0),
            cmd((1, 1), (2, 2), 0),
        ];

        let plan = simulate(&units, &commands);
        let positions: Vec<(i32, i32)> = plan
            .iter()
            .map(|c| (c.attacker_pos.x, c.attacker_pos.y))
            .collect();
        assert_eq!(positions, vec![(0, 0), (1, 0), (0, 1), (1, 1)]);
    }
}
