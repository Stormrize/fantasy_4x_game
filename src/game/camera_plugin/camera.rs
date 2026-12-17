use crate::app_state::AppState;
use crate::world::game_configs::CameraConfig;
use crate::world::hex;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::math::ops::sqrt;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::{camera::ScalingMode, prelude::*};

#[derive(Resource)]
pub struct CameraZoom {
    pub zoom: f32,
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CameraZoom { zoom: 1.0 })
            .add_systems(OnEnter(AppState::InGameRenderer), setup_camera)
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
            illuminance: 8_000.0,
            shadow_maps_enabled: config.shadow_maps_enabled,
            ..default()
        },
        Transform::from_xyz(-2.0, 5.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn camera_movement(
    mut camera_q: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    hover_map: Res<HoverMap>,
    ui_nodes: Query<(), With<Node>>,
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

    let pan_speed = 20.0 * sqrt(target_zoom.zoom) * time.delta_secs() + config.camera_pan_speed;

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
