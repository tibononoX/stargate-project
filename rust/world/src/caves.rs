//! Where a world's caves are (docs/rust-plan/27-caves.md, C2): each square of its ground, a kilometre wide or about, has one at the most, by its number and the
//! world's seed; a lava tube, where runny lava ran; halls in limestone, where rain falls on it and plants grow. It is there only if it fits: rock over its roof, its floor over the water by it, clear of the gate.
pub mod bare;
pub mod few;
mod brows;
mod lids;
pub mod walled;

use core::f64::consts::TAU;

use base::sums::{acos, cos, length, sin, smooth};
use forms::caves::halls::Halls;
use forms::caves::mouths::{ROCK, UNDER};
use forms::caves::sheets::{Cave, Hollowed};
use forms::caves::tube::{Mouth, Tube};
use rules::environment::{Rock, rock_of};

use crate::map::covers::QuickBiome;
use crate::map::lattices::{Lattice, span};
use crate::map::small_facts;
use crate::map::volcanoes::{Draws, Kind, Volcano};
use crate::map::ways::{V3, dot, face_way, way_face};
use crate::moment::Chart;
use crate::numbers::covers::{COVERS, Cover};
use crate::worlds::{Ground, Here, Mapped, Own, Placed};

/// How wide a square is, m, at the middle of a face's edge or about; its draws' own number; how many of them on such ground hold a tube, if one fits.
const WIDE: f64 = 1000.0;
const SALT: u32 = 2701;
const SHARE: f64 = 0.5;
const TRIES: usize = 8;
/// The land over its roof at the least, m, but by its mouth.
pub const OVER: f64 = 2.0;
/// From this rise over run on, 15 degrees, one walks in from the hillside; on flatter land its roof fell in.
const STEEP: f64 = 0.33;
/// A hillside's face of rock is so far in, m.
const FACE: [usize; 2] = [5, 20];
/// What fell of its mouth lies so far past it, m; looked at so many ways round.
const STREWN: f64 = 11.0;
const ROUND: usize = 16;
/// How its land leans is told over so far, m.
const LEANT: f64 = 12.0;
/// Nobody walks up to a mouth in a slope steeper than this, 38 degrees.
const CLIFF: f64 = 0.78;
/// How far it stays from the gate, and from a river's water, m; how high its floor is over the sea.
pub const FROM_GATE: f64 = 60.0;
const FROM_RIVER: f64 = 80.0;
const OVER_SEA: f64 = 1.0;
/// How old its lava may be where water runs, million years: older tubes have fallen in or are filled. With no water they stay.
const OLD: f64 = 10.0;
/// Its lava ran so far past its volcano's foot, of the foot's width.
const PAST: f64 = 1.15;
/// Limestone is hollow where so much rain falls in a year, m; stone drips there where its year is so warm on the mean, °C, and its rain so much, m: from none to all of it.
const RAIN: f64 = 0.5;
const DRIPS: [[f64; 2]; 2] = [[1.0, 12.0], [0.4, 1.0]];
/// How far apart the places it is looked over at lie along it, m; how far across, in half widths.
const LOOKS: f64 = 3.0;
/// A hall's roof falls in only where so much rock lies over it at the most, m; the land leans so much over the hole at the most, m.
const FELL: f64 = 9.0;
const LEANS: f64 = 3.0;
/// Under less rock than this, m, no stone has dripped by its mouth.
const DRY: f64 = 0.8;
const ACROSS: [f64; 5] = [-0.95, -0.5, 0.0, 0.5, 0.95];

/// A square of the ground: which face of the planet's cube, which column and row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub face: u32,
    pub i: u32,
    pub j: u32,
}
/// How many of them a face's side has on a planet so big, m.
fn across(radius: f64) -> f64 {
    (TAU / 4.0 * radius / WIDE).round().max(1.0)
}
impl Cell {
    /// The square a way of the map's frame is in.
    pub fn of(q: V3, radius: f64) -> Cell {
        let (face, s, t) = way_face(q);
        let n = across(radius);
        let on = |v: f64| (v * n).clamp(0.0, n - 1.0) as u32;
        Cell { face: face as u32, i: on(s), j: on(t) }
    }
    /// The way in it so far along its two sides, 0 to 1.
    pub fn way(self, [s, t]: [f64; 2], radius: f64) -> V3 {
        let n = across(radius);
        face_way(self.face as usize, (f64::from(self.i) + s) / n, (f64::from(self.j) + t) / n)
    }
}
/// Those within so many m of a way of the gate's land's frame, and a few past it.
pub fn cells_round(p: &Placed, d: V3, reach: f64, out: &mut Vec<Cell>) {
    let (q, radius) = (p.globe.to_map(d), p.globe.radius);
    out.clear();
    for face in 0..6 {
        let Some([i0, i1, j0, j1]) = span(face, q, reach / radius, across(radius) as i32) else { continue };
        let all = (i0..=i1).flat_map(|i| (j0..=j1).map(move |j| Cell { face: face as u32, i: i as u32, j: j as u32 }));
        out.extend(all);
    }
}

/// Whether its lava ran, not ash.
fn runny(v: &Volcano) -> bool {
    matches!(v.kind, Kind::Shield | Kind::Giant | Kind::Swell | Kind::Patera)
}
/// Whether tubes are left in what a volcano poured out, so far from its middle (radians): runny lava's, not ash's, and not too old where water runs.
fn holds(v: &Volcano, off: f64, wet: bool) -> bool {
    runny(v) && off > 1.1 * v.crater && off < PAST * v.wide && (!wet || v.age <= OLD)
}
/// Whether runny lava ran over a place, the map's frame.
pub fn lava_ran(m: &Mapped, q: V3) -> bool {
    let wet = m.map.kit.no_water < 0.5;
    let off = |v: &Volcano| acos(dot(v.at, q).clamp(-1.0, 1.0));
    if m.plan.volcanoes.iter().any(|v| holds(v, off(v), wet)) {
        return true;
    }
    let small = small_facts(&m.plan);
    // (A small shield's foot is under three km wide each way.)
    small.spots(q, 3.0 / m.map.radius_km, 0.5, false).into_iter().filter_map(|s| small.at(s)).any(|v| holds(&v, off(&v), wet))
}

/// Whether a world's rock is limestone, with water to hollow it and plants to sour that.
pub fn limestone(m: &Mapped) -> bool {
    let kit = &m.map.kit;
    kit.no_water < 0.5 && kit.no_plants < 0.5 && rock_of(&m.facts.env, m.facts.seed) == Rock::Limestone
}

/// Which ground lies by its mouth, by its number.
pub fn ground(here: &Here) -> usize {
    COVERS.iter().position(|o| *o == here.cover).unwrap_or(0)
}
/// Whether a world may have caves at all: limestone, a volcano whose lava ran, or the small ones of its lattices.
pub fn hollow(m: &Mapped) -> bool {
    limestone(m) || m.plan.volcanoes.iter().any(runny) || !Lattice::of(m.plan.ground.land.regime).is_empty()
}

/// A cave of a world: where its own places begin (its x is the chart's right, its z the chart's back), how high its mouth's floor is over the gate's ground, m, and
/// what it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub cell: Cell,
    pub chart: Chart,
    pub high: f64,
    pub cave: Cave,
}
/// The cave of a square of ground, if it has one. For a job's thread: it reads the land itself.
pub fn cave_of(p: &Placed, cell: Cell, ground: &mut Ground, own: &mut Own) -> Option<Site> {
    let (m, radius) = (&p.mapped, p.globe.radius);
    let mut r = Draws::of([m.facts.seed, SALT, cell.face, cell.i, cell.j]);
    if r.share() >= SHARE {
        return None;
    }
    let lava = lava_ran(m, cell.way([0.5, 0.5], radius));
    if !lava && !limestone(m) {
        return None;
    }
    let pull = 9.81 * m.facts.body.gravity;
    (0..TRIES).find_map(|_| {
        let [s, t, turn, over, seed] = core::array::from_fn(|_| r.share());
        let seed = (seed * f64::from(u32::MAX)) as u32;
        let up = p.globe.from_map(cell.way([0.1 + 0.8 * s, 0.1 + 0.8 * t], radius));
        if !ground.hold_own(p, up, own) {
            return None;
        }
        let here = ground.here(p, up);
        if here.water > 0.0 || matches!(here.cover, Cover::Map(QuickBiome::Ice | QuickBiome::SandSea | QuickBiome::DriedSeaBed)) || !lava && f64::from(here.rain) < RAIN {
            return None;
        }
        // (How the land leans over some metres.)
        let flat = Chart { turn: Chart::default().frame(up), at_gate: false };
        let bed = |at: [f64; 2]| ground.bed(p, flat.way(at, radius));
        let leans = [(bed([6.0, 0.0]) - bed([-6.0, 0.0])) / 12.0, (bed([0.0, 6.0]) - bed([0.0, -6.0])) / 12.0];
        let steep = length(leans);
        // (And to the right of the way in, so far along it: its x is its right.)
        let aside = |[x, z]: [f64; 2], far: f64| {
            let at = |right: f64| bed([x * far + z * right, z * far - x * right]);
            (at(LEANT) - at(-LEANT)) / (2.0 * LEANT)
        };
        if steep > CLIFF {
            return None;
        }
        let (mouth, [x, z]) = if steep >= STEEP {
            // (Into the hill, within half a turn's seventh of straight up it.)
            let (a, [x, z]) = (0.9 * (turn - 0.5), leans.map(|l| l / steep));
            let to = [x * cos(a) - z * sin(a), x * sin(a) + z * cos(a)];
            // (Where the hill has risen over its roof.)
            let rises = if lava { Tube::high_of(seed, pull) } else { Halls::high_of(seed) } + ROCK;
            let face = (FACE[0]..=FACE[1]).map(|s| s as f64).find(|s| bed(to.map(|v| v * s)) - here.bed > rises)?;
            (Mouth::Hillside { face, aside: aside(to, face) }, to)
        } else {
            let deep = 1.15 * if lava { Tube::high_of(seed, pull) } else { Halls::high_of(seed) } + OVER + 0.3 + 1.5 * over * over;
            let to = [sin(TAU * turn), cos(TAU * turn)];
            (Mouth::Fallen { deep, leans: [(bed(to.map(|v| v * LEANT)) - here.bed) / LEANT, aside(to, LEANT)] }, to)
        };
        let [right, _, back] = flat.turn;
        let turned = |a: f64, b: f64| -> V3 { core::array::from_fn(|k| a * right[k] + b * back[k]) };
        let chart = Chart { turn: [turned(z, -x), up, turned(x, z)], at_gate: false };
        let high = here.bed - if let Mouth::Fallen { deep, .. } = mouth { deep } else { 0.0 };
        let cave = if lava {
            Cave::Lava(Tube::new(seed, pull, mouth))
        } else {
            let there = |v: f32, [from, to]: [f64; 2]| smooth(from, to, f64::from(v));
            Cave::Limestone(Halls::new(seed, pull, mouth, there(here.summer - here.half, DRIPS[0]) * there(here.rain, DRIPS[1])))
        };
        let mut site = Site { cell, chart, high, cave };
        site.fits(p, ground).then(|| {
            site.settled(p, ground);
            site
        })
    })
}
impl Site {
    /// How high the land stood at its mouth, m over the gate's ground: where its roof fell in, over the hole.
    pub fn land(&self) -> f64 {
        self.high + if let Mouth::Fallen { deep, .. } = self.cave.mouth() { deep } else { 0.0 }
    }
    /// How far in the land may lie open or thin over it, m: its ramp; or, from a hillside, till the hill has risen over its roof.
    pub fn open(&self) -> f64 {
        (self.cave.mouth().ramp() + 3.0).max(self.cave.face() + UNDER)
    }
    /// How far from its mouth the land may be open, m.
    pub fn reach(&self) -> f64 {
        let hole = self.cave.hole().map_or(0.0, |h| length(h.at) + 2.0 * h.wide);
        (self.open() + 2.0 * self.cave.half_at(0.0)).max(self.cave.widest() + 2.0).max(hole)
    }
    /// None of its stones left where its roof stands out of the land; the roof of its hall fallen in, if it is one of those and little enough rock lies over it.
    fn settled(&mut self, p: &Placed, ground: &Ground) {
        let from = self.open() + 6.0;
        let Cave::Limestone(halls) = &mut self.cave else { return };
        let bed = |at: [f64; 2]| ground.bed(p, self.chart.way(at, p.globe.radius)) - self.high;
        let stones: Vec<_> = halls.drips.iter().copied().filter(|d| halls.line.beside(d.at)[0] > from || halls.at(d.at).is_some_and(|h| bed(d.at) - h.roof > DRY)).collect();
        halls.drips = stones;
        let Some(mut hole) = halls.may_open().filter(|h| h.on[0] - 2.0 * h.wide > from) else { return };
        let land = |a: f64, off: f64| bed([hole.at[0] + off * sin(a), hole.at[1] + off * cos(a)]);
        let (low, high) = (0..8).map(|k| land(TAU * f64::from(k) / 8.0, 1.3 * hole.wide)).chain([land(0.0, 0.0)]).fold((f64::MAX, f64::MIN), |(a, b), l| (a.min(l), b.max(l)));
        if high - hole.roof < FELL && high - low < LEANS {
            hole.top = high + 1.5;
            halls.opened(hole);
        }
    }
    /// Whether the land there holds it, its squares held: all of it in its own square of ground, so that no two ever meet.
    fn fits(&self, p: &Placed, ground: &Ground) -> bool {
        let (radius, cave) = (p.globe.radius, &*self.cave);
        if cave.line().long() < self.open() + 30.0 {
            return false;
        }
        let along: Vec<f64> = (0..=(cave.line().long() / LOOKS) as usize).map(|k| k as f64 * LOOKS).collect();
        let places: Vec<([f64; 2], f64)> = along.iter().flat_map(|s| ACROSS.map(|t| (cave.line().place([*s, t * cave.wide_at(*s)]), *s))).collect();
        let ways: Vec<V3> = places.iter().map(|(at, _)| self.chart.way(*at, radius)).collect();
        let gate = Chart::default();
        let mine = |w: &V3| Cell::of(p.globe.to_map(*w), radius) == self.cell && length(gate.flat(*w, radius)) > FROM_GATE;
        // (And the land round its mouth, as far as what fell of it lies: read past its tile's edge, that land is none, and stones hung in the air over it.)
        let round: Vec<V3> = (0..=ROUND).map(|k| {
            let (a, far) = (TAU * k as f64 / ROUND as f64, if k == ROUND { 0.0 } else { self.reach() + STREWN });
            self.chart.way([far * sin(a), far * cos(a)], radius)
        }).collect();
        if !ways.iter().all(mine) || !Ground::one_tile(p, &ways) || !Ground::one_tile(p, &[round, ways[..1].to_vec()].concat()) {
            return false;
        }
        let mut land = vec![0.0; ways.len()];
        ground.beds(p, &ways, &mut land);
        let mut lowest = f64::MAX;
        for ((at, s), land) in places.iter().zip(&land) {
            let Some(sheets) = cave.at(*at) else { continue };
            lowest = lowest.min(self.high + sheets.floor);
            if *s > self.open() && land - (self.high + sheets.roof) < OVER {
                return false;
            }
        }
        self.dry(p, ground, (&ways, lowest))
    }
    /// Whether no water reaches it: none over it, its floor over the sea and the lakes by it, no river near.
    fn dry(&self, p: &Placed, ground: &Ground, (ways, lowest): (&[V3], f64)) -> bool {
        let radius = p.globe.radius;
        if p.mapped.map.kit.no_water < 0.5 && lowest < p.globe.land[0] + OVER_SEA {
            return false;
        }
        let over = |w: &V3| ground.wet(p, *w).1 <= 0.0 && ground.river(p, *w).is_none_or(|(r, _)| f64::from(r.away()) > FROM_RIVER);
        let round = [0.25, 0.75].into_iter().flat_map(|s| (0..8).map(move |k| (s, TAU * f64::from(k) / 8.0)));
        ways.iter().skip(2).step_by(3 * ACROSS.len()).all(over)
            && round.into_iter().all(|(s, a)| {
                let [x, z] = self.cave.line().place([s * self.cave.line().long(), 0.0]);
                let w = self.chart.way([x + 120.0 * sin(a), z + 120.0 * cos(a)], radius);
                let (bed, deep) = ground.wet(p, w);
                deep <= 0.0 || bed + deep < lowest
            })
    }
}
