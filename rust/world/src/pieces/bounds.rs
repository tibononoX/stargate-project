//! How high and how low the land goes under a piece, over the whole map: what hides it, and what it hides.
use super::nodes::{Node, across, side_of};
use crate::map::GlobeMap;
use crate::map::ways::{CHANNELS, V3, cell_around, way_face};

/// What the relief and the map's finer levels may add under and over the map, m.
pub const LIFT: [f64; 2] = [-1500.0, 4000.0];

/// Piece by piece, down to a cell of the map a piece, each with its neighbours' (the map is read between its cells, and a little aside); finer ones have their
/// ancestor's.
pub struct Bounds {
    levels: Vec<Vec<[f32; 2]>>,
    pub lowest: f64,
    pub highest: f64,
}
impl Bounds {
    pub fn new(map: &GlobeMap) -> Bounds {
        let size = map.size;
        let deepest = (0..).find(|d| across(*d) as usize >= size).unwrap_or(0);
        let finest = (0..6 * size * size).map(|c| {
            let (face, i, j) = (c / size / size, (c % size) as i32, (c / size % size) as i32);
            let round = (-2..=2).flat_map(|dj| (-2..=2).map(move |di| (i + di, j + dj)));
            round.fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], (x, y)| {
                let h = map.cells[CHANNELS * cell_around(face, x, y, size)];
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
        Bounds { levels, lowest: all[0].into(), highest: all[1].into() }
    }
    /// The lowest and the highest ground under a piece, m over the map's sea, its sea's surface as ground: over 4 km deep, told by its floor, it was under
    /// the horizon while its surface was not, and the sky showed there in notches.
    pub fn of(&self, n: Node) -> [f64; 2] {
        let d = usize::from(n.depth).min(self.levels.len() - 1);
        let (by, size) = (usize::from(n.depth) - d, across(d) as usize);
        let (i, j) = ((n.i >> by) as usize, (n.j >> by) as usize);
        let [low, high] = self.levels[d][(usize::from(n.face) * size + j) * size + i];
        [f64::from(low) + LIFT[0], (f64::from(high) + LIFT[1]).max(0.0)]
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
