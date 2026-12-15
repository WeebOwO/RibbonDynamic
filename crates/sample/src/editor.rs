use glam::Vec2;
use raylib::prelude::*;
use rdynamic::trajectory::{Curve, Trajectory};

const GOLD: Color = Color::new(255, 205, 123, 255);
const MINT: Color = Color::new(96, 218, 197, 255);
const MUTED: Color = Color::new(160, 174, 196, 255);
const TRACK: Color = Color::new(61, 73, 94, 255);
const SCALE: f32 = 430.;
const LIMIT: f32 = 0.25;
const SPEED_Y: i32 = 447;
const WAVE_Y: i32 = 503;
const AMPLITUDE_Y: i32 = 559;

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Middle,
    Tip,
}

#[derive(Clone, Copy)]
enum Drag {
    Point(usize),
    SwingSpeed,
    WaveCount,
    Amplitude,
}

#[derive(Default)]
pub struct Editor {
    pub path: Trajectory,
    drag: Option<Drag>,
    editing: Option<Selection>,
}

fn center(width: i32) -> Vec2 {
    Vec2::new(width as f32 - 163., 252.)
}
fn pixel(v: Vec2) -> Vector2 {
    Vector2::new(v.x, v.y)
}
fn handle_scale(amplitude: f32) -> Vec2 {
    // Keep control points accessible even when the displacement is zero.
    Vec2::new(SCALE, -SCALE) * amplitude.clamp(0.25, 1.)
}

impl Editor {
    pub fn update(&mut self, rl: &RaylibHandle) {
        let c = center(rl.get_screen_width());
        let scale = handle_scale(self.path.amplitude);
        let m = rl.get_mouse_position();
        let mouse = Vec2::new(m.x, m.y);
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            self.drag = None;
            if (mouse.x - c.x).abs() <= 122. && (mouse.y - 86.).abs() <= 16. {
                let selected = if mouse.x < c.x {
                    Selection::Middle
                } else {
                    Selection::Tip
                };
                self.editing = if self.editing == Some(selected) {
                    None
                } else {
                    Some(selected)
                };
                return;
            }
            if let Some(selected) = self.editing {
                let curve = if selected == Selection::Middle {
                    &self.path.middle
                } else {
                    &self.path.tip
                };
                self.drag = curve
                    .points()
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (i, (c + *p * scale).distance(mouse)))
                    .filter(|(_, dist)| *dist <= 12.)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| Drag::Point(i));
            }
            if (mouse.x - c.x).abs() <= 132. {
                if (mouse.y - SPEED_Y as f32).abs() <= 14. {
                    self.drag = Some(Drag::SwingSpeed);
                }
                if (mouse.y - WAVE_Y as f32).abs() <= 14. {
                    self.drag = Some(Drag::WaveCount);
                }
                if (mouse.y - AMPLITUDE_Y as f32).abs() <= 14. {
                    self.drag = Some(Drag::Amplitude);
                }
            }
        }
        if !rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
            self.drag = None;
        }
        if let Some(selected) = self.editing {
            let curve = if selected == Selection::Middle {
                &mut self.path.middle
            } else {
                &mut self.path.tip
            };
            if rl.is_key_pressed(KeyboardKey::KEY_BACKSPACE) {
                *curve = Curve::preset(selected == Selection::Middle);
                self.drag = None;
            }
            if let Some(Drag::Point(i)) = self.drag {
                curve.set_point(
                    i,
                    ((mouse - c) / scale).clamp(Vec2::splat(-LIMIT), Vec2::splat(LIMIT)),
                );
            }
        }
        let u = ((mouse.x - c.x) / 244. + 0.5).clamp(0., 1.);
        match self.drag {
            Some(Drag::SwingSpeed) => self.path.swing_speed = 2. * u,
            Some(Drag::WaveCount) => self.path.wave_count = (u * 200.).round() / 100.,
            Some(Drag::Amplitude) => self.path.amplitude = (u * 200.).round() / 100.,
            _ => {}
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle, cycle: f32, tip: Vec2) {
        let c = center(d.get_screen_width());
        let x = c.x as i32 - 122;
        d.draw_rectangle(x - 20, 22, 284, 562, Color::new(33, 41, 55, 255));
        d.draw_text("TRAJECTORY   /   YZ", x, 42, 20, GOLD);
        for (selected, label, px) in [
            (Selection::Middle, "Middle", x),
            (Selection::Tip, "Tip", x + 126),
        ] {
            let active = self.editing == Some(selected);
            let color = if selected == Selection::Middle {
                MINT
            } else {
                GOLD
            };
            d.draw_rectangle(px, 70, 118, 32, if active { color } else { TRACK });
            d.draw_text(
                label,
                px + 12,
                78,
                16,
                if active { Color::BLACK } else { color },
            );
        }
        d.draw_text(
            if self.editing.is_some() {
                "Drag points   Backspace: reset"
            } else {
                "Click a path name to edit"
            },
            x,
            112,
            14,
            MUTED,
        );
        for i in -2..=2 {
            let v = i * 54;
            let color = if i == 0 { MUTED } else { TRACK };
            d.draw_line(x + 122 + v, 144, x + 122 + v, 360, color);
            d.draw_line(x + 14, 252 + v, x + 230, 252 + v, color);
        }
        let amplitude = self.path.amplitude;
        let scale = Vec2::new(SCALE, -SCALE) / amplitude.max(1.);
        let xy = |p: Vec2| pixel(c + p * scale);
        let handle = |p: Vec2| pixel(c + p * handle_scale(amplitude));
        for (selected, curve, color) in [
            (Selection::Middle, &self.path.middle, MINT),
            (Selection::Tip, &self.path.tip, GOLD),
        ] {
            let active = self.editing == Some(selected);
            let dim = self.editing.is_some() && !active;
            let mut prev = xy(curve.at(0.) * amplitude);
            for i in 1..=128 {
                let next = xy(curve.at(i as f32 / 128.) * amplitude);
                d.draw_line_ex(prev, next, 2., if dim { TRACK } else { color });
                prev = next;
            }
            if active {
                for &p in curve.points() {
                    d.draw_circle_v(handle(p), 6., Color::RAYWHITE);
                    d.draw_circle_v(handle(p), 3., TRACK);
                }
            }
            let phase = self.path.phase_at(
                cycle,
                if selected == Selection::Middle {
                    0.5
                } else {
                    1.
                },
            );
            let marker = curve.by_distance(phase) * amplitude;
            d.draw_circle_v(xy(marker), 5., color);
        }
        d.draw_circle_v(xy(tip), 5., Color::PINK);
        d.draw_circle(x + 5, 393, 5., GOLD);
        d.draw_text("Tip target", x + 17, 385, 16, GOLD);
        d.draw_circle(x + 128, 393, 5., Color::PINK);
        d.draw_text("Actual tip", x + 140, 385, 16, Color::PINK);
        let waves = self.path.wave_count;
        let speed = self.path.swing_speed;
        for (y, label, u) in [
            (SPEED_Y, format!("Swing Speed  {speed:.2} Hz"), speed / 2.),
            (WAVE_Y, format!("Wave Count     {waves:.2}"), waves / 2.),
            (
                AMPLITUDE_Y,
                format!("Amplitude       {amplitude:.2}x"),
                amplitude / 2.,
            ),
        ] {
            d.draw_text(&label, x, y - 32, 17, Color::RAYWHITE);
            d.draw_rectangle(x, y - 2, 244, 4, TRACK);
            let length = (244. * u).round() as i32;
            d.draw_rectangle(x, y - 2, length, 4, MINT);
            d.draw_circle(x + length, y, 7., MINT);
        }
    }
}
