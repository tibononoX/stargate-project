//! How high and how low the land goes under a piece, over the whole map: what hides it, and what it hides.
use base::bytemuck::Zeroable;
use base::num::{M8, V3 as Way, Wide};

use super::nodes::{Node, across, side_of};
use crate::given::Lattices;
use crate::map::craters::{CRATER_CELLS, CRATER_SHAPE, CRATER_SPAN, shallower};
use crate::map::ways::{CHANNELS, V3, cell_around, face_way, way_face};
use crate::worlds::Placed;

/// What the relief and the map's finer levels may add under and over the map, m.
pub const LIFT: [f64; 2] = [-1500.0, 4000.0];
/// Its lattices' craters (`craters.wgsl`), the widest sizes of them, are told cell by cell where the widest may go deeper than this, m: on a small world, whose pull is
/// weak, one 80 km wide is 16 km deep, and its land fell out of its bounds; its pieces were left out in full view (ticket 285). Those narrower than a cell, which a
/// cell's middle may miss, count wherever they may lie: as deep as one as wide as a cell.
const DEEP: f64 = 1200.0;
const SIZES: i32 = 3;

/// Piece by piece, down to a cell of the map a piece, each with its neighbours' (the map is read between its cells, and a little aside); finer ones have their
/// ancestor's.
pub struct Bounds {
    levels: Vec<Vec<[f32; 2]>>,
    /// The lowest its ground may be, m over the map's sea.
    pub lowest: f64,
    pub highest: f64,
    /// What may be under the map's land as told here, m (under 0).
    under: f64,
}
impl Bounds {
    pub fn new(p: &Placed) -> Bounds {
        let map = &p.mapped.map;
        let size = map.size;
        let dug = with_craters(p);
        let high = |c: usize| dug.as_ref().map_or(map.cells[CHANNELS * c], |h| h[c]);
        let cell = core::f64::consts::FRAC_PI_2 * p.globe.radius / size as f64;
        let under = LIFT[0] - if dug.is_some() { deep_of(p, cell) } else { 0.0 };
        let deepest = (0..).find(|d| across(*d) as usize >= size).unwrap_or(0);
        let finest = (0..6 * size * size).map(|c| {
            let (face, i, j) = (c / size / size, (c % size) as i32, (c / size % size) as i32);
            let round = (-2..=2).flat_map(|dj| (-2..=2).map(move |di| (i + di, j + dj)));
            round.fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], (x, y)| {
                let h = high(cell_around(face, x, y, size));
                [lo.min(h), hi.max(h)]
            })
        });
        let mut levels = vec![finest.collect::<Vec<_>>()];
        for d in (0..deepest).rev() {
            let (n, below) = (across(d) as usize, &levels[levels.len() - 1]);
            let one = |k: usize| {
                let (face, i, j) = (k / n / n, k % n, k / n % n);
                let child = |q: usize| below[(face * 2 * n + 2 * j + (q >> 1)) * 2 * n + 2 * i + (q & 1)];
                (0..4).map(child).fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], c| [lo.min(c[0]), hi.max(c[1])])
            };
            levels.push((0..6 * n * n).map(one).collect());
        }
        levels.reverse();
        let all = levels[0].iter().fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], c| [lo.min(c[0]), hi.max(c[1])]);
        Bounds { levels, lowest: f64::from(all[0]) + under, highest: all[1].into(), under }
    }
    /// The lowest and the highest ground under a piece, m over the map's sea, its sea's surface as ground: over 4 km deep, told by its floor, it was under
    /// the horizon while its surface was not, and the sky showed there in notches.
    pub fn of(&self, n: Node) -> [f64; 2] {
        let d = usize::from(n.depth).min(self.levels.len() - 1);
        let (by, size) = (usize::from(n.depth) - d, across(d) as usize);
        let (i, j) = ((n.i >> by) as usize, (n.j >> by) as usize);
        let [low, high] = self.levels[d][(usize::from(n.face) * size + j) * size + i];
        [f64::from(low) + self.under, (f64::from(high) + LIFT[1]).max(0.0)]
    }
    /// The highest the land may be within `reach` m of the way `q` (the map's frame, unit), m over the map's sea, on a planet so big: who flies higher over
    /// it than something of it is drawn to sees none of that, whatever mountains stand round.
    pub fn highest_round(&self, q: V3, reach: f64, radius: f64) -> f64 {
        // (Pieces at least as wide as that, by a face's corners too, where they are a third as wide: the nine such a step apart are all it touches.)
        let depth = (0..self.levels.len()).rev().find(|d| side_of(*d, radius) / 3.0 >= reach).unwrap_or(0);
        let side = if q[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let u = {
            let u = cross(side, q);
            let l = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
            u.map(|c| c / l)
        };
        let v = cross(q, u);
        let (step, size) = (reach / radius, f64::from(across(depth)));
        let at = |a: i32, b: i32| {
            let way = core::array::from_fn(|k| q[k] + step * (f64::from(a) * u[k] + f64::from(b) * v[k]));
            let (face, s, t) = way_face(way);
            let of = |c: f64| ((c * size) as u32).min(across(depth) - 1);
            self.of(Node { face: face as u8, depth: depth as u8, i: of(s), j: of(t) })[1]
        };
        (0..9).map(|k| at(k % 3 - 1, k / 3 - 1)).fold(f64::NEG_INFINITY, f64::max)
    }
}
/// How deep a crater so wide (m) goes there, m.
fn deep_of(p: &Placed, wide: f64) -> f64 {
    CRATER_SHAPE.deep * wide * shallower(wide / 1000.0, f64::from(p.numbers.craterComplex_))
}
/// How high its land is in the middle of each of its map's cells, m, its lattices' widest craters in it; none: they are not deep there, its map alone will do.
fn with_craters(p: &Placed) -> Option<Vec<f32>> {
    let map = &p.mapped.map;
    if p.numbers.craterRule_.x <= 0.0 || deep_of(p, CRATER_SPAN.widest * CRATER_CELLS[0]) < DEEP {
        return None;
    }
    // (All from the gate's own place, a step of some metres there on its other side: nothing beside a crater so wide.)
    let mut lattices = Lattices::zeroed();
    p.globe.lattices_at(p.globe.point([0.0, 1.0, 0.0]), &mut lattices);
    let (size, r) = (map.size, p.globe.radius);
    let px = (core::f64::consts::FRAC_PI_2 * r / size as f64) as f32;
    let mut state = crate::land::eight::State::new(&p.numbers, &lattices);
    let mut out: Vec<f32> = map.cells.chunks_exact(CHANNELS).map(|c| c[0]).collect();
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let narrow = |v: V3| Way::new(v[0] as f32, v[1] as f32, v[2] as f32);
    for (n, eight) in out.chunks_mut(8).enumerate() {
        let ways: [V3; 8] = core::array::from_fn(|k| {
            let c = (8 * n + k).min(6 * size * size - 1);
            p.globe.from_map(face_way(c / size / size, at(c % size), at(c / size % size)))
        });
        let over = f32::lanes(|k| eight.get(k).copied().unwrap_or(0.0));
        let off = <Way<f32>>::lanes(|k| narrow([r * ways[k][0], r * (ways[k][1] - 1.0), r * ways[k][2]]));
        let cut = state.cratersHere(M8::all(true), off, <Way<f32>>::lanes(|k| narrow(ways[k])), over, px, SIZES).array();
        eight.iter_mut().zip(cut).for_each(|(h, by)| *h += by);
    }
    Some(out)
}
