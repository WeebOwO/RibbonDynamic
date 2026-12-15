mod camera_controller;
mod editor;
mod render;

use camera_controller::{CameraController, to_glam, to_raylib};
use glam::Vec3;
use raylib::prelude::{KeyboardKey::*, *};
use rdynamic::{
    skin::Pose,
    trajectory::{DEFAULT_ROLL, Phase},
};

fn home(camera: &mut Camera3D, controls: &mut CameraController) {
    controls.yaw = 0.32;
    controls.pitch = -0.18;
    controls.speed = 6.;
    camera.position = to_raylib(Vec3::new(0., 0.1, 0.) - controls.forward() * 11.);
}

fn main() {
    let snapshot = std::env::args().any(|s| s == "--snapshot");
    let capture = std::env::args().any(|s| s == "--capture");
    let mut index = 0;
    if capture {
        std::fs::create_dir_all("target/trajectory").unwrap();
    }
    let (mut rl, thread) = raylib::init()
        .size(1180, 700)
        .title("RibbonDynamic | Trajectory")
        .msaa_4x()
        .resizable()
        .build();
    rl.set_target_fps(60);
    rl.set_window_min_size(1020, 700);
    let mut camera = Camera3D::perspective(
        Vector3::new(0., 0., 11.),
        Vector3::zero(),
        Vector3::new(0., 1., 0.),
        42.,
    );
    let mut controls = CameraController::new(0., 0.);
    home(&mut camera, &mut controls);

    let mut roll = DEFAULT_ROLL;
    let mut editor = editor::Editor::default();
    let mut count = 4usize;
    let (mut bones, mut axes, mut paused) = (true, false, false);
    let mut phase = Phase::default();
    let mut play_speed = 1.0_f32;

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.1);
        if rl.is_key_pressed(KEY_MINUS) {
            count = (count - 1).max(2);
        }
        if rl.is_key_pressed(KEY_EQUAL) {
            count = (count + 1).min(24);
        }
        if rl.is_key_pressed(KEY_B) {
            bones = !bones;
        }
        if rl.is_key_pressed(KEY_X) {
            axes = !axes;
        }
        if rl.is_key_pressed(KEY_R) {
            home(&mut camera, &mut controls);
        }
        if rl.is_key_pressed(KEY_SPACE) {
            paused = !paused;
        }
        let held = |key| if rl.is_key_down(key) { 1. } else { 0. };
        roll = (roll + (held(KEY_T) - held(KEY_G)) * dt).clamp(0., std::f32::consts::PI);
        play_speed = (play_speed + (held(KEY_UP) - held(KEY_DOWN)) * dt).clamp(0.1, 3.);
        editor.update(&rl);
        controls.update(&mut rl, &mut camera, dt);

        // Playback scales the animation clock. Single steps use animation seconds.
        let seconds = if capture {
            if index == 0 { 0. } else { 1. / 30. }
        } else if rl.is_key_pressed(KEY_LEFT) || rl.is_key_pressed(KEY_RIGHT) {
            paused = true;
            if rl.is_key_pressed(KEY_LEFT) {
                -1. / 30.
            } else {
                1. / 30.
            }
        } else if paused {
            0.
        } else {
            dt * play_speed
        };
        phase.advance(seconds, editor.path.swing_speed);
        let local = editor.path.sample(phase, count, roll);
        // Compute world transforms for skinning.
        let pose = Pose::from_local(&local);
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::new(23, 27, 36, 255));
        let mut view = camera;
        // Offset the preview without changing the fly camera state.
        let right = controls.forward().cross(Vec3::Y).normalize();
        let offset = right * 1.85;
        view.position = to_raylib(to_glam(camera.position) + offset);
        view.target = to_raylib(to_glam(camera.target) + offset);
        render::scene(&mut d, view, &pose, bones, axes);
        let tip = pose.joints[count];
        editor.draw(&mut d, phase.swing, glam::Vec2::new(tip.z, tip.y));

        let h = d.get_screen_height();
        let w = d.get_screen_width();
        let gold = Color::new(254, 205, 123, 255);
        d.draw_text("RIBBON  /  LIVE", 22, 18, 20, gold);
        d.draw_text(
            &format!(
                "{} bones     Twist {:.0} deg     Play Speed {:.2}x    {}    Swing {:.1}%",
                count,
                roll.to_degrees(),
                play_speed,
                if paused { "PAUSED" } else { "PLAY" },
                phase.swing * 100.
            ),
            22,
            54,
            18,
            Color::RAYWHITE,
        );
        d.draw_rectangle(22, h - 91, w - 44, 3, Color::DARKGRAY);
        d.draw_rectangle(22, h - 91, ((w - 44) as f32 * phase.swing) as i32, 3, gold);
        d.draw_text("Space  Play / pause      Left / Right  Step      Up / Down  Play speed      - / +  Bones      G / T  Twist",22,h-72,16,Color::RAYWHITE);
        d.draw_text("B  Skeleton     X  Axes     RMB  Look     WASD + Q/E  Move     MMB  Pan     Wheel  Fly speed     R  Home",22,h-40,16,Color::LIGHTGRAY);
        drop(d);
        if capture {
            rl.load_image_from_screen(&thread)
                .export_image(&format!("target/trajectory/{index:02}.png"));
            index += 1;
            if index == 60 {
                break;
            }
        }
        if snapshot {
            rl.load_image_from_screen(&thread)
                .export_image("target/ribbon-live.png");
            break;
        }
    }
}
