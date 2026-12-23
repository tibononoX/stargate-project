//! The Planet Viewer's ground underfoot (rust-plan/13, step 6; the owner, 2026-12-22: "Make sure the planet viewer will be updated to visualize those new
//! changes"): a square of the world's ground round a place, read point by point by the rule one walks on (`world::worlds::Ground`), and seen by a low star, by
//! what made it (soil, loose stones, its hard layers and what falls from them) or by how wet its water keeps it. Pure: asked and shown by `tools::planet`.
use std::collections::HashMap;

use world::map::ways::V3;
use world::tiles::{Lists, TileKey, TileNumbers};
use world::worlds::{Ground, Here, Placed};

use super::mix;

/// So many points a side; how wide the square may be, km.
pub const SIDE: usize = 240;
pub const ACROSS: [f64; 4] = [0.5, 1.0, 2.0, 5.0];

/// What of it is shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seen {
    Lit,
    Made,
    Wet,
}
impl Seen {
    pub const ALL: [Seen; 3] = [Seen::Lit, Seen::Made, Seen::Wet];
    pub fn name(self) -> &'static str {
        match self {
            Seen::Lit => "By a low star",
            Seen::Made => "What made it",
            Seen::Wet => "How wet it is",
        }
    }
    pub fn key(self) -> &'static [([u8; 3], &'static str)] {
        match self {
            Seen::Lit => &[(LAND, "facing its star"), (DARK, "turned from it"), (WATER, "water")],
            Seen::Made => &[(SOIL, "soil"), (STONES, "loose stones, too steep for soil"), (CLIFF, "a hard layer's cliff"), (SCREE, "what fell from it"), (WATER, "water")],
            Seen::Wet => &[(DRY, "dry"), (WETTED, "wet by its water"), (WATER, "water")],
        }
    }
}
const LAND: [u8; 3] = [232, 214, 178];
const DARK: [u8; 3] = [18, 24, 44];
const WATER: [u8; 3] = [60, 130, 210];
const SOIL: [u8; 3] = [120, 140, 84];
const STONES: [u8; 3] = [170, 160, 146];
const CLIFF: [u8; 3] = [214, 96, 60];
const SCREE: [u8; 3] = [232, 190, 92];
const DRY: [u8; 3] = [196, 176, 136];
const WETTED: [u8; 3] = [74, 96, 120];

/// A square of ground: the way of its middle on the map, how wide it is, km, its points by rows from its north-west.
pub struct Square {
    pub at: V3,
    pub km: f64,
    pub points: Vec<Here>,
}

/// The way `east` and `south` km from another, on the map.
fn beside(d: V3, [east, south]: [f64; 2], radius_km: f64) -> V3 {
    let across = d[0].hypot(d[2]).max(1e-6);
    let e = [d[2] / across, 0.0, -d[0] / across];
    let n = [d[1] * e[2], d[2] * e[0] - d[0] * e[2], -d[1] * e[0]];
    let p: V3 = std::array::from_fn(|k| d[k] + (e[k] * east - n[k] * south) / radius_km);
    let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    p.map(|v| v / l)
}

impl Square {
    /// Read point by point: the map's squares it needs made as the game makes them.
    pub fn read(placed: &Placed, at: V3, km: f64) -> Square {
        let radius = placed.mapped.map.radius_km;
        let (mut ground, mut lists, mut keys) = (Ground::new(placed.mapped.map.size), Lists::default(), Vec::new());
        let mut held: HashMap<TileKey, TileNumbers> = HashMap::new();
        let step = km / SIDE as f64;
        let points = (0..SIDE * SIDE).map(|p| {
            let off = [p % SIDE, p / SIDE].map(|v| (v as f64 + 0.5 - SIDE as f64 / 2.0) * step);
            let q = beside(at, off, radius);
            let d = placed.globe.from_map(q);
            if !ground.hold(placed, d, |k| held.get(&k)) {
                placed.lattice.reads(world::patch::trees::tile_at(placed.lattice, placed.globe.to_map(d)).0, &mut keys);
                for k in &keys {
                    held.entry(*k).or_insert_with(|| {
                        let mut t = TileNumbers::default();
                        placed.mapped.tile(*k, &mut lists, &mut t);
                        t
                    });
                }
                assert!(ground.hold(placed, d, |k| held.get(&k)), "its squares were made");
            }
            ground.here(placed, d)
        });
        Square { at, km, points: points.collect() }
    }
    fn high(&self, x: usize, y: usize) -> f64 {
        let h = &self.points[y.min(SIDE - 1) * SIDE + x.min(SIDE - 1)];
        h.bed + f64::from(h.water.max(0.0) as f32)
    }
    /// How much of a star's light a point takes, by its neighbours' heights; `star` as the relief's (`lit::Star`).
    pub fn light(&self, x: usize, y: usize, [up, side]: super::lit::Star) -> f64 {
        let step = 1000.0 * self.km / SIDE as f64;
        let rise = |a: f64, b: f64, over: usize| (b - a) / (step * over.max(1) as f64);
        let (l, r, t, b) = (x.saturating_sub(1), (x + 1).min(SIDE - 1), y.saturating_sub(1), (y + 1).min(SIDE - 1));
        let (east, north) = (rise(self.high(l, y), self.high(r, y), r - l), rise(self.high(x, b), self.high(x, t), b - t));
        let ((s, c), (sin, cos)) = (side.to_radians().sin_cos(), up.to_radians().sin_cos());
        ((sin - cos * (east * s + north * c)) / (1.0 + east * east + north * north).sqrt()).max(0.0)
    }
    /// How wet a point is by its water: all at its edge, none 1.8 m over it (`world/rules/soils.wgsl` `seepAt`, without its ragged edge).
    pub fn wet(h: &Here) -> f64 {
        let t = ((h.water + 1.8) / 1.7).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
    /// Its picture, four bytes a point.
    pub fn painted(&self, seen: Seen, star: super::lit::Star) -> Vec<u8> {
        let of = |p: usize| {
            let (h, light) = (&self.points[p], self.light(p % SIDE, p / SIDE, star) / star[0].to_radians().sin().max(0.05));
            // (Under every way of seeing it, its relief; fainter where it is not what is asked.)
            let shaded = |c: [u8; 3], most: f64| mix(DARK, c, ((1.0 - most) + most * (0.12 + 0.62 * light)).clamp(0.0, 1.0));
            if h.water > 0.0 {
                return WATER;
            }
            match seen {
                Seen::Lit => shaded(LAND, 1.0),
                Seen::Made => {
                    let soil = mix(SOIL, STONES, f64::from(h.stony));
                    shaded(mix(mix(soil, SCREE, f64::from(h.scree)), CLIFF, f64::from(h.cliff)), 0.6)
                }
                Seen::Wet => shaded(mix(DRY, WETTED, Square::wet(h)), 0.6),
            }
        };
        (0..self.points.len()).map(of).flat_map(|[r, g, b]| [r, g, b, 255]).collect()
    }
    /// What it is told by: its lowest and highest ground, m apart; how steep its half is; how much of it is stony, cliff, wet and water.
    pub fn told(&self) -> Vec<(String, String)> {
        let n = self.points.len() as f64;
        let share = |of: &dyn Fn(&Here) -> f64| format!("{:.1} %", 100.0 * self.points.iter().map(of).sum::<f64>() / n);
        let (lo, hi) = self.points.iter().fold((f64::MAX, f64::MIN), |(lo, hi), h| (lo.min(h.bed), hi.max(h.bed)));
        let mut slopes: Vec<f32> = self.points.iter().map(|h| h.slope).collect();
        slopes.sort_by(f32::total_cmp);
        let steep = |k: usize| format!("{:.0}°", f64::from(slopes[k]).atan().to_degrees());
        vec![
            ("Its relief".into(), format!("{:.0} m from its lowest to its highest", hi - lo)),
            ("Its slopes".into(), format!("half under {}, a tenth over {}", steep(slopes.len() / 2), steep(slopes.len() * 9 / 10))),
            ("Loose stones".into(), share(&|h| f64::from(h.stony))),
            ("Hard layers' cliffs".into(), share(&|h| f64::from(h.cliff))),
            ("Wet by its water".into(), share(&|h| if h.water > 0.0 { 0.0 } else { Square::wet(h) })),
            ("Water".into(), share(&|h| f64::from(u8::from(h.water > 0.0)))),
        ]
    }
}
