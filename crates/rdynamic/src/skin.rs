//! A unit-length chain of equal bones bound along +X.
use glam::{Quat, Vec3};

pub struct Pose {
    /// N bones have N+1 joints, including the free tip.
    pub joints: Vec<Vec3>,
    pub world: Vec<Quat>,
}

impl Pose {
    /// Accumulate local rotations and advance along each bone's X axis.
    pub fn from_local(local: &[Quat]) -> Self {
        let mut joints = vec![Vec3::ZERO];
        let mut world = Vec::with_capacity(local.len());
        let mut parent = Quat::IDENTITY;
        for (i, &rotation) in local.iter().enumerate() {
            parent = (parent * rotation).normalize();
            world.push(parent);
            joints.push(joints[i] + parent * Vec3::X / local.len() as f32);
        }
        Self { joints, world }
    }

    /// Linear blend skinning at normalized length `s` and lateral bind offset `y`.
    pub fn vertex(&self, s: f32, y: f32) -> Vec3 {
        let n = self.world.len();
        assert!(n > 0);
        // Each bone has full weight at its midpoint and shares weight equally at interior joints.
        let u = (s * n as f32 - 0.5).clamp(0., (n - 1) as f32);
        let left = u.floor() as usize;
        let right = (left + 1).min(n - 1);
        let skin = |i: usize| {
            // Transform the bind vertex into bone space, then back into the posed world.
            let offset = Vec3::new(s - i as f32 / n as f32, y, 0.);
            self.joints[i] + self.world[i] * offset
        };
        skin(left).lerp(skin(right), u.fract())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rigid_parent_moves_the_entire_strip() {
        let turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let pose = Pose::from_local(&[turn, Quat::IDENTITY, Quat::IDENTITY, Quat::IDENTITY]);
        for i in 0..=24 {
            let s = i as f32 / 24.;
            assert!(pose.vertex(s, 0.04).distance(Vec3::new(-0.04, s, 0.)) < 1e-5);
        }
    }
    #[test]
    fn twist_changes_width_direction_only() {
        let pose = Pose::from_local(&[
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            Quat::IDENTITY,
        ]);
        assert!(pose.joints[2].distance(Vec3::X) < 1e-5);
        assert!(pose.vertex(0.5, 0.04).distance(Vec3::new(0.5, 0., 0.04)) < 1e-5);
    }
}
