//! Live snapshot of the selected layer for the info popup.
//!
//! Unlike the codex sidebar, which renders static race data, everything here is
//! read from the ECS query at the moment the popup is opened: current HP,
//! level, yields, remaining build charges and so on.

use bevy::ecs::system::SystemParam;
use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::ui::in_game_ui::theme;
use crate::world::components::{Gold, Id, PlayerRace, TileLayer};
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::building::{
    BUILDING_LEVELS, BuildingLevel, BuildingType, Levels,
};
use crate::world::game_resources::data::resource::{CommonKind, RareKind, ResourceType};
use crate::world::game_resources::data::unit::{
    CombatBasicStats, CurrentHp, FieldOfView, HelperBasicStats, LevelCost, MovementPoints,
    UnitCost, UnitLevel, UnitType,
};
use crate::world::game_resources::resource_map::ResourceMap;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::SelectedTarget;
use crate::world::ui_and_graphic_resources::localization::Language;

const UNIT_LEVELS: u8 = 3;

pub(super) type UnitInfoQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Id,
        &'static PlayerRace,
        &'static UnitType,
        Option<&'static UnitLevel>,
        Option<&'static LevelCost>,
        Option<&'static CurrentHp>,
        Option<&'static CombatBasicStats>,
        Option<&'static MovementPoints>,
        Option<&'static FieldOfView>,
        Option<&'static HelperBasicStats>,
        Option<&'static UnitCost>,
    ),
>;

pub(super) type BuildingInfoQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Id,
        &'static PlayerRace,
        &'static BuildingType,
        &'static BuildingLevel,
        &'static Levels,
    ),
>;

/// Query side of the info popup, bundled so the system signature stays small.
#[derive(SystemParam)]
pub(crate) struct InfoContext<'w, 's> {
    ui: Res<'w, UiConfig>,
    units_map: Res<'w, UnitsMap>,
    buildings_map: Res<'w, BuildingMap>,
    resources: Res<'w, ResourceMap>,
    terrain: Res<'w, TerrainMap>,
    units: UnitInfoQuery<'w, 's>,
    buildings: BuildingInfoQuery<'w, 's>,
}

pub(super) struct InfoSnapshot {
    pub title: String,
    pub subtitle: String,
    pub accent: Color,
    pub sections: Vec<InfoSection>,
}

pub(super) struct InfoSection {
    pub title: String,
    pub rows: Vec<(String, String)>,
}

impl<'w, 's> InfoContext<'w, 's> {
    pub(super) fn ui(&self) -> &UiConfig {
        &self.ui
    }

    /// Builds the popup content for `target`, or `None` when the entity behind
    /// the selected cell no longer exists.
    pub(super) fn snapshot(
        &self,
        target: SelectedTarget,
        language: Language,
    ) -> Option<InfoSnapshot> {
        match target.layer {
            TileLayer::Unit => self.unit_snapshot(target.pos, language),
            TileLayer::Building => self.building_snapshot(target.pos, language),
            TileLayer::Resource => self.resource_snapshot(target.pos, language),
            TileLayer::Terrain => self.terrain_snapshot(target.pos, language),
            TileLayer::Fog => None,
        }
    }

    /// Short title used by the confirmation modal.
    pub(super) fn target_title(&self, target: SelectedTarget, language: Language) -> String {
        self.snapshot(target, language)
            .map(|snapshot| snapshot.title)
            .unwrap_or_else(|| self.label(language, layer_key(target.layer)))
    }

    /// Gold needed to raise the selected unit or building one level, if it can
    /// still level up.
    pub(super) fn upgrade_cost(&self, target: SelectedTarget) -> Option<Gold> {
        let (x, y) = self.coords(target.pos)?;
        match target.layer {
            TileLayer::Unit => {
                let entity = self.units_map.get(x, y)?;
                let (_, _, _, level, level_cost, ..) = self.units.get(entity).ok()?;
                let level = level?;
                level.next()?;
                Some(level_cost?.level_cost(*level)?.new_level_cost)
            }
            TileLayer::Building => {
                let entity = self.buildings_map.get(x, y)?;
                let (_, _, building_type, level, levels) = self.buildings.get(entity).ok()?;
                if !building_type.has_upgrades() {
                    return None;
                }
                level.next()?;
                levels.next_upgrade_cost(*level)
            }
            TileLayer::Resource | TileLayer::Terrain | TileLayer::Fog => None,
        }
    }

    fn unit_snapshot(&self, pos: IVec2, language: Language) -> Option<InfoSnapshot> {
        let (x, y) = self.coords(pos)?;
        let entity = self.units_map.get(x, y)?;
        let (_, race, unit_type, level, level_cost, hp, combat, moves, fov, helper, unit_cost) =
            self.units.get(entity).ok()?;

        let race_name = theme::race_display_name(race.0.as_str());
        let mut rows = vec![(self.label(language, "owner"), race_name.clone())];

        if matches!(unit_type, UnitType::Helper) {
            if let Some(stats) = helper {
                rows.push(self.stat(language, "health", stats.health));
                rows.push(self.stat(language, "stat_defense", stats.defense));
                rows.push(self.stat(language, "stat_build_points", stats.build_gather_points));
            }
            if let Some(cost) = unit_cost {
                rows.push(self.stat(language, "stat_cost", cost.0));
            }
        } else {
            if let Some(level) = level {
                rows.push((
                    self.label(language, "stat_level"),
                    format!("{}/{}", *level as u8 + 1, UNIT_LEVELS),
                ));
            }
            if let Some(hp) = hp {
                let health = combat
                    .map(|stats| format!("{}/{}", hp.0, stats.health))
                    .unwrap_or_else(|| hp.0.to_string());
                rows.push((self.label(language, "health"), health));
            }
            if let Some(stats) = combat {
                rows.push(self.stat(language, "stat_attack", stats.attack));
                rows.push(self.stat(language, "stat_defense", stats.defense));
                rows.push(self.stat(language, "range", stats.range));
            }
            if let (Some(level), Some(level_cost)) = (level, level_cost)
                && level.next().is_some()
                && let Some(cost) = level_cost.level_cost(*level)
            {
                rows.push(self.stat(language, "stat_new_level_cost", cost.new_level_cost));
            }
        }

        if let Some(moves) = moves {
            rows.push(self.stat(language, "moves", moves.0));
        }
        if let Some(fov) = fov {
            rows.push(self.stat(language, "stat_field_of_view", fov.0));
        }

        Some(InfoSnapshot {
            title: self.label(language, unit_key(*unit_type)),
            subtitle: format!("{} · {race_name}", self.label(language, "layer_unit")),
            accent: theme::race_color(race.0.as_str()),
            sections: vec![InfoSection {
                title: self.label(language, "section_base_stats"),
                rows,
            }],
        })
    }

    fn building_snapshot(&self, pos: IVec2, language: Language) -> Option<InfoSnapshot> {
        let (x, y) = self.coords(pos)?;
        let entity = self.buildings_map.get(x, y)?;
        let (_, race, building_type, level, levels) = self.buildings.get(entity).ok()?;
        let stats = levels.stats(*level);
        let race_name = theme::race_display_name(race.0.as_str());

        let rows = vec![
            (self.label(language, "owner"), race_name.clone()),
            (
                self.label(language, "stat_level"),
                format!("{}/{}", *level as u8 + 1, BUILDING_LEVELS),
            ),
            (self.label(language, "health"), stats.health().to_string()),
            (
                self.label(language, "stat_defense"),
                stats.defense().to_string(),
            ),
            (
                self.label(language, "stat_control_radius"),
                stats.control_radius().to_string(),
            ),
            (
                self.label(language, "stat_see_radius"),
                stats.see_radius().to_string(),
            ),
            (
                self.label(language, "stat_new_level_cost"),
                levels
                    .next_upgrade_cost(*level)
                    .map(|cost| cost.to_string())
                    .unwrap_or_else(|| "-".to_string()),
            ),
            (
                self.label(language, "maintenance"),
                stats.maintenance().to_string(),
            ),
            (
                self.label(language, "resource_gold"),
                stats.gold().to_string(),
            ),
            (
                self.label(language, "resource_food"),
                stats.food().to_string(),
            ),
            (
                self.label(language, "resource_science"),
                stats.science().to_string(),
            ),
            (
                self.label(language, "stat_housing"),
                stats.housing().to_string(),
            ),
            (
                self.label(language, "stat_spawn_capacity"),
                stats.spawn_capacity().to_string(),
            ),
        ];

        Some(InfoSnapshot {
            title: self.label(language, building_key(*building_type)),
            subtitle: format!("{} · {race_name}", self.label(language, "layer_building")),
            accent: theme::race_color(race.0.as_str()),
            sections: vec![InfoSection {
                title: self.label(language, "section_base_stats"),
                rows,
            }],
        })
    }

    fn resource_snapshot(&self, pos: IVec2, language: Language) -> Option<InfoSnapshot> {
        let (x, y) = self.coords(pos)?;
        let resource = self.resources.get(x, y)?;
        let race = resource.owner_race();
        let race_name = theme::race_display_name(race.0.as_str());

        let rows = match resource {
            ResourceType::Common(common) => vec![
                (self.label(language, "owner"), race_name.clone()),
                (self.label(language, "amount"), common.amount.to_string()),
                (
                    self.label(language, "claimed_by"),
                    common
                        .owner_id
                        .map(|id| id.0.to_string())
                        .unwrap_or_else(|| self.label(language, "none")),
                ),
            ],
            ResourceType::Rare(rare) => vec![
                (self.label(language, "owner"), race_name.clone()),
                (self.label(language, "power"), rare.power.to_string()),
            ],
        };

        let title = match resource {
            ResourceType::Common(common) => common_key(common.kind),
            ResourceType::Rare(rare) => rare_key(rare.kind),
        };

        Some(InfoSnapshot {
            title: self.label(language, title),
            subtitle: format!("{} · {race_name}", self.label(language, "layer_resource")),
            accent: theme::race_color(race.0.as_str()),
            sections: vec![InfoSection {
                title: self.label(language, "section_properties"),
                rows,
            }],
        })
    }

    fn terrain_snapshot(&self, pos: IVec2, language: Language) -> Option<InfoSnapshot> {
        let (x, y) = self.coords(pos)?;
        let biome = self.terrain.get_biome(x, y);

        let (title_key, owner, accent) = match biome {
            Some(biome) => {
                let race_name = theme::race_display_name(biome.owner_race.0.as_str());
                (
                    biome_key(biome.biome_type),
                    race_name,
                    theme::race_color(biome.owner_race.0.as_str()),
                )
            }
            None => ("biome_void", self.label(language, "none"), theme::MUTED),
        };

        Some(InfoSnapshot {
            title: self.label(language, title_key),
            subtitle: self.label(language, "layer_terrain"),
            accent,
            sections: vec![InfoSection {
                title: self.label(language, "section_properties"),
                rows: vec![(self.label(language, "owner"), owner)],
            }],
        })
    }

    fn coords(&self, pos: IVec2) -> Option<(usize, usize)> {
        let size = self.terrain.size;
        let inside = pos.x >= 0 && pos.y >= 0 && (pos.x as usize) < size && (pos.y as usize) < size;
        inside.then_some((pos.x as usize, pos.y as usize))
    }

    fn label(&self, language: Language, key: &'static str) -> String {
        self.ui.get(language, key).to_string()
    }

    fn stat(
        &self,
        language: Language,
        key: &'static str,
        value: impl ToString,
    ) -> (String, String) {
        (self.label(language, key), value.to_string())
    }
}

/// Renders the snapshot inside an already-created modal panel.
pub(super) fn spawn_info_body(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    snapshot: &InfoSnapshot,
) {
    let title_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    theme::spawn_dot(commands, title_row, snapshot.accent, 11.0);
    theme::spawn_label(
        commands,
        title_row,
        ui,
        language,
        snapshot.title.clone(),
        23.0,
        theme::GOLD_TEXT,
    );

    theme::spawn_label(
        commands,
        parent,
        ui,
        language,
        snapshot.subtitle.clone(),
        13.0,
        theme::MUTED,
    );
    spawn_divider(commands, parent);

    for section in &snapshot.sections {
        spawn_section(commands, parent, ui, language, section);
    }
}

fn spawn_section(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    section: &InfoSection,
) {
    let block = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                margin: UiRect::top(Val::Px(6.0)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    theme::spawn_label(
        commands,
        block,
        ui,
        language,
        section.title.to_uppercase(),
        14.0,
        theme::GOLD_TEXT,
    );
    spawn_divider(commands, block);

    for (label, value) in &section.rows {
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(block),
            ))
            .id();

        theme::spawn_label(
            commands,
            row,
            ui,
            language,
            label.clone(),
            15.0,
            theme::MUTED,
        );
        theme::spawn_label(
            commands,
            row,
            ui,
            language,
            value.clone(),
            15.0,
            theme::TEXT,
        );
    }
}

fn spawn_divider(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            ..default()
        },
        BackgroundColor(theme::BORDER_SOFT),
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

fn unit_key(unit_type: UnitType) -> &'static str {
    match unit_type {
        UnitType::DamageDealer => "unit_damage",
        UnitType::Support => "unit_support",
        UnitType::Skill => "unit_skill",
        UnitType::Helper => "unit_builder",
    }
}

fn building_key(building_type: BuildingType) -> &'static str {
    match building_type {
        BuildingType::Capital => "building_capital",
        BuildingType::CapturedCity => "building_captured_city",
        BuildingType::BarbarianCity => "building_barbarian_city",
        BuildingType::House => "building_house",
        BuildingType::MediumBuilding => "building_medium",
        BuildingType::LargeBuilding => "building_large",
        BuildingType::ResearchCenter => "building_research",
        BuildingType::Watchtower => "building_watchtower",
        BuildingType::Beacon => "building_beacon",
        BuildingType::DarkIdol => "building_dark_idol",
        BuildingType::ProtectionTotem => "building_protection_totem",
        BuildingType::Ward => "building_ward",
        BuildingType::Road => "building_road",
        BuildingType::Bridge => "building_bridge",
        BuildingType::TeleportGate => "building_teleport_gate",
        BuildingType::Fortification => "building_fortification",
        BuildingType::Wall => "building_wall",
        BuildingType::FieldCamp => "building_field_camp",
        BuildingType::Mine => "building_mine",
        BuildingType::RallyPoint => "building_rally_point",
        BuildingType::Forge => "building_forge",
        BuildingType::ManaSource => "building_mana_source",
        BuildingType::ManaAccumulator => "building_mana_accumulator",
        BuildingType::SoulCollector => "building_soul_collector",
        BuildingType::Infirmary => "building_infirmary",
        BuildingType::ManaShield => "building_mana_shield",
    }
}

fn common_key(kind: CommonKind) -> &'static str {
    match kind {
        CommonKind::Food => "resource_food",
        CommonKind::Gold => "resource_gold",
        CommonKind::Science => "resource_science",
    }
}

fn rare_key(kind: RareKind) -> &'static str {
    match kind {
        RareKind::ManaScroll => "rare_mana_scroll",
        RareKind::HealScroll => "rare_heal_scroll",
        RareKind::AttackScroll => "rare_attack_scroll",
        RareKind::RevealScroll => "rare_reveal_scroll",
    }
}

fn biome_key(biome: BiomeType) -> &'static str {
    match biome {
        BiomeType::SmallBiome => "biome_small",
        BiomeType::MediumBiome => "biome_medium",
        BiomeType::LargeBiome => "biome_large",
        BiomeType::Ground => "biome_void",
    }
}

fn layer_key(layer: TileLayer) -> &'static str {
    match layer {
        TileLayer::Terrain => "layer_terrain",
        TileLayer::Resource => "layer_resource",
        TileLayer::Building => "layer_building",
        TileLayer::Unit => "layer_unit",
        TileLayer::Fog => "layer_fog",
    }
}
