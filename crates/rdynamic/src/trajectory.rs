//! Two closed paths in the plane perpendicular to the rest chain (+X).
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub const DEFAULT_ROLL: f32 = 0.85;
const ARC_STEPS: usize = 256;

#[derive(Clone, Copy, Default)]
pub struct Phase {
    pub swing: f32,
    pub twist: f32,
}

impl Phase {
    /// Integrate animation time, so a rate change never repositions the ribbon.
    pub fn advance(&mut self, seconds: f32, swing_speed: f32) {
        self.swing = (self.swing + seconds * swing_speed).rem_euclid(1.);
        self.twist = (self.twist + seconds * 0.5).rem_euclid(1.);
    }
}

#[derive(Clone)]
pub struct Curve {
    /// Horizontal = Z, vertical = Y. Units are fractions of total ribbon length.
    points: [Vec2; 8],
    lengths: OnceLock<[f32; ARC_STEPS + 1]>,
}

impl Curve {
    pub fn preset(middle: bool) -> Self {
        let points = std::array::from_fn(|i| {
            let a = (i as f32 + 0.5) * TAU / 8.;
            if middle {
                Vec2::from_angle(a) * 0.105
            } else {
                Vec2::new(0.105 * (2. * a).sin(), 0.21 * a.sin())
            }
        });
        Self {
            points,
            lengths: OnceLock::new(),
        }
    }

    pub fn points(&self) -> &[Vec2; 8] {
        &self.points
    }

    pub fn set_point(&mut self, index: usize, point: Vec2) {
        self.points[index] = point;
        self.lengths.take();
    }

    /// Periodic Catmull-Rom. Negative phases wrap around for delayed joints.
    pub fn at(&self, cycle: f32) -> Vec2 {
        let n = self.points.len();
        let u = cycle.rem_euclid(1.) * n as f32;
        let [a, b, c, d]: [Vec2; 4] =
            std::array::from_fn(|k| self.points[(u.floor() as usize + n + k - 1) % n]);
        let t = u.fract();
        b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
    }

    fn arc_lengths(&self) -> &[f32; ARC_STEPS + 1] {
        self.lengths.get_or_init(|| {
            let mut lengths = [0.; ARC_STEPS + 1];
            let mut prev = self.at(0.);
            for i in 1..=ARC_STEPS {
                let next = self.at(i as f32 / ARC_STEPS as f32);
                lengths[i] = lengths[i - 1] + prev.distance(next);
                prev = next;
            }
            lengths
        })
    }

    pub fn by_distance(&self, cycle: f32) -> Vec2 {
        let lengths = self.arc_lengths();
        // Invert cumulative distance so uneven knot spacing does not alter speed.
        let distance = cycle.rem_euclid(1.) * lengths[ARC_STEPS];
        let i = lengths
            .partition_point(|&d| d <= distance)
            .clamp(1, ARC_STEPS);
        let span = lengths[i] - lengths[i - 1];
        let u = if span > 0. {
            (distance - lengths[i - 1]) / span
        } else {
            0.
        };
        self.at(((i - 1) as f32 + u) / ARC_STEPS as f32)
    }
}

#[derive(Clone)]
pub struct Trajectory {
    pub middle: Curve,
    pub tip: Curve,
    /// Traversals per animation second.
    pub swing_speed: f32,
    /// Total phase lag in cycles from tip to root.
    pub wave_count: f32,
    /// Global gain on the displacement already shaped by morphing.
    pub amplitude: f32,
}

impl Default for Trajectory {
    fn default() -> Self {
        Self {
            middle: Curve::preset(true),
            tip: Curve::preset(false),
            swing_speed: 0.5,
            wave_count: 0.6,
            amplitude: 1.,
        }
    }
}

impl Trajectory {
    /// u is normalized bind length, with the tip at 1.
    pub fn phase_at(&self, cycle: f32, u: f32) -> f32 {
        cycle - self.wave_count * (1. - u)
    }

    /// Morph displacements at matching arc fractions, then apply the rest position.
    pub fn targets(&self, cycle: f32, count: usize) -> Vec<Vec3> {
        assert!(count > 0);
        (0..=count)
            .map(|i| {
                let s = i as f32 / count as f32;
                let t = self.phase_at(cycle, s);
                let middle = self.middle.by_distance(t);
                let offset = if s <= 0.5 {
                    middle * (2. * s)
                } else {
                    middle.lerp(self.tip.by_distance(t), 2. * s - 1.)
                };
                let bind = Vec3::X * s;
                bind + self.amplitude * Vec3::new(0., offset.y, offset.x)
            })
            .collect()
    }

    pub fn sample(&self, phase: Phase, count: usize, roll: f32) -> Vec<Quat> {
        let targets = self.targets(phase.swing, count);
        let mut parent = Quat::IDENTITY;
        targets
            .windows(2)
            .enumerate()
            .map(|(i, pair)| {
                let s = (i + 1) as f32 / count as f32;
                // Use direction only. FK restores exact lengths, so targets are guides.
                let tangent = (pair[1] - pair[0]).normalize();
                let swing = Quat::from_rotation_arc(Vec3::X, tangent);
                let twist = roll * s.sqrt() * (TAU * self.phase_at(phase.twist, s)).sin();
                let world = swing * Quat::from_rotation_x(twist);
                let local = parent.inverse() * world;
                parent = world;
                local.normalize()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::Pose;

    #[test]
    fn edited_path_interpolates_and_wraps() {
        let mut path = Curve::preset(false);
        path.set_point(0, Vec2::new(0.2, -0.13));
        for (i, p) in path.points.iter().enumerate() {
            assert!(path.at(i as f32 / 8. - 1.).distance(*p) < 1e-6);
        }
        let v0 = path.at(0.) - path.at(-0.0001);
        let v1 = path.at(0.0001) - path.at(0.);
        assert!(v0.distance(v1) < 1e-5);
    }

    #[test]
    fn tip_leads_and_middle_follows() {
        let path = Trajectory::default();
        for n in [2, 4, 6, 24] {
            let at_tip = path.targets(0., n);
            let tip = path.tip.points[0];
            assert!(at_tip[n].distance(Vec3::new(1., tip.y, tip.x)) < 1e-6);
            let later = path.targets(path.wave_count * 0.5, n);
            let mid = path.middle.points[0];
            assert!(later[n / 2].distance(Vec3::new(0.5, mid.y, mid.x)) < 1e-6);
        }
    }

    #[test]
    fn morph_and_fk_preserve_anchors_and_lengths() {
        let path = Trajectory {
            wave_count: 0.,
            ..Trajectory::default()
        };
        let guide = path.targets(0., 4);
        assert_eq!(guide[0], Vec3::ZERO);
        assert!(guide[1].distance(guide[2] * 0.5) < 1e-6);
        assert!(guide[3].distance(guide[2].lerp(guide[4], 0.5)) < 1e-6);
        for n in [2, 3, 4, 5, 6, 24] {
            for i in 0..60 {
                let t = i as f32 / 60.;
                let pose =
                    Pose::from_local(&path.sample(Phase { swing: t, twist: t }, n, DEFAULT_ROLL));
                assert_eq!(pose.joints[0], Vec3::ZERO);
                assert!(
                    pose.joints
                        .windows(2)
                        .all(|w| (w[0].distance(w[1]) - 1. / n as f32).abs() < 1e-5)
                );
            }
        }
    }

    #[test]
    fn same_bind_positions_share_targets_at_different_resolutions() {
        let path = Trajectory {
            wave_count: 1.25,
            ..Trajectory::default()
        };
        for frame in 0..60 {
            let cycle = frame as f32 / 60.;
            let coarse = path.targets(cycle, 4);
            for n in [8, 12, 24] {
                let fine = path.targets(cycle, n);
                for i in 0..=4 {
                    assert!(coarse[i].distance(fine[i * n / 4]) < 1e-6);
                }
            }
        }
    }

    #[test]
    fn amplitude_scales_only_transverse_displacement() {
        let mut path = Trajectory::default();
        let original = path.targets(0.23, 6);
        for gain in [0., 0.5, 2.] {
            path.amplitude = gain;
            for (i, point) in path.targets(0.23, 6).iter().enumerate() {
                let bind = Vec3::X * (i as f32 / 6.);
                assert!(point.distance(bind + gain * (original[i] - bind)) < 1e-6);
            }
        }
    }

    #[test]
    fn swing_rate_changes_only_future_travel() {
        let mut phase = Phase::default();
        phase.advance(0.5, 0.5);
        phase.advance(0., 1.);
        assert_eq!(phase.swing, 0.25);
        phase.advance(0.5, 1.);
        assert_eq!((phase.swing, phase.twist), (0.75, 0.5));
        phase.advance(0.5, 0.);
        assert_eq!((phase.swing, phase.twist), (0.75, 0.75));
    }

    #[test]
    fn uneven_points_give_even_travel() {
        let mut path = Curve::preset(false);
        let old_length = path.arc_lengths()[ARC_STEPS];
        path.set_point(1, Vec2::new(0.22, 0.23));
        let lengths = path.arc_lengths();
        assert_ne!(old_length, lengths[ARC_STEPS]);
        let mut prev = path.by_distance(0.);
        for j in 0..8 {
            let mut travel = 0.;
            for k in 1..=64 {
                let next = path.by_distance((64 * j + k) as f32 / 512.);
                travel += prev.distance(next);
                prev = next;
            }
            assert!((travel / lengths[ARC_STEPS] - 0.125).abs() < 0.002);
        }
    }
}
