//! Where the waters near the ear meet their land: a brook's nearest reach, a still water's shore, the sea's beach, as a few places along each, told from the ring
//! the land was asked on (`beds`); and what is to be heard there (`flowing`; docs/rust-plan/21-the-sound/06-the-steps.md, S4). `Hearing` asks for it only where
//! a water has a voice of its own (`own`), as all have in the game.
use base::glam::Vec3;

use crate::beds::{DIRS, DISTS, Of, Patch, Ring, Water, asked, breaks, dir_of};
use crate::covers::COVERS;
use crate::dsp::smooth;
use crate::flowing::Voice;
use crate::foley::Ground;
use crate::rapids::{BROOK, Run};

/// A water's bank: some places along it, m east and north of the ear, the nearest first; how far that is, how far from one to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bank {
    pub at: [Option<Vec3>; 4],
    pub far: f32,
    pub apart: f32,
}
/// m: nearer than the first, a water is heard by its points; past the second, only as a wide sound from its side, as today.
pub const RIVERS: (f32, f32) = (45.0, 80.0);
const LAKES: (f32, f32) = (25.0, 45.0);
const SEAS: (f32, f32) = (60.0, 110.0);
/// How far apart along its bank, for how far it is, m.
fn apart(far: f32, least: f32) -> f32 {
    (0.8 * far).clamp(least, 60.0)
}

/// The nearest reach of a river: the place of its bank nearest the ear, one up it and one down; how much it carries. None near.
pub fn reach(r: &Ring) -> Option<(Bank, f32)> {
    let carries = r.flow()?;
    let round: [f32; DIRS] = core::array::from_fn(|k| r.out[k][0].away);
    let far = r.here.away;
    if !far.is_finite() || round.iter().any(|a| !a.is_finite()) {
        return met(r).map(|b| (b, carries));
    }
    // (The nearest way to it is the one along which it comes nearer the fastest; amid it, the one across it.)
    let (mut to, mut twice) = (Vec3::ZERO, [0.0f32; 2]);
    for (k, a) in round.iter().enumerate() {
        let d = dir_of(k);
        to -= d * *a;
        // (Its double angle, from north by east.)
        twice[0] += a * 2.0 * d.x * d.z;
        twice[1] += a * (d.z * d.z - d.x * d.x);
    }
    let sure = to.length() / (0.5 * DIRS as f32 * DISTS[0]);
    if sure < 0.5 {
        let a = 0.5 * twice[0].atan2(twice[1]);
        let across = Vec3::new(a.sin(), 0.0, a.cos());
        to = if across.dot(to) < 0.0 { -across } else { across };
    }
    let to = to.normalize_or(Vec3::Z);
    let (first, step) = (to * far, apart(far, 7.0));
    let along = Vec3::Y.cross(to);
    let beside = |way: f32| Some(settled(r, first + along * way * step, to, step));
    Some((Bank { at: [Some(first), beside(1.0), beside(-1.0), None], far, apart: step }, carries))
}
/// A place beside the nearest one, brought onto the river as the place asked nearest it knows it.
fn settled(r: &Ring, p: Vec3, to: Vec3, step: f32) -> Vec3 {
    let Some((k, j)) = asked(p.x, p.z) else { return p };
    let (q, a) = (dir_of(k) * DISTS[j], r.out[k][j].away);
    if !a.is_finite() {
        return p;
    }
    let short = (q - p).dot(to);
    let off = if short > 0.0 { short - a } else { short + a };
    p + to * off.clamp(-step, step)
}
/// How the river runs at a place of its bank: as the place asked nearest it that has its river tells.
fn run_at(r: &Ring, at: Vec3) -> Option<Run> {
    let place = |k: usize, j: usize| dir_of(k) * DISTS[j];
    let all = (0..DIRS).flat_map(|k| (0..DISTS.len()).map(move |j| (k, j)));
    let told = all.filter_map(|(k, j)| Some((place(k, j).distance_squared(at), r.out[k][j].run?)));
    told.chain(r.here.run.map(|w| (at.length_squared(), w))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|w| w.1)
}
/// The same by what the ring met alone, where the land does not tell how far its river is: some way to the nearest that has it, no more is known.
fn met(r: &Ring) -> Option<Bank> {
    let is = |p: &Patch| matches!(p.water, Water::River(_));
    let j = (0..DISTS.len()).find(|j| r.out.iter().any(|row| is(&row[*j])))?;
    let to = (0..DIRS).filter(|k| is(&r.out[*k][j])).map(dir_of).sum::<Vec3>().normalize_or(Vec3::Z);
    let far = if is(&r.here) { 1.0 } else { 0.8 * DISTS[j] };
    let (step, along) = (apart(far, 7.0), Vec3::Y.cross(to));
    Some(Bank { at: [Some(to * far), Some(to * far + along * step), Some(to * far - along * step), None], far, apart: step })
}

/// The shore of the sea, or of still water, nearest the ear, `many` places along it; which way asked its nearest is, what the boots meet on its land side.
pub fn shore(r: &Ring, sea: bool, many: usize) -> Option<(Bank, usize, Ground)> {
    let is = |p: &Patch| if sea { p.water == Water::Sea } else { p.water == Water::Lake && breaks(p) > 0.0 };
    let mut at = [None::<(Vec3, Ground)>; DIRS];
    for (k, row) in r.out.iter().enumerate() {
        let (mut from, mut last) = (&r.here, 0.0);
        for (p, d) in row.iter().zip(DISTS) {
            if is(from) != is(p) {
                // (Between the two, as the ground goes down to the water's top.)
                let (a, b) = (from.over, p.over);
                let share = if a.is_finite() && b.is_finite() && a * b < 0.0 { a / (a - b) } else { 0.5 };
                let land = if is(p) { from } else { p };
                at[k] = Some((dir_of(k) * (last + (d - last) * share), ground(land)));
                break;
            }
            (from, last) = (p, d);
        }
    }
    let to = |k: usize| at[k % DIRS].map(|a| a.0);
    // (From one way to the next the shore runs straight, unless they are too unlike to be one shore.)
    let runs = |k: usize| to(k).zip(to(k + 1)).filter(|(a, b)| a.length().max(b.length()) < 4.0 * a.length().min(b.length()).max(4.0));
    let (mut best, mut first) = (f32::INFINITY, None);
    for k in 0..DIRS {
        let Some(a) = to(k) else { continue };
        let share = runs(k).map_or(0.0, |(a, b)| (-a.dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0));
        let p = runs(k).map_or(a, |(a, b)| a + (b - a) * share);
        if p.length() < best {
            (best, first) = (p.length(), Some((k, share, p)));
        }
    }
    let (k, share, p) = first?;
    let step = apart(best, if sea { 12.0 } else { 5.0 });
    let mut bank = Bank { at: [Some(p), None, None, None], far: best, apart: step };
    // (By turns up and down it.)
    for n in 1..many.min(4) {
        let (way, far) = (n % 2 == 1, step * n.div_ceil(2) as f32);
        bank.at[n] = walked(&runs, (k, p), way, far);
    }
    let k = if share > 0.5 { (k + 1) % DIRS } else { k };
    Some((bank, k, at[k].or(at[(k + 1) % DIRS]).map_or(Ground::Sand, |a| a.1)))
}
/// So far along a shore from a place of it, one way or the other; none: it does not go so far.
fn walked(runs: &impl Fn(usize) -> Option<(Vec3, Vec3)>, (mut k, mut p): (usize, Vec3), up: bool, mut far: f32) -> Option<Vec3> {
    for _ in 0..DIRS {
        let (a, b) = runs(k)?;
        let end = if up { b } else { a };
        let long = (end - p).length();
        if long >= far {
            return Some(p + (end - p) * (far / long.max(1e-6)));
        }
        far -= long;
        (p, k) = (end, if up { (k + 1) % DIRS } else { (k + DIRS - 1) % DIRS });
    }
    None
}
fn ground(p: &Patch) -> Ground {
    p.ground.unwrap_or(match p.of {
        Of::Cover(c) => COVERS.get(usize::from(c)).map_or(Ground::Sand, |c| c.ground),
        _ => Ground::Sand,
    })
}
/// How far a still water goes, m, seen from its shore that way: what the wind has to raise its waves on.
fn fetch(r: &Ring, k: usize) -> f32 {
    let row = &r.out[k];
    let Some(j) = row.iter().position(|p| p.water == Water::Lake) else { return DISTS[0] };
    let last = (j..DISTS.len()).take_while(|j| row[*j].water == Water::Lake).last().unwrap_or(j);
    DISTS[last] - if j == 0 { 0.0 } else { DISTS[j - 1] }
}

/// So many places at the most: a river's three, a still shore's two, a beach's four.
pub const PLACES: usize = 9;
/// What is to be heard at one of them: where, m east and north of the ear; its voice, how much of it (`flowing`: what a river carries, how high the waves are), s from
/// one wave to the next, how much later than the first place's the wave comes there, s; dB over its row's level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub at: Vec3,
    pub voice: Voice,
    pub much: f32,
    pub every: f32,
    /// How white a river is there (`rapids`).
    pub white: f32,
    pub after: f32,
    pub db: f32,
}
/// All that is to be heard near, and how much of each wide sound is left to its bed, dB: the river's, the surf's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub wants: [Option<Want>; PLACES],
    pub beds: [f32; 2],
}
impl Near {
    /// Only the places whose voice there is: the others' water is left to its wide sound, as loud as it was.
    pub fn only(mut self, has: impl Fn(Voice) -> bool) -> Near {
        self.wants = self.wants.map(|w| w.filter(|w| has(w.voice)));
        for (bed, places) in [(0, 0..3), (1, 5..PLACES)] {
            if self.wants[places].iter().all(Option::is_none) {
                self.beds[bed] = 0.0;
            }
        }
        self
    }
}
/// dB: how loud a river is there, by how it runs, or, untold, by what it carries.
pub fn louds(run: Option<Run>, carries: f32) -> f32 {
    run.map_or_else(|| loud(carries), |r| r.loud(carries))
}
/// dB: a river's loudness by what it carries, a brook's 0. More water falls louder, until it runs deep and wide and slow: nearly silent.
pub fn loud(carries: f32) -> f32 {
    9.0 * smooth(0.0, 0.45, carries) - 3.0 - 20.0 * smooth(0.5, 0.95, carries)
}
/// How high a wind (m/s, 10 m up) raises the waves of so much water, m: the shore's guide's rule for a short fetch.
pub fn waves(wind: f32, fetch: f32) -> f32 {
    0.0016 * wind * (fetch.max(1.0) / 9.81).sqrt()
}
/// The sea's swell, s from one to the next, as today's; how high it is by the wind, 0 to 1.
pub const SWELL: f32 = 9.0;
pub fn heavy(wind: f32) -> f32 {
    (0.3 + 0.05 * wind).min(1.0)
}
/// What is heard near, in a wind of so much over open ground coming `from` that way.
pub fn near(r: &Ring, wind: f32, from: Vec3) -> Near {
    let mut all = Near { wants: [None; PLACES], beds: [0.0; 2] };
    // (Nearer than the first distance, whole; past the second, none. What each place stands for is as long as they are apart.)
    let fade = |far: f32, (a, b): (f32, f32)| 1.0 - smooth(a, b, far);
    let level = |share: f32, apart: f32, least: f32| 20.0 * share.max(1e-3).log10() + 10.0 * (apart / least).log10();
    if let Some((b, much)) = reach(r).filter(|(b, _)| b.far < RIVERS.1) {
        let share = fade(b.far, RIVERS);
        for (k, at) in b.at.iter().take(3).enumerate() {
            all.wants[k] = at.map(|at| {
                let run = run_at(r, at);
                let white = run.map_or(BROOK, |r| r.white());
                Want { at, voice: Voice::Brook, much, every: 0.0, white, after: 0.0, db: louds(run, much) + level(share, b.apart, 7.0) }
            });
        }
        all.beds[0] = -14.0 * share;
    }
    if let Some((b, k, _)) = shore(r, false, 2).filter(|(b, ..)| b.far < LAKES.1) {
        // (The wind's waves come to the shore it blows on.)
        let (share, blown) = (fade(b.far, LAKES), 0.6 + 0.4 * from.dot(dir_of(k)));
        let high = waves(wind, fetch(r, k)) * blown;
        for (n, at) in b.at.iter().take(2).enumerate() {
            let db = 20.0 * (high.max(1e-4) / 0.05).log10() + level(share, b.apart, 5.0);
            all.wants[3 + n] =
                at.filter(|_| high > 0.004).map(|at| Want { at, voice: Voice::Lap, much: (high / 0.12).min(1.0), every: 0.9 + 3.0 * high.min(0.3), white: 0.0, after: 0.0, db });
        }
    }
    if let Some((b, _, of)) = shore(r, true, 4).filter(|(b, ..)| b.far < SEAS.1) {
        let (share, much) = (fade(b.far, SEAS), heavy(wind));
        let voice = match of {
            Ground::Rock => Voice::Rocks,
            Ground::Gravel => Voice::Shingle,
            _ => Voice::Sand,
        };
        for (n, at) in b.at.iter().enumerate() {
            // (A wave comes in aslant, and breaks along the beach: some 25 m a second.)
            let along = [0.0, 1.0, -1.0, 2.0][n] * b.apart;
            all.wants[5 + n] = at.map(|at| Want { at, voice, much, every: SWELL, white: 0.0, after: 0.1 + along / 25.0, db: 6.0 * (much - 0.5) + level(share, b.apart, 12.0) });
        }
        all.beds[1] = -13.0 * share;
    }
    all
}
