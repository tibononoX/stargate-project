//! The ear's frame: metres east (x), up (y) and north (z) of a place on the planet, kept while one stays within a couple of kilometres of it.
use base::glam::{DVec3, Quat, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: DVec3,
    pub east: DVec3,
    pub up: DVec3,
    pub north: DVec3,
}
/// m from its origin past which a new frame is taken.
pub const KEPT: f64 = 2000.0;
impl Frame {
    /// At a place, its up the planet's there (`up`), north by the planet's axis (y).
    pub fn at(origin: [f64; 3], up: [f64; 3]) -> Frame {
        let up = DVec3::from(up).normalize_or(DVec3::Y);
        let east = DVec3::Y.cross(up).try_normalize().unwrap_or(DVec3::X);
        Frame { origin: origin.into(), east, up, north: up.cross(east) }
    }
    pub fn local(&self, p: [f64; 3]) -> Vec3 {
        let d = DVec3::from(p) - self.origin;
        Vec3::new(d.dot(self.east) as f32, d.dot(self.up) as f32, d.dot(self.north) as f32)
    }
    pub fn turn(&self, v: [f64; 3]) -> Vec3 {
        let d = DVec3::from(v);
        Vec3::new(d.dot(self.east) as f32, d.dot(self.up) as f32, d.dot(self.north) as f32)
    }
    pub fn planet(&self, v: Vec3) -> [f64; 3] {
        (self.origin + self.east * f64::from(v.x) + self.up * f64::from(v.y) + self.north * f64::from(v.z)).into()
    }
    pub fn planet_way(&self, v: Vec3) -> [f64; 3] {
        (self.east * f64::from(v.x) + self.up * f64::from(v.y) + self.north * f64::from(v.z)).into()
    }
    /// From this frame to a head looking `ahead` with its top `up` (both on the planet): x right, y up, z ahead.
    pub fn head(&self, ahead: [f64; 3], up: [f64; 3]) -> Quat {
        let z = self.turn(ahead).normalize_or(Vec3::Z);
        let y0 = self.turn(up).normalize_or(Vec3::Y);
        let x = y0.cross(z).normalize_or(Vec3::X);
        let y = z.cross(x);
        // (Its rows are the head's axes in this frame: the turn into the head.)
        Quat::from_mat3(&base::glam::Mat3::from_cols(x, y, z).transpose())
    }
}
