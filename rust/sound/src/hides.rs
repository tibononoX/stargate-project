//! What hides a sound besides the land's own hills: **a proposition, not in the game** (docs/rust-plan/21-the-sound/06-the-steps.md, S9). The woods between it and the
//! ear, which take its highs; and the few plain things that stand near: the gate, its DHD, the jumper, boulders. A sound bends round a thing's edges: each way
//! round it is longer by so much, and loses by how many half waves that is (Maekawa's rule), the highs most; the ways add up, so that a thing small against the
//! wave hides nothing, a great one much.
use base::glam::Vec3;

use crate::beds::{DISTS, Ring, asked};
use crate::place::{Air, Way};

/// A plain thing near, standing on the ground: its middle, m from the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    /// A boulder: its radius.
    Ball(Vec3, f32),
    /// Its half sizes along its own three ways (units): the DHD, the jumper.
    Box(Vec3, [Vec3; 3], Vec3),
    /// The gate: the way it faces, its radius, its hole's (none once something fills it: an iris, an event horizon).
    Hoop(Vec3, Vec3, f32, f32),
}
/// How much each hides, which a proposition may change (`proposed`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// dB a hundred metres of thick wood take from all of a sound, and from 4 kHz besides; a thing: how many times its rule's loss.
    pub loss: f32,
    pub highs: f32,
    /// dB, the most there is of it.
    pub most: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Veil {
    Woods,
    Things,
}
pub const ALL: [Veil; 2] = [Veil::Woods, Veil::Things];
/// (A wood's: ISO 9613-2 has 6 dB at 1 kHz and 9 at 4 for a hundred metres of thick leaves; measured woods with their trunks and their soft floor take the highs
/// harder, 15 to 20 dB at 4 kHz.)
pub const fn nature(v: Veil) -> Nature {
    match v {
        Veil::Woods => Nature { loss: 5.0, highs: 12.0, most: 12.0 },
        Veil::Things => Nature { loss: 1.0, highs: 1.0, most: 20.0 },
    }
}

impl Thing {
    pub fn middle(&self) -> Vec3 {
        match self {
            Thing::Ball(c, _) | Thing::Box(c, ..) | Thing::Hoop(c, ..) => *c,
        }
    }
    /// The same thing seen from somewhere else.
    pub fn moved(self, by: Vec3) -> Thing {
        match self {
            Thing::Ball(c, r) => Thing::Ball(c + by, r),
            Thing::Box(c, w, h) => Thing::Box(c + by, w, h),
            Thing::Hoop(c, n, r, hole) => Thing::Hoop(c + by, n, r, hole),
        }
    }
    /// How far it reaches from its middle along a way (a unit).
    fn reaches(&self, u: Vec3) -> f32 {
        match self {
            Thing::Ball(_, r) => *r,
            Thing::Box(_, w, h) => u.dot(w[0]).abs() * h.x + u.dot(w[1]).abs() * h.y + u.dot(w[2]).abs() * h.z,
            Thing::Hoop(_, n, r, _) => r * (1.0 - u.dot(*n).powi(2)).max(0.0).sqrt(),
        }
    }
    /// Whether a place is in it, or so near that the sound is its own.
    fn holds(&self, p: Vec3) -> bool {
        let o = p - self.middle();
        let d = o.length();
        d < 1e-3 || d < self.reaches(o / d) + 0.3
    }
}
/// How much of a sound at `hz` comes by a thing, 0 to 1 of its power: each way round it, longer than the straight one.
fn comes_by(ways: &[(f32, f32)], hz: f32, air: &Air) -> f32 {
    let of = |(over, longer): &(f32, f32)| {
        let n = 2.0 * longer * hz / air.speed();
        // (In its shadow, Maekawa's; clear of the edge, all of it again little by little, leaving the edge as steeply as the shadow comes to it.)
        if *over < 0.0 { 1.0 - 2.0 / 3.0 * (-10.0 / 3.0 * n).exp() } else { 1.0 / (3.0 + 20.0 * n) }
    };
    ways.iter().map(of).sum::<f32>().min(1.0)
}
/// The ways round a thing between the ear and a sound at `at`: how far over the straight line each edge stands (under 0: the line is clear of it), how much longer
/// the way over it is, m. None: it does not stand between.
fn round(t: &Thing, at: Vec3) -> Option<([(f32, f32); 4], usize)> {
    let d = at.length();
    let dir = at / d.max(1e-3);
    let c = t.middle();
    let along = c.dot(dir);
    if along <= 0.0 || along >= d || t.holds(Vec3::ZERO) || t.holds(at) {
        return None;
    }
    let off = dir * along - c;
    let longer = |s: f32| along.hypot(s) + (d - along).hypot(s) - d;
    let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(dir);
    let mut ways = [(0.0, 0.0); 4];
    // (Over it, and past it on both sides; not under: it stands on the ground.)
    for (w, u) in ways.iter_mut().zip([up, side, -side]) {
        let s = t.reaches(u) - off.dot(u);
        *w = (s, longer(s));
    }
    // (Well clear of it, nothing of it is heard: the way over that edge so much longer that a deep sound has it all.)
    if ways[..3].iter().any(|w| w.0 < 0.0 && w.1 > CLEAR) {
        return None;
    }
    let mut many = 3;
    if let Thing::Hoop(_, n, _, hole) = t
        && *hole > 0.0
        && dir.dot(*n).abs() > 0.05
    {
        // (Through its hole: how far from its edge the line crosses its plane.)
        let p = dir * (c.dot(*n) / dir.dot(*n)) - c;
        let s = p.length() - hole;
        ways[3] = (s, longer(s));
        many = 4;
    }
    Some((ways, many))
}
/// m longer over an edge the line is clear of: nothing of it is heard any more (2 % of what 500 Hz has is still lost there).
const CLEAR: f32 = 0.35;
/// Frequencies a sound is held against, Hz: its loudness by the first, the highs it keeps by the rest.
const BODY: f32 = 500.0;
const HIGHS: [f32; 8] = [1000.0, 1500.0, 2200.0, 3300.0, 5000.0, 7500.0, 11000.0, 16000.0];

/// A sound's way, quieter and duller by the things between.
pub fn past(w: &mut Way, at: Vec3, things: &[Thing], n: &Nature, air: &Air) {
    if !air.carries() || n.loss <= 0.0 {
        return;
    }
    let (mut body, mut highs) = (0.0f32, [0.0f32; HIGHS.len()]);
    for t in things {
        let Some((ways, many)) = round(t, at) else { continue };
        let lost = |hz: f32| -10.0 * comes_by(&ways[..many], hz, air).log10();
        body += lost(BODY);
        for (sum, hz) in highs.iter_mut().zip(HIGHS) {
            *sum += lost(hz);
        }
    }
    if body <= 0.0 && highs[HIGHS.len() - 1] <= 0.05 {
        return;
    }
    let body = (body * n.loss).min(n.most);
    w.spl -= body;
    // (What it keeps of its highs: up to where they have lost 6 dB more than its body.)
    let more = |k: usize| (highs[k] * n.loss * n.highs).min(n.most + 8.0) - body;
    if let Some(k) = (0..HIGHS.len()).find(|k| more(*k) > 6.0) {
        let (a, hz) = if k == 0 { (0.0, BODY) } else { (more(k - 1), HIGHS[k - 1]) };
        let share = (6.0 - a) / (more(k) - a).max(1e-3);
        w.cut = w.cut.min(hz * (HIGHS[k] / hz).powf(share.clamp(0.0, 1.0)));
    }
    w.hidden = w.hidden.max((body / 12.0).min(1.0));
}

/// How many metres of thick wood lie between the ear and a place so far off, by the land asked round it.
pub fn woods(r: &Ring, at: Vec3) -> f32 {
    let d = at.with_y(0.0).length();
    let k = asked(at.x, at.z).map_or(0, |(k, _)| k);
    let (mut sum, mut from, mut last) = (0.0, r.here.trees, 0.0);
    for (p, j) in r.out[k].iter().zip(DISTS) {
        let to = j.min(d);
        // (From one place asked to the next, half of each.)
        sum += 0.5 * (from + p.trees) * (to - last);
        (from, last) = (p.trees, to);
        if j >= d {
            break;
        }
    }
    // (One who hears from high over the crowns, or a bird up there, has little wood between.)
    sum * (1.0 - (at.y.abs() / d.max(1.0)).min(1.0))
}
/// A sound's way, softer and duller by so many metres of wood.
pub fn through(w: &mut Way, metres: f32, n: &Nature) {
    if metres < 1.0 {
        return;
    }
    let lost = (n.loss * metres / 100.0).min(n.most);
    w.spl -= lost;
    // (The highs besides, as their pitch: where they are 6 dB down.)
    if n.highs > 0.0 {
        w.cut = w.cut.min((4000.0 * 6.0 / (n.highs * metres / 100.0)).max(600.0));
    }
    w.hidden = w.hidden.max((lost / n.most.max(1.0)).min(1.0) * 0.5);
}
