use base::stream::Stream;
use base::sums::{self, smooth};
use rules::geology::GlobeLand;

use super::plates::{Plate, somewhere};
use super::ways::{V3, bell, cross, dot, hash3, long, unit};

/// Near where three plates meet, each two of them make so much of its land, so many km before one edge is wholly the nearest.
const JUNCTION: f64 = 300.0;
/// How many draws at most until no two of a world's belts are alike, and how near two numbers are to be.
const TRIES: i32 = 600;
const ALIKE: f64 = 0.1;
/// How many older plates a world as big as the Earth has: some thirty of their edges, two in three of them old belts on what land is left of them.
const OLDER: f64 = 11.0;
/// How much its belts' ages lean, on a world whose ranges are mostly young, and on one whose are mostly worn.
const LEANS: [f64; 2] = [0.7, -0.6];

/// Two of the three plates round a place: which, how much farther off the second is than the first (radians), how much of its land is theirs.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub a: usize,
    pub b: usize,
    pub more: f64,
    pub part: f64,
}
impl Pair {
    /// The three pairs of the three nearest, their parts one together: never a step where one edge takes over from another.
    pub fn three(who: [usize; 3], off: [f64; 3], radius_km: f64) -> [Pair; 3] {
        let pair = |a: usize, b: usize, c: usize| Pair { a: who[a], b: who[b], more: off[b] - off[a], part: smooth(-JUNCTION, JUNCTION, ((off[c] - off[b]) * radius_km) / 2.0) };
        let mut out = [pair(0, 1, 2), pair(0, 2, 1), pair(1, 2, 0)];
        let all = out.iter().fold(0.0, |s, p| s + p.part);
        out.iter_mut().for_each(|p| p.part /= all);
        out
    }
}

/// Where a place is by the edge of two plates: how far from it and how far along it, km; the way across it there.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub off: f64,
    pub along: f64,
    pub across: V3,
}
impl Edge {
    /// Of the plates whose middles are `a` and `b`, the second `more` radians farther off than the first.
    pub fn of([a, b]: [V3; 2], w: V3, more: f64, radius_km: f64) -> Edge {
        let toward = |p: V3| {
            let up = dot(p, w);
            unit(core::array::from_fn(|i| p[i] - up * w[i]))
        };
        let (x, y) = (toward(a), toward(b));
        let t: V3 = core::array::from_fn(|i| y[i] - x[i]);
        // (One goes nearer the one as fast as away from the other only between them: beside both, half as many km count for as much.)
        let turn = long(t);
        let (middle, pole) = (unit(core::array::from_fn(|i| a[i] + b[i])), unit(cross(a, b)));
        Edge { off: (more * radius_km) / turn.max(0.12), along: radius_km * sums::atan2(dot(w, pole), dot(w, middle)), across: unit(t) }
    }
}

/// A belt of mountains, where two plates push together, its own from end to end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Belt {
    pub id: i32,
    /// 0 worn, 1 young: how rough, most of how high.
    pub age: f64,
    /// Its highest against its world's; how wide its core and its foothills are against the Earth's middling ones.
    pub tall: f64,
    pub wide: f64,
    /// How much of its high land behind stands as a plateau, and how far that goes, km.
    pub plateau: f64,
    pub far: f64,
    /// Which of its two plates rides over the other: 1 the first listed, or -1.
    pub over: f64,
}
/// What a belt makes of a place: how high (of its world's highest), how mountainous, how far its high land goes there, km.
#[derive(Clone, Copy, Debug)]
pub struct Across {
    pub high: f64,
    pub rough: f64,
    pub end: f64,
}

/// What a world's belts are drawn from: its salt, how their ages lean, each plate's own draw; those on its land, the longest first; its
/// older plates, whose edges that met are its old ones.
#[derive(Clone, Debug, Default)]
pub struct Belts {
    pub salt: i32,
    pub lean: f64,
    pub draws: Vec<i32>,
    pub met: Vec<(usize, usize)>,
    pub olds: Vec<Plate>,
}
impl Belts {
    /// `radius`: its world's, the Earth's 1.
    pub fn new(land: &GlobeLand, seed: u32, plates: usize, radius: f64) -> Belts {
        let mut r = Stream::new(seed, 2025);
        r.share();
        let many = sums::round(OLDER * radius * radius).max(6.0).min(16.0) as usize;
        let olds = (0..if plates > 0 { many } else { 0 })
            .map(|_| {
                let (at, pole) = (somewhere(&mut r), somewhere(&mut r));
                let speed = 0.5 + r.share();
                Plate { at, weight: 0.1 * r.share(), spin: pole.map(|c| c * speed), continent: false }
            })
            .collect();
        Belts { salt: (land.salt % 65_521) as i32 + 1, lean: LEANS[usize::from(!land.young)], draws: vec![0; plates], met: Vec::new(), olds }
    }
    /// The belt between two plates, the first listed first.
    pub fn of(&self, i: usize, j: usize) -> Belt {
        let id = (i * 64 + j) as i32;
        let u = |which: i32| hash3(id, which, 1024 * (1 + self.draws[i]) + self.draws[j], self.salt);
        let bent = |u: f64, by: f64| u + by * u * (1.0 - u);
        let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
        let age = bent(u(1), self.lean);
        Belt {
            id,
            age,
            tall: mix(0.38, 1.1, 0.7 * age + 0.3 * u(2)),
            wide: mix(0.8, 2.0, u(3)),
            plateau: smooth(0.25, 0.8, u(4)),
            far: mix(220.0, 1300.0, bent(u(5), -0.4)),
            over: if u(6) < 0.5 { -1.0 } else { 1.0 },
        }
    }
    /// An old belt's own numbers, 0 to 1.
    pub fn own(&self, id: i32, which: i32) -> f64 {
        hash3(id, which, 91, self.salt)
    }
    /// A belt's own noise along it, -1 to 1: `s` in its lengths, `which` of its noises.
    pub fn along(&self, id: i32, s: f64, which: i32) -> f64 {
        let (i, u) = (s.floor(), s - s.floor());
        let at = |i: i32| hash3(i, id, which, self.salt);
        let (a, b) = (at(i as i32), at(i as i32 + 1));
        2.0 * (a + (b - a) * u * u * (3.0 - 2.0 * u)) - 1.0
    }
    /// The same over its insides, along it and across it: ranges and basins longer than they are wide, none from end to end.
    pub fn inside(&self, id: i32, [s, x]: [f64; 2], which: i32) -> f64 {
        let ease = |u: f64| u * u * (3.0 - 2.0 * u);
        let (i, j, u, v) = (s.floor(), x.floor(), ease(s - s.floor()), ease(x - x.floor()));
        let at = |i: i32, j: i32| hash3(i, j, 16 + 8 * id + which, self.salt);
        let row = |j: i32| {
            let (a, b) = (at(i as i32, j), at(i as i32 + 1, j));
            a + (b - a) * u
        };
        let (a, b) = (row(j as i32), row(j as i32 + 1));
        2.0 * (a + (b - a) * v) - 1.0
    }
    /// A belt across, `s` km along it, `y` km behind its crest (under 0 in front of it), so much of its high land there (`part`): its foothills and its core,
    /// knots and saddles along it; behind them its high land, ranges and basins, the flatter the more it is a plateau; that one's rim.
    pub fn across(&self, b: &Belt, [s, y]: [f64; 2], part: f64) -> Across {
        let along = |long: f64, which: i32| self.along(b.id, s / long, which);
        let knot = along(380.0, 1);
        let side = along(230.0, if y < 0.0 { 6 } else { 7 });
        let x = y / (b.wide * (1.0 + 0.28 * along(700.0, 2) + 0.3 * side));
        let far = part * b.far * (1.0 + 0.5 * along(900.0, 3) + 0.25 * along(260.0, 4));
        let zone = smooth(-120.0, 60.0, y) * (1.0 - smooth(0.75 * far, 1.25 * far + 160.0, y));
        let ranges = 0.65 * self.inside(b.id, [s / 520.0, y / 190.0], 0) + 0.35 * self.inside(b.id, [s / 260.0 + 9.5, y / 105.0], 1);
        let crest = bell(x, if x < 0.0 { 112.0 } else { 180.0 });
        let rim = (0.3 + 0.7 * b.plateau) * bell(y - far - 50.0, 115.0);
        Across {
            high: b.tall
                * (0.5 * crest * (0.9 + 0.7 * knot) + zone * (0.155 + 0.21 * b.plateau + 0.21 * ranges * (1.0 - 0.4 * b.plateau)) + 0.18 * rim * (1.0 + 0.8 * ranges)),
            rough: (0.35 + 0.65 * b.age) * (1.15 * crest * (1.0 + 0.3 * knot) + zone * (0.36 + 0.75 * ranges) * (1.0 - 0.35 * b.plateau) + 0.7 * rim * (1.0 + ranges)),
            end: 1.2 * far,
        }
    }

    /// Each plate's own draw, taken again plate by plate until no two of its belts are alike and there are all kinds of them.
    pub fn settle(&mut self, met: Vec<(usize, usize)>) {
        self.met = met;
        let mut least = self.wanting();
        for t in 1..=TRIES {
            if least == 0 {
                break;
            }
            let (i, j) = self.met[(hash3(t, 1, 7, self.salt) * self.met.len() as f64) as usize];
            let plate = if hash3(t, 2, 7, self.salt) < 0.5 { i } else { j };
            let was = core::mem::replace(&mut self.draws[plate], t);
            let now = self.wanting();
            if now <= least { least = now } else { self.draws[plate] = was }
        }
    }
    /// How many of its belts are alike (as wide and as high, to a tenth), and how many kinds it has none of: a young and a worn one, a high plateau and a
    /// narrow one among its longer half.
    pub fn wanting(&self) -> usize {
        let all: Vec<Belt> = self.met.iter().map(|(i, j)| self.of(*i, *j)).collect();
        let near = |a: f64, b: f64| (a - b).abs() < ALIKE * a.max(b);
        let wide = |b: &Belt| 305.0 * b.wide + b.far;
        let alike = all.iter().enumerate().map(|(k, a)| all[k + 1..].iter().filter(|b| near(wide(a), wide(b)) && near(a.tall, b.tall)).count()).sum::<usize>();
        let long = &all[..all.len().min(all.len().div_ceil(2).max(2))];
        let none = |few: usize, any: bool| usize::from(all.len() >= few && !any);
        alike
            + none(4, all.iter().any(|b| b.age > 0.7))
            + none(4, all.iter().any(|b| b.age < 0.35))
            + none(2, long.iter().any(|b| b.far > 700.0 && b.plateau > 0.5 && b.age > 0.45))
            + none(4, long.iter().any(|b| b.far < 450.0))
    }
}
