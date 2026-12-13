//! Persistent bottom-right command panel, modelled after the Civilization
//! command cluster.
//!
//! From left to right the panel shows:
//!
//! | part          | what lives there                                      |
//! |---------------|-------------------------------------------------------|
//! | `skills.rs`   | command icons for the current selection              |
//! | `end_turn.rs` | the big "next turn" button                            |
//!
//! The big button ends the turn during the player phase and simulates the
//! planned round during combat; both phases keep it visible.

mod end_turn;
mod panel;
mod skills;
mod trees;

pub(crate) use end_turn::sync_end_turn_caption;
pub(crate) use panel::spawn_right_panel;
pub(crate) use skills::{animate_skills_panel, sync_command_buttons, update_command_layout};
