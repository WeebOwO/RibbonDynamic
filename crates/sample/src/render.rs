use crate::camera_controller::{to_glam, to_raylib};
use glam::Vec3;
use raylib::prelude::*;
use rdynamic::skin::Pose;

// Scale the unit-length ribbon only for display.
fn scene_point(p: Vec3) -> Vector3 {
    to_raylib((p - Vec3::new(0.46, -0.04, 0.)) * 8.)
}

pub fn scene(d: &mut RaylibDrawHandle, camera: Camera3D, pose: &Pose, bones: bool, axes: bool) {
    {
        let mut view = d.begin_mode3D(camera);
        let grid = Color::new(49, 56, 70, 255);
        for i in -10..=10 {
            let v = i as f32;
            view.draw_line3D(
                Vector3::new(v, -3.1, -10.),
                Vector3::new(v, -3.1, 10.),
                grid,
            );
            view.draw_line3D(
                Vector3::new(-10., -3.1, v),
                Vector3::new(10., -3.1, v),
                grid,
            );
        }
        // Keep 24 mesh segments regardless of bone count.
        let row = |i: usize| {
            [-1., -0.82, -0.74, 0.74, 0.82, 1.].map(|y| pose.vertex(i as f32 / 24., y * 0.04))
        };
        let mut a = row(0);
        for i in 1..=24 {
            let b = row(i);
            let normal = (b[0] - a[0]).cross(a[5] - a[0]).normalize_or_zero();
            let silk = if normal.dot(Vec3::new(-0.3, 0.65, 0.7)) > 0.6 {
                Color::new(255, 78, 99, 255)
            } else {
                Color::new(214, 37, 79, 255)
            };
            for k in 0..5 {
                let trim = k == 1 || k == 3;
                let front = if trim { Color::GOLD } else { silk };
                let back = if trim {
                    Color::ORANGE
                } else {
                    Color::new(139, 38, 82, 255)
                };
                // Reverse the winding to draw the back face in a different color.
                for [p, q, r] in [[a[k], b[k], a[k + 1]], [a[k + 1], b[k], b[k + 1]]] {
                    let [p, q, r] = [p, q, r].map(scene_point);
                    view.draw_triangle3D(p, q, r, front);
                    view.draw_triangle3D(p, r, q, back);
                }
            }
            a = b;
        }
    }
    // Draw the skeleton in screen space so the mesh cannot hide it.
    let visible = |p: Vector3| {
        (to_glam(p) - to_glam(camera.position))
            .dot(to_glam(camera.target) - to_glam(camera.position))
            > 0.02
    };
    for (i, &p) in pose.joints.iter().enumerate() {
        if !visible(scene_point(p)) {
            continue;
        }
        let start = d.get_world_to_screen(scene_point(p), camera);
        if bones {
            if let Some(&next) = pose.joints.get(i + 1).filter(|&&v| visible(scene_point(v))) {
                let end = d.get_world_to_screen(scene_point(next), camera);
                d.draw_line_ex(start, end, 4., Color::BLACK);
                d.draw_line_ex(start, end, 2., Color::RAYWHITE);
            }
            d.draw_circle_v(start, 6., Color::BLACK);
            d.draw_circle_v(
                start,
                4.,
                if i == 0 { Color::GOLD } else { Color::RAYWHITE },
            );
        }
        if axes && let Some(&q) = pose.world.get(i) {
            for (axis, color) in [
                (Vec3::X, Color::RED),
                (Vec3::Y, Color::LIME),
                (Vec3::Z, Color::SKYBLUE),
            ] {
                let end = scene_point(p + q * axis * 0.07);
                if visible(end) {
                    let screen = d.get_world_to_screen(end, camera);
                    d.draw_line_ex(start, screen, 3., color);
                }
            }
        }
    }
}
