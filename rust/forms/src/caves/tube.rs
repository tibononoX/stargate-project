//! A lava tube, from its seed: a flat arch over a level floor, ledges along its walls where its lava stood, heaps and blocks where its roof came down
//! (docs/rust-plan/27-caves.md, C1; Kazumura's: up to 15 m wide, a third as high, falling 0.5 to 1 degree).
use base::stream::Stream;
use base::sums::{length, mix, smooth, sqrt};
use core::f64::consts::{PI, TAU};

use super::mouths;
use super::sheets::{Block, Hollowed, Line, Sheets, along, arch, over};

/// How wide, m, where one weighs as on Earth, and the most anywhere; a third as high, but never too low to walk in.
const WIDE: [f64; 2] = [4.0, 15.0];
const WIDEST: f64 = 40.0;
const LOWEST: f64 = 2.9;
/// How long, m; how it falls, degrees.
const LONG: [f64; 2] = [60.0, 200.0];
const FALLS: [f64; 2] = [0.5, 1.0];
/// Its inner end: the roof comes down to the floor over so much of its width.
pub(super) const ENDS: f64 = 1.2;
/// The steepest a heap of fallen rock lies, and the ramp of one that reaches the open land: one walks up both. Rise over run.
const HEAP: f64 = 0.3;
const RAMP: f64 = 0.385;
/// How far over the land its floor's sheet has risen past its mouth, m.
pub(super) const LIP: f64 = 0.8;
/// The room there is in its low place, m, where it has one; one tube in so many has.
const LOW: [f64; 2] = [1.3, 1.6];
const LOW_IN: f64 = 0.2;
/// The way through its blocks that is left open, m each side of its middle.
const WAY: f64 = 0.8;

/// Its rule's own number (`Stream`).
const SALT: u32 = 270;

/// How one comes in: from a hillside, level, its face of rock so far in; or down a heap where the roof fell in, the open land so high over the tube's floor.
/// And how that land leans, rise over run: along the way in, and to its right (`aside`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mouth {
    Hillside { face: f64, aside: f64 },
    Fallen { deep: f64, leans: [f64; 2] },
}
impl Mouth {
    /// How far in it is the cave it leads to, m: down the ramp from the open land, or a little past a hillside's face.
    pub fn ramp(self) -> f64 {
        match self {
            Mouth::Hillside { face, .. } => face + 2.0,
            Mouth::Fallen { deep, .. } => deep / RAMP * 1.5,
        }
    }
}
/// Where its roof came down inside: how far along, how far each way, how high the heap; the roof is as much higher there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fall {
    at: f64,
    half: f64,
    high: f64,
}
/// A ledge along one wall (−1 its left one, 1 its right): how high over its floor, how far out from the wall, both in shares of the tube's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ledge {
    side: f64,
    high: f64,
    out: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Tube {
    pub line: Line,
    pub mouth: Mouth,
    /// Its half width and its height, m, in its middle stretch.
    pub half: f64,
    pub high: f64,
    /// Its floor's rise over run along it: under 0 where it goes down from its mouth.
    pub rises: f64,
    pub blocks: Vec<Block>,
    face: f64,
    own: u32,
    falls: Vec<Fall>,
    ledges: Vec<Ledge>,
    low: Option<[f64; 2]>,
}

pub(super) fn within(r: &mut Stream, [from, to]: [f64; 2]) -> f64 {
    r.between(from, to)
}

impl Tube {
    /// How high the tube of a seed is, m, before it is known where its mouth is.
    pub fn high_of(seed: u32, pull: f64) -> f64 {
        Tube::sized(&mut Stream::new(seed, SALT), pull)[1]
    }
    /// Its half width and its height, m.
    fn sized(r: &mut Stream, pull: f64) -> [f64; 2] {
        let lighter = sqrt(9.81 / pull.max(0.5)).max(1.0);
        // (More small ones than great.)
        let t = r.share();
        let half = (mix(WIDE[0], WIDE[1], t * sqrt(t)) * lighter).min(WIDEST) / 2.0;
        [half, (half * 2.0 / 3.0 * mix(0.9, 1.1, r.share())).max(LOWEST)]
    }
    /// By its seed, where one weighs `pull` m/s²: a roof bears a wider span on a lighter world.
    pub fn new(seed: u32, pull: f64, mouth: Mouth) -> Tube {
        let r = &mut Stream::new(seed, SALT);
        let [half, high] = Tube::sized(r, pull);
        let ramp = mouth.ramp();
        let long = within(r, LONG).max(half * 10.0).max(ramp + 40.0);
        let rises = within(r, FALLS) * PI / 180.0 * if r.share() < 0.5 { 1.0 } else { -1.0 };
        // (Two or three bends, never tighter than two of its widths; none at its mouth, whose sides go out farther than that.)
        let many = 2 + usize::from(r.share() < 0.5);
        let first = if r.share() < 0.5 { 1.0 } else { -1.0 };
        let bends: Vec<[f64; 3]> = (0..many)
            .map(|k| {
                let share = (long - ramp) / many as f64;
                let over = share * mix(0.6, 0.9, r.share());
                let turn = mix(0.35, 0.9, r.share()).min(over / (1.5 * 4.0 * half));
                [ramp + share * (k as f64 + 0.5), turn * if k % 2 == 0 { first } else { -first }, over]
            })
            .collect();
        let line = Line::bent(long, &bends);
        let falls = (0..(long / 70.0) as usize + usize::from(r.share() < 0.5))
            .map(|_| {
                let high = high * mix(0.12, 0.3, r.share());
                let reach = (high / HEAP * 1.5 * mix(1.0, 1.5, r.share())).max(half * 0.8);
                Fall { at: mix(ramp + reach, long - half * 1.5 - reach, r.share()), half: reach, high }
            })
            .collect();
        let ledges = (0..1 + usize::from(r.share() < 0.45))
            .flat_map(|k| [-1.0, 1.0].map(|side| (k, side)))
            .filter_map(|(k, side)| {
                let ledge = Ledge { side, high: mix(0.14, 0.24, r.share()) + 0.22 * k as f64, out: mix(0.09, 0.17, r.share()) * if k == 0 { 1.0 } else { 0.55 } };
                (r.share() < 0.8).then_some(ledge)
            })
            .collect();
        let low = (r.share() < LOW_IN).then(|| [mix(ramp + 4.0, long, mix(0.35, 0.8, r.share())), within(r, LOW)]);
        let mut tube = Tube { line, mouth, half, high, rises, blocks: Vec::new(), face: mouths::face(mouth, high), own: seed, falls, ledges, low };
        tube.blocks = tube.strewn(r);
        tube.blocks.extend(mouths::fallen(&tube, seed));
        tube
    }
    /// How much of its low place is there: 1 in its middle, over some three metres each way, and more the higher its roof has to come down.
    fn lowers(&self, s: f64) -> f64 {
        self.low.map_or(0.0, |[at, _]| 1.0 - smooth(0.5, 3.0 + 0.9 * (self.high - LOWEST), (s - at).abs()))
    }
    /// Where its floor lies in its middle, its heaps apart.
    fn level(&self, s: f64) -> f64 {
        s.max(0.0) * self.rises
    }
    /// How high its heaps stand so far along, and so far from its middle (in half widths).
    fn heaped(&self, s: f64, t: f64) -> f64 {
        self.falls.iter().map(|f| f.high * (1.0 - smooth(0.0, 1.0, (s - f.at).abs() / f.half)) * (1.0 - 0.35 * t * t)).fold(0.0, f64::max)
    }
    /// Its blocks: heaped where its roof fell, a few elsewhere, the way through its middle left open.
    fn strewn(&self, r: &mut Stream) -> Vec<Block> {
        let mut all: Vec<Block> = Vec::new();
        let tries = (self.line.long() * self.half * 0.9) as usize;
        for _ in 0..tries {
            let (s, side) = (self.line.long() * r.share(), r.share() * 2.0 - 1.0);
            let t = r.share();
            let (wide, turned) = (mix(0.3, 1.1 + 0.12 * self.half, t * t * t), r.share() * TAU);
            let near = self.falls.iter().map(|f| 1.0 - smooth(0.3, 1.3, (s - f.at).abs() / f.half)).fold(0.03, f64::max);
            let entry = if s < self.mouth.ramp() { 0.7 } else { 0.0 };
            let right = side * (self.half_at(s) * 0.92 - wide / 2.0);
            if r.share() > near.max(entry) || right.abs() < WAY + wide * 0.7 {
                continue;
            }
            let at = self.line.place([s, right]);
            let clear = all.iter().all(|b| length([b.at[0] - at[0], b.at[1] - at[1]]) > (b.wide + wide) * 0.45);
            if clear && self.at(at).is_some_and(|a| a.room() > wide * 1.2) {
                all.push(Block { at, wide, turned });
            }
        }
        all
    }
}
impl Hollowed for Tube {
    fn line(&self) -> &Line {
        &self.line
    }
    fn mouth(&self) -> Mouth {
        self.mouth
    }
    fn half(&self) -> f64 {
        self.half
    }
    fn high(&self) -> f64 {
        self.high
    }
    fn blocks(&self) -> &[Block] {
        &self.blocks
    }
    /// Its half width so far along: wider and narrower by a tenth or two, drawn in at its low place.
    fn half_at(&self, s: f64) -> f64 {
        let wave = 1.0 + 0.13 * along(s / (5.0 * self.half), self.own) + 0.05 * along(s / 4.0, self.own ^ 1);
        self.half * wave * (1.0 - 0.25 * self.lowers(s)) * mouths::flares(s, self.half, self.face)
    }
    fn face(&self) -> f64 {
        self.face
    }
    fn here(&self, [s, right]: [f64; 2]) -> Option<Sheets> {
        mouths::widened(self, (self.own, &mouths::LAVA), [s, right], |right| self.passage([s, right]))
    }
}
impl Tube {
    /// Its floor and its roof, the sides of its mouth apart.
    fn passage(&self, [s, right]: [f64; 2]) -> Option<Sheets> {
        let half = self.half_at(s);
        let t = right / half;
        // (Its inner end is round.)
        let past = ((s - (self.line.long() - ENDS * self.half)) / (ENDS * self.half)).max(0.0);
        let out = sqrt(t * t + past * past);
        if out >= 1.0 || s < -self.half {
            return None;
        }
        // (Before its mouth its floor comes up out of the land, so that none of its edge is seen.)
        let ground = self.level(s) + self.heaped(s, t) + LIP * smooth(0.0, 0.8, -s / self.half);
        // (Ropes of old lava across its floor, a few centimetres; its roof's drips.)
        let floor = ground + 0.025 * over([s / 0.9, right / 2.2], self.own ^ 2) + 0.06 * over([s / 5.0, right / 4.0], self.own ^ 3);
        let floor = self.ledges.iter().fold(floor, |floor, l| {
            let wide = l.out * (1.0 + 0.4 * along(s / 6.0, self.own ^ 4)) * smooth(-0.55, -0.15, along(s / 14.0, self.own ^ 5 ^ (l.high * 100.0) as u32));
            let on = smooth(1.0 - wide - 0.03, 1.0 - wide, t * l.side);
            floor.max(mix(floor, self.level(s) + l.high * self.high, if wide > 0.02 { on } else { 0.0 }))
        });
        let high = self.high * (1.0 + 0.1 * along(s / (4.0 * self.half), self.own ^ 6));
        let fell = self.heaped(s, 0.0) * 1.25 * arch(out);
        let drips = 0.06 * over([s / 0.45, right / 0.45], self.own ^ 7) + 0.12 * over([s / 2.5, right / 2.0], self.own ^ 8);
        let mut roof = self.level(s) + high * arch(out) + fell + drips * (1.0 - out);
        if let Some([_, room]) = self.low {
            roof = mix(roof, ground + 0.12 + room * arch(out), self.lowers(s));
        }
        fell_in(self, (self.own, &mouths::LAVA), self.half, [s, right], [floor, roof])
    }
}
/// A floor and a roof there, all of that roof gone where it fell in: what it was lies there as a ramp up to the land. None where there is no room.
pub(super) fn fell_in(of: &impl Hollowed, face: (u32, &mouths::Face), half: f64, [s, right]: [f64; 2], [floor, roof]: [f64; 2]) -> Option<Sheets> {
    let roof = mouths::roofed(of, face, [s, right], roof);
    let floor = if let Mouth::Fallen { deep, .. } = of.mouth() {
        let climbs = mouths::climbs(of, s);
        floor * (1.0 - climbs / deep) + climbs + LIP * climbs / deep * smooth(0.0, 0.8, -s / half)
    } else {
        floor
    };
    (roof > floor).then_some(Sheets { floor, roof })
}
