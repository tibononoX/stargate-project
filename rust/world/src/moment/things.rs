//! What the things among the trees are told each beat: the rocks' paint, by the world's bedrock; how much grows on them; which side of them is shaded
//! where the eye is; a metre's pixels a metre away; the eye's frame on the planet, which the look's noises are read from at a place of the chart.
use base::num::{Pad, V2, V3 as Three, V4};
use rules::light::V3;

use super::View;
use super::place::{At, Chart};
use crate::given::Frame;
use crate::worlds::Placed;

/// How habitable a world must be for all that grows on a rock to grow.
pub(super) const LIVES: f64 = 0.1;
/// Each bedrock's own grain (how flecked with crystals, how pitted, how uneven its broad patches are, how much it rusts) and its beds, or the cracks
/// it splits along (how far apart, m; how unlike one another; how dark the line between two): today's `rocks/paint.ts`.
fn paint_of(rock: rules::environment::Rock) -> ([f32; 4], [f32; 3]) {
    use rules::environment::Rock::*;
    match rock {
        Granite => ([1.0, 0.0, 1.0, 0.3], [0.42, 0.02, 0.5]),
        Basalt => ([0.25, 1.0, 0.9, 0.8], [0.34, 0.03, 0.5]),
        Sandstone => ([0.45, 0.15, 0.9, 0.4], [0.085, 0.2, 0.4]),
        Limestone => ([0.0, 0.5, 0.9, 0.15], [0.17, 0.08, 0.45]),
        Slate => ([0.0, 0.0, 0.8, 0.5], [0.03, 0.14, 0.5]),
        Quartz => ([0.3, 0.0, 0.7, 0.25], [0.3, 0.03, 0.35]),
    }
}
fn three(v: V3) -> Three<f32> {
    Three { x: v[0] as f32, y: v[1] as f32, z: v[2] as f32 }
}

/// A world's rocks' paint, worked out once: its grain and its beds.
pub struct Paint([f32; 4], [f32; 3]);
impl Paint {
    pub fn of(place: &Placed) -> Paint {
        let (grain, beds) = paint_of(rules::environment::rock_of(&place.mapped.facts.env, place.mapped.facts.seed));
        Paint(grain, beds)
    }
    /// What the things among the trees are told: the eye's frame on the planet and where it is on the chart (what the look's noises are read from
    /// at a place of the chart); a metre's pixels a metre away; the rocks' paint, by the world's bedrock; how much grows on them, by how the world
    /// may bear life; the way their shaded side faces, level (nothing by the equator).
    pub fn give(&self, place: &Placed, chart: &Chart, at: &At, v: &View, eye: [f32; 2], f: &mut Frame) {
        let (facts, g) = (&place.mapped.facts, &place.globe);
        let frame = chart.frame(at.up);
        f.u_eyeAxes = frame.map(|a| Pad { v: three(a), pad: 0.0 });
        f.u_lookEye = V2::new(eye[0], eye[1]);
        f.u_focal = v.across as f32 / (2.0 * v.wide);
        (f.u_grain, f.u_beds) = (V4::from(self.0), Three::from(self.1));
        f.u_life = (facts.body.habitability / LIVES).min(1.0) as f32;
        // (The map's pole, the gate's frame: its north there along the chart's axes. On a world locked to its sun, the way to that.)
        let sunward = place.mapped.map.sunward;
        let pole = g.from_map(sunward.unwrap_or([0.0, 1.0, 0.0]));
        let d = at.up;
        let lat = pole[0] * d[0] + pole[1] * d[1] + pole[2] * d[2];
        let t: V3 = core::array::from_fn(|k| pole[k] - d[k] * lat);
        let along = |a: V3| t[0] * a[0] + t[1] * a[1] + t[2] * a[2];
        let (nx, nz) = (along(frame[0]), along(frame[2]));
        let n = match (nx * nx + nz * nz).sqrt() {
            0.0 => 1.0,
            n => n,
        };
        let lat = if sunward.is_some() { -(1.0 - lat * lat).max(0.0).sqrt() * base::sums::smooth(-0.1, 0.05, lat) } else { lat };
        let side = if lat > 0.0 { 1.0 } else if lat < 0.0 { -1.0 } else { 0.0 };
        let much = side * ((lat.abs() - 0.05) / 0.25).min(1.0).max(0.0);
        f.u_shady = three([much * nx / n, 0.0, much * nz / n]);
    }
}
