//! The hologram's own picture (rust/docs/systems/the-jumpers-hud.md, phase 3; docs/rust-plan/16-flying-better/12-the-ground-under-a-hover.md): what it is told this frame, laid by
//! `hud_holo.rs` (its eye as the block's; its ground's heights and where a ship would be clear, at places of the chart, so that nothing of it swims as one turns; what stands by a solid
//! of its form; the trees it shows (`hud_relief::KEPT`) by their pictures; the ship by its own model's parts), and its marks on the glass.
use draw::holo::{Block, FLATS, Flat as Corner, Hull, PARTS, PLACES};
use draw::trees::Stood;
use sim::craft::Craft;

use crate::hud_holo::{EASE, FADES, Looks, P3, SIDE, View};
use crate::hud_relief::{CELLS, KEPT, Landing, RADII, Relief};
use crate::hud_stands::{HEADROOM, LOW, ROOM, Stands, Tree, outline};

/// Its picture's side is made in steps of so many px: it is made again only as the window or the view changes it by so much; one it was made at is kept
/// while the block fits in it, and is under so many steps smaller (the view widens and comes back with the speed).
const STEP: u32 = 64;
const LOOSE: u32 = 3;
/// So many of its pixels for one of the window's, either way: the ship's own model is small there, its edges need it.
const FINE: f64 = 2.0;
/// Its picture's longer side at the most, px: larger on the window than this (seen aslant, on a sheet of light one turns one's head from), it is drawn coarser there. A card holds 8,192.
const FINEST: f64 = 2048.0;
/// So many trees on it at the most.
const TREES: usize = 4096;

/// The ship from its side, beside its map: the panel's four corners on the window (px: its top left, top right, bottom left, bottom right); how far ahead of its middle and behind it is
/// seen, how much of the height, m; how far under the spot's ground its foot is, how high over it the ship's feet are shown, m.
#[derive(Clone, Copy, Debug)]
pub struct Aside {
    pub corners: [[f64; 2]; 4],
    pub span: [f64; 2],
    pub low: f64,
    pub feet: f64,
}
/// A ship on it: which, its middle in the block's own reckoning (m: right of the spot, ahead of it), its feet over the spot's ground, m; its ways, to its port, its roof and its nose; 0 the
/// one flown, 1 another, 2 another in the way of it.
#[derive(Clone, Copy, Debug)]
pub struct On {
    pub craft: Craft,
    at: [f64; 2],
    feet: f64,
    ways: [P3; 3],
    kind: f32,
}
impl On {
    /// The one that hovers there.
    pub fn flown(v: &View) -> On {
        On { craft: v.shown.craft, at: [0.0; 2], feet: v.shown.high.max(0.0), ways: v.shown.ways, kind: 0.0 }
    }
    /// Another, where it is; none off the block.
    pub fn other(v: &View, b: &sim::ship::Body) -> Option<On> {
        let [wide, _, long] = outline(b.craft);
        let at = v.own([b.at[0], b.at[2]]);
        let room = crate::hud_stands::Room { at: v.shown.at, ahead: v.shown.ahead, craft: v.shown.craft };
        let kind = if room.holds(&crate::hud_stands::parked(b)) { 2.0 } else { 1.0 };
        v.holds(at, 0.5 * long.hypot(wide)).then(|| On { craft: b.craft, at, feet: b.at[1] - b.shape().stands - v.under, ways: sim::views::ways_in(b.q), kind })
    }
}
/// What its picture is told this frame (none laid: not drawn), kept from frame to frame.
#[derive(Default)]
pub struct Pictured {
    pub block: Block,
    /// How much of its picture it draws into, how much of that from the left is its ground's, and how large the picture is (px).
    pub used: [u32; 2],
    pub split: u32,
    pub size: [u32; 2],
    pub flat: Vec<Corner>,
    pub stood: Vec<Stood>,
    pub land: Vec<[f32; 4]>,
    /// The ships' parts: which ship, which of its meshes; where each is.
    pub parts: (Vec<(usize, usize)>, Vec<Hull>),
    pub aside: Option<Aside>,
    pub laid: bool,
    /// Where on the window its picture's top left, top right and bottom left are (px).
    corners: [[f64; 2]; 3],
}
impl Pictured {
    /// A frame's begun for a view: its lists emptied (their room made once), its eye the block's, its picture as large as the block is seen there; `dim`: how much of the trees is
    /// seen, in the ship's room or not.
    pub fn begin(&mut self, v: &View, (light, shade): (P3, f64), (looks, dim): (&Looks, [f32; 2])) {
        if self.flat.capacity() < FLATS {
            self.flat.reserve(FLATS);
            self.stood.reserve(TREES);
            self.parts.0.reserve(PARTS);
            self.parts.1.reserve(PARTS);
        }
        self.flat.clear();
        self.stood.clear();
        self.parts.0.clear();
        self.parts.1.clear();
        self.laid = false;
        let box_ = seen_box(v);
        let [x0, x1, y0, y1] = box_;
        let more = if v.flat.is_some() { self.aside.map_or(0.0, |a| across(&a.corners)) } else { 0.0 };
        let wide = (x1 - x0) * v.unit() + more;
        let fine = FINE.min(FINEST / wide.max((y1 - y0) * v.unit()).max(1.0));
        let px = |points: f64| (points * v.unit() * fine).ceil().max(1.0) as u32;
        self.split = px(x1 - x0);
        self.used = [self.split + (more * fine).ceil() as u32, px(y1 - y0)];
        let was = self.size;
        self.size = [0, 1].map(|k| if self.used[k] <= was[k] && was[k] - self.used[k] < LOOSE * STEP { was[k] } else { self.used[k].div_ceil(STEP) * STEP });
        self.corners = [v.window([x0, y1]), v.window([x1, y1]), v.window([x0, y0])];
        let f = |v: f64| v as f32;
        let four = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        let ([fx, fz], eye) = (v.shown.ahead, v.eye());
        let (above, reach) = match &v.flat {
            Some(flat) => (1.0, [f(flat.span[0]), f(flat.span[1]), 90.0, 91.0]),
            None => (0.0, [f(SIDE), f(SIDE), f(FADES[0]), f(FADES[1])]),
        };
        let refused = matches!(v.shown.landing, Some(Landing::Refused(_)));
        self.block = Block {
            see: if v.flat.is_some() { from_above(box_) } else { see(v.camera(), box_) },
            aside: self.aside.filter(|_| v.flat.is_some()).map_or([0.0; 16], |a| from_aside(&a)),
            ways: [f(fx), f(fz), f(v.k), f(SIDE)],
            light: [f(light[0]), f(light[1]), f(light[2]), f(shade)],
            thing: four(looks.thing.0, looks.thing.1 * dim[0]),
            room: four(looks.room.0, looks.room.1 * dim[1]),
            eye: [f(eye[0]), f(eye[1]), f(eye[2]), 1.0],
            land: [0.0; 4],
            reach,
            how: [above, looks.hides, f(v.unit() * fine), f(EASE)],
            lines: [0.0, 0.0, 1.0, looks.line.1],
            clear: four(looks.clear, 0.0),
            held: four(looks.held, 0.0),
            steep: four(looks.steep, 0.0),
            sea: four(looks.sea, 0.0),
            line: four(looks.line.0, 0.0),
            rim: four(looks.rim, 0.0),
            hull: four(looks.gilt.0, looks.gilt.1),
            sole: [0.0, 0.0, 0.0, v.shown.craft.number() as f32],
            print: four(looks.print[usize::from(refused)], if refused { 1.0 } else { 0.0 }),
        };
    }
    /// Its ground: at places of the chart itself, the relief's own, how high it is, how clear of what stands a ship set down there facing as it does now would be, whether it is the sea.
    pub fn ground(&mut self, r: &Relief, v: &View) {
        let grid = Relief::grid_for(v.radius);
        let size = RADII[grid] / CELLS as f64;
        // (How near the next grid it is, 0 to 1: as it comes to it, it is laid as that one would be, so that nothing tells where one gives way to the other.)
        let next = if grid + 1 < RADII.len() { (1.0 + (v.radius / RADII[grid]).log2()).clamp(0.0, 1.0) } else { 0.0 };
        let from = v.shown.at.map(|c| (c / size).floor() as i64 - (PLACES as i64 / 2 - 1));
        let place = |i: usize, k: usize| (from[k] + i as i64) as f64 * size;
        let far = v.flat.as_ref().map_or(v.radius, |f| f.span[0].hypot(f.span[1]) / v.k) + 7.0 * size;
        let [wide, tall, long] = outline(v.shown.craft);
        // (Past what is told of what stands, not known: held.)
        let (known, open) = (KEPT - 0.5 * long.hypot(wide) - ROOM, 2.0 + 0.25 * v.radius);
        self.land.clear();
        self.land.resize(PLACES * PLACES, [0.0; 4]);
        for i in 0..PLACES {
            for j in 0..PLACES {
                let c = [place(i, 0), place(j, 1)];
                let off = (c[0] - v.shown.at[0]).hypot(c[1] - v.shown.at[1]);
                if let Some((h, sea)) = (off <= far).then(|| r.ground(c)).flatten() {
                    self.land[i * PLACES + j] = [(h - v.under) as f32, open.min(known - off) as f32, if sea { 1.0 } else { 0.0 }, 1.0];
                }
            }
        }
        let half = [0.5 * wide, 0.5 * long];
        // (Thousands of trees by a thousand places, each frame: each place turned once, and a thing worked out only where it can be nearer than the nearest so far.)
        let own: [[f64; 2]; PLACES * PLACES] = core::array::from_fn(|n| v.own([place(n / PLACES, 0), place(n % PLACES, 1)]));
        for s in r.stands_round(v.shown.at, KEPT).filter(|s| s.form.top() > LOW) {
            let (hard, leaves) = s.form.reaches(tall + HEADROOM);
            let most = half[0].hypot(half[1]) + ROOM + hard.max(leaves) + open;
            let span = |k: usize| {
                let at = |m: f64| (s.at[k] + m) / size - from[k] as f64;
                at(-most).ceil().clamp(0.0, PLACES as f64) as usize..(at(most).floor().clamp(-1.0, PLACES as f64 - 1.0) + 1.0) as usize
            };
            let (o, round, down) = (v.own(s.at), round_all(half, [hard, leaves]), span(1));
            for i in span(0) {
                for j in down.clone() {
                    let (q, to) = (own[i * PLACES + j], &mut self.land[i * PLACES + j][1]);
                    let off = [o[0] - q[0], o[1] - q[1]];
                    let near = f64::from(*to) + round;
                    if near > 0.0 && off[0] * off[0] + off[1] * off[1] < near * near {
                        *to = to.min(clear_by(off, half, [hard, leaves]) as f32);
                    }
                }
            }
        }
        coarser(&mut self.land, from, ease(NEXT, next) as f32);
        let each = RADII[grid] * APART;
        let f = |v: f64| v as f32;
        self.block.land = [f(v.shown.at[0] / size - from[0] as f64), f(v.shown.at[1] / size - from[1] as f64), f(1.0 / size), PLACES as f32];
        self.block.lines = [f(v.shown.at[0].rem_euclid(each)), f(v.shown.at[1].rem_euclid(each)), f(each), self.block.lines[3]];
        // (Lines half as far apart between them, fainter as it widens, gone as the next grid's take their place.)
        self.block.line[3] = f(1.0 - next);
    }
    /// A part of a ship on it as it is now: which ship and which of its meshes on the card, where it is in the ship's own frame; seen on the block, the one flown from its side too where that
    /// is shown.
    pub fn part(&mut self, v: &View, on: &On, (of, at): ((usize, usize), [f32; 16])) {
        let shape = on.craft.shape();
        let ways = on.ways.map(|w| {
            let [fx, fz] = v.shown.ahead;
            [-w[0] * fz + w[2] * fx, w[1], w[0] * fx + w[2] * fz]
        });
        // (Its model's foot is `over` under where the ship is; that is `stands` over its feet.)
        let mut put = |k: f64, [right, feet, ahead]: P3, aside: f32| {
            if self.parts.1.len() < PARTS {
                let [x, y, z] = ways.map(|w| w.map(|c| c * k));
                let to = [x, y, z, [right - y[0] * shape.over, feet + k * shape.stands - y[1] * shape.over, ahead - y[2] * shape.over]];
                self.parts.0.push(of);
                self.parts.1.push(Hull { at: within(&to, &at), how: [aside, on.kind, 0.0, 0.0] });
            }
        };
        put(v.k, v.at(on.at, on.feet), 0.0);
        if let Some(a) = self.aside.filter(|_| v.flat.is_some() && on.kind == 0.0) {
            put(1.0, [0.0, a.feet, 0.0], 1.0);
        }
    }
    /// What the scene is told of it.
    pub fn told(&self) -> draw::holo::Told<'_> {
        draw::holo::Told { used: self.used, split: self.split, flat: &self.flat, stood: &self.stood, land: &self.land, hulls: (&self.parts.0, &self.parts.1) }
    }
    /// A tree on it by its pictures, so much of it seen: its foot on the relief's ground there (m over the spot's), eased as the block eases it; none past its sides.
    pub fn tree(&mut self, v: &View, (st, tree): (&Stands, &Tree), ground: f64, (in_room, seen): (bool, f32)) {
        let at = v.own(st.at);
        if !v.holds(at, 6.0) || self.stood.len() >= TREES {
            return;
        }
        let foot = v.at(at, ground);
        let tall = tree.tall.max(0.1);
        // (Its height eased as a whole, as much as its top is: its own shape kept.)
        let lift = ((v.lift(ground + tall) - foot[1]) / (tall * v.k)).clamp(0.05, 1.0);
        let f = |v: f64| v as f32;
        self.stood.push(Stood {
            place: [f(foot[0]), f(foot[1]), f(foot[2]), tree.size],
            how: [tree.turn, f(lift), if in_room { 1.0 } else { 0.0 }, seen],
            how2: [if tree.lies { 1.0 } else { 0.0 }, if tree.south { 1.0 } else { 0.0 }, 0.0, 0.0],
            which: tree.which,
            bend: draw::trees::BEND,
        });
    }
    /// Its marks on the window, its picture as much as it was drawn into: one; a map, seen aslant on its screen, in pieces, and the ship from its side beside it.
    pub fn mark(&self, p: &mut crate::hud_painter::Painter, v: &View) {
        let share = |w: u32, k: usize| w as f32 / self.size[k].max(1) as f32;
        let (map, down) = (share(self.split, 0), share(self.used[1], 1));
        let Some(flat) = &v.flat else {
            p.picture(self.corners, ([0.0; 2], [map, down]), 1.0);
            return;
        };
        pieces(p, &flat.corners, [6, 3], [[0.0, 0.0], [map, down]]);
        if let Some(a) = &self.aside {
            pieces(p, &a.corners, [3, 3], [[map, 0.0], [share(self.used[0], 0), down]]);
        }
    }
}
/// From so far on the way to the next grid it begins to be laid as that one; its lines so much of the grid's radius apart: 5 m at the nearest, then twice that each time.
const NEXT: [f64; 2] = [0.75, 1.0];
const APART: f64 = 5.0 / 32.0;
fn ease([a, b]: [f64; 2], v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Its places so much of the way to what a grid twice as coarse would have there (every other place its own), as the picture goes between places: through each height, the rest eased
/// between them (`holo_land.wgsl`). One with a place not read near it stays as it is.
fn coarser(land: &mut [[f32; 4]], from: [i64; 2], much: f32) {
    if much <= 0.0 {
        return;
    }
    // (How much of the places round one, from three before it to three after: of its height, of the rest; one of the coarse grid's own, one between two.)
    const HIGH: [[f32; 7]; 2] = [[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0], [-0.0625, 0.0, 0.5625, 0.0, 0.5625, 0.0, -0.0625]];
    const REST: [[f32; 7]; 2] = [[0.0, 0.125, 0.0, 0.75, 0.0, 0.125, 0.0], [0.0, 0.0, 0.5, 0.0, 0.5, 0.0, 0.0]];
    let mut was = [[0.0_f32; 4]; PLACES * PLACES];
    was.copy_from_slice(land);
    for (n, to) in land.iter_mut().enumerate() {
        let at = [n / PLACES, n % PLACES];
        if at.iter().any(|i| !(3..PLACES - 3).contains(i)) || to[3] < 1.0 {
            continue;
        }
        let [i, j] = [0, 1].map(|k| (from[k] + at[k] as i64).rem_euclid(2) as usize);
        let (mut all, mut whole) = ([0.0_f32; 3], true);
        for a in 0..7 {
            for b in 0..7 {
                let (high, rest) = (HIGH[i][a] * HIGH[j][b], REST[i][a] * REST[j][b]);
                if high != 0.0 || rest != 0.0 {
                    let v = was[(at[0] + a - 3) * PLACES + at[1] + b - 3];
                    whole &= v[3] >= 1.0;
                    all = [all[0] + high * v[0], all[1] + rest * v[1], all[2] + rest * v[2]];
                }
            }
        }
        if whole {
            (0..3).for_each(|k| to[k] += (all[k] - to[k]) * much);
        }
    }
}
/// How clear a ship is, m, of something so far right and ahead of its middle, half of the ship so wide and so long: of what is hard in it, by the room it keeps; of its leaves, by its own
/// outline (`hud_stands::Room::holds`); under 0, not at all.
fn clear_by(o: [f64; 2], half: [f64; 2], [hard, leaves]: [f64; 2]) -> f64 {
    let off = |room: f64| {
        let d = [o[0].abs() - half[0] - room, o[1].abs() - half[1] - room];
        d[0].max(0.0).hypot(d[1].max(0.0)) + d[0].max(d[1]).min(0.0)
    };
    let by = |room: f64, reach: f64| if reach > 0.0 { off(room) - reach } else { f64::INFINITY };
    by(ROOM, hard).min(by(0.0, leaves))
}
/// `clear_by` is never less than how far off the thing is, less this: the ring round the ship's room and all the thing reaches, and a hair for the sums' own roundings.
fn round_all(half: [f64; 2], [hard, leaves]: [f64; 2]) -> f64 {
    (half[0] + ROOM).hypot(half[1] + ROOM) + hard.max(leaves) + 1e-6
}
/// A picture between four corners of the window (its top left, top right, bottom left, bottom right) in so many pieces across and down, from its near corner to its far one.
fn pieces(p: &mut crate::hud_painter::Painter, [a, b, c, d]: &[[f64; 2]; 4], [across, down]: [usize; 2], [near, far]: [[f32; 2]; 2]) {
    let at = |s: f64, t: f64| [0, 1].map(|k| (a[k] + (b[k] - a[k]) * s) * (1.0 - t) + (c[k] + (d[k] - c[k]) * s) * t);
    for i in 0..across {
        for j in 0..down {
            let ([s0, s1], [t0, t1]) = ([i, i + 1].map(|v| v as f64 / across as f64), [j, j + 1].map(|v| v as f64 / down as f64));
            let of = |s: f64, t: f64| [near[0] + (far[0] - near[0]) * s as f32, near[1] + (far[1] - near[1]) * t as f32];
            p.picture([at(s0, t0), at(s1, t0), at(s0, t1)], (of(s0, t0), of(s1, t1)), 1.0);
        }
    }
}
fn across([a, b, ..]: &[[f64; 2]; 4]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
/// How much of what the eye sees is the block's, as far as it may reach (across, from and to; up, from and to; points): its sides, its ground eased no higher or lower than so far.
fn seen_box(v: &View) -> [f64; 4] {
    if let Some(f) = &v.flat {
        return [-f.span[0], f.span[0], -f.span[1], f.span[1]];
    }
    let mut box_ = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for k in 0..8 {
        let q = [if k & 1 == 0 { -SIDE } else { SIDE }, if k & 2 == 0 { -EASE } else { EASE }, if k & 4 == 0 { -SIDE } else { SIDE }];
        if let Some(([x, y], _)) = v.projected(q) {
            box_ = [box_[0].min(x - 2.0), box_[1].max(x + 2.0), box_[2].min(y - 2.0), box_[3].max(y + 2.0)];
        }
    }
    box_
}
/// Four columns of three (the last where it is) after a four by four, by columns.
fn within(to: &[P3; 4], at: &[f32; 16]) -> [f32; 16] {
    core::array::from_fn(|n| {
        let (c, r) = (n / 4, n % 4);
        if r == 3 { at[n] } else { (0..4).map(|k| to[k][r] * f64::from(at[4 * c + k])).sum::<f64>() as f32 }
    })
}
/// From the block's frame to its picture seen from straight above; from the ship's own, m (right, up over the spot's ground, ahead), to its panel, its nose to the right: what is to its
/// starboard the nearest.
fn from_above([x0, x1, y0, y1]: [f64; 4]) -> [f32; 16] {
    let (sx, sy, deep) = (2.0 / (x1 - x0), 2.0 / (y1 - y0), 0.4 / (2.0 * EASE));
    [sx, 0.0, 0.0, 0.0, 0.0, 0.0, -deep, 0.0, 0.0, sy, 0.0, 0.0, -0.5 * (x0 + x1) * sx, -0.5 * (y0 + y1) * sy, 0.5, 1.0].map(|v| v as f32)
}
fn from_aside(a: &Aside) -> [f32; 16] {
    let (sx, sy) = (1.0 / a.span[0], 2.0 / a.span[1]);
    [0.0, 0.0, -0.01, 0.0, 0.0, sy, 0.0, 0.0, sx, 0.0, 0.0, 0.0, 0.0, a.low * sy - 1.0, 0.5, 1.0].map(|v| v as f32)
}

/// From the block's frame to its picture, for its eye (its height's sine and cosine, how far it is, points) and so much of what it sees (across, from
/// and to; up, from and to; points as the window has them): columns of four. Its depth from 0 at a fifth of its distance to 1 at three times it.
pub fn see((s, c, w): (f64, f64, f64), [x0, x1, y0, y1]: [f64; 4]) -> [f32; 16] {
    let (cx, cy, hx, hy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (x1 - x0), 0.5 * (y1 - y0));
    let (near, far) = (0.2 * w, 3.0 * w);
    let (a, b) = (far / (far - near), -far * near / (far - near));
    let rows =
        [[w / hx, cx * s / hx, -cx * c / hx, -cx * w / hx], [0.0, (w * c + cy * s) / hy, (w * s - cy * c) / hy, -cy * w / hy], [0.0, -a * s, a * c, a * w + b], [0.0, -s, c, w]];
    core::array::from_fn(|k| rows[k % 4][k / 4] as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the picture's eye sees of a place is where the block's own reckoning puts it: the same place across and up its picture, nearer nearer.
    /// Seen ever so large (the owner's Tel'tak, one's head turned from its HUD: 10,880 px across, and the game fell, 2026-12-28), its picture is no larger than so much, and lies on the
    /// window as large as it is seen.
    #[test]
    fn its_picture_has_a_most() {
        let shown = crate::hud_holo::tests::view(25.0).shown;
        let wide = |unit: f64| {
            let v = View::of(25.0, ([792.0, 700.0], [1.0, 0.0], [0.0, -1.0], unit), shown, 0.0);
            let mut p = Pictured::default();
            p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (&crate::hud_holo::BLUE, [1.0; 2]));
            assert!(p.size.iter().all(|s| f64::from(*s) <= FINEST + f64::from(STEP)), "{unit}: {:?}", p.size);
            (p.corners[1][0] - p.corners[0][0], p.used[0])
        };
        let (one, many) = (wide(1.0), wide(40.0));
        assert!((many.0 / one.0 - 40.0).abs() < 1e-6 && many.1 > one.1, "{one:?} {many:?}");
        assert!((f64::from(one.1) - FINE * one.0).abs() <= 1.0, "two pixels of it for one of the window's");
    }
    #[test]
    fn the_picture_sees_as_the_block_does() {
        let v = crate::hud_holo::tests::view(25.0);
        let mut p = Pictured::default();
        p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (&crate::hud_holo::BLUE, [1.0; 2]));
        let m = p.block.see;
        let clip = |q: P3| -> [f64; 4] { core::array::from_fn(|r| (0..4).map(|c| f64::from(m[c * 4 + r]) * [q[0], q[1], q[2], 1.0][c]).sum()) };
        let mut depths = Vec::new();
        for q in [[0.0, 0.0, 0.0], [100.0, 30.0, -100.0], [-110.0, -40.0, 110.0], [0.0, 60.0, 120.0]] {
            let (on, _) = v.seen(q).expect("seen");
            let c = clip(q);
            let (x, y, z) = (c[0] / c[3], c[1] / c[3], c[2] / c[3]);
            assert!(x.abs() <= 1.0 && y.abs() <= 1.0 && (0.0..=1.0).contains(&z), "{q:?}: {x} {y} {z}");
            // (Across its picture as the window has it, then on the window from its corners.)
            let (u, t) = (0.5 * (x + 1.0), 0.5 * (1.0 - y));
            let [a, b, cc] = p.corners;
            let w = [a[0] + u * (b[0] - a[0]) + t * (cc[0] - a[0]), a[1] + u * (b[1] - a[1]) + t * (cc[1] - a[1])];
            assert!((w[0] - on[0]).abs() < 0.01 && (w[1] - on[1]).abs() < 0.01, "{q:?}: {w:?} against {on:?}");
            depths.push((v.seen(q).expect("seen").1, z));
        }
        depths.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(depths.windows(2).all(|w| w[0].1 < w[1].1), "{depths:?}");
        assert!(p.size[0] % STEP == 0 && p.size[0] >= p.used[0] && p.used[0] > 200);
    }

    /// A tree is told where it stands on the block, as high as the block eases it, its shape kept.
    #[test]
    fn a_tree_is_told_where_it_stands() {
        let v = crate::hud_holo::tests::view(25.0);
        let mut p = Pictured::default();
        p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (&crate::hud_holo::BLUE, [1.0; 2]));
        let tree = |which: u32, tall: f64| Tree { which, turn: 0.5, size: 1.2, lies: false, south: false, tall };
        let st = |at: [f64; 2]| Stands { at, foot: 0.0, form: crate::hud_stands::Form::Round { wide: 1.0, high: 1.0 }, what: "TREES", drawn: true, tree: None };
        let (shown, ahead) = (v.shown.at, v.shown.ahead);
        let at = |a: f64, b: f64| [shown[0] - a * ahead[1] + b * ahead[0], shown[1] + a * ahead[0] + b * ahead[1]];
        p.tree(&v, (&st(at(5.0, 10.0)), &tree(3, 4.0)), 0.0, (false, 1.0));
        p.tree(&v, (&st(at(-8.0, 2.0)), &tree(1, 40.0)), 2.0, (true, 1.0));
        p.tree(&v, (&st(at(20.0, 20.0)), &tree(2, 4.0)), 0.0, (false, 1.0));
        assert_eq!(p.stood.len(), 2, "none past its sides");
        let (low, tall) = (&p.stood[0], &p.stood[1]);
        assert_eq!((low.which, tall.which), (3, 1));
        assert!((low.place[0] as f64 - 5.0 * v.k).abs() < 1e-3 && (low.place[2] as f64 - 10.0 * v.k).abs() < 1e-3 && low.place[1].abs() < 1e-3);
        assert!(low.how[1] > 0.9 && tall.how[1] < 0.5 && tall.how[2] == 1.0, "{:?} {:?}", low.how, tall.how);
        assert!((f64::from(tall.place[1]) + f64::from(tall.how[1]) * 40.0 * v.k - v.lift(42.0)).abs() < 1e-3);
    }

    /// Ground where a ship would find something standing in its room is told as held, by as much as it is; past a tree's reach it is clear; past what is told of what stands, held.
    #[test]
    fn its_ground_says_where_a_ship_would_be_clear() {
        use crate::hud_stands::{Form, Room, SHARES};
        let tree = Stands { at: [100.0, 40.0], foot: 0.0, form: Form::Crown { low: 2.0, high: 10.0, wide: 2.0, trunk: 0.3 }, what: "TREES", drawn: true, tree: None };
        for radius in [RADII[0], RADII[4]] {
            let v = crate::hud_holo::tests::view(0.7 * radius);
            let room = Room { at: v.shown.at, ahead: v.shown.ahead, craft: v.shown.craft };
            let mut r = Relief::default();
            let k = RADII.iter().position(|r| *r == radius).expect("one of its radii");
            while r.beat((world::worlds::Which::gate(3000), world::moment::Chart::default(), k), v.shown.at, &mut |_| Some((0.0, false))) > 0 {}
            for _ in 0..SHARES {
                r.stood(&room, &mut |out| out(tree));
            }
            let mut p = Pictured::default();
            p.ground(&r, &v);
            let size = 1.0 / f64::from(p.block.land[2]);
            for i in 0..PLACES {
                for j in 0..PLACES {
                    let [_, clear, _, known] = p.land[i * PLACES + j];
                    let at = [v.shown.at[0] + (i as f64 - f64::from(p.block.land[0])) * size, v.shown.at[1] + (j as f64 - f64::from(p.block.land[1])) * size];
                    if known > 0.5 && clear.abs() > 1e-3 {
                        let off = (at[0] - 100.0).hypot(at[1] - 50.0);
                        let holds = Room { at, ..room }.holds(&tree) || off > KEPT - 6.0;
                        assert_eq!(clear < 0.0, holds, "{at:?}, {off} m off: {clear}");
                    }
                }
            }
        }
    }

    /// The places and the things left out change nothing: the same to the last bit as every thing worked out at every place, in a thick wood, on each of its radii.
    #[test]
    fn its_ground_is_the_same_with_what_cannot_matter_left_out() {
        use crate::hud_stands::{Form, Room, SHARES};
        // (A wood of 3 m between its trees, each a little off its place, and a rock and a wall now and then.)
        let mut wood = Vec::new();
        for n in 0..4900_u32 {
            let chance = |k: u32| f64::from((n * 7919 + k * 104_729).wrapping_mul(2_654_435_761) >> 12) / f64::from(1_u32 << 20);
            let at = [100.0 + 3.0 * (f64::from(n % 70) - 35.0 + chance(1)), 50.0 + 3.0 * (f64::from(n / 70) - 35.0 + chance(2))];
            let form = match n % 11 {
                0 => Form::Round { wide: 0.3 + 2.0 * chance(3), high: 3.0 * chance(4) },
                1 => Form::Block { half: [0.2 + chance(3), 0.2 + 3.0 * chance(5)], turn: 6.0 * chance(4), high: 2.0 },
                _ => Form::Crown { low: 6.0 * chance(3), high: 14.0, wide: 0.5 + 3.0 * chance(4), trunk: 0.1 + 0.4 * chance(5) },
            };
            wood.push(Stands { at, foot: 0.0, form, what: "TREES", drawn: true, tree: None });
        }
        let mut lowered = 0;
        for (k, radius) in RADII.into_iter().enumerate() {
            let v = crate::hud_holo::tests::view(0.7 * radius);
            let room = Room { at: v.shown.at, ahead: v.shown.ahead, craft: v.shown.craft };
            let (mut r, mut bare) = (Relief::default(), Relief::default());
            for r in [&mut r, &mut bare] {
                while r.beat((world::worlds::Which::gate(3000), world::moment::Chart::default(), k), v.shown.at, &mut |p| Some((0.01 * p[0], p[1] > 90.0))) > 0 {}
            }
            for share in 0..SHARES {
                r.stood(&room, &mut |out| wood.iter().skip(share).step_by(SHARES).for_each(|s| out(*s)));
            }
            let (mut p, mut plain) = (Pictured::default(), Pictured::default());
            p.ground(&r, &v);
            plain.ground(&bare, &v);
            let [wide, tall, long] = outline(v.shown.craft);
            let (half, size) = ([0.5 * wide, 0.5 * long], radius / CELLS as f64);
            let from = v.shown.at.map(|c| (c / size).floor() as i64 - (PLACES as i64 / 2 - 1));
            for s in r.stands_round(v.shown.at, KEPT).filter(|s| s.form.top() > LOW) {
                let (hard, leaves) = s.form.reaches(tall + HEADROOM);
                let most = half[0].hypot(half[1]) + ROOM + hard.max(leaves) + 2.0 + 2.0 * size;
                for (n, to) in plain.land.iter_mut().enumerate() {
                    let c = [(from[0] + (n / PLACES) as i64) as f64 * size, (from[1] + (n % PLACES) as i64) as f64 * size];
                    if (c[0] - s.at[0]).abs() > most || (c[1] - s.at[1]).abs() > most {
                        continue;
                    }
                    let (o, q) = (v.own(s.at), v.own(c));
                    let clear = clear_by([o[0] - q[0], o[1] - q[1]], half, [hard, leaves]) as f32;
                    lowered += usize::from(clear < to[1]);
                    to[1] = to[1].min(clear);
                }
            }
            for (n, (a, b)) in p.land.iter().zip(&plain.land).enumerate() {
                assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits), "place {n} of the {radius} m plate: {a:?} against {b:?}");
            }
        }
        assert!(lowered > 2000, "its trees near enough to tell: {lowered}");
    }

    /// As it widens past what one grid holds, its ground and its lines are where they were: the next grid's are what the last had come to.
    #[test]
    fn nothing_jumps_as_one_grid_gives_way_to_the_next() {
        // (The land as the picture has it at a place of the chart, as `holo_land.wgsl` reads it.)
        let seen = |p: &Pictured, at: [f64; 2], v: &View| {
            let [x, z, each, _] = p.block.land.map(f64::from);
            let q = [x + (at[0] - v.shown.at[0]) * each, z + (at[1] - v.shown.at[1]) * each];
            let (i, t) = (q.map(|c| c.floor() as usize), q.map(f64::fract));
            let high = t.map(|t| [-t * t * t + 2.0 * t * t - t, 3.0 * t * t * t - 5.0 * t * t + 2.0, -3.0 * t * t * t + 4.0 * t * t + t, t * t * t - t * t].map(|w| 0.5 * w));
            let rest = t.map(|t| [(1.0 - t).powi(3), 3.0 * t * t * t - 6.0 * t * t + 4.0, -3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0, t * t * t].map(|w| w / 6.0));
            let land = |n: usize| p.land[(i[0] + n / 4 - 1) * PLACES + i[1] + n % 4 - 1];
            let of = |w: &[[f64; 4]; 2], k: usize| -> f64 { (0..16).map(|n| w[0][n / 4] * w[1][n % 4] * f64::from(land(n)[k])).sum() };
            [of(&high, 0), of(&rest, 1), of(&rest, 2)]
        };
        let laid = |radius: f64| {
            let (v, mut r, mut p) = (crate::hud_holo::tests::view(radius), Relief::default(), Pictured::default());
            let land = |c: [f64; 2]| (6.0 * (c[0] / 23.0).sin() + 4.0 * (c[1] / 17.0).cos(), c[1] > 62.0);
            while r.beat((world::worlds::Which::gate(3000), world::moment::Chart::default(), Relief::grid_for(radius)), v.shown.at, &mut |c| Some(land(c))) > 0 {}
            p.ground(&r, &v);
            (v, p)
        };
        for edge in [RADII[0], RADII[1]] {
            let ((v, before), (w, after)) = (laid(edge), laid(1.002 * edge));
            assert!(after.block.land[2] < 0.6 * before.block.land[2], "another grid");
            for n in 0..400 {
                let off = [f64::from(n % 20) - 9.7, f64::from(n / 20) - 9.7].map(|c| 0.07 * edge * c);
                let at = [v.shown.at[0] + off[0], v.shown.at[1] + off[1]];
                let (a, b) = (seen(&before, at, &v), seen(&after, at, &w));
                assert!((a[0] - b[0]).abs() < 0.12 && (a[2] - b[2]).abs() < 0.02, "{at:?}: {a:?} then {b:?}");
            }
            // (Its lines: those between are all there as it begins, none as it ends; the next one's between are the last one's own.)
            assert!(before.block.line[3] < 0.01 && after.block.line[3] > 0.99 && after.block.lines[2] == 2.0 * before.block.lines[2]);
        }
    }

    /// The ship's parts are where the ship is: over the spot, as high as it is, its nose ahead, as large as the block has a metre.
    #[test]
    fn the_ship_is_its_own_model_where_it_is() {
        let v = crate::hud_holo::tests::view(25.0);
        let mut p = Pictured::default();
        p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (&crate::hud_holo::BLUE, [1.0; 2]));
        let here = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let craft = v.shown.craft;
        p.part(&v, &On::flown(&v), ((0, 7), here));
        assert_eq!((p.parts.0.as_slice(), p.parts.1.len()), (&[(0, 7)][..], 1), "seen on the block alone");
        let by = |m: [f32; 16], q: P3| -> [f64; 3] { core::array::from_fn(|r| (0..4).map(|c| f64::from(m[4 * c + r]) * [q[0], q[1], q[2], 1.0][c]).sum()) };
        let to = |q: P3| by(p.parts.1[0].at, q);
        let shape = craft.shape();
        // (Its feet, in its model's own frame.)
        let feet = to([0.0, shape.over - shape.stands, 0.0]);
        assert!(feet[0].abs() < 1e-3 && (feet[1] - v.lift(v.shown.high)).abs() < 1e-3 && feet[2].abs() < 1e-3, "{feet:?}");
        let (nose, port) = (to([0.0, 0.0, 4.0]), to([1.5, 0.0, 0.0]));
        assert!((nose[2] - 4.0 * v.k).abs() < 1e-3 && (port[0] + 1.5 * v.k).abs() < 1e-3, "{nose:?} {port:?}");
        // (Another, of any craft, 12 m ahead, stood 1 m over the spot's ground: there, by its own model, as another; in the way, once nearer; none far off.)
        for other in sim::craft::ALL {
            let stood = |ahead: f64| {
                let [x, z] = v.chart([0.0, ahead]);
                sim::ship::Body::parked_as(other, [x, v.under + 1.0, z], 0.4)
            };
            let on = On::other(&v, &stood(22.0)).expect("on the block");
            let mut p = Pictured::default();
            p.part(&v, &on, ((2, 5), here));
            let shape = other.shape();
            let feet = by(p.parts.1[0].at, [0.0, shape.over - shape.stands, 0.0]);
            assert!(feet[0].abs() < 1e-3 && (feet[1] - v.lift(1.0)).abs() < 1e-3 && (feet[2] - 22.0 * v.k).abs() < 1e-3, "{other:?}: {feet:?}");
            assert_eq!((p.parts.0[0], p.parts.1[0].how[1], On::other(&v, &stood(5.0)).map(|o| o.kind)), ((2, 5), 1.0, Some(2.0)), "{other:?}");
            assert!(On::other(&v, &stood(90.0)).is_none());
        }
    }
}
