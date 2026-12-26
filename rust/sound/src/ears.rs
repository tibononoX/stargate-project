//! Where the sound ends: speakers (2 to 7.1), or headphones through a model of the head. Directions in the head's frame: x right, y up, z ahead.
use base::glam::Vec3;

use crate::dsp::{Biquad, Delay, Kind};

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
    line: Delay,
    shadow: [[f32; 4]; 2],
    zs: [[f32; 2]; 2],
    back: Biquad,
    above: Biquad,
    late: [f32; 2],
    head: HeadSet,
    rate: f32,
}
const SOUND: f32 = 343.0;
impl Binaural {
    pub fn new(head: HeadSet, rate: f32) -> Binaural {
        let mut b =
            Binaural { line: Delay::new(96), shadow: [[1.0, 0.0, 0.0, 0.0]; 2], zs: [[0.0; 2]; 2], back: Biquad::default(), above: Biquad::default(), late: [0.0; 2], head, rate };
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
    /// One sample in, the two ears' out, added to `out`.
    #[inline]
    pub fn run(&mut self, x: f32, g: f32, out: &mut [f32]) {
        let x = self.above.run(self.back.run(x));
        self.line.push(x);
        for e in 0..2 {
            let s = self.line.read(self.late[e]);
            let [b0, b1, a1, _] = self.shadow[e];
            let z = &mut self.zs[e];
            let y = b0 * s + b1 * z[0] - a1 * z[1];
            z[0] = s;
            z[1] = y;
            out[e] += y * g;
        }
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
