//! What the gate's back has where the front has its symbols (today's `gateBack.ts` `panel`, `slab`, `cut`): a slanted panel of bars that bends twice
//! on its way down to the rim, the wall round the rim, the maze right round the V's foot.
use base::sums::{atan2, length};

use super::super::build::Build;
use super::super::layout::{BAND, CUT, DEG, RISE, frame_at, polar, through};
use super::super::{V2, V3, maze, mix, part, stone};
use super::HALF;
use super::carving::BACK_PLATES;

/// How high the back's panel is, so far out: level at its head, then down, then steeper to the rim, which stands over it; its two bends. The rim
/// there; the maze's floor, so high up (y).
pub(super) fn panel_at(r: f64) -> f64 {
    through(&[[0.8192, 0.0215], [0.84, 0.0313], [0.904, 0.048], [0.9209, 0.0476]], r)
}
const BENDS: [f64; 2] = [0.84, 0.904];
pub(super) fn back_rim_at(r: f64) -> f64 {
    through(&[[BAND.opening, RISE.inside], [BAND.tiles[0], 0.0276]], r)
}
pub(super) fn back_maze_at(r: f64) -> f64 {
    through(&[[0.848, 0.0262], [0.908, 0.0405], [0.985, 0.0597]], r)
}
/// The panel: its foot and head; its end beside the maze, from where the maze ends under the V; how deep its grooves are; the channel over its
/// head, how high its floor is.
const FOOT: f64 = 0.8192;
const HEAD: f64 = 0.9209;
const END: [V2; 2] = [[0.0319, 0.8486], [0.0769, 0.92]];
const GROOVE: f64 = 0.0028;
const CHANNEL: f64 = 0.0425;

/// Where, round the gate (degrees), something is, so far out: always there, or along a straight line, from its inner end.
type Way<'a> = &'a dyn Fn(f64) -> f64;
fn still(a: f64) -> impl Fn(f64) -> f64 {
    move |_| a
}
fn along([x0, y0]: V2, [x1, y1]: V2) -> impl Fn(f64) -> f64 {
    move |r| {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let (d, m) = (dx * dx + dy * dy, x0 * dx + y0 * dy);
        let k = ((m * m - d * (x0 * x0 + y0 * y0 - r * r)).max(0.0).sqrt() - m) / d;
        atan2(x0 + k * dx, y0 + k * dy) / DEG
    }
}
fn spoke(r0: f64, a0: f64, r1: f64, a1: f64) -> impl Fn(f64) -> f64 {
    along(polar(r0, a0 * DEG), polar(r1, a1 * DEG))
}
/// The broad rail halfway to the next chevron, and the two slanted ones before it: an edge of theirs, so far across them.
fn lane(k: f64) -> impl Fn(f64) -> f64 {
    spoke(FOOT, mix(16.2, 17.1, k), HEAD, mix(18.0, 19.0, k))
}

/// What stands of a piece of the panel over it (`up`), how far down its walls go, its stone; which of its walls show: towards the chevron, away
/// from it, at its foot, at its head.
#[derive(Clone, Copy)]
struct Slab {
    up: f64,
    deep: f64,
    stone: f64,
    walls: [bool; 4],
}
impl Default for Slab {
    fn default() -> Self {
        Slab { up: 0.0, deep: GROOVE, stone: stone::PANEL, walls: [true; 4] }
    }
}
const NONE: [bool; 4] = [false; 4];
/// Of the panel's own stone, as high as it, with these walls.
fn walled(walls: [bool; 4]) -> Slab {
    Slab { walls, ..Slab::default() }
}
/// A ridge of it, with all its walls but its foot's.
fn ridge() -> Slab {
    Slab { stone: stone::EDGE, walls: [true, true, false, true], ..Slab::default() }
}
/// A plate on it: so high, with no wall of the panel's under it.
fn tab() -> Slab {
    Slab { up: 0.0013, deep: 0.0, ..ridge() }
}
/// A cut across a sunken plate: how high over the panel, half its width, how light.
const SUNK: [f64; 3] = [-0.002, 0.0003, 0.62];

/// Half of the panel as it is made: which side of the chevron.
struct Half<'a> {
    b: &'a mut Build,
    side: f64,
}
impl Half<'_> {
    /// A piece of the panel between two ways and two circles, bent where the panel is.
    fn slab(&mut self, from: Way, to: Way, [r0, r1]: V2, Slab { up, deep, stone, walls }: Slab) {
        let side = self.side;
        let rs: Vec<f64> = [r0].into_iter().chain(BENDS.into_iter().filter(|r| *r > r0 + 1e-4 && *r < r1 - 1e-4)).chain([r1]).collect();
        // (Round the gate, in short lengths: `k`, 0 to 1, from one way to the other.)
        let many = (rs.iter().fold(f64::NEG_INFINITY, |most, r| most.max(to(*r) - from(*r))) / 1.6).ceil().max(1.0);
        let on = |r: f64, k: f64, more: f64| -> V3 {
            let [x, y] = polar(r, side * mix(from(r), to(r), k) * DEG);
            [x, y, panel_at(r) + more]
        };
        let shares = |n: usize| (n as f64 / many, (n as f64 + 1.0) / many);
        for i in 1..rs.len() {
            let (s, r) = (rs[i - 1], rs[i]);
            for (k0, k1) in (0..many as usize).map(shares) {
                self.b.face_as(&[on(s, k0, up), on(s, k1, up), on(r, k1, up), on(r, k0, up)], stone, part::FRAME, side, [0.0, 0.0, 1.0]);
            }
            for (k, way) in [(0.0, -side), (1.0, side)] {
                if walls[k as usize] {
                    self.b.face_as(&[on(s, k, up), on(r, k, up), on(r, k, -deep), on(s, k, -deep)], stone::DARK, part::STONE, 0.0, [way, 0.0, 0.0]);
                }
            }
        }
        for (r, way, shows) in [(r0, -1.0, walls[2]), (r1, 1.0, walls[3])] {
            for (k0, k1) in (0..if shows { many as usize } else { 0 }).map(shares) {
                self.b.face_as(&[on(r, k0, up), on(r, k1, up), on(r, k1, -deep), on(r, k0, -deep)], stone::DARK, part::STONE, 0.0, [0.0, way, 0.0]);
            }
        }
    }

    /// A thin cut in the panel, between two places (degrees, how far out): how high over it, half its width, how light.
    fn cut(&mut self, [a0, r0]: V2, [a1, r1]: V2, [up, half, light]: [f64; 3]) {
        let (p, q) = (polar(r0, self.side * a0 * DEG), polar(r1, self.side * a1 * DEG));
        let points: Vec<V3> = (0..9)
            .map(|i| {
                let (x, y) = (mix(p[0], q[0], f64::from(i) / 8.0), mix(p[1], q[1], f64::from(i) / 8.0));
                [x, y, panel_at(length([x, y])) + up + 0.0003]
            })
            .collect();
        self.b.groove(&points, -half, light, 0.2, 1.16);
    }
    /// A cut from one way to another, each so far out.
    fn across(&mut self, one: Way, r: f64, other: Way, s: f64, look: [f64; 3]) {
        self.cut([one(r), r], [other(s), s], look);
    }
    /// A dark line right round a sunken plate.
    fn round(&mut self, one: Way, other: Way, s0: f64, s1: f64) {
        let rs: Vec<f64> = [s0].into_iter().chain(BENDS.into_iter().filter(|r| *r > s0 && *r < s1)).chain([s1]).collect();
        let at = |r: f64, k: f64| -> V3 {
            let [x, y] = polar(r, self.side * mix(one(r), other(r), k) * DEG);
            [x, y, panel_at(r) + 0.0003]
        };
        let near = rs.iter().map(|r| at(*r, 0.0));
        let far = rs.iter().rev().map(|r| at(*r, 1.0));
        let points: Vec<V3> = near.chain([at(s1, 0.5)]).chain(far).chain([at(s0, 0.5), at(s0, 0.0)]).collect();
        self.b.line(&points, 0.0005, 0.42, 0.1);
    }

    /// What shows between its bars; the channel over its head, under the frame.
    fn grooves(&mut self, maze: Way) {
        let side = self.side;
        let under = Slab { up: -GROOVE, stone: stone::GROOVE, walls: NONE, ..Slab::default() };
        self.slab(maze, &still(HALF), [0.8487, HEAD], under);
        self.slab(&still(0.0), &still(HALF), [FOOT, 0.8487], under);
        let ahead = BAND.scales[1] + 0.0006;
        for i in 0..6 {
            let (a, c) = (mix(maze(HEAD), HALF, f64::from(i) / 6.0), mix(maze(HEAD), HALF, f64::from(i + 1) / 6.0));
            let at = |r: f64, angle: f64, z: f64| -> V3 {
                let [x, y] = polar(r, side * angle * DEG);
                [x, y, z]
            };
            self.b.face(&[at(HEAD - 0.0005, a, CHANNEL), at(HEAD - 0.0005, c, CHANNEL), at(ahead, c, CHANNEL), at(ahead, a, CHANNEL)], stone::DARK);
            let wall = [at(ahead, a, CHANNEL), at(ahead, c, CHANNEL), at(ahead, c, frame_at(ahead)), at(ahead, a, frame_at(ahead))];
            self.b.face_as(&wall, stone::WALL, part::STONE, 0.0, [0.0, -1.0, 0.0]);
        }
    }

    /// The triangle beside the maze, sunk in its frame; under it and the maze, down to the rim, a ledge with its row of tabs.
    fn triangle(&mut self, maze: Way) {
        let side = self.side;
        let out = 5.44;
        let slope = spoke(0.844, 2.6, 0.9141, 4.98);
        self.slab(maze, &slope, [0.8487, 0.9141], walled([false, true, false, false]));
        self.slab(&still(5.0), &still(out), [0.844, 0.9141], walled([true, true, false, false]));
        self.slab(maze, &still(out), [0.9141, HEAD], walled([false, true, true, true]));
        self.slab(&slope, &still(5.0), [0.844, 0.9141], Slab { up: -0.002, stone: stone::WALL, walls: NONE, ..Slab::default() });
        // (It and the other sunken plate: a dark line right round; two cuts across, from side to side.)
        self.round(&slope, &still(5.0), 0.844, 0.9141);
        self.across(&slope, 0.853, &still(5.0), 0.887, SUNK);
        self.across(&slope, 0.88, &still(5.0), 0.854, SUNK);
        self.slab(&still(0.0), &still(out), [FOOT, 0.844], walled([false, true, false, true]));
        let turned = |r: f64, a: f64| -> V3 {
            let [x, y] = polar(r, side * a * DEG);
            [x, y, panel_at(r)]
        };
        let end: V3 = [side * END[0][0], END[0][1], panel_at(0.8492)];
        self.b.face_as(&[[0.0, 0.8488, panel_at(0.8488)], end, turned(0.844, 2.6), [0.0, 0.844, panel_at(0.844)]], stone::PANEL, part::FRAME, side, [0.0, 0.0, 1.0]);
        self.b.face_as(&[end, turned(0.8487, slope(0.8487)), turned(0.844, 2.6)], stone::PANEL, part::FRAME, side, [0.0, 0.0, 1.0]);
        for a in [0.9, 2.1, 3.35, 4.58] {
            self.slab(&still(a - 0.29), &still(a + 0.29), [FOOT, 0.838], tab());
        }
    }

    /// Five bars, each with a plate at its head, a line down from it to another at its foot; before each, two thin ridges.
    fn bars(&mut self) {
        for a in [6.51, 8.06, 9.65, 11.28, 12.91] {
            self.slab(&still(a - 0.47), &still(a + 0.56), [FOOT, HEAD - 0.0012], walled([true, true, false, true]));
            self.slab(&still(a - 0.3), &still(a + 0.3), [0.904, HEAD], Slab { up: 0.0016, deep: 0.002, stone: stone::EDGE, ..Slab::default() });
            self.slab(&still(a - 0.1), &still(a + 0.5), [FOOT, 0.8375], tab());
            self.cut([a, 0.9042], [a + 0.2, 0.8373], [0.0, 0.0005, 0.4]);
            for [u, v] in [[-0.97, -0.84], [-0.77, -0.65]] {
                self.slab(&still(a + u), &still(a + v), [FOOT, HEAD - 0.005], ridge());
            }
        }
        for [u, v] in [[13.56, 13.7], [13.79, 13.93]] {
            self.slab(&still(u), &still(v), [FOOT, HEAD - 0.005], ridge());
        }
    }

    /// Halfway to the next chevron: a framed plate, two slanted rails, and between its rails and theirs a broad one, its round head under a hood.
    fn plate(&mut self) {
        let (near, far) = (spoke(0.8505, 14.75, 0.9148, 14.45), spoke(0.8505, 15.95, 0.9148, 17.55));
        self.slab(&still(14.07), &near, [0.8505, 0.9148], walled([true, true, false, false]));
        self.slab(&far, &lane(0.0), [0.8505, 0.9148], walled([true, true, false, false]));
        self.slab(&still(14.07), &lane(0.0), [0.9148, HEAD], Slab::default());
        self.slab(&still(14.07), &lane(0.0), [FOOT, 0.8505], walled([true, true, false, true]));
        self.slab(&near, &far, [0.8505, 0.9148], Slab { up: -0.002, stone: stone::WALL, walls: NONE, ..Slab::default() });
        self.round(&near, &far, 0.8505, 0.9148);
        self.across(&near, 0.856, &far, 0.906, SUNK);
        self.across(&near, 0.899, &far, 0.865, SUNK);
        for [u, v] in [[0.1, 0.46], [0.56, 0.92]] {
            self.slab(&lane(u), &lane(v), [FOOT, HEAD - 0.001], ridge());
        }
        let open = walled([true, false, false, true]);
        self.slab(&lane(1.04), &still(HALF), [FOOT, 0.897], open);
        self.slab(&spoke(0.897, 19.28, 0.9015, 19.4), &still(HALF), [0.897, 0.9015], open);
        self.slab(&spoke(0.9015, 19.4, 0.905, 19.72), &still(HALF), [0.9015, 0.905], open);
        self.slab(&still(19.12), &still(HALF), [0.9125, HEAD], Slab { up: 0.0035, stone: stone::EDGE, walls: [true, false, true, true], ..Slab::default() });
        // (Its cuts go right across it, over the next ninth's half of it.)
        let edge = lane(1.04);
        let beyond = |r: f64| 2.0 * HALF - edge(r);
        if self.side > 0.0 {
            self.across(&edge, 0.834, &beyond, 0.868, [0.0, 0.0004, 0.55]);
            self.across(&edge, 0.886, &beyond, 0.852, [0.0, 0.0004, 0.55]);
        }
    }

    /// The wall round the rim, which stands over the panel's foot.
    fn wall(&mut self) {
        let t0 = BAND.tiles[0];
        for i in 0..8 {
            let (p, q) = (polar(1.0, (self.side * HALF * f64::from(i) * DEG) / 8.0), polar(1.0, (self.side * HALF * f64::from(i + 1) * DEG) / 8.0));
            let at = |[x, y]: V2, z: f64| -> V3 { [x * t0, y * t0, z] };
            let (low, high) = (panel_at(FOOT) - GROOVE, back_rim_at(t0));
            let out = [[p[0], p[1], 0.0], [q[0], q[1], 0.0], [q[0], q[1], 0.0], [p[0], p[1], 0.0]];
            self.b.plate_each(&[at(p, low), at(q, low), at(q, high), at(p, high)], &out, stone::WALL, part::STONE, 0.0);
        }
    }

    /// The maze's floor, its walls: the frame's end over it, the channel's, the panel's; under the V's foot, the ledge's; its plates.
    fn maze(&mut self) {
        let side = self.side;
        let cut_at = |y: f64| mix(CUT[1][0], CUT[0][0], (y - CUT[1][1]) / (CUT[0][1] - CUT[1][1]));
        let wide = |y: f64| if y > 0.921 { cut_at(y) } else { mix(END[0][0], END[1][0], (y - END[0][1]) / (END[1][1] - END[0][1])) };
        let high = |x: f64, y: f64| {
            if y > 0.9222 {
                frame_at(length([x, y]))
            } else if y > 0.918 {
                CHANNEL
            } else {
                panel_at(length([x, y]))
            }
        };
        let ys = [0.8487, 0.87, 0.9005, 0.908, 0.9179, 0.9181, 0.9209, 0.9211, 0.9221, 0.9223, 0.95, 0.9851, 0.9985];
        for i in 1..ys.len() {
            let (under, y) = (ys[i - 1], ys[i]);
            let at = |v: f64, z: f64| -> V3 { [side * wide(v), v, z] };
            let floor = |v: f64| at(v, back_maze_at(v));
            self.b.face(&[[0.0, under, back_maze_at(under)], floor(under), floor(y), [0.0, y, back_maze_at(y)]], stone::FLOOR);
            if y < 0.986 {
                self.b.face_as(&[floor(under), floor(y), at(y, high(wide(y), y)), at(under, high(wide(under), under))], stone::DARK, part::STONE, 0.0, [-side, 0.0, 0.0]);
            }
        }
        let (x, y) = (side * END[0][0], END[0][1]);
        let ledge = [[0.0, 0.8488, back_maze_at(0.8488)], [x, y, back_maze_at(0.8488)], [x, y, panel_at(0.8492)], [0.0, 0.8488, panel_at(0.8488)]];
        self.b.face_as(&ledge, stone::DARK, part::STONE, 0.0, [0.0, 1.0, 0.0]);
        maze::plates(self.b, BACK_PLATES, &back_maze_at, if side < 0.0 { 1.0 } else { -1.0 });
        let seam: Vec<V3> =
            [FOOT, 0.84, 0.8487].into_iter().map(|r| [0.0, r, panel_at(r) + 0.0003]).chain([0.8489, 0.908, 0.93].into_iter().map(|r| [0.0, r, back_maze_at(r) + 0.0003])).collect();
        self.b.line(&seam, 0.0006, 0.35, 0.0);
    }
}

/// Half of what the back has where the front has its symbols.
pub(super) fn panel(b: &mut Build, side: f64) {
    let mut half = Half { b, side };
    let maze = along(END[0], END[1]);
    half.grooves(&maze);
    half.triangle(&maze);
    half.bars();
    half.plate();
    half.wall();
    half.maze();
}
