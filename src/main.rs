use bevy::input::mouse::MouseWheel;
use bevy::{ prelude::*};
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use std::collections::VecDeque;

/// Pendulum parameters
#[derive(Resource)]
struct DoublePendulum {
    m1: f32, // Mass of first pendulum
    m2: f32, // Mass of second pendulum
    l1: f32, // Length of first rod
    l2: f32, // Length of second rod
    a1: f32, // Angle of first pendulum
    a2: f32, // Angle of second pendulum
    a1_v: f32, // Angular velocity
    a2_v: f32, // Angular velocity
    g: f32,   // Gravity
}



#[derive(Resource)]
struct Trail {
    points: Vec<Vec2>,
    max_points: usize,
}

#[derive(Component)]
struct PendulumMarker;

#[derive(Component)]
struct MainCamera;

fn main() {

    App::new()
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Double Pendulum".into(),
                resolution: (1920., 1080.).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(DoublePendulum {
            m1: 10.0,
            m2: 10.0,
            l1: 1.0,
            l2: 1.0,
            a1: std::f32::consts::PI / 2.0,
            a2: std::f32::consts::PI / 2.0,
            a1_v: 0.0,
            a2_v: 0.0,
            g: 9.8,
        })
        // Add this in your main() function, before .run()
        .insert_resource(Trail {
            points: Vec::new(),
            max_points: 500, // Adjust this to control trail length
        })
        .add_systems(Update, (update_pendulum, zoom_camera, draw_trail))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    let camera = Camera2d {
        ..default()
    };

    // Camera
    commands.spawn((
        camera,
        MainCamera,
        Transform::from_xyz(0.0, 0.0, 0.0)
            .with_scale(Vec3::splat(0.1)),
    ));

    // Marker for visualization
    commands.spawn((
        PendulumMarker,
        Transform::default(),
    ));
}

fn draw_trail(
    mut trail: ResMut<Trail>,
    query: Query<&Transform, With<PendulumMarker>>,
    mut gizmos: Gizmos,
) {
    
    if let Ok(transform) = query.single() {
        trail.points.push(transform.translation.truncate());
        
        // Remove oldest point if we exceed max length
        if trail.points.len() > trail.max_points {
            trail.points.remove(0);
        }

        // Draw trail
        for points in trail.points.windows(2) {
            if let [p1, p2] = points {
                gizmos.line_2d(
                    *p1,
                    *p2,
                    Color::linear_rgba(0.5, 0.5, 1.0, 0.5), // Light blue, semi-transparent
                );
            }
        }
    }
}

fn zoom_camera (
    // scroll wheel input
    mut scroll_evr: EventReader<MouseWheel>,
    // query to get camera transform
    mut q_camera: Query<(&Camera, &mut Transform), With<MainCamera>>
) {
    // get the camera info and transform
    let (_camera, mut camera_transform) = q_camera.single_mut().ok().unwrap();

    // track scroll wheels.
    for ev in scroll_evr.read() {
        // Positive y = scroll up, negative y = scroll down
        let zoom_factor = 1.1_f32.powf(-ev.y); // Note the negative sign
        camera_transform.scale *= zoom_factor; // smaller scale = zoom in
    }
}

fn update_pendulum(
    time: Res<Time>,
    mut pendulum: ResMut<DoublePendulum>,
    mut query: Query<&mut Transform, With<PendulumMarker>>,
    mut gizmos: Gizmos,
) {
    let dt = time.delta_secs();

    let DoublePendulum {
        m1,
        m2,
        l1,
        l2,
        a1,
        a2,
        a1_v,
        a2_v,
        g,
    } = *pendulum;

    // Equations of motion (classical double pendulum)
    let num1 = -g * (2.0 * m1 + m2) * a1.sin();
    let num2 = -m2 * g * (a1 - 2.0 * a2).sin();
    let num3 = -2.0 * (a1 - a2).sin() * m2
        * (a2_v * a2_v * l2 + a1_v * a1_v * l1 * (a1 - a2).cos());
    let den = l1 * (2.0 * m1 + m2 - m2 * (2.0 * (a1 - a2)).cos());

    let a1_a = (num1 + num2 + num3) / den;

    let num4 = 2.0 * (a1 - a2).sin()
        * (a1_v * a1_v * l1 * (m1 + m2)
            + g * (m1 + m2) * a1.cos()
            + a2_v * a2_v * l2 * m2 * (a1 - a2).cos());
    let den2 = l2 * (2.0 * m1 + m2 - m2 * (2.0 * (a1 - a2)).cos());

    let a2_a = num4 / den2;

    // Update state
    let new_p = pendulum.as_mut();
    new_p.a1_v += a1_a * dt;
    new_p.a2_v += a2_a * dt;
    new_p.a1 += new_p.a1_v * dt;
    new_p.a2 += new_p.a2_v * dt;

    // Position of pendulum bobs
    let x1 = new_p.l1 * new_p.a1.sin();
    let y1 = -new_p.l1 * new_p.a1.cos();

    let x2 = x1 + new_p.l2 * new_p.a2.sin();
    let y2 = y1 - new_p.l2 * new_p.a2.cos();

    // Draw rods + masses using Bevy gizmos
    gizmos.line_2d(Vec2::ZERO, Vec2::new(x1, y1), Color::WHITE);
    gizmos.line_2d(Vec2::new(x1, y1), Vec2::new(x2, y2), Color::WHITE);

    gizmos.circle_2d(Vec2::new(x1, y1), 0.05*l1, Color::linear_rgb(1.0, 0.0, 0.0));
    gizmos.circle_2d(Vec2::new(x2, y2), 0.05*l2, Color::linear_rgb(0.0, 0.0, 1.0));

    // Keep entity transform synced
    if let Ok(mut transform) = query.single_mut() {
        transform.translation = Vec3::new(x2, y2, 0.0);
    }
}
