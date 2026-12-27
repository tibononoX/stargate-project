//! Where the sound ends: speakers (2 to 7.1), or headphones through a model of the head. Directions in the head's frame: x right, y up, z ahead.
use base::glam::Vec3;
use base::num::F8;

use crate::BLOCK;
use crate::dsp::{Biquad, Biquads, Kind};

/// The speakers, in the order a sound card's channels have them (WAVE's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Stereo,
    Two1,
    Quad,
    Five1,
    Seven1,
}
/// A set of ears for headphones: the head's size and how much its ears' shape colours what comes from above or behind. Chosen by the owner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadSet {
    pub name: &'static str,
    /// m.
    pub radius: f32,
    pub pinna: f32,
}
pub const HEADS: [HeadSet; 3] =
    [HeadSet { name: "small", radius: 0.078, pinna: 0.8 }, HeadSet { name: "medium", radius: 0.0875, pinna: 1.0 }, HeadSet { name: "large", radius: 0.097, pinna: 1.2 }];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ears {
    Headphones(HeadSet),
    Speakers(Layout),
}
impl Ears {
    pub fn channels(self) -> usize {
        match self {
            Ears::Headphones(_) => 2,
            Ears::Speakers(l) => l.channels(),
        }
    }
}
impl Layout {
    /// The speakers a device of `n` channels has, where nothing else is said of it.
    pub fn of(n: usize) -> Layout {
        match n {
            0..=2 => Layout::Stereo,
            3 => Layout::Two1,
            4..=5 => Layout::Quad,
            6..=7 => Layout::Five1,
            _ => Layout::Seven1,
        }
    }
    /// Which of a device's `n` channels each of these speakers is; none where it has not all of them.
    pub fn on(self, n: usize) -> Option<&'static [usize]> {
        match (self, n) {
            (Layout::Stereo, 2..) => Some(&[0, 1]),
            (Layout::Two1, 3) => Some(&[0, 1, 2]),
            (Layout::Two1, 6..) => Some(&[0, 1, 3]),
            (Layout::Quad, 4) => Some(&[0, 1, 2, 3]),
            (Layout::Quad, 5) => Some(&[0, 1, 3, 4]),
            (Layout::Quad, 6..) => Some(&[0, 1, 4, 5]),
            (Layout::Five1, 6..) => Some(&[0, 1, 2, 3, 4, 5]),
            (Layout::Seven1, 8..) => Some(&[0, 1, 2, 3, 4, 5, 6, 7]),
            _ => None,
        }
    }
    /// Each speaker that is not the deep one: its channel and its angle to the right of ahead, degrees.
    pub fn speakers(self) -> &'static [(usize, f32)] {
        match self {
            Layout::Stereo | Layout::Two1 => &[(0, -30.0), (1, 30.0)],
            Layout::Quad => &[(0, -45.0), (1, 45.0), (2, -135.0), (3, 135.0)],
            Layout::Five1 => &[(0, -30.0), (1, 30.0), (2, 0.0), (4, -110.0), (5, 110.0)],
            Layout::Seven1 => &[(0, -30.0), (1, 30.0), (2, 0.0), (4, -145.0), (5, 145.0), (6, -90.0), (7, 90.0)],
        }
    }
    pub fn lfe(self) -> Option<usize> {
        match self {
            Layout::Two1 => Some(2),
            Layout::Five1 | Layout::Seven1 => Some(3),
            _ => None,
        }
    }
    pub fn channels(self) -> usize {
        match self {
            Layout::Stereo => 2,
            Layout::Two1 => 3,
            Layout::Quad => 4,
            Layout::Five1 => 6,
            Layout::Seven1 => 8,
        }
    }
    /// Only ahead: what is behind is heard as if mirrored in front.
    fn ahead_only(self) -> bool {
        matches!(self, Layout::Stereo | Layout::Two1)
    }
}

/// The angle of `d` to the right of ahead, degrees.
pub fn azimuth(d: Vec3) -> f32 {
    d.x.atan2(d.z).to_degrees()
}

/// A point's gains on each channel (pairs of speakers, Pulkki's), `spread` of it shared equally among all; power kept.
pub fn pan(layout: Layout, d: Vec3, spread: f32, out: &mut [f32; 8]) {
    *out = [0.0; 8];
    let sp = layout.speakers();
    let mut az = azimuth(d);
    if layout.ahead_only() && az.abs() > 90.0 {
        az = az.signum() * (180.0 - az.abs());
    }
    let n = sp.len();
    let mut best: Option<(usize, usize, f32, f32)> = None;
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (sp[i].1, sp[j].1);
            let span = (b - a).rem_euclid(360.0);
            if i == j || span <= 0.0 || span >= 180.0 {
                continue;
            }
            let off = (az - a).rem_euclid(360.0);
            if off <= span && best.is_none_or(|(_, _, s, _)| span < s) {
                best = Some((i, j, span, off));
            }
        }
    }
    if let Some((i, j, span, off)) = best {
        let t = off / span * crate::dsp::HALF_PI;
        out[sp[i].0] = t.cos();
        out[sp[j].0] = t.sin();
    } else {
        let near = sp.iter().min_by(|a, b| (a.1 - az).abs().total_cmp(&(b.1 - az).abs())).map_or(0, |s| s.0);
        out[near] = 1.0;
    }
    // (Above or below, a point spreads: speakers stand round the ear only.)
    let s = (spread + d.y.abs().powi(2) * 0.6).clamp(0.0, 1.0);
    let even = 1.0 / n as f32;
    for (c, _) in sp {
        out[*c] = ((1.0 - s) * out[*c] * out[*c] + s * even).sqrt();
    }
}

/// One way into two ears: late at the far one by the head's width (Woodworth), dulled by its shadow (Brown and Duda's one pole, one zero), the
/// ear's shape: a shelf down behind, a notch that climbs with what is above.
#[derive(Clone, Debug)]
pub struct Binaural {
    /// What went by, shaped, the last of it last.
    past: [f32; PAST],
    shadow: [[f32; 4]; 2],
    zs: [[f32; 2]; 2],
    back: Biquad,
    above: Biquad,
    late: [f32; 2],
    head: HeadSet,
    rate: f32,
}
const SOUND: f32 = 343.0;
/// Samples kept of what went by: the far ear is late by fewer.
const PAST: usize = 128;
impl Binaural {
    pub fn new(head: HeadSet, rate: f32) -> Binaural {
        let mut b =
            Binaural { past: [0.0; PAST], shadow: [[1.0, 0.0, 0.0, 0.0]; 2], zs: [[0.0; 2]; 2], back: Biquad::default(), above: Biquad::default(), late: [0.0; 2], head, rate };
        b.toward(Vec3::Z);
        b
    }
    /// Another head in its place: nothing is asked of the memory.
    pub fn worn(&mut self, head: HeadSet, d: Vec3) {
        self.head = head;
        self.toward(d);
    }
    /// Its filters for a sound from `d` (a unit, in the head's frame).
    pub fn toward(&mut self, d: Vec3) {
        self.toward_as(d, false);
    }
    /// The same; `as_is`: a recording, which had its colour from the ears it was made by: straight ahead it is let be, and has the head's shadow only as it is to a side.
    pub fn toward_as(&mut self, d: Vec3, as_is: bool) {
        let ahead = if as_is { 1.05 + 0.95 * (0.6 * std::f32::consts::PI).cos() } else { 1.0 };
        let r = self.head.radius;
        let lateral = d.x.clamp(-1.0, 1.0).asin();
        let itd = r / SOUND * (lateral.abs() + lateral.abs().sin()) * self.rate;
        self.late = if d.x >= 0.0 { [itd, 0.0] } else { [0.0, itd] };
        let k = 2.0 * self.rate;
        let beta = 2.0 * SOUND / r;
        for (e, side) in [(0usize, -1.0f32), (1, 1.0)] {
            let cos = (d.x * side).clamp(-1.0, 1.0);
            let theta = cos.acos().to_degrees();
            let alpha = (1.05 + 0.95 * (theta / 150.0 * std::f32::consts::PI).cos()).max(0.1) / ahead;
            let (b0, b1, a0, a1) = (alpha * k + beta, beta - alpha * k, k + beta, beta - k);
            self.shadow[e] = [b0 / a0, b1 / a0, a1 / a0, 0.0];
        }
        let p = if as_is { 0.0 } else { self.head.pinna };
        self.back.set(Kind::HighShelf(-5.0 * p * (-d.z).max(0.0)), 3500.0, 0.7, self.rate);
        let up = d.y.clamp(-1.0, 1.0);
        self.above.set(Kind::Peak(-9.0 * p * (1.0 - up.abs() * 0.5)), 6500.0 + 3500.0 * up.max(0.0) - 1500.0 * (-up).max(0.0), 4.0, self.rate);
    }
    /// How late each ear hears it: whole samples, and what of one is left.
    fn lates(&self) -> [(usize, f32); 2] {
        self.late.map(|l| {
            let l = l.clamp(0.0, (PAST - 2) as f32);
            (l as usize, l - l.floor())
        })
    }
}

/// Every way into the two ears, eight worked out at a time: they were a third of all a full scene took, one by one (2026-12-27). Each is fed a block, or is not
/// heard in it; then all that were are run, and come out together.
pub struct Ways {
    all: Vec<Binaural>,
    feeds: Vec<[f32; BLOCK]>,
    fed: Vec<usize>,
}
type Lanes = [[f32; 8]; BLOCK];
impl Ways {
    pub fn new(many: usize, head: HeadSet, rate: f32) -> Ways {
        Ways { all: (0..many).map(|_| Binaural::new(head, rate)).collect(), feeds: vec![[0.0; BLOCK]; many], fed: Vec::with_capacity(many) }
    }
    pub fn way(&mut self, i: usize) -> &mut Binaural {
        &mut self.all[i]
    }
    pub fn swap(&mut self, i: usize, j: usize) {
        self.all.swap(i, j);
    }
    /// What goes in by one of them this block, once a block, written whole by whoever asks.
    pub fn feed(&mut self, i: usize) -> &mut [f32; BLOCK] {
        self.fed.push(i);
        &mut self.feeds[i]
    }
    /// All that were fed, added to what the two ears hear.
    pub fn run(&mut self, out: &mut [[f32; BLOCK]]) {
        let mut heard = [[F8::all(0.0); BLOCK]; 2];
        for ids in self.fed.chunks(8) {
            eight(&mut self.all, &self.feeds, ids, &mut heard);
        }
        self.fed.clear();
        for (out, heard) in out.iter_mut().zip(&heard) {
            for (o, h) in out.iter_mut().zip(heard) {
                let h = h.array();
                *o += (h[0] + h[1]) + (h[2] + h[3]) + ((h[4] + h[5]) + (h[6] + h[7]));
            }
        }
    }
}
/// Up to eight ways, what goes in by each shaped by the ear, then late and in the head's shadow at either.
fn eight(all: &mut [Binaural], feeds: &[[f32; BLOCK]], ids: &[usize], heard: &mut [[F8; BLOCK]; 2]) {
    let mut lanes: Lanes = [[0.0; 8]; BLOCK];
    for (l, i) in ids.iter().enumerate() {
        lanes.iter_mut().zip(&feeds[*i]).for_each(|(v, x)| v[l] = *x);
    }
    let of = |f: &dyn Fn(&Binaural) -> Biquad| Biquads::of(std::array::from_fn(|l| ids.get(l).map_or_else(Biquad::default, |i| f(&all[*i]))));
    let (mut back, mut above) = (of(&|b| b.back), of(&|b| b.above));
    for v in &mut lanes {
        *v = above.run(back.run(F8::of(*v))).array();
    }
    let (backs, aboves) = (back.states(), above.states());
    let mut ears: [Lanes; 2] = [[[0.0; 8]; BLOCK]; 2];
    for (l, i) in ids.iter().enumerate() {
        let b = &mut all[*i];
        b.back.left(backs.map(|z| z[l]));
        b.above.left(aboves.map(|z| z[l]));
        let mut line = [0.0f32; PAST + BLOCK];
        line[..PAST].copy_from_slice(&b.past);
        line[PAST..].iter_mut().zip(&lanes).for_each(|(x, v)| *x = v[l]);
        for (ear, (late, part)) in ears.iter_mut().zip(b.lates()) {
            let (near, next) = (&line[PAST - late..][..BLOCK], &line[PAST - late - 1..][..BLOCK]);
            for ((v, a), b) in ear.iter_mut().zip(near).zip(next) {
                v[l] = a + (b - a) * part;
            }
        }
        b.past.copy_from_slice(&line[BLOCK..]);
    }
    for (e, (ear, heard)) in ears.iter().zip(heard).enumerate() {
        let of = |f: &dyn Fn(&Binaural) -> f32| F8::of(std::array::from_fn(|l| ids.get(l).map_or(0.0, |i| f(&all[*i]))));
        let [b0, b1, a1] = [0, 1, 2].map(|n| of(&|b| b.shadow[e][n]));
        let (mut was, mut y) = (of(&|b| b.zs[e][0]), of(&|b| b.zs[e][1]));
        for (h, s) in heard.iter_mut().zip(ear) {
            let s = F8::of(*s);
            y = b0 * s + b1 * was - a1 * y;
            was = s;
            *h = *h + y;
        }
        let (was, y) = (was.array(), y.array());
        ids.iter().enumerate().for_each(|(l, i)| all[*i].zs[e] = [was[l], y[l]]);
    }
}

/// Wide sounds, round the ear (first order: W and the three of X, Y, Z in the head's frame).
pub type Round = [f32; 4];
/// A sound from `d`, `spread` of it from nowhere in particular.
pub fn encode(d: Vec3, spread: f32) -> Round {
    let v = d.normalize_or_zero() * (1.0 - spread.clamp(0.0, 1.0));
    [1.0, v.x, v.y, v.z]
}
/// A speaker's or a virtual one's share of what is round: none negative (in phase), its power kept for what comes from all round.
pub fn decode_gain(u: Vec3, n: usize) -> Round {
    let k = (1.0 / (1.5 * n as f32)).sqrt();
    [k, k * u.x, k * u.y, k * u.z]
}
/// The virtual speakers headphones hear what is round from: eight about, one above.
pub fn virtual_ring() -> [Vec3; 9] {
    let mut out = [Vec3::Y; 9];
    for (i, o) in out.iter_mut().take(8).enumerate() {
        let a = (i as f32 * 45.0).to_radians();
        *o = Vec3::new(a.sin(), 0.0, a.cos());
    }
    out
}
pub fn speaker_dir(az: f32) -> Vec3 {
    let a = az.to_radians();
    Vec3::new(a.sin(), 0.0, a.cos())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{Delay, Noise};

    /// One way, a sample at a time, as its sums are written: what eight at once are held to.
    struct Plain(Binaural, Delay);
    impl Plain {
        fn run(&mut self, x: f32) -> [f32; 2] {
            let b = &mut self.0;
            let x = b.above.run(b.back.run(x));
            self.1.push(x);
            std::array::from_fn(|e| {
                let s = self.1.read(b.late[e]);
                let [b0, b1, a1, _] = b.shadow[e];
                let y = b0 * s + b1 * b.zs[e][0] - a1 * b.zs[e][1];
                b.zs[e] = [s, y];
                y
            })
        }
    }
    /// Thirteen sounds that turn about the head, some of them not heard for a while, as one by one: less than a hundredth of a thousandth of it apart.
    #[test]
    fn eight_at_once_are_heard_as_one_by_one() {
        const MANY: usize = 13;
        let head = HEADS[2];
        let mut ways = Ways::new(MANY, head, crate::RATE);
        let mut plain: Vec<Plain> = (0..MANY).map(|_| Plain(Binaural::new(head, crate::RATE), Delay::new(96))).collect();
        let mut noise: Vec<Noise> = (0..MANY as u32).map(|k| Noise::new(k + 1)).collect();
        let (mut all, mut off) = (0.0f64, 0.0f64);
        for n in 0..400usize {
            let (mut out, mut held) = ([[0.0f32; BLOCK]; 2], [[0.0f32; BLOCK]; 2]);
            for k in (0..MANY).filter(|k| (n / 50 + k) % 4 != 0) {
                let a = n as f32 * 0.01 * (k as f32 - 6.0) + k as f32;
                let d = Vec3::new(a.sin(), 0.6 * (a * 0.7).sin(), a.cos()).normalize();
                ways.way(k).toward_as(d, k % 3 == 0);
                plain[k].0.toward_as(d, k % 3 == 0);
                let x: [f32; BLOCK] = std::array::from_fn(|_| noise[k].pink());
                *ways.feed(k) = x;
                for (i, x) in x.iter().enumerate() {
                    let two = plain[k].run(*x);
                    held.iter_mut().zip(two).for_each(|(h, y)| h[i] += y);
                }
            }
            ways.run(&mut out);
            for (o, h) in out.iter().flatten().zip(held.iter().flatten()) {
                all += f64::from(*h).powi(2);
                off += f64::from(o - h).powi(2);
            }
        }
        let db = 10.0 * (off / all).log10();
        println!("eight at once against one by one: {db:.0} dB");
        assert!(all > 1.0 && db < -100.0, "{db}");
    }
}
