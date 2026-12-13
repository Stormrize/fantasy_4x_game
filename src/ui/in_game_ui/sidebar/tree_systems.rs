//! Systems that keep the already-spawned tree in sync with [`GlossaryState`].
//!
//! They run when [`GlossaryState`] changes (a click inside the panel or an
//! inspected map cell), but only the visuals tied to `selected` and `expanded`
//! are affected.

use bevy::prelude::*;

use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState;

use super::palette;
use super::state::{FolderArrow, FolderBody, TreeRow};

/// Shows or hides folder bodies and flips the fold arrows.
pub fn sync_tree(
    state: Res<GlossaryState>,
    mut bodies: Query<(&FolderBody, &mut Node)>,
    mut arrows: Query<(&FolderArrow, &mut Text)>,
    mut rows: Query<(&TreeRow, &mut BackgroundColor, &mut BorderColor)>,
) {
    if !state.is_changed() {
        return;
    }

    for (body, mut node) in &mut bodies {
        node.display = if state.is_expanded(&body.0) {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (arrow, mut text) in &mut arrows {
        let glyph = if state.is_expanded(&arrow.0) {
            "v"
        } else {
            ">"
        };
        if text.0 != glyph {
            text.0 = glyph.to_string();
        }
    }

    for (row, mut background, mut border) in &mut rows {
        let selected = state.selected.as_ref() == Some(&row.0);
        background.0 = palette::row_bg(selected);
        *border = BorderColor::all(if selected {
            palette::BORDER
        } else {
            palette::BORDER_SOFT
        });
    }
}
