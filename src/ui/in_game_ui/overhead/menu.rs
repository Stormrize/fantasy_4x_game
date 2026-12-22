//! Lifecycle of the overhead menu: follow the selection, project it to the
//! screen, and run the staggered pop animation.

use bevy::prelude::*;
use bevy_persistent::Persistent;

use crate::world::components::AlreadySelectedTile;
use crate::world::components::{Id, TileLayer};
use crate::world::game_configs::{GameLogicConfig, RenderConfig, UiConfig};
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::unit::UnitType;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::grid::tile;
use crate::world::hex;
use crate::world::settings::SettingsConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::{
    OverheadUiState, SelectedTarget, actions_for_target,
};

use super::buttons::{OverheadActionButton, OverheadButtonAnim, spawn_action_button};
use super::layout::{MENU_HEIGHT, MENU_WIDTH, OVERHEAD_GAP, POP_RISE_PERCENT, head_height};

/// Marker of the single transparent root that holds the action circles.
#[derive(Component)]
pub(crate) struct OverheadMenuRoot;

/// What the menu is currently built for. When this changes, all circles are
/// respawned and the pop animation starts from the beginning.
#[derive(Component, Default)]
pub(crate) struct OverheadMenu {
    pub target: Option<SelectedTarget>,
    /// Whether the selected entity belongs to the local player.
    pub owned: bool,
    /// Whether the selected entity is a helper (which cannot level up).
    pub helper: bool,
}

#[allow(clippy::too_many_arguments)]
/// Rebuilds the circles when the selected layer changes and hides the menu when
/// nothing is selected.
pub(crate) fn sync_overhead_menu(
    mut commands: Commands,
    selected: Res<AlreadySelectedTile>,
    ui: Res<UiConfig>,
    settings: Res<Persistent<SettingsConfig>>,
    config: Res<GameLogicConfig>,
    units: Res<UnitsMap>,
    buildings: Res<BuildingMap>,
    attributes: Query<(&Id, Option<&UnitType>)>,
    buttons: Query<Entity, With<OverheadActionButton>>,
    mut state: ResMut<OverheadUiState>,
    root: Single<(Entity, &mut OverheadMenu, &mut Node), With<OverheadMenuRoot>>,
) {
    let (root_entity, mut menu, mut node) = root.into_inner();
    let target = selected_target(&selected);
    let flags = target
        .map(|target| target_flags(target, &config, &units, &buildings, &attributes))
        .unwrap_or_default();

    if menu.target == target && menu.owned == flags.owned && menu.helper == flags.helper {
        return;
    }

    for entity in &buttons {
        commands.entity(entity).despawn();
    }

    // The old target is gone: never leave a confirmation around for it.
    if menu.target != target && state.popup.is_some() {
        state.close();
    }

    menu.target = target;
    menu.owned = flags.owned;
    menu.helper = flags.helper;

    let Some(target) = target else {
        node.display = Display::None;
        return;
    };

    node.display = Display::Flex;
    let actions = actions_for_target(target.layer, flags.owned, flags.helper);
    for (index, action) in actions.iter().copied().enumerate() {
        spawn_action_button(
            &mut commands,
            root_entity,
            &ui,
            settings.language,
            action,
            target,
            index,
            actions.len(),
        );
    }
}

/// Projects the selected tile (plus a per-layer head height) to the screen and
/// keeps the menu anchored above it. Runs every frame so the menu follows the
/// camera.
pub(crate) fn position_overhead_menu(
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    config: Res<RenderConfig>,
    menu: Single<(&OverheadMenu, &mut Node), With<OverheadMenuRoot>>,
) {
    let (menu, mut node) = menu.into_inner();
    let Some(target) = menu.target else {
        return;
    };

    let Some(window) = window.iter().next() else {
        return;
    };
    let Some((camera, camera_transform)) = camera.iter().next() else {
        return;
    };

    let center = hex::tile_center(target.pos.x, target.pos.y, config.tile_size);
    let world = Vec3::new(
        center.x,
        head_height(target.layer, config.tile_size),
        center.y,
    );

    let Ok(viewport) = camera.world_to_viewport(camera_transform, world) else {
        node.display = Display::None;
        return;
    };

    // Keep the menu fully on screen even near the map edges.
    let max_left = (window.width() - MENU_WIDTH - 4.0).max(4.0);
    let max_top = (window.height() - MENU_HEIGHT - 4.0).max(4.0);
    let left = (viewport.x - MENU_WIDTH * 0.5).clamp(4.0, max_left);
    let top = (viewport.y - MENU_HEIGHT - OVERHEAD_GAP).clamp(4.0, max_top);

    node.left = Val::Px(left);
    node.top = Val::Px(top);
    node.display = Display::Flex;
}

/// Pops the circles in one by one, left to right.
pub(crate) fn animate_overhead_buttons(
    time: Res<Time>,
    mut buttons: Query<(&mut OverheadButtonAnim, &mut UiTransform, &mut Visibility)>,
) {
    for (mut anim, mut transform, mut visibility) in &mut buttons {
        anim.elapsed += time.delta_secs();

        let progress = ((anim.elapsed - anim.delay) / anim.duration).clamp(0.0, 1.0);
        if progress <= 0.0 {
            *visibility = Visibility::Hidden;
            transform.scale = Vec2::ZERO;
            continue;
        }

        *visibility = Visibility::Visible;
        let eased = ease_out_back(progress);
        transform.scale = Vec2::splat(eased);
        transform.translation = Val2::percent(0.0, (1.0 - progress) * POP_RISE_PERCENT);
    }
}

fn selected_target(selected: &AlreadySelectedTile) -> Option<SelectedTarget> {
    let pos = selected.pos?;
    let layer = selected.layer?;
    if matches!(layer, TileLayer::Fog) {
        return None;
    }
    Some(SelectedTarget { pos, layer })
}

/// Ownership and unit kind of the selected target, used to pick its actions.
#[derive(Default, Clone, Copy)]
struct TargetFlags {
    owned: bool,
    helper: bool,
}

fn target_flags(
    target: SelectedTarget,
    config: &GameLogicConfig,
    units: &UnitsMap,
    buildings: &BuildingMap,
    attributes: &Query<(&Id, Option<&UnitType>)>,
) -> TargetFlags {
    let entity = match target.layer {
        TileLayer::Unit => {
            let Some((x, y)) = tile(target.pos, units.size) else {
                return TargetFlags::default();
            };
            units.get(x, y)
        }
        TileLayer::Building => {
            let Some((x, y)) = tile(target.pos, buildings.size) else {
                return TargetFlags::default();
            };
            buildings.get(x, y)
        }
        TileLayer::Resource | TileLayer::Terrain => {
            return TargetFlags {
                owned: true,
                helper: false,
            };
        }
        TileLayer::Fog => return TargetFlags::default(),
    };

    let Some(entity) = entity else {
        return TargetFlags::default();
    };
    let Ok((id, unit_type)) = attributes.get(entity) else {
        return TargetFlags::default();
    };
    TargetFlags {
        owned: *id == config.player.id,
        helper: unit_type.is_some_and(|kind| matches!(kind, UnitType::Helper)),
    }
}

/// Overshoots slightly before settling at 1, which gives the pop its bounce.
fn ease_out_back(t: f32) -> f32 {
    const C1: f32 = 1.701_58;
    const C3: f32 = C1 + 1.0;
    let t = t - 1.0;
    1.0 + C3 * t * t * t + C1 * t * t
}
