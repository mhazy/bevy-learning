mod worker;

use std::f32::consts::PI;
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    post_process::bloom::{Bloom},
    prelude::*,
};
use bevy::color::palettes::tailwind::{PINK_100, RED_500};
use bevy::picking::pointer::PointerInteraction;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use rand::prelude::*;
use crate::worker::{SpawnWorkerCommand, Worker, WorkerPlugin};
use bevy::camera_controller::free_camera::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_plugins(EguiPlugin::default())
        .add_plugins(FreeCameraPlugin)
        .add_plugins(MeshPickingPlugin)
        .add_systems(Update, (point_camera))
        .add_plugins((
            WorldInspectorPlugin::new(),
            WorkerPlugin
        ))
        .add_systems(Update, (draw_cursor, draw_lights, draw_mesh_intersections).chain())
        .add_systems(
            Update,
            on_mouse_changed.run_if(resource_changed::<ButtonInput<MouseButton>>)
        )
        .run();
}

fn draw_cursor(
    camera_query: Single<(&Camera, &GlobalTransform)>,
    ground: Single<&GlobalTransform, With<Ground>>,
    window: Single<&Window>,
    mut cursor_data: Single<&mut CursorData>,
    mut gizmos: Gizmos,
    on_ground: Single<&OnGround>
) {
    let (camera, camera_transform) = *camera_query;

    if let Some(cursor_position) = window.cursor_position()
        // Calculate a ray pointing from the camera into the world based on the cursor's position.
        && let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position)
        // Calculate if and where the ray is hitting the ground plane.
        && let Some(point) = ray.plane_intersection_point(ground.translation(), InfinitePlane3d::new(ground.up()))
    {
        cursor_data.0.x = point.x;
        cursor_data.0.y = point.y;
        cursor_data.0.z = point.z;

        if on_ground.0 == true {
            // Draw a circle just above the ground plane at that position.
            gizmos.circle(
                Isometry3d::new(
                    point + ground.up() * 0.1,
                    Quat::from_rotation_arc(Vec3::Z, ground.up().as_vec3()),
                ),
                0.2,
                Color::WHITE,
            );
        }
    }
}

fn draw_lights(
    mut lights: Query<(&mut Transform, &Light)>,
    mut gizmos: Gizmos,
    on_ground: Single<&OnGround>
) {
    for light_data in &mut lights {
        let (mut transform, light) = light_data;

        if light.is_moving {
            transform.rotate_around(Vec3::ZERO, Quat::from_rotation_y(light.turning_rate));
        }

        let start_hue = if on_ground.0 == true { 30.0 } else { 0. };
        let end_hue = if on_ground.0 == true { 0. } else { 30. };
        gizmos.ray_gradient(
            transform.translation,
            -transform.translation.normalize() * 2.0,
            Color::hsl(start_hue, 1.0, 0.6),
            Color::hsl(end_hue, 1.0, 0.6),
        );
    }
}

#[derive(Component)]
struct Ground;

#[derive(Component)]
struct Light {
    turning_rate: f32,
    is_moving: bool
}

#[derive(Reflect, Component)]
struct CursorData(Vec3);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // plane
    let colour_material = materials.add(StandardMaterial {
        base_color: Color::hsl(0.5, 1.0, 1.0),
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(20., 20.))),
        MeshMaterial3d(colour_material),
        Pickable::default(),
        Ground,
    ))
        .observe(over_ground)
        .observe(out_ground);

    let mut rng = rand::rng();

    let total_lights = 10;
    let slice = (PI * 2.0) / (total_lights as f32);

    // lights
    for i in 1..=total_lights {
        let radius = 10.0;
        let position = Vec3::new(
            (slice * (i as f32)).cos() * radius,
            radius,
            (slice * (i as f32)).sin() * radius
        );
        commands.spawn((
            SpotLight {
                shadows_enabled: true,
                range: 10000.0,
                ..default()
            },
            Transform::from_translation(position).looking_at(Vec3::ZERO, Vec3::Y),
            Name::new(format!("Light {}", i)),
            Light {
                is_moving: rng.random_bool(0.5),
                turning_rate: rng.random_range(0.001..0.005)
            },
        ));
    }

    // camera
    commands.spawn((
        Camera3d::default(),
        FreeCamera {
            ..default()
        },
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        Bloom::OLD_SCHOOL,
        Tonemapping::AcesFitted,
        Transform::from_xyz(15.0, 5.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // initial cursor position
    commands.spawn(CursorData(Vec3::ZERO.clone()));

    commands.spawn((OnGround(false)));
}

fn on_mouse_changed(
    mouse: Res<ButtonInput<MouseButton>>,
    cursor_data: Single<&CursorData>,
    on_ground: Single<&OnGround>,
    workers: Query<&Worker>,
    mut commands: Commands
) {
    if on_ground.0 == true && mouse.just_pressed(MouseButton::Left) {
        commands.queue(SpawnWorkerCommand {
            location: Vec3::new(cursor_data.0.x, cursor_data.0.y, cursor_data.0.z),
            id: (workers.count() + 1).to_string()
        });
    }
}

#[derive(Component)]
struct OnGround(bool);

fn over_ground(
    _: On<Pointer<Over>>,
    mut on_ground: Single<&mut OnGround>
) {
    on_ground.0 = true;
}

fn out_ground(
    _: On<Pointer<Out>>,
    mut on_ground: Single<&mut OnGround>
) {
    on_ground.0 = false;
}

/// A system that draws hit indicators for every pointer.
fn draw_mesh_intersections(pointers: Query<&PointerInteraction>, mut gizmos: Gizmos) {
    for (point, normal) in pointers
        .iter()
        .filter_map(|interaction| interaction.get_nearest_hit())
        .filter_map(|(_entity, hit)| hit.position.zip(hit.normal))
    {
        gizmos.sphere(point, 0.05, RED_500);
        gizmos.arrow(point, point + normal.normalize() * 0.5, PINK_100);
    }
}

fn point_camera(
    mut camera_query: Query<&mut Transform, With<Camera>>
) {
    for mut transform in camera_query.iter_mut() {
        transform.look_at(Vec3::ZERO, Vec3::Y);
    }
}