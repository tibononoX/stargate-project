//! Where a cave has room and where there is rock (docs/rust-plan/27-caves/09-the-walls-field.md): its two sheets' room, and as much more as its rock went back there,
//! by its beds, its cracks and the blocks that fell. Never less than the sheets': whoever walks by them never walks through rock.
use base::sums::mix;
use core::cell::OnceCell;

use super::build::{Build, FAR, Post, toward};
use super::sheets::{Hollowed, STEP, Sheets, length_of};

/// The most it goes past its sheets' room, m.
pub const MOST: f64 = FAR;
/// Its middle is no higher over its floor than this many times how high its passage is, under the open sky or in a hall.
const MIDDLE: f64 = 0.9;
/// How often the way to a place is halved to find where its sheets end.
const EDGED: usize = 7;
/// Under so much rock, m, none of it went back; under more, at the most so much a metre.
const THIN: f64 = 0.3;
const WEARS: f64 = 0.5;
/// A hole in its roof and its ragged edge end so far from its middle, of how wide it is.
const CLEAR: f64 = 1.35;

/// The land over a cave, as high as told each `APART` along x and z.
pub struct Land {
    from: [f64; 2],
    wide: usize,
    high: Vec<f64>,
}
impl Land {
    const APART: f64 = 1.0;
    /// As `told` has it at places, all asked at once.
    pub fn over(of: &dyn Hollowed, told: impl FnOnce(&[[f64; 2]]) -> Vec<f64>) -> Land {
        let ends = [0, 1].map(|k| {
            let (a, b) = of.line().at.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k])));
            let reach = of.widest() + MOST + 2.0;
            [a - reach, b + reach]
        });
        let [wide, deep] = ends.map(|[a, b]| ((b - a) / Land::APART) as usize + 2);
        let from = ends.map(|e| e[0]);
        let places: Vec<[f64; 2]> = (0..wide * deep).map(|n| [from[0] + (n % wide) as f64 * Land::APART, from[1] + (n / wide) as f64 * Land::APART]).collect();
        Land { from, wide, high: told(&places) }
    }
    /// How high it lies at a place, between those told.
    pub fn at(&self, at: [f64; 2]) -> f64 {
        let on: [f64; 2] = core::array::from_fn(|k| ((at[k] - self.from[k]) / Land::APART).max(0.0));
        let deep = self.high.len() / self.wide;
        let [a, b] = [(on[0] as usize).min(self.wide - 2), (on[1] as usize).min(deep - 2)];
        let [u, v] = [(on[0] - a as f64).min(1.0), (on[1] - b as f64).min(1.0)];
        let row = |b: usize| mix(self.high[b * self.wide + a], self.high[b * self.wide + a + 1], u);
        mix(row(b), row(b + 1), v)
    }
}

pub struct Field<'a> {
    pub of: &'a dyn Hollowed,
    pub build: Build,
    pub land: Land,
    /// By how far along its middle line, each `STEP`: its floor there, and the height of its middle.
    mids: Vec<[f64; 2]>,
}
impl<'a> Field<'a> {
    pub fn new(of: &'a dyn Hollowed, (seed, lava): (u32, bool), land: Land) -> Field<'a> {
        let mut last = [0.0, 1.0];
        let mids: Vec<[f64; 2]> = (0..of.line().at.len()).map(|k| {
            if let Some(h) = of.here([k as f64 * STEP, 0.0]) {
                last = [h.floor, h.floor + 0.5 * h.room().min(2.0 * MIDDLE * of.high().max(of.half_at(k as f64 * STEP)))];
            }
            last
        }).collect();
        let build = if lava {
            let floor = |of_it: f64| { let k = (of_it * of.line().at.len() as f64) as usize; (of.line().at[k], mids[k][0]) };
            Build::lava(seed, of.high(), [floor(0.35), floor(0.9)])
        } else {
            Build::new(seed)
        };
        Field { of, build, land, mids }
    }
    /// Its floor and its middle's height so far along.
    fn mid(&self, s: f64) -> [f64; 2] {
        let on = (s / STEP).clamp(0.0, (self.mids.len() - 1) as f64);
        let k = (on as usize).min(self.mids.len() - 2);
        core::array::from_fn(|i| mix(self.mids[k][i], self.mids[k + 1][i], on - k as f64))
    }
    /// What is the same all the way up over a place.
    pub fn column(&self, at: [f64; 3]) -> Column {
        self.along(at, self.of.line().beside([at[0], at[2]]))
    }
    /// The same a step or two from another, looked for by that one's stretch of its middle line alone.
    pub fn column_by(&self, c: &Column, at: [f64; 3]) -> Column {
        self.along(at, self.of.line().beside_near(c.s, [at[0], at[2]]))
    }
    fn along(&self, [x, _, z]: [f64; 3], [s, right]: [f64; 2]) -> Column {
        let line = self.of.line();
        let [mx, mz] = line.place([s, 0.0]);
        let own = self.of.here([s, right]);
        Column { at: [x, z], own, right, ledge: OnceCell::new(), land: self.land.at([x, z]), s, middle: [mx, mz], mid: self.mid(s), hall: ((self.of.half_at(s) / self.of.high() - 1.0) / 1.5).clamp(0.0, 1.0), post: self.build.post([x, z]) }
    }
    /// Its floor at its sheets' edge, on the way from its middle line to a place past it: it goes on as high under a wall that went back.
    fn ledge(&self, c: &Column) -> f64 {
        *c.ledge.get_or_init(|| self.edge([c.s, c.right]))
    }
    fn edge(&self, [s, right]: [f64; 2]) -> f64 {
        let from = s.min(self.of.line().long() - 2.0 * self.of.half_at(s));
        let (mut within, mut past, mut floor) = (0.0, 1.0, f64::MIN);
        for _ in 0..EDGED {
            let t = (within + past) / 2.0;
            if let Some(h) = self.of.here([mix(from, s, t), right * t]) { (within, floor) = (t, h.floor) } else { past = t }
        }
        floor
    }
    /// Whether there is room over a place at a height.
    pub fn room(&self, c: &Column, y: f64) -> bool {
        // (Its floor past its sheets' edge is long to find: asked for last.)
        c.told(y).unwrap_or_else(|| self.went(c, y)) == What::Room && (c.own.is_some() || y > self.ledge(c))
    }
    /// What is there.
    pub fn what(&self, c: &Column, y: f64) -> What {
        c.told(y).unwrap_or_else(|| if c.own.is_none() && y <= self.ledge(c) { What::Floor } else { self.went(c, y) })
    }
    /// What is there past its sheets' room, by how far its rock went back.
    fn went(&self, c: &Column, y: f64) -> What {
        let [floor, mid] = c.mid;
        let at = [c.at[0], y, c.at[1]];
        let (way, far) = toward(at, [c.middle[0], mid, c.middle[1]]);
        // (Little of it went where little rock lies over it, and none at its mouth: its edge there is its sheets'.)
        // (Nor beside a hole in its roof: between the two a thin curtain of rock was left hanging.)
        let hole = self.of.hole().map_or(f64::MAX, |h| length_of([c.s - h.on[0], c.right - h.on[1]]) - h.wide * CLEAR);
        let back = self.build.back(&c.post, y, (floor, c.hall)).min((c.land - y - THIN).min(hole) * WEARS);
        if back <= 0.0 {
            return What::Rock;
        }
        let q: [f64; 3] = core::array::from_fn(|k| at[k] + way[k] * back.min(far));
        // (So near by, it is beside the same stretch of its middle line.)
        self.of.here(self.of.line().beside_near(c.s, [q[0], q[2]])).map_or(What::Rock, |h| if q[1] >= h.roof { What::Rock } else if q[1].min(y) <= h.floor { What::Floor } else { What::Room })
    }
}
/// What is at a place: room, its rock, or what one walks on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Room,
    Rock,
    Floor,
}
/// What is the same all the way up over a place: its sheets there; where it is along its middle line; that line's place beside it, its floor and its
/// middle's height; how much of a hall it is in; its rock's cracks.
pub struct Column {
    at: [f64; 2],
    pub own: Option<Sheets>,
    /// Its floor there where its sheets end before it, once asked for.
    ledge: OnceCell<f64>,
    /// How high the land over it is.
    land: f64,
    s: f64,
    right: f64,
    middle: [f64; 2],
    mid: [f64; 2],
    hall: f64,
    pub post: Post,
}
impl Column {
    /// How much higher its beds lie there than at its mouth, m.
    pub fn dips(&self) -> f64 {
        self.post.dips
    }
    /// What its sheets tell of a height over it.
    fn told(&self, y: f64) -> Option<What> {
        let h = self.own?;
        // (Its floor is not carved: one walks on the sheets'.)
        if y <= h.floor { Some(What::Floor) } else { (y < h.roof).then_some(What::Room) }
    }
}
