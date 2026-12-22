//! Overhead action menu shown above the selected map layer.
//!
//! One circular button per action pops in above the selected cell, left to
//! right, in the order defined by
//! [`crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::actions_for`].
//!
//! | file          | responsibility                                        |
//! |---------------|-------------------------------------------------------|
//! | `layout.rs`   | screen-space constants, root spawn, arc / height math |
//! | `buttons.rs`  | one action circle, hover, click observer              |
//! | `menu.rs`     | menu lifecycle, projection to screen, pop animation   |
//! | `popup.rs`    | centered confirmation / info modal                    |
//! | `info.rs`     | live ECS snapshot used by the info modal              |
//!
//! The action order and the per-layer action sets are *data*, not UI code; edit
//! them in `world::ui_and_graphic_resources::in_game_ui::overhead_state`.

mod buttons;
mod info;
mod layout;
mod menu;
mod popup;

pub(crate) use layout::spawn_overhead_ui;
pub(crate) use menu::{animate_overhead_buttons, position_overhead_menu, sync_overhead_menu};
pub(crate) use popup::sync_popup;
