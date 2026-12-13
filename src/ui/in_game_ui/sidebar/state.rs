//! Marker components for the codex tree and detail pane.
//!
//! The selection itself lives in
//! [`crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState`],
//! because the info action updates it from the game logic. This module only
//! keeps the ECS markers used to render that state.

use bevy::prelude::*;

use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::{Folder, GlossaryNode};

/// A clickable tree row bound to the entry it represents.
#[derive(Component, Clone)]
pub struct TreeRow(pub GlossaryNode);

/// Container holding the children of an expanded folder.
#[derive(Component, Clone)]
pub struct FolderBody(pub Folder);

/// The `▶` / `▼` glyph of a folder row.
#[derive(Component, Clone)]
pub struct FolderArrow(pub Folder);

/// The scrollable body of the tree, shown while no entry is open.
#[derive(Component)]
pub struct TreeBody;

/// Container of the open entry: the back button and the detail scroll area.
/// Shown instead of the tree.
#[derive(Component)]
pub struct DetailView;

/// The scrollable body of the detail pane.
#[derive(Component)]
pub struct DetailBody {
    /// Entry currently drawn inside the body, used to skip redundant rebuilds.
    pub shown: Option<GlossaryNode>,
}
