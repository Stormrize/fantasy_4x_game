//! Combat-phase HUD: the command bar and the "how combat works" help panel.
//!
//! The Frozen Synapse-inspired planning loop (skill selection, simulate step)
//! lives in the persistent right-hand panel (`ui::in_game_ui::right_panel`).
//! Here only the army navigation and the help toggle remain.
//!
//! | file            | what lives there                                      |
//! |-----------------|-------------------------------------------------------|
//! | `bar.rs`        | layout of the bottom bar, assembles the pieces        |
//! | `help_panel.rs` | the "how combat works" panel                          |
//! | `army_nav.rs`   | `\|<  <  >  >\|` buttons that walk through your army   |
//! | `buttons.rs`    | the buttons used by the bar                           |

mod army_nav;
mod bar;
mod buttons;
mod help_panel;

pub(crate) use bar::spawn_combat_bar;
