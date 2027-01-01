//! A cave in limestone, from its seed: a low passage water once filled, down to a hall or two where it met others; a stream's trench along its floor in some; stone
//! that dripped from its roof and rose from its floor, in pairs, where the land over it is warm and wet (docs/rust-plan/27-caves.md, C9).
use base::stream::Stream;
use base::sums::{length, mix, sin_cos, smooth, sqrt};
use core::f64::consts::TAU;

use super::mouths;
use super::sheets::{Block, Drip, Hole, Hollowed, Line, Sheets, along, arch, length_of, over};
use super::tube::{ENDS, LIP, Mouth, fell_in, within};

/// Its passage: half how wide, how high, m; the most of a hall on a lighter world, of the Earth's.
const HALF: [f64; 2] = [1.3, 2.5];
const HIGH: [f64; 2] = [2.7, 3.9];
const LIGHTER: f64 = 1.8;
/// Down to its first hall: how far, m, and how steeply on the mean, rise over run; from there to a second one.
const DOWN: [f64; 2] = [26.0, 58.0];
const FALLS: [f64; 2] = [0.06, 0.18];
const ON: [f64; 2] = [16.0, 34.0];
const ONWARD: f64 = 0.1;
/// A hall: half how wide, m; how long and how high, of that; never higher, m. How many caves have a second.
const HALL: [f64; 2] = [7.0, 19.0];
const LONG: [f64; 2] = [0.85, 1.3];
const TALL: [f64; 2] = [0.5, 0.85];
const TALLEST: f64 = 14.0;
const SECOND: f64 = 0.4;
/// The rock left over a hall at the least where its roof fell in at its mouth, m, the land level.
const LEFT: f64 = 3.0;
/// How many have a trench, half how wide it is, how deep, m; its walls' foot to their top across.
const CUT: f64 = 0.45;
const TRENCH: [[f64; 2]; 2] = [[0.95, 1.3], [0.7, 1.5]];
const LEANS: f64 = 0.35;
/// How many have a low place before their hall, and the room there, m.
const LOW_IN: f64 = 0.35;
const LOW: [f64; 2] = [1.3, 1.6];
/// The way through that is left open, m each side of its middle; how high over it a stone may hang.
const WAY: f64 = 0.9;
const HEAD: f64 = 2.3;
/// So many stones that dripped, at the most.
const DRIPS: usize = 420;
/// So many straws at the most round a large one, so far from it, m.
const ROUND: f64 = 6.0;
const OFF: [f64; 2] = [0.15, 1.1];
/// How many stones lie along a wall's foot, a metre of it in a passage and in a hall, before the gaps between their heaps; how large at the most, m.
const FOOT: [f64; 2] = [4.0, 14.0];
const SLABS: [f64; 2] = [0.7, 2.6];
/// Past its last hall with no way on, it narrows to this share of its passage: a hall's own wall, no niche in it.
const SHUT: f64 = 0.35;

/// How many have a hall whose roof fell in where little rock lies over it, half how wide it is, m, of the hall at the most; its edge, of that.
const HOLED: f64 = 0.34;
const HOLE: [f64; 2] = [1.6, 4.6];
const OF_HALL: f64 = 0.38;
const EDGE: f64 = 0.16;

/// Its rule's own number (`Stream`).
const SALT: u32 = 271;

/// A hall: where its middle is along it, how far it goes each way along and across, how high; how high a heap lies in its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hall {
    at: f64,
    long: f64,
    half: f64,
    high: f64,
    heap: f64,
}
impl Hall {
    /// How much of it is there so far along: 1 in its middle, 0 from its ends on.
    fn share(&self, s: f64) -> f64 {
        let u = (s - self.at) / self.long;
        (1.0 - u * u).max(0.0)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Halls {
    pub line: Line,
    pub mouth: Mouth,
    /// Its passage's half width and height, m.
    pub half: f64,
    pub high: f64,
    pub blocks: Vec<Block>,
    pub drips: Vec<Drip>,
    face: f64,
    own: u32,
    halls: Vec<Hall>,
    /// Where its floor goes down: from, to, by how much.
    falls: Vec<[f64; 3]>,
    trench: Option<[f64; 2]>,
    low: Option<[f64; 2]>,
    hole: Option<Hole>,
}

impl Halls {
    /// Where the roof of its first hall would have fallen in, if it is one of those: up to its roof as it is, whoever knows the land over it opens it.
    pub fn may_open(&self) -> Option<Hole> {
        let r = &mut Stream::new(self.own, SALT + 1);
        let h = self.halls[0];
        if r.share() >= HOLED {
            return None;
        }
        let [a, b, wide] = core::array::from_fn(|_| r.share());
        let wide = mix(HOLE[0], HOLE[1], wide * wide).min(OF_HALL * h.half.min(h.long));
        let on = [h.at + 0.3 * (a - 0.5) * h.long, 0.3 * (b - 0.5) * h.half];
        let roof = self.here(on)?.roof;
        Some(Hole { on, at: self.line.place(on), wide, roof, top: roof })
    }
    /// Its roof gone there, up to `top`: no stone hangs from what fell.
    pub fn opened(&mut self, hole: Hole) {
        self.drips.retain(|d| length([d.at[0] - hole.at[0], d.at[1] - hole.at[1]]) > (1.0 + 2.0 * EDGE) * hole.wide + d.foot);
        self.hole = Some(hole);
    }
    /// How high the passage of a seed is, m, before it is known where its mouth is.
    pub fn high_of(seed: u32) -> f64 {
        Halls::sized(&mut Stream::new(seed, SALT))[1]
    }
    fn sized(r: &mut Stream) -> [f64; 2] {
        [within(r, HALF), within(r, HIGH)]
    }
    /// By its seed, where one weighs `pull` m/s²; `drips`: how much of what may drip there does, 0 to 1.
    pub fn new(seed: u32, pull: f64, mouth: Mouth, drips: f64) -> Halls {
        let r = &mut Stream::new(seed, SALT);
        let [half, high] = Halls::sized(r);
        let lighter = sqrt(9.81 / pull.max(0.5)).clamp(1.0, LIGHTER);
        let start = mouth.ramp() + 4.0;
        let (way, t) = (within(r, DOWN), r.share());
        let down = way * within(r, FALLS);
        let wide = mix(HALL[0], HALL[1], t * t) * lighter;
        // (Under level land its roof has only so much rock over it.)
        let most = if let Mouth::Fallen { deep, .. } = mouth { deep + down - LEFT } else { TALLEST * lighter };
        let hall = |r: &mut Stream, from: f64, wide: f64| {
            let (long, tall) = (wide * within(r, LONG), wide * within(r, TALL));
            let tall = tall.min(TALLEST * lighter).min(most).max(high + 0.5);
            Hall { at: from + long, long, half: wide, high: tall, heap: tall * mix(0.06, 0.16, r.share()) }
        };
        let mut halls = vec![hall(r, start + way, wide)];
        let mut falls = vec![[start, start + way, down]];
        let mut bends = vec![Halls::bend(r, start, way)];
        let mut end = halls[0].at + halls[0].long;
        if r.share() < SECOND {
            let on = within(r, ON);
            falls.push([end, end + on, on * ONWARD * r.share()]);
            bends.push(Halls::bend(r, end, on));
            let less = (wide * mix(0.5, 0.8, r.share())).max(HALL[0] * 0.8);
            let next = hall(r, end + on, less);
            end = next.at + next.long;
            halls.push(next);
        }
        let tail = if r.share() < 0.6 { within(r, [12.0, 36.0]) } else { 1.0 };
        if tail > 10.0 {
            bends.push(Halls::bend(r, end, tail));
        }
        let line = Line::bent(end + tail, &bends);
        let trench = (r.share() < CUT).then(|| [within(r, TRENCH[0]).min(half * 0.7), within(r, TRENCH[1])]);
        let low = (r.share() < LOW_IN).then(|| [start + way * mix(0.5, 0.85, r.share()), within(r, LOW)]);
        let mut cave = Halls { line, mouth, half, high, blocks: Vec::new(), drips: Vec::new(), face: mouths::face(mouth, high), own: seed, halls, falls, trench, low, hole: None };
        cave.blocks = cave.strewn(r);
        cave.drips = cave.dripped(r, drips);
        cave
    }
    /// A bend of a passage that begins there and is so long: none of it in a hall.
    fn bend(r: &mut Stream, from: f64, long: f64) -> [f64; 3] {
        let turn = mix(0.3, 0.85, r.share()) * if r.share() < 0.5 { 1.0 } else { -1.0 };
        [from + long * 0.45, turn, long * 0.7]
    }
    /// How much of a hall there is so far along it, and how high its roof stands there.
    fn halled(&self, s: f64) -> [f64; 2] {
        let high = self.high * (1.0 + 0.08 * along(s / 5.0, self.own ^ 6));
        self.halls.iter().map(|h| (h.share(s), h.high)).fold([0.0, high], |[most, tall], (share, to)| if share > most { [share, mix(high, to, share)] } else { [most, tall] })
    }
    fn level(&self, s: f64) -> f64 {
        -self.falls.iter().map(|[from, to, by]| by * smooth(*from, *to, s)).sum::<f64>()
    }
    fn lowers(&self, s: f64) -> f64 {
        self.low.map_or(0.0, |[at, _]| 1.0 - smooth(0.5, 3.5, (s - at).abs()))
    }
    /// How deep its trench is so far along: none by its mouth, in its halls, where it is low, at its end.
    fn cut(&self, s: f64) -> f64 {
        let from = self.mouth.ramp();
        let there = smooth(from + 3.0, from + 9.0, s) * (1.0 - smooth(0.0, 0.25, self.halled(s)[0])) * (1.0 - self.lowers(s));
        self.trench.map_or(0.0, |t| t[1] * there * (1.0 - smooth(self.line.long() - 8.0, self.line.long() - 3.0, s)))
    }
    /// Its blocks: heaped in its halls' middles and on its ramp, a few elsewhere, the way through left open.
    fn strewn(&self, r: &mut Stream) -> Vec<Block> {
        let mut all: Vec<Block> = Vec::new();
        for _ in 0..(self.line.long() * 6.0) as usize {
            let (s, side, t) = (self.line.long() * r.share(), r.share() * 2.0 - 1.0, r.share());
            let hall = self.halled(s)[0];
            let (wide, turned) = (mix(0.3, 1.0 + 1.6 * hall, t * t * t), r.share() * TAU);
            let entry = if s < self.mouth.ramp() { 0.6 } else { 0.0 };
            let right = side * (self.half_at(s) * 0.9 - wide / 2.0);
            if r.share() > (0.02 + 0.5 * hall * hall * (1.0 - side * side)).max(entry) || right.abs() < WAY + wide * 0.7 {
                continue;
            }
            let at = self.line.place([s, right]);
            let clear = all.iter().all(|b| length([b.at[0] - at[0], b.at[1] - at[1]]) > (b.wide + wide) * 0.45);
            if clear && self.at(at).is_some_and(|a| a.room() > wide * 1.2) {
                all.push(Block { at, wide, turned });
            }
        }
        self.footed(r, &mut all);
        all
    }
    /// What broke off its walls and lies along their foot, in heaps, the large and the small together.
    fn footed(&self, r: &mut Stream, all: &mut Vec<Block>) {
        for _ in 0..(self.line.long() * FOOT[1]) as usize {
            let [s, side, chance, t, out, turned] = core::array::from_fn(|_| r.share());
            let (s, side) = (mix(self.mouth.ramp(), self.line.long() - 1.0, s), if side < 0.5 { -1.0 } else { 1.0 });
            let hall = self.halled(s)[0].sqrt();
            let heaped = smooth(-0.35, 0.35, over([s / 4.0, side * 9.5], self.own ^ 13));
            if chance > heaped * mix(FOOT[0] / FOOT[1], 1.0, hall) {
                continue;
            }
            let wide = mix(0.2, mix(SLABS[0], SLABS[1], hall), t * t);
            let right = side * (self.half_at(s) * (0.97 - 0.34 * out * out) - 0.35 * wide);
            if right * side < WAY + wide * 0.7 {
                continue;
            }
            let at = self.line.place([s, right]);
            let clear = all.iter().all(|b| length_of([b.at[0] - at[0], b.at[1] - at[1]]) > (b.wide + wide) * 0.3);
            if clear && self.at(at).is_some_and(|a| a.room() > wide * 0.6) {
                all.push(Block { at, wide, turned: turned * TAU });
            }
        }
    }
    /// Its stones that dripped: in rows along the cracks of its roof, most in its halls, each over the one that rose under it; the oldest have met.
    fn dripped(&self, r: &mut Stream, drips: f64) -> Vec<Drip> {
        let mut all: Vec<Drip> = Vec::new();
        let (from, long) = (self.mouth.ramp() + 3.0, self.line.long());
        let room: f64 = self.halls.iter().map(|h| h.long * h.half).sum();
        for _ in 0..((long * 8.0 + room * 6.0) * drips) as usize {
            if all.len() == DRIPS {
                break;
            }
            let [s, side, chance, t, slim, met, up, foot] = core::array::from_fn(|_| r.share());
            let s = mix(from, long - 1.0, s);
            let (hall, right) = (self.halled(s)[0], (side * 2.0 - 1.0) * self.half_at(s) * 0.93);
            let crack = smooth(0.15, 0.55, over([s / 8.0, right / 0.9], self.own ^ 11));
            if chance > crack * (0.12 + 0.88 * hall.min(0.6) / 0.6) {
                continue;
            }
            let at = self.line.place([s, right]);
            let Some(h) = self.at(at).filter(|h| h.room() > 0.5) else { continue };
            let wide = mix(0.05, 0.34 + 0.36 * hall, t * t * t);
            let mut hangs = (wide * mix(4.0, 10.0, slim)).min(h.room() * 0.75);
            let mut rises = if up < 0.65 && wide > 0.09 { (hangs * mix(0.35, 0.95, foot)).min(0.95 * h.room() - hangs) } else { 0.0 };
            // (An old one and the one under it have met: a pillar.)
            if wide > 0.2 && met < 0.4 && h.room() < 14.0 * wide {
                (hangs, rises) = (h.room() * 0.5, h.room() * 0.5);
            }
            let foot = wide * mix(1.1, 1.7, foot);
            let in_the_way = right.abs() < WAY + foot * 0.6 && (rises > 0.0 || h.room() - hangs < HEAD);
            let near = |d: &Drip| length([d.at[0] - at[0], d.at[1] - at[1]]);
            let on_a_block = rises > 0.0 && self.blocks.iter().any(|b| length([b.at[0] - at[0], b.at[1] - at[1]]) < 0.6 * (b.wide + foot));
            if in_the_way || on_a_block || all.iter().any(|d| near(d) < 0.7 * (d.foot + foot)) {
                continue;
            }
            all.push(Drip { at, hangs, wide, rises, foot });
            // (Water that finds one way through the roof finds others beside it: thin ones round a large one.)
            for _ in 0..(ROUND * smooth(0.08, 0.3, wide) * r.share()) as usize {
                let [turned, off, t, slim] = core::array::from_fn(|_| r.share());
                let (sin, cos) = sin_cos(turned * TAU);
                let off = wide / 2.0 + mix(OFF[0], OFF[1], off * off);
                let at = [at[0] + sin * off, at[1] + cos * off];
                let Some(h) = self.at(at) else { continue };
                let wide = mix(0.03, 0.09, t * t);
                let hangs = (wide * mix(6.0, 16.0, slim)).min(h.room() * 0.5);
                if all.len() < DRIPS && (self.line.beside(at)[1].abs() > WAY || h.room() - hangs > HEAD) {
                    all.push(Drip { at, hangs, wide, rises: 0.0, foot: wide });
                }
            }
        }
        all
    }
}
impl Hollowed for Halls {
    fn line(&self) -> &Line {
        &self.line
    }
    fn mouth(&self) -> Mouth {
        self.mouth
    }
    fn half(&self) -> f64 {
        self.halls.iter().map(|h| h.half).fold(self.half, f64::max) * 1.1
    }
    fn high(&self) -> f64 {
        self.high
    }
    fn blocks(&self) -> &[Block] {
        &self.blocks
    }
    fn drips(&self) -> &[Drip] {
        &self.drips
    }
    fn hole(&self) -> Option<Hole> {
        self.hole
    }
    fn half_at(&self, s: f64) -> f64 {
        let last = self.halls[self.halls.len() - 1];
        let shut = if self.line.long() - last.at - last.long < 10.0 { mix(1.0, SHUT, smooth(0.0, 0.8 * last.long, s - last.at)) } else { 1.0 };
        let half = shut * self.half * (1.0 + 0.14 * along(s / 7.0, self.own) + 0.06 * along(s / 2.5, self.own ^ 1));
        let rough = 1.0 + 0.06 * along(s / 5.0, self.own ^ 3);
        let half = half * mouths::flares(s, self.half, self.face);
        self.halls.iter().map(|h| mix(half, h.half * rough, h.share(s))).fold(half, f64::max)
    }
    fn face(&self) -> f64 {
        self.face
    }
    fn here(&self, [s, right]: [f64; 2]) -> Option<Sheets> {
        mouths::widened(self, (self.own, &mouths::LIME), [s, right], |right| self.passage([s, right]))
    }
}
impl Halls {
    /// Its floor and its roof, the sides of its mouth apart.
    fn passage(&self, [s, right]: [f64; 2]) -> Option<Sheets> {
        let half = self.half_at(s);
        let t = right / half;
        let ends = ENDS * self.half;
        let past = ((s - (self.line.long() - ends)) / ends).max(0.0);
        let out = sqrt(t * t + past * past);
        if out >= 1.0 || s < -self.half {
            return None;
        }
        let ([hall, tall], cut) = (self.halled(s), self.cut(s));
        let level = self.level(s) + LIP * smooth(0.0, 0.8, -s / self.half);
        // (Round below as above, where water filled it; level in its halls, clay on their floor, a heap of what fell in their middle.)
        let bowl = 0.2 * self.high * t * t * t * t * (1.0 - hall);
        let heap = self.halls.iter().map(|h| h.heap * (1.0 - smooth(0.0, 1.0, length_of([(s - h.at) / h.long, right / h.half]) / 0.75))).fold(0.0, f64::max);
        let shelf = cut * self.trench.map_or(0.0, |[wide, _]| smooth(wide, wide + LEANS, right.abs()));
        let uneven = 0.05 * over([s / 1.6, right / 1.3], self.own ^ 2) + (0.1 + 0.14 * hall) * over([s / 5.5, right / 5.0], self.own ^ 4);
        let ground = level + heap;
        let floor = ground + bowl + shelf + uneven;
        // (Pockets where water stood under its roof.)
        let pockets = (0.12 + 0.2 * hall) * over([s / 1.9, right / 1.7], self.own ^ 7) + (0.18 + 0.7 * hall) * over([s / 6.0, right / 4.5], self.own ^ 8);
        let mut roof = level + cut + tall * arch(out) + pockets * (1.0 - out);
        if let Some([_, room]) = self.low {
            roof = mix(roof, ground + 0.12 + room * arch(out), self.lowers(s));
        }
        if let Some(h) = self.hole {
            let [x, z] = [s - h.on[0], right - h.on[1]];
            let edge = h.wide * (1.0 + 0.14 * over([x / 1.3, z / 1.3], self.own ^ 12));
            roof = mix(roof, h.top, 1.0 - smooth(edge, edge + EDGE * h.wide, length_of([x, z])));
        }
        fell_in(self, (self.own, &mouths::LIME), self.half, [s, right], [floor, roof])
    }
}
