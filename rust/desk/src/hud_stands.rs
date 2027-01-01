//! What stands round the jumper, whatever it is, as its relief in hover shows it and as its landing counts it (rust/docs/systems/the-jumpers-hud.md,
//! phase 3): each thing told as its foot and one of three forms. Its sources are all here, in `around`: a thing of a new kind (a building, a ruin) is
//! told there the same way, and the relief shows it and counts it.
use core::f64::consts::PI;
use forms::things::stone_of;
use sim::craft::Craft;
use world::map::ways::{V3, dot};
use world::moment::Chart;
use world::patch::trees::{CELL, TILE, Tile};
use world::worlds::Placed;

/// How many shares the things are told in, one a frame, in turn.
pub const SHARES: usize = 4;
/// What stands lower than this over its foot (m) is no matter to set down on.
pub const LOW: f64 = 0.4;
/// The jumper's own outline on the ground (m, long, wide and tall: `forms::jumper::shape`), the room a ship keeps round it to set down and over its roof.
pub const LONG: f64 = 9.11;
pub const WIDE: f64 = 3.61;
pub const TALL: f64 = 2.75;
pub const ROOM: f64 = 1.0;
pub const HEADROOM: f64 = 0.5;
/// A ship's outline on the ground, m: how wide, how tall, how long.
pub fn outline(craft: Craft) -> [f64; 3] {
    craft.numbers().room
}

/// A thing's form, m over its foot: a crown on a stem (a tree: its crown's foot and top, how far it reaches round, its trunk's radius at its foot);
/// round (a rock, a bush:
/// how far it reaches round its middle, how high it stands); a block (what is built: half its size across and along, turned so on the chart, radians;
/// how high).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Crown { low: f64, high: f64, wide: f64, trunk: f64 },
    Round { wide: f64, high: f64 },
    Block { half: [f64; 2], turn: f64, high: f64 },
}
impl Form {
    /// How high it stands over its foot.
    pub fn top(self) -> f64 {
        match self {
            Form::Crown { high, .. } | Form::Round { high, .. } | Form::Block { high, .. } => high,
        }
    }
    /// How far round its middle it reaches on the ground, at the most.
    pub fn reach(self) -> f64 {
        match self {
            Form::Crown { wide, .. } | Form::Round { wide, .. } => wide,
            Form::Block { half, .. } => half[0].hypot(half[1]),
        }
    }
    /// How far round its middle it reaches lower than so high over its foot: what is hard (a trunk, a rock, a wall), and its leaves (none over it).
    pub fn reaches(self, high: f64) -> (f64, f64) {
        match self {
            Form::Crown { low, wide, trunk, .. } => (trunk, if low < high { wide } else { 0.0 }),
            _ => (self.reach(), 0.0),
        }
    }
}
/// Something standing: where its middle is on the chart (m), its foot (m over the gate's ground), its form, the word a landing is refused by,
/// whether the relief draws its form (the gate has its own mark, a ship its own model), and a tree's model (the hologram draws a tree near by it: `hud_pictured.rs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub at: [f64; 2],
    pub foot: f64,
    pub form: Form,
    pub what: &'static str,
    pub drawn: bool,
    pub tree: Option<Tree>,
}
/// A tree's model as the forest draws it: which of its pool, its turn on the chart (radians), its size, whether it lies, whether it grows on the
/// planet's southern half; how tall it stands (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub which: u32,
    pub turn: f32,
    pub size: f32,
    pub lies: bool,
    pub south: bool,
    pub tall: f64,
}

/// What the things are asked round: its world and chart; the place under the jumper on the chart (m) and how far round it (m); which share of them this
/// frame; the place's way (the map's frame) and its cell on the planet's lattice (its face, its cells), and how a cell's way there lies on the chart (m a
/// cell, along its face's two ways): those of its face laid on the chart by these alone, those of another face by their way, once near.
#[derive(Clone, Copy)]
pub struct Near<'a> {
    p: &'a Placed,
    chart: &'a Chart,
    pub at: [f64; 2],
    pub reach: f64,
    pub share: usize,
    way: V3,
    face: usize,
    cell: [f64; 2],
    along: [[f64; 2]; 2],
}
impl Near<'_> {
    /// Round a place of the chart, on a world's lattice.
    pub fn of<'a>(p: &'a Placed, chart: &'a Chart, at: [f64; 2], (reach, share): (f64, usize)) -> Near<'a> {
        let r = p.globe.radius;
        let way = p.globe.to_map(chart.way(at, r));
        let (face, i, j) = p.lattice.cell(way);
        let flat = |i: f64, j: f64| chart.flat(p.globe.from_map(p.lattice.way(face, i, j)), r);
        let (o, a, b) = (flat(i, j), flat(i + 1.0, j), flat(i, j + 1.0));
        let along = [[a[0] - o[0], a[1] - o[1]], [b[0] - o[0], b[1] - o[1]]];
        Near { p, chart, at: o, reach, share, way: way.map(|v| v / dot(way, way).sqrt()), face, cell: [i, j], along }
    }
    /// Whether a tile of things may hold some near: of its face, its cells within reach; of another, its middle as near as its angle and its size.
    fn holds(&self, t: Tile) -> bool {
        let side = f64::from(TILE) / f64::from(t.what.fine());
        let (from, to) = ([f64::from(t.i) * side, f64::from(t.j) * side], [f64::from(t.i + 1) * side, f64::from(t.j + 1) * side]);
        if t.face == self.face {
            let most = self.most();
            return (0..2).all(|k| to[k] >= self.cell[k] - most && from[k] <= self.cell[k] + most);
        }
        let way = self.p.lattice.way(t.face, 0.5 * (from[0] + to[0]), 0.5 * (from[1] + to[1]));
        dot(way, self.way) >= ((self.reach + side * CELL) / self.p.globe.radius).min(PI).cos()
    }
    /// How many cells of its face it reaches either way.
    fn most(&self) -> f64 {
        self.reach / self.along[0][0].hypot(self.along[0][1]).min(self.along[1][0].hypot(self.along[1][1])).max(1e-6) + 1.0
    }
    /// Where a place of a face's cells is on the chart, if it is near.
    fn on(&self, face: usize, [i, j]: [f64; 2]) -> Option<[f64; 2]> {
        let at = if face == self.face {
            let (di, dj, most) = (i - self.cell[0], j - self.cell[1], self.most());
            if di.abs() > most || dj.abs() > most {
                return None;
            }
            [self.at[0] + di * self.along[0][0] + dj * self.along[1][0], self.at[1] + di * self.along[0][1] + dj * self.along[1][1]]
        } else {
            // (Over its face's edge: by its way, once it is as near as its angle.)
            let way = self.p.lattice.way(face, i, j);
            if dot(way, self.way) < (self.reach / self.p.globe.radius).cos() {
                return None;
            }
            self.chart.flat(self.p.globe.from_map(way), self.p.globe.radius)
        };
        ((at[0] - self.at[0]).hypot(at[1] - self.at[1]) <= self.reach).then_some(at)
    }
}

/// A ship standing there, as its room holds it: the relief shows it by its own model (`switched.rs`, `holo_drawn`).
pub fn parked(b: &sim::ship::Body) -> Stands {
    let ([cos, sin], half) = (b.round(), [b.shape().lies[1], 0.5 * b.shape().size[2]]);
    Stands { at: [b.at[0], b.at[2]], foot: f64::NAN, form: Form::Block { half, turn: sin.atan2(cos), high: b.craft.spec().tall }, what: b.craft.spec().sign, drawn: false, tree: None }
}
/// Everything standing near, this frame's share of it: the trees near (their pool's models grown), the big things lying among them, and the gate
/// (its place on the chart; on its own chart, its ring and its DHD where they stand, `sim::met::gate_built`'s). A thing of a new kind is told here.
pub fn around(forest: &crate::forest::Forest, ((gate, at_gate), moored): (([f64; 2], bool), Option<&crate::berths::Berths>), near: &Near<'_>, out: &mut dyn FnMut(Stands)) {
    for t in forest.tiles().filter(|(t, _)| near.holds(*t)).flat_map(|(_, trees)| trees.iter().skip(near.share).step_by(SHARES)) {
        let (Some(at), Some((which, m, trunk))) = (near.on(t.face, t.cell), forest.model(t.tree)) else { continue };
        let (k, [x, y, z], [sx, sy, sz]) = (t.size, m.crown, m.crown_size);
        // (Its own height and breadth: `Standing::shape`.)
        let [_, up, out_] = t.shape().map(|s| s * k);
        let form = if m.lies {
            // (Fallen: a log as long as it reaches, as high as it is thick.)
            Form::Round { wide: m.radius * out_, high: 2.0 * trunk * up }
        } else if [x, y, z, sx, sy, sz].iter().all(|v| v.is_finite()) {
            Form::Crown { low: (y - sy) * up, high: (y + sy) * up, wide: sx.max(sz) * out_, trunk: trunk * out_ }
        } else {
            // (No leaves: as high as it goes, its branches half as wide as its ball.)
            Form::Crown { low: 0.4 * m.top * up, high: m.top * up, wide: 0.5 * m.radius * out_, trunk: trunk * out_ }
        };
        let tree = Tree { which: which as u32, turn: t.turn as f32, size: t.size as f32, lies: m.lies, south: t.south, tall: m.top * k };
        out(Stands { at, foot: t.foot, form, what: "TREES", drawn: true, tree: Some(tree) });
    }
    let things = forest.things();
    for l in things.big_tiles().filter(|(t, _)| near.holds(*t)).flat_map(|(_, lying)| lying.iter().skip(near.share).step_by(SHARES)) {
        let (Some(at), Some(ball)) = (near.on(l.face, l.cell), things.ball(l.kind)) else { continue };
        let what = if stone_of(l.kind).is_some() { "ROCKS" } else { "BUSHES" };
        let form = Form::Round { wide: ball.radius * l.size, high: (ball.centre[1] + ball.radius) * l.size };
        out(Stands { at, foot: l.foot, form, what, drawn: true, tree: None });
    }
    // (The other ships, where they stand.)
    for s in moored.iter().flat_map(|m| &m.all).map(|b| &b.pilot.flying.ship).filter(|b| b.touching && near.share == 0).map(parked) {
        if (s.at[0] - near.at[0]).hypot(s.at[1] - near.at[1]) < near.reach + s.form.reach() {
            out(s);
        }
    }
    if near.share != 0 || (gate[0] - near.at[0]).hypot(gate[1] - near.at[1]) > near.reach + GATE.0 {
        return;
    }
    let gated = |at: [f64; 2], wide: f64, high: f64| Stands { at, foot: f64::NAN, form: Form::Round { wide, high }, what: "THE GATE", drawn: false, tree: None };
    if at_gate {
        let [x, z, _] = forms::dhd::told::SPOT;
        out(gated(gate, GATE.1, GATE.2));
        out(gated([gate[0] + x, gate[1] + z], DHD.0, DHD.1));
    } else {
        out(gated(gate, GATE.0, GATE.2));
    }
}
/// The gate's room (m): round its ring and its DHD, which way it faces not known; round its ring alone; how high it stands. Its DHD's, round it.
const GATE: (f64, f64, f64) = (7.7, 3.6, 6.7);
const DHD: (f64, f64) = (1.5, 1.2);

/// The ship's room on the ground: where its middle is on the chart, its heading there (a level unit way), which ship.
#[derive(Clone, Copy, Debug, Default)]
pub struct Room {
    pub at: [f64; 2],
    pub ahead: [f64; 2],
    pub craft: Craft,
}
impl Room {
    /// Whether a thing stands in it: higher than `LOW`, what of it is lower than its roof and headroom coming within it, what is hard within its room
    /// round it, leaves within its own outline.
    pub fn holds(&self, s: &Stands) -> bool {
        let [wide, tall, long] = outline(self.craft);
        let (hard, leaves) = s.form.reaches(tall + HEADROOM);
        if s.form.top() <= LOW {
            return false;
        }
        let d = [s.at[0] - self.at[0], s.at[1] - self.at[1]];
        let [fx, fz] = self.ahead;
        let (along, across) = (d[0] * fx + d[1] * fz, -d[0] * fz + d[1] * fx);
        let off = |room: f64| (along.abs() - (0.5 * long + room)).max(0.0).hypot((across.abs() - (0.5 * wide + room)).max(0.0));
        off(ROOM) < hard || off(0.0) < leaves
    }
    /// What stands in it as its mark on the land shows it: right of its middle and ahead of it, how far round it is in the way, m.
    pub fn shows(&self, s: &Stands) -> [f64; 3] {
        let (hard, leaves) = s.form.reaches(outline(self.craft)[1] + HEADROOM);
        let (d, [fx, fz]) = ([s.at[0] - self.at[0], s.at[1] - self.at[1]], self.ahead);
        [-d[0] * fz + d[1] * fx, d[0] * fx + d[1] * fz, hard.max(leaves).max(0.4)]
    }
    /// Half of its length and of its breadth on the ground, with the room it keeps, m.
    pub fn half(&self) -> [f64; 2] {
        let [wide, _, long] = outline(self.craft);
        [0.5 * long + ROOM, 0.5 * wide + ROOM]
    }
    /// Its corners, middles of its sides and middle on the chart, three rows across, each from its back to its nose: where its ground is read for how it slopes and whether it is the sea.
    pub fn points(&self) -> [[f64; 2]; 9] {
        let [fx, fz] = self.ahead;
        let [l, w] = self.half();
        core::array::from_fn(|k| {
            let (a, b) = ((k % 3) as f64 - 1.0, (k / 3) as f64 - 1.0);
            [self.at[0] + a * l * fx - b * w * fz, self.at[1] + a * l * fz + b * w * fx]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree, a rock or a block in the jumper's room refuses it, one beside it or low does not; its room is along its heading.
    #[test]
    fn what_stands_in_its_room_refuses_it() {
        let room = Room { at: [10.0, 20.0], ahead: [0.0, -1.0], ..Room::default() };
        let crown = |at: [f64; 2], middle: f64| Stands {
            at,
            foot: 0.0,
            form: Form::Crown { low: middle - 2.5, high: middle + 2.5, wide: 2.5, trunk: 0.3 },
            what: "TREES",
            drawn: true,
            tree: None,
        };
        let tree = |at: [f64; 2]| crown(at, 4.5);
        // (Ahead along -z: 4.6 m of it before its middle, 1.8 aside, a crown of 2.5 m; a metre more of room for what is hard.)
        assert!(room.holds(&tree([10.0, 20.0 - 6.8])), "a crown reaching into it ahead");
        assert!(!room.holds(&tree([10.0, 20.0 - 7.2])), "one 7.2 m ahead, its leaves within its room, not its outline");
        assert!(room.holds(&tree([10.0 + 4.2, 20.0])), "one 4.2 m aside");
        assert!(!room.holds(&tree([10.0 + 4.4, 20.0])), "one 4.4 m aside");
        // (A crown high over its roof: its trunk alone.)
        assert!(!room.holds(&crown([10.0 + 5.0, 20.0], 9.0)), "a crown over its roof, 5 m aside");
        assert!(room.holds(&crown([10.0 + 3.0, 20.0], 9.0)), "its trunk 3 m aside");
        let rock = |high: f64| Stands { at: [11.0, 21.0], foot: 0.0, form: Form::Round { wide: 0.5, high }, what: "ROCKS", drawn: true, tree: None };
        assert!(room.holds(&rock(0.8)) && !room.holds(&rock(0.3)), "a rock under 0.4 m is no matter");
        let built = Stands { at: [10.0, 30.0], foot: 0.0, form: Form::Block { half: [4.0, 4.0], turn: 0.0, high: 3.0 }, what: "BUILT", drawn: true, tree: None };
        assert!(room.holds(&built), "a block reaching it from behind");
        let p = room.points();
        assert_eq!(p[4], [10.0, 20.0]);
        assert!((p[0][1] - (20.0 + 5.555)).abs() < 1e-9 && (p[2][1] - (20.0 - 5.555)).abs() < 1e-9, "its ends along its heading: {p:?}");
    }

    /// The forms: how high each stands, how far it reaches.
    #[test]
    fn a_form_s_top_and_reach() {
        let crown = Form::Crown { low: 5.0, high: 9.0, wide: 2.0, trunk: 0.4 };
        assert_eq!(crown.top(), 9.0);
        assert_eq!((crown.reaches(4.0), crown.reaches(6.0)), ((0.4, 0.0), (0.4, 2.0)), "under its crown, its trunk");
        assert_eq!(Form::Round { wide: 1.0, high: 0.7 }.reach(), 1.0);
        assert!((Form::Block { half: [3.0, 4.0], turn: 0.3, high: 5.0 }.reach() - 5.0).abs() < 1e-12);
    }
}
