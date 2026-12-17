use super::chords::Cutter;
use crate::map::shapes::MouthKind;
use crate::map::valleys::width_of;
use crate::map::ways::{V3, angle, cross, dot, one_at, unit};

/// A mouth or a fan laid out on the sphere: where it begins, the way it goes and across it, how far it reaches (m), its river's bed there (m), its slope, half
/// its width (m), its fingers' ways (radians).
#[derive(Clone, Copy, Debug)]
pub struct Laid<'a> {
    /// None: a fan.
    pub kind: Option<MouthKind>,
    pub at: V3,
    pub way: V3,
    pub across: V3,
    pub radius: f64,
    pub bed: f64,
    pub slope: f64,
    pub dry: bool,
    pub fingers: &'a [f64],
    pub wide: f64,
    pub cell: u32,
}
fn along(a: V3, b: V3, t: f64) -> V3 {
    unit(core::array::from_fn(|k| a[k] + (b[k] - a[k]) * t))
}
fn frame(at: V3, to: V3) -> (V3, V3) {
    let up = dot(at, to);
    let way = unit(core::array::from_fn(|k| to[k] - at[k] * up));
    (way, cross(at, way))
}

/// What of its world's mouths and fans may reach so far (radians) round a way.
pub struct Reach<'a> {
    pub cut: &'a Cutter<'a>,
    pub middle: V3,
    pub reach: f64,
}
impl<'a> Reach<'a> {
    fn near(&self, at: V3, radius: f64) -> bool {
        angle(at, self.middle) < self.reach + (1.2 * radius) / self.cut.radius_m
    }
    /// (Only those whose cell is near enough to reach it: a river leaves its cell within two of its cells' sides.)
    fn maybe(&self, c: u32, radius: f64) -> bool {
        angle(self.cut.grid.ways[c as usize], self.middle) < self.reach + (1.2 * radius) / self.cut.radius_m + 2.0 * self.cut.cell_rad
    }
    pub fn fans(&self) -> impl Iterator<Item = Laid<'a>> + '_ {
        let plan = self.cut.plan;
        plan.shapes.fans.iter().filter(|f| self.maybe(f.cell, f.radius)).filter_map(|f| {
            let l = self.cut.leaving(f.cell as usize).filter(|l| self.near(l.at, f.radius))?;
            let (way, across) = frame(l.at, l.next);
            let wide = width_of(f64::from(plan.water.flow[f.cell as usize])) / 2.0;
            Some(Laid { kind: None, at: l.at, way, across, radius: f.radius, bed: l.bed, slope: f.slope, dry: f.dry, fingers: &[], wide, cell: f.cell })
        })
    }
    pub fn mouths(&self) -> impl Iterator<Item = Laid<'a>> + '_ {
        let cut = self.cut;
        let over = |d: V3| one_at(&cut.plan.shore, cut.map.size, d);
        cut.plan.shapes.mouths.iter().filter(|m| self.maybe(m.cell, m.radius)).filter_map(move |m| {
            let l = cut.leaving(m.cell as usize)?;
            // Its head: where its river's way into the sea crosses the shore, from its cell's middle out to the sea's.
            let out = over(l.at) > 0.0;
            let (a, b) = if out { (l.at, l.next) } else { (l.from, l.at) };
            let (mut lo, mut hi) = (0.0, 1.0);
            if over(a) <= 0.0 {
                hi = 0.0;
            } else {
                for _ in 0..12 {
                    let t = (lo + hi) / 2.0;
                    if over(along(a, b, t)) > 0.0 { lo = t } else { hi = t }
                }
            }
            let at = along(a, b, hi);
            if !self.near(at, m.radius) {
                return None;
            }
            // (Where its sea is so shallow there that its first level has no shore on the way, its head is that sea's middle itself: its way on past it.)
            let (way, across) = frame(at, if hi == 1.0 && out { along(a, b, 2.0) } else { l.next });
            let wide = width_of(m.flow) / 2.0;
            Some(Laid { kind: Some(m.kind), at, way, across, radius: m.radius, bed: 0.0, slope: 0.0, dry: false, fingers: &m.fingers, wide, cell: m.cell })
        })
    }
}
