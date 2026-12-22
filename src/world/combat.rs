use bevy::math::IVec2;

/// Combat command: a unit at `attacker_pos` acts on `target_pos`.
#[derive(Debug, Clone, Copy)]
pub struct CombatCommand {
    pub attacker_pos: IVec2,
    pub target_pos: IVec2,
    /// `0` — basic attack, `1..=N` — ability.
    pub skill_type: u8,
}
