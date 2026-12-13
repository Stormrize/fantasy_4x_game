//! Static codex sidebar: a collapsible tree of every race that is replaced by
//! the detail of the selected entry.
//!
//! The codex content is a pure glossary. It reads only the static data in
//! `world::game_resources::data` (and the `UiConfig` copies loaded at startup)
//! and never touches the world maps, the ECS, or the player state. The one
//! exception is the inspected map cell written by the info action, which the
//! command panel uses. Because the content is static, the tree is spawned once
//! and never rebuilt; only the detail pane is redrawn, and only when the player
//! selects something.
//!
//! # Layout
//!
//! The panel shows exactly one scrollable area at a time. Clicking a leaf entry
//! covers the tree with the entry detail; the back button returns to the tree.
//!
//! ```text
//! ┌───────────────────────────────┐   ┌───────────────────────────────┐
//! │ Codex                         │   │ Codex                         │
//! ├───────────────────────────────┤   ├───────────────────────────────┤
//! │ Fire Mages                    │   │ < Back                        │
//! │   Buildings                   │   │ Fireball                      │
//! │   Skills                      │   │ ─────────────────────────     │
//! │   Effects                     │   │ selected entry + stats        │
//! │     Buffs / Debuffs           │   │                               │
//! │   Resources                   │   │                               │
//! │     Common / Rare             │   │                               │
//! │   Terrain                     │   │                               │
//! │   Units                       │   │                               │
//! └───────────────────────────────┘   └───────────────────────────────┘
//!             tree                                entry
//! ```
//!
//! # Files
//!
//! | file           | responsibility                                     |
//! |----------------|----------------------------------------------------|
//! | `shell.rs`     | panel layout, title, scroll areas, slide toggle    |
//! | `tree.rs`      | spawning the tree rows and their fold state        |
//! | `tree_systems` | syncing fold visibility and selection highlight    |
//! | `state.rs`     | marker components for the tree and detail pane     |
//! | `catalog.rs`   | static reads of races, units, buildings, effects   |
//! | `labels.rs`    | names, locale keys, colours and value formatting   |
//! | `palette.rs`   | grey palette with golden borders and yellow select |
//! | `icons.rs`     | icon slots with placeholders for future art        |
//! | `widgets.rs`   | cards, stats, navigation rows and link chips       |
//! | `detail/`      | one renderer per entry kind                        |

mod catalog;
mod detail;
mod icons;
mod labels;
mod palette;
mod shell;
mod state;
mod tree;
mod tree_systems;
mod widgets;

pub(crate) use detail::sync_detail;
pub(crate) use shell::{animate_sidebar_visibility, spawn_sidebar, sync_sidebar_mode};
pub(crate) use tree_systems::sync_tree;
