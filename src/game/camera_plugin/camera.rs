use crate::app::AppState;
use crate::world::game_configs::CameraConfig;
use crate::world::hex;
use bevy::camera::Hdr;
use bevy::camera::ScalingMode;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::math::ops::sqrt;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::Tonemapping;
use bevy::window::PrimaryWindow;

/// Distance in logical pixels from the window border that triggers edge scroll.
const EDGE_SCROLL_MARGIN: f32 = 24.0;

#[derive(Resource)]
pub struct CameraZoom {
    pub zoom: f32,
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CameraZoom { zoom: 1.0 })
            .add_systems(OnEnter(AppState::InGameRenderer), setup_camera)
            .add_systems(Update, sync_camera_clear_color)
            .add_systems(
                Update,
                (camera_movement, apply_zoom_smoothing).run_if(in_state(AppState::InGameRenderer)),
            );
    }
}

#[derive(Component)]
pub struct MainCamera;

fn setup_camera(mut commands: Commands, config: Res<CameraConfig>) {
    let look_at = hex::tile_center(config.pos_x, config.pos_y, config.tile_size);
    let look_at = look_at.extend(0.0).xzy();
    let map_extent = config.terrain_size as f32 * config.tile_size;
    let dist = map_extent.max(1.0) * 0.85;
    let camera_pos = look_at + Vec3::new(dist, dist, dist);

    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::None,
            ..default()
        },
        IsDefaultUiCamera,
        Hdr,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.1,
            ..Bloom::NATURAL
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: config.camera_viewport_height,
            },
            near: -10_0000.0,
            far: 10_0000.0,
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_translation(camera_pos).looking_at(look_at, Vec3::Y),
    ));

    commands.insert_resource(GlobalAmbientLight {
        // note: can be made prettier later
        color: Color::WHITE,
        brightness: 400.0,
        ..default()
    });

    commands.spawn((
        DirectionalLight {
            illuminance: 1_000.0,
            shadow_maps_enabled: config.shadow_maps_enabled,
            ..default()
        },
        Transform::from_xyz(-2.0, 5.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// The background star field is rendered by its own 2D camera before the 3D
/// camera, so `MainCamera` must not clear the frame while in game. Outside the
/// game (e.g. main menu) it is the only camera and must clear again.
fn sync_camera_clear_color(
    state: Res<State<AppState>>,
    mut cameras: Query<&mut Camera, With<MainCamera>>,
) {
    let should_skip_clear = *state.get() == AppState::InGameRenderer;

    for mut camera in &mut cameras {
        let skips_clear = matches!(camera.clear_color, ClearColorConfig::None);
        if skips_clear != should_skip_clear {
            camera.clear_color = if should_skip_clear {
                ClearColorConfig::None
            } else {
                ClearColorConfig::Default
            };
        }
    }
}

/// Screen-space direction (`x` right, `y` down) pointing away from the nearest
/// window edge, or zero when the cursor is not inside the edge margin.
fn edge_scroll_direction(cursor: Vec2, window_size: Vec2, margin: f32) -> Vec2 {
    if window_size.x <= 0.0 || window_size.y <= 0.0 {
        return Vec2::ZERO;
    }

    let margin = margin.max(0.0);
    let mut direction = Vec2::ZERO;

    // Skip an axis when the window is too small for a dead zone between edges.
    if window_size.x > margin * 2.0 {
        if cursor.x <= margin {
            direction.x = -1.0;
        } else if cursor.x >= window_size.x - margin {
            direction.x = 1.0;
        }
    }

    if window_size.y > margin * 2.0 {
        if cursor.y <= margin {
            direction.y = -1.0;
        } else if cursor.y >= window_size.y - margin {
            direction.y = 1.0;
        }
    }

    direction
}

#[allow(clippy::too_many_arguments)]
fn camera_movement(
    mut camera_q: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    hover_map: Res<HoverMap>,
    ui_nodes: Query<(), With<Node>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut mouse_wheel_reader: MessageReader<MouseWheel>,
    mut target_zoom: ResMut<CameraZoom>,
    config: Res<CameraConfig>,
) {
    let Ok((mut transform, projection)) = camera_q.single_mut() else {
        return;
    };

    // Do not zoom the map while the cursor is over HUD panels (scrolling a
    // sidebar list should not move the camera).
    let pointer_over_ui = hover_map
        .get(&PointerId::Mouse)
        .is_some_and(|hits| hits.keys().any(|entity| ui_nodes.contains(*entity)));

    let pan_speed = sqrt(target_zoom.zoom) * time.delta_secs() + config.camera_pan_speed;

    let iso_forward = Vec3::new(-1.0, 0.0, -1.0).normalize();
    let iso_right = Vec3::new(1.0, 0.0, -1.0).normalize();

    if keyboard.pressed(KeyCode::KeyW) {
        transform.translation += iso_forward * pan_speed;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        transform.translation -= iso_forward * pan_speed;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        transform.translation += iso_right * pan_speed;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        transform.translation -= iso_right * pan_speed;
    }

    if config.edge_scroll_enabled
        && !pointer_over_ui
        && let Ok(window) = window_q.single()
        && let Some(cursor) = window.cursor_position()
    {
        let direction = edge_scroll_direction(
            cursor,
            Vec2::new(window.width(), window.height()),
            EDGE_SCROLL_MARGIN,
        );
        if direction != Vec2::ZERO {
            let edge_speed = sqrt(target_zoom.zoom) * config.edge_scroll_speed * time.delta_secs();
            let delta = iso_right * direction.x - iso_forward * direction.y;
            transform.translation += delta.normalize() * edge_speed;
        }
    }

    let zoom_speed = 0.2 + config.camera_zoom_speed;
    if let Projection::Orthographic(_) = *projection {
        if !pointer_over_ui {
            for mouse_wheel in mouse_wheel_reader.read() {
                let scroll = match mouse_wheel.unit {
                    MouseScrollUnit::Line => mouse_wheel.y * zoom_speed,
                    MouseScrollUnit::Pixel => mouse_wheel.y * zoom_speed * 0.05,
                };
                if config.invert_zoom {
                    target_zoom.zoom = (target_zoom.zoom + scroll)
                        .clamp(config.min_orthographic_scale, config.max_orthographic_scale);
                } else {
                    target_zoom.zoom = (target_zoom.zoom - scroll)
                        .clamp(config.min_orthographic_scale, config.max_orthographic_scale);
                }
            }
        } else {
            // Consume the events so the camera does not lurch when the pointer
            // leaves the panel.
            mouse_wheel_reader.clear();
        }
    }
}
fn apply_zoom_smoothing(
    mut camera_q: Query<&mut Projection, With<MainCamera>>,
    target_zoom: Res<CameraZoom>,
    time: Res<Time>,
) {
    let Ok(mut projection) = camera_q.single_mut() else {
        return;
    };

    let Projection::Orthographic(ref mut ortho) = *projection else {
        return;
    };

    let smoothness = 8.0;
    let t = 1.0 - (-smoothness * time.delta_secs()).exp();
    ortho.scale = ortho.scale.lerp(target_zoom.zoom, t);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_scroll_triggers_only_near_borders() {
        let window = Vec2::new(1920.0, 1080.0);
        assert_eq!(
            edge_scroll_direction(Vec2::new(960.0, 540.0), window, 24.0),
            Vec2::ZERO
        );
        assert_eq!(
            edge_scroll_direction(Vec2::new(0.0, 540.0), window, 24.0),
            Vec2::new(-1.0, 0.0)
        );
        assert_eq!(
            edge_scroll_direction(Vec2::new(1920.0, 540.0), window, 24.0),
            Vec2::new(1.0, 0.0)
        );
        assert_eq!(
            edge_scroll_direction(Vec2::new(960.0, 0.0), window, 24.0),
            Vec2::new(0.0, -1.0)
        );
        assert_eq!(
            edge_scroll_direction(Vec2::new(960.0, 1080.0), window, 24.0),
            Vec2::new(0.0, 1.0)
        );
    }

    #[test]
    fn edge_scroll_handles_corners_and_degenerate_windows() {
        let window = Vec2::new(800.0, 600.0);
        assert_eq!(
            edge_scroll_direction(Vec2::new(0.0, 0.0), window, 24.0),
            Vec2::new(-1.0, -1.0)
        );
        assert_eq!(
            edge_scroll_direction(Vec2::new(800.0, 600.0), window, 24.0),
            Vec2::new(1.0, 1.0)
        );
        assert_eq!(
            edge_scroll_direction(Vec2::new(10.0, 10.0), Vec2::ZERO, 24.0),
            Vec2::ZERO
        );
        // A margin larger than half the window must not trigger in the center.
        assert_eq!(
            edge_scroll_direction(Vec2::new(400.0, 300.0), window, 1000.0),
            Vec2::ZERO
        );
    }
}
