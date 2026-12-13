//! Selection state and identities of the codex entries.
//!
//! These types live in `world` because both the UI and the game logic use
//! them: the info action updates the inspected cell and reveals an entry,
//! while the sidebar renders the tree and the detail pane. The UI only owns
//! the ECS marker components.

use bevy::platform::collections::HashSet;
use bevy::prelude::{IVec2, Resource};

use crate::world::components::{PlayerRace, TileLayer};
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::buffs_and_debuffs::{BuffId, DebuffId};
use crate::world::game_resources::data::building::BuildingType;
use crate::world::game_resources::data::resource::{CommonKind, RareKind};
use crate::world::game_resources::data::unit::UnitType;

/// Top-level groups shown under every race.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    Buildings,
    Skills,
    Effects,
    Resources,
    Terrain,
    Units,
}

impl Category {
    /// Display order inside a race.
    pub const ALL: [Category; 6] = [
        Category::Buildings,
        Category::Skills,
        Category::Effects,
        Category::Resources,
        Category::Terrain,
        Category::Units,
    ];
}

/// Nested groups under `Effects` and `Resources`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SubCategory {
    Buffs,
    Debuffs,
    Common,
    Rare,
}

impl SubCategory {
    pub const ALL: [SubCategory; 2] = [SubCategory::Buffs, SubCategory::Debuffs];
    pub const RESOURCES: [SubCategory; 2] = [SubCategory::Common, SubCategory::Rare];
}

/// A collapsible folder in the tree.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Folder {
    Race(PlayerRace),
    Category(PlayerRace, Category),
    Sub(PlayerRace, Category, SubCategory),
}

/// Anything the tree can point at. Folder variants identify collapsible rows;
/// only leaf entries (buildings, units, skills, effects, resources, terrain)
/// can fill the detail pane.
#[derive(Clone, PartialEq, Debug)]
pub enum GlossaryNode {
    Race(PlayerRace),
    Category(PlayerRace, Category),
    Sub(PlayerRace, Category, SubCategory),
    Building(PlayerRace, BuildingType),
    Unit(PlayerRace, UnitType),
    Skill(PlayerRace, UnitType, usize),
    Buff(PlayerRace, BuffId),
    Debuff(PlayerRace, DebuffId),
    CommonResource(PlayerRace, CommonKind),
    RareResource(PlayerRace, RareKind),
    /// Terrain has an owner only when it belongs to a race. `None` biome means
    /// void, which may also have no owner.
    Terrain(Option<PlayerRace>, Option<BiomeType>),
}

impl GlossaryNode {
    /// Race this entry belongs to. Terrain without an owner has none.
    pub fn race(&self) -> Option<&PlayerRace> {
        match self {
            GlossaryNode::Race(race)
            | GlossaryNode::Category(race, _)
            | GlossaryNode::Sub(race, _, _)
            | GlossaryNode::Building(race, _)
            | GlossaryNode::Unit(race, _)
            | GlossaryNode::Skill(race, _, _)
            | GlossaryNode::Buff(race, _)
            | GlossaryNode::Debuff(race, _)
            | GlossaryNode::CommonResource(race, _)
            | GlossaryNode::RareResource(race, _) => Some(race),
            GlossaryNode::Terrain(race, _) => race.as_ref(),
        }
    }

    /// Every folder that must be open for this entry to be visible.
    pub fn ancestors(&self) -> Vec<Folder> {
        let Some(race) = self.race().cloned() else {
            return Vec::new();
        };
        match self {
            GlossaryNode::Race(_) => Vec::new(),
            GlossaryNode::Category(_, _) => {
                vec![Folder::Race(race)]
            }
            GlossaryNode::Sub(_, category, _) => {
                vec![
                    Folder::Race(race.clone()),
                    Folder::Category(race, *category),
                ]
            }
            GlossaryNode::Buff(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race.clone(), Category::Effects),
                Folder::Sub(race, Category::Effects, SubCategory::Buffs),
            ],
            GlossaryNode::Debuff(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race.clone(), Category::Effects),
                Folder::Sub(race, Category::Effects, SubCategory::Debuffs),
            ],
            GlossaryNode::CommonResource(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race.clone(), Category::Resources),
                Folder::Sub(race, Category::Resources, SubCategory::Common),
            ],
            GlossaryNode::RareResource(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race.clone(), Category::Resources),
                Folder::Sub(race, Category::Resources, SubCategory::Rare),
            ],
            GlossaryNode::Building(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race, Category::Buildings),
            ],
            GlossaryNode::Unit(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race, Category::Units),
            ],
            GlossaryNode::Skill(_, _, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race, Category::Skills),
            ],
            GlossaryNode::Terrain(_, _) => vec![
                Folder::Race(race.clone()),
                Folder::Category(race, Category::Terrain),
            ],
        }
    }
}

/// A map cell selected with the info action.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InspectedTile {
    pub pos: IVec2,
    pub layer: TileLayer,
}

/// The sidebar's own selection, fold state and the map cell inspected with the
/// info action. The tree itself only changes in response to clicks inside the
/// panel; `inspected` is written by the action router.
#[derive(Resource, Default)]
pub struct GlossaryState {
    pub selected: Option<GlossaryNode>,
    pub expanded: HashSet<Folder>,
    /// Map cell inspected with the info action. The action router resolves it
    /// to a glossary entry and reveals that entry in the tree.
    pub inspected: Option<InspectedTile>,
}

impl GlossaryState {
    /// Initial state: the first race is open and nothing is selected.
    pub fn initial(current_race: Option<&PlayerRace>) -> Self {
        let mut state = Self::default();
        if let Some(race) = current_race {
            state.expanded.insert(Folder::Race(race.clone()));
        }
        state
    }

    pub fn is_expanded(&self, folder: &Folder) -> bool {
        self.expanded.contains(folder)
    }

    pub fn toggle(&mut self, folder: Folder) {
        if !self.expanded.remove(&folder) {
            self.expanded.insert(folder);
        }
    }

    /// Is `pos` the inspected cell on exactly this `layer`?
    pub fn is_inspected(&self, pos: IVec2, layer: TileLayer) -> bool {
        self.inspected == Some(InspectedTile { pos, layer })
    }

    /// Inspects `(pos, layer)`, or clears the inspection when it is already
    /// active. Returns whether the cell is inspected afterwards.
    pub fn toggle_inspected(&mut self, pos: IVec2, layer: TileLayer) -> bool {
        if self.is_inspected(pos, layer) {
            self.inspected = None;
            false
        } else {
            self.inspected = Some(InspectedTile { pos, layer });
            true
        }
    }

    /// Selects `node` and opens every folder above it, so a link from the
    /// detail pane also reveals the target in the tree.
    pub fn reveal(&mut self, node: GlossaryNode) {
        for folder in node.ancestors() {
            self.expanded.insert(folder);
        }
        self.selected = Some(node);
    }
}
