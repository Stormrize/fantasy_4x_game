use bevy::prelude::*;

use super::components::SkillsPanel;

/// Duration of the slide in / out.
const SLIDE_SECS: f32 = 0.2;
/// How far below its place the hidden panel sits, in percent of its own height.
const HIDDEN_OFFSET_PERCENT: f32 = 130.0;
/// Scale of the hidden panel; grows to 1.0 while sliding in.
const HIDDEN_SCALE: f32 = 0.92;

/// Pose of the panel for an eased progress `t` (0 = hidden, 1 = shown).
pub(super) fn panel_pose(t: f32) -> UiTransform {
    UiTransform {
        translation: Val2::percent(0.0, (1.0 - t) * HIDDEN_OFFSET_PERCENT),
        scale: Vec2::splat(HIDDEN_SCALE + (1.0 - HIDDEN_SCALE) * t),
        ..default()
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Moves `SkillsPanel::progress` towards its target and applies it. The panel is
/// `Display::None` while fully hidden, so it neither takes space nor eats clicks.
/// Does nothing once the animation has finished.
pub(crate) fn animate_skills_panel(
    time: Res<Time>,
    panel: Single<(&mut SkillsPanel, &mut Node, &mut UiTransform)>,
) {
    let (mut panel, mut node, mut transform) = panel.into_inner();

    let target = if panel.open { 1.0 } else { 0.0 };
    if panel.progress == target {
        return;
    }

    let step = time.delta_secs() / SLIDE_SECS;
    let progress = if panel.open {
        (panel.progress + step).min(1.0)
    } else {
        (panel.progress - step).max(0.0)
    };
    panel.progress = progress;

    // The same curve both ways: sliding out plays the slide-in backwards.
    *transform = panel_pose(ease_out_cubic(progress));

    let display = if progress > 0.0 {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
}
