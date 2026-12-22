use crate::world::events::action_messages::Action;

/// Result of bot turn planning.
#[derive(Debug, Default)]
pub struct BotTurnPlan {
    pub actions: Vec<Action>,
}
