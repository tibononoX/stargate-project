//! The aft cabin's benches (today's `ships/cabin.ts` `cabin`, its last part): down both sides, a base and its ends, the board its back's blocks are
//! on, a bracket on its aft end; padded seats and backs from post to post; over them the raised band (cockpit.rs `zigzag`).
use super::{POSTS, WELL, bulkhead_at, floor};
use crate::jumper::bulkhead::aft_face;
use crate::jumper::cockpit::zigzag;
use crate::jumper::mesh::{Corner, How, Mesh, add, colour, mat, mul, unit};
use crate::jumper::ramp::hinge;
use crate::jumper::relief::{Surface, triangles};
use crate::jumper::room::{Bay, Side};
use crate::jumper::trig::sin;
use crate::jumper::{P2, V3};
use base::sums::power;
use std::f64::consts::PI;

/// Before the strut by the bulkhead its benches stop short, so far.
const GAP: f64 = 0.13;
/// Across from the cabin's middle and up from its floor (m), both sides the same, each line up from the aisle and out: a bench's base; its seat's
/// cushion; its back's blocks, from one place to another, so many rows, so deep.
const BENCH: [P2; 8] = [[0.5, 0.0], [0.5, 0.07], [0.48, 0.075], [0.48, 0.15], [0.55, 0.19], [0.55, 0.3], [0.47, 0.33], [0.47, 0.41]];
const SEAT: [P2; 7] = [[0.51, 0.41], [0.5, 0.43], [0.505, 0.455], [0.535, 0.48], [0.6, 0.49], [0.8, 0.492], [0.93, 0.485]];
const BACK_FROM: P2 = [0.915, 0.49];
const BACK_TO: P2 = [0.965, 0.95];
const BACK_ROWS: usize = 3;
const BACK_DEEP: f64 = 0.055;
/// Forward of the hinge (m): where the benches' bases begin; their seats.
const FROM_BASE: f64 = 0.45;
const FROM_SEATS: f64 = 0.56;
const LEATHER: V3 = [0.42, 0.4, 0.365];
const PALE: V3 = [0.5, 0.47, 0.41];

/// One side's drawing: a flat shape across the cabin, a line drawn out along it, a cushion.
struct Drawn<'a> {
    mesh: &'a Mesh,
    side: f64,
    floor: f64,
}
impl Drawn<'_> {
    fn put(&self, line: &[P2]) -> Vec<P2> {
        line.iter().map(|&[x, h]| [self.side * x, self.floor + h]).collect()
    }
    /// A flat shape across the cabin, facing fore or aft.
    fn cap(&self, shape: &[P2], z: f64, way: f64, col: V3, mat: f64) {
        for t in triangles(shape) {
            self.mesh.flat(&t.map(|i| [shape[i][0], shape[i][1], z]), [0.0, 0.0, way], col, mat);
        }
    }
    /// A line of the side (up from the aisle and out) drawn out along the cabin, from one place to another, facing its left; smooth if asked.
    #[allow(clippy::too_many_arguments)]
    fn strip(&self, line: &[P2], z0: f64, z1: f64, col: V3, mat: f64, smooth: bool) {
        let side = self.side;
        let ways: Vec<V3> = line.windows(2).map(|l| unit([-side * (l[1][1] - l[0][1]), l[1][0] - l[0][0], 0.0])).collect();
        let along: Vec<V3> = (0..line.len()).map(|i| unit(add(ways[i.saturating_sub(1)], ways[i.min(ways.len() - 1)]))).collect();
        for i in 0..line.len() - 1 {
            let (a, b) = (line[i], line[i + 1]);
            let corner = |[x, h]: P2, z: f64, n: V3| Corner::at([side * x, self.floor + h, z], n);
            let (na, nb) = if smooth { (along[i], along[i + 1]) } else { (ways[i], ways[i]) };
            self.mesh.poly(&[corner(a, z0, na), corner(b, z0, nb), corner(b, z1, nb), corner(a, z1, na)], col, mat, How::facing(ways[i]));
        }
    }
    fn pad(&self, line: &[P2], close: &[P2], z0: f64, z1: f64, col: V3) {
        self.strip(line, z0, z1, col, mat::SEAT, true);
        for (z, way) in [(z0, -1.0), (z1, 1.0)] {
            self.cap(&self.put(&[line, close].concat()), z, way, mul(col, 0.7), mat::SEAT);
        }
    }
}

pub(super) fn benches(mesh: &Mesh, q: &Side, bays: &[Bay; 3]) {
    let (floor, wall, cabin) = (floor(), bulkhead_at(), colour(mat::CABIN));
    let at = |d: f64| hinge()[1] + d;
    let side = q.side;
    let d = Drawn { mesh, side, floor };
    // The bench, in two: its base and its ends, what its back's blocks are on (a board leaning as they do, its head level out to the wall); dark
    // between.
    let base = [&BENCH[..], &[[1.07, 0.41]]].concat();
    let rest = [[BACK_FROM[0], 0.41], [BACK_TO[0] + 0.002, BACK_TO[1] + 0.006], [1.08, BACK_TO[1] + 0.006]];
    let parted = at(POSTS[2]);
    for (z0, z1) in [(at(FROM_BASE), parted - GAP), (parted, wall + 1.0)] {
        d.strip(&base, z0, z1, mul(cabin, 0.95), mat::CABIN, false);
        d.strip(&rest, z0, z1, mul(cabin, 0.8), mat::CABIN, false);
        for (z, way) in [(z0, -1.0), (z1, 1.0)] {
            // (Where a pod's piston goes down into its well behind the dark between its halves, their ends stop at that dark.)
            let well: Vec<P2> = if z > WELL.aft && z < WELL.fore { vec![[1.07, WELL.high - floor], [0.64, WELL.high - floor], [0.64, 0.0]] } else { vec![[1.07, 0.0]] };
            d.cap(&d.put(&[&base[..], &well].concat()), z, way, mul(cabin, 0.8), mat::CABIN);
            d.cap(&d.put(&[&rest[..], &[[1.08, 0.41]]].concat()), z, way, mul(cabin, 0.75), mat::CABIN);
        }
    }
    d.strip(&[[0.64, 0.0], [0.64, 0.4], [1.08, 0.4]], parted - GAP, parted, mul(cabin, 0.1), mat::CABIN, false);
    // (A bracket on its aft end, a dark shape like an hourglass cut in it.)
    let from = at(FROM_BASE);
    let end = Surface::new(move |x, h, o| [side * x, floor + h, from - o], |_, _| [0.0, 0.0, -1.0], Vec::new());
    mesh.slab(&end, &[[0.56, 0.03], [0.94, 0.03], [0.94, 0.4], [0.49, 0.4], [0.49, 0.34], [0.56, 0.31]], 0.002, 0.03, mul(PALE, 0.95), mat::CABIN, None);
    let glass =
        [[0.63, 0.07], [0.87, 0.07], [0.87, 0.13], [0.81, 0.18], [0.81, 0.26], [0.87, 0.31], [0.87, 0.35], [0.63, 0.35], [0.63, 0.31], [0.69, 0.26], [0.69, 0.18], [0.63, 0.13]];
    mesh.laid(&end, &glass, 0.032, mul(cabin, 0.16), mat::CABIN, false, None);
    // (From post to post, then on to the bulkhead: its last blocks end upright where that leans in over them, its seat runs into it.)
    for (k, post) in POSTS.into_iter().enumerate() {
        let next = bays.get(k + 1);
        // (From a strut, or past a post without one, to the next ones' edge, or short of the strut by the bulkhead.)
        let from = at(post) + if bays[k].strut.is_some() { 0.012 } else { -0.0115 };
        let to = next.map_or(aft_face(wall, BACK_TO[1]) - 0.012, |n| n.post - if n.strut.is_some() { GAP } else { 0.0235 });
        let middle = (from + to) / 2.0;
        let halves = [
            (from, middle - 0.006, if k > 0 { from } else { at(FROM_SEATS) - 0.04 }, middle - 0.006),
            (middle + 0.006, to, middle + 0.006, if next.is_some() { to } else { wall + 1.0 }),
        ];
        for (z0, z1, s0, s1) in halves {
            d.pad(&SEAT, &[[0.93, 0.41]], s0, s1, LEATHER);
            for r in 0..BACK_ROWS {
                let place = |t: f64| [BACK_FROM[0] + (BACK_TO[0] - BACK_FROM[0]) * t, BACK_FROM[1] + (BACK_TO[1] - BACK_FROM[1]) * t];
                let block: Vec<P2> = (0..11)
                    .map(|i| {
                        let t = f64::from(i) / 10.0;
                        let [x, h] = place((r as f64 + 0.015 + 0.97 * t) / BACK_ROWS as f64);
                        [x - BACK_DEEP * power(sin(PI * t), 0.38), h]
                    })
                    .collect();
                d.pad(&block, &[], z0, z1, mul(LEATHER, 1.06));
            }
        }
        zigzag(mesh, q, at(post), at(post) + 0.668, next.is_none());
    }
}
