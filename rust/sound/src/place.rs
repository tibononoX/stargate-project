//! The ways to the ear, worked out from what is really round it: how far through which air (its loudness, its highs, how late), what hides a
//! sound (rays: half hidden is duller and quieter, behind a ridge it comes over the top), and what the place sends back (rays out from the ear:
//! the first echoes from their sides, the tail as long and dull as the place makes it). One rule for a valley, a wood, a cave, a cockpit.
use base::glam::Vec3;

use crate::echoes::{Room, TAPS, Tap};
use crate::hides::Thing;

/// What a ray meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Soil,
    Rock,
    /// Old lava, a cave's: rough and full of holes, dust on its floor.
    Lava,
    /// A limestone cave's: smooth and wet, clay on its floor.
    Limestone,
    Grass,
    Snow,
    Sand,
    Water,
    Ice,
    Trunk,
    Leaves,
    Metal,
    /// Inside a ship: panels, seats, padding.
    Cabin,
}
impl Stuff {
    /// How much it swallows (mid), the highs it gives back (Hz), how much it scatters, how much goes through it.
    pub fn acts(self) -> (f32, f32, f32, f32) {
        match self {
            Stuff::Soil => (0.3, 4000.0, 0.5, 0.0),
            Stuff::Rock => (0.05, 9000.0, 0.3, 0.0),
            Stuff::Lava => (0.14, 6000.0, 0.6, 0.0),
            Stuff::Limestone => (0.1, 7500.0, 0.5, 0.0),
            Stuff::Grass => (0.5, 2500.0, 0.6, 0.0),
            Stuff::Snow => (0.7, 1500.0, 0.5, 0.0),
            Stuff::Sand => (0.4, 3000.0, 0.4, 0.0),
            Stuff::Water => (0.02, 12000.0, 0.05, 0.0),
            Stuff::Ice => (0.03, 10000.0, 0.1, 0.0),
            Stuff::Trunk => (0.15, 5000.0, 0.8, 0.0),
            Stuff::Leaves => (0.6, 2000.0, 0.9, 0.7),
            Stuff::Metal => (0.03, 12000.0, 0.1, 0.0),
            Stuff::Cabin => (0.25, 7000.0, 0.4, 0.0),
        }
    }
}
/// Where a ray stopped: how far, the face it met, what it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met {
    pub far: f32,
    pub normal: Vec3,
    pub stuff: Stuff,
}
/// What is round the ear, asked by rays: from a place (m, from the ear) toward a direction (a unit), the first thing met within `far`.
pub trait Around {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met>;
    /// How high the ground is so far east and north of the ear, m over it (under 0: below); none: not known.
    fn ground(&self, _east: f32, _north: f32) -> Option<f32> {
        None
    }
    /// The plain things that stand near and may hide a sound (`hides`: a proposition, asked by a tool alone), each from the ear.
    fn things(&self, _each: &mut dyn FnMut(Thing)) {}
    /// The tree that stands nearest to a place, m east and north of the ear, within so many metres of it.
    fn tree(&self, _at: [f32; 2], _within: f32) -> Trees {
        Trees::Untold
    }
}
/// A tree near a place, for a bird: whoever tells of the place knows nothing of trees; they are still to come there; none stands there; where its foot is from
/// the ear, and how high it stands, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trees {
    Untold,
    Later,
    None,
    Tree(Vec3, f32),
}
/// Nothing at all round.
pub struct Nothing;
impl Around for Nothing {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
}

/// The air the ear is in: its density (kg/m³), the speed of sound in it (m/s), its warmth (°C), how damp (0 to 1); or the ear under water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    pub density: f32,
    pub speed: f32,
    pub celsius: f32,
    pub damp: f32,
    pub under_water: bool,
}
pub const EARTH: Air = Air { density: 1.225, speed: 343.0, celsius: 15.0, damp: 0.6, under_water: false };
pub const NO_AIR: Air = Air { density: 0.0, speed: 343.0, celsius: -270.0, damp: 0.0, under_water: false };
/// kg/m³ under which no sound goes through it.
pub const THINNEST: f32 = 1e-4;
impl Air {
    pub fn carries(&self) -> bool {
        self.under_water || self.density > THINNEST
    }
    /// dB a sound of the same strength is louder or quieter by in this air than in the Earth's (its impedance, ρc).
    pub fn impedance_db(&self) -> f32 {
        if self.under_water { 0.0 } else { 10.0 * ((self.density * self.speed).max(1e-9) / (1.225 * 343.0)).log10() }
    }
    pub fn speed(&self) -> f32 {
        if self.under_water { 1480.0 } else { self.speed.max(50.0) }
    }
    /// dB a metre the air takes from `hz` (ISO 9613-1), scaled by how thin it is.
    pub fn absorbs(&self, hz: f32) -> f32 {
        let t = self.celsius + 273.15;
        let pr = (self.density / 1.225).clamp(0.001, 100.0);
        let t0 = 293.15;
        let psat = 10f32.powf(-6.8346 * (273.16 / t).powf(1.261) + 4.6151);
        let h = (self.damp * 100.0).clamp(1.0, 100.0) * psat / pr;
        let fro = pr * (24.0 + 4.04e4 * h * (0.02 + h) / (0.391 + h));
        let frn = pr * (t / t0).powf(-0.5) * (9.0 + 280.0 * h * (-4.170 * ((t / t0).powf(-1.0 / 3.0) - 1.0)).exp());
        let f2 = hz * hz;
        8.686 * f2 * (1.84e-11 / pr * (t / t0).sqrt() + (t / t0).powf(-2.5) * (0.01275 * (-2239.1 / t).exp() / (fro + f2 / fro) + 0.1068 * (-3352.0 / t).exp() / (frn + f2 / frn)))
    }
    /// Hz above which `far` m of it has taken 6 dB.
    pub fn keeps(&self, far: f32) -> f32 {
        if self.under_water {
            return 20_000.0;
        }
        let mut hz: f32 = 20_000.0;
        while hz > 200.0 && self.absorbs(hz) * far > 6.0 {
            hz *= 0.84;
        }
        hz
    }
}

/// How a point reaches the ear: its level there (dB SPL; none: not at all), from where, the highs kept, how late (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub spl: f32,
    pub dir: Vec3,
    pub cut: f32,
    pub late: f32,
    /// 0 to 1: how much of it was hidden.
    pub hidden: f32,
}
pub const UNHEARD: f32 = -100.0;
/// A sound of `spl` dB at a metre, `width` m wide, at `at` (m from the ear), through `air` and what is `around`.
pub fn way(at: Vec3, spl: f32, width: f32, air: &Air, around: &dyn Around) -> Way {
    let d = at.length().max(0.05);
    let dir = at / d;
    if !air.carries() {
        return Way { spl: UNHEARD, dir, cut: 20.0, late: 0.0, hidden: 1.0 };
    }
    let near = (d * d + 0.25 * width * width).sqrt().max(0.3);
    let mut level = spl - 20.0 * near.log10() + air.impedance_db();
    let mut cut = air.keeps(d);
    let mut from = dir;
    let hidden;
    if air.under_water {
        level -= 30.0;
        cut = cut.min(500.0);
    }
    if let Some(m) = around.ray(Vec3::ZERO, dir, d - 0.5) {
        let (_, _, _, through) = m.stuff.acts();
        if through > 0.0 {
            hidden = 1.0 - through;
            level -= 6.0 * hidden;
            cut = cut.min(3000.0);
        } else {
            let (over, delta) = over_the_top(at, d, m.far, around);
            let n = 2.0 * delta * 500.0 / air.speed();
            level -= (10.0 * (3.0 + 20.0 * n).log10()).min(25.0);
            cut = cut.min((4000.0 / (1.0 + 4.0 * delta)).max(250.0));
            from = over;
            hidden = 1.0;
        }
    } else {
        // (Half hidden: two rays to its sides, for trunks and rocks.)
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::X) * (0.5 + 0.5 * width.min(4.0));
        let mut part = 0.0;
        for s in [side, -side] {
            let to = at + s;
            if let Some(m) = around.ray(Vec3::ZERO, to.normalize_or(dir), to.length() - 0.5) {
                part += 0.5 * (1.0 - m.stuff.acts().3);
            }
        }
        hidden = part * 0.5;
        level -= 4.0 * hidden;
        cut = cut.min(20_000.0 * (1.0 - 0.8 * hidden));
    }
    Way { spl: level, dir: from, cut, late: d / air.speed(), hidden }
}
/// Over what hides it: the way up (from the ear) that first clears it, and how much longer that way is (m).
fn over_the_top(at: Vec3, d: f32, block: f32, around: &dyn Around) -> (Vec3, f32) {
    let dir = at / d;
    let up = (Vec3::Y - dir * dir.y).normalize_or(Vec3::Y);
    for deg in [3.0f32, 6.0, 10.0, 16.0, 25.0, 40.0, 60.0] {
        let a = deg.to_radians();
        let tilt = dir * a.cos() + up * a.sin();
        if around.ray(Vec3::ZERO, tilt, block + 1.0).is_none() {
            let top = tilt * (block / a.cos());
            return (tilt, top.length() + (at - top).length() - d);
        }
    }
    (Vec3::Y, 2.0 * block)
}

/// So many rays out from the ear for what the place sends back.
pub const RAYS: usize = 64;
/// m: farther, nothing comes back that counts.
pub const FARTHEST: f32 = 400.0;
/// The rays' directions, even over the sphere (Fibonacci's).
pub fn rays() -> [Vec3; RAYS] {
    std::array::from_fn(|i| {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / RAYS as f32;
        let r = (1.0 - y * y).sqrt();
        let a = i as f32 * 2.399_963;
        Vec3::new(r * a.cos(), y, r * a.sin())
    })
}
/// What the place sends back, from rays out of the ear.
pub fn room(air: &Air, around: &dyn Around) -> Room {
    if !air.carries() {
        return crate::echoes::OPEN;
    }
    let c = air.speed();
    let mut hits: [(f32, Tap); RAYS] = [(0.0, crate::echoes::OPEN.taps[0]); RAYS];
    let (mut n, mut open, mut swallow, mut bright, mut path, mut closed) = (0usize, 0usize, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for d in rays() {
        let Some(m) = around.ray(Vec3::ZERO, d, FARTHEST) else {
            open += 1;
            continue;
        };
        let (a, hi, scatter, through) = m.stuff.acts();
        let t = m.far.max(0.3);
        let facing = d.dot(m.normal).abs();
        let back = (1.0 - a) * (1.0 - through) * (facing.powi(4) * (1.0 - scatter) + 0.35 * scatter * facing);
        let gain = back / (2.0 * t) * 4.0 / (RAYS as f32).sqrt();
        hits[n] = (gain, Tap { late: 2.0 * t / c, gain, dir: d, bright: hi.min(air.keeps(2.0 * t)) });
        n += 1;
        swallow += a + through * 0.5;
        closed += 1.0 - through;
        bright += hi;
        path += t;
    }
    let shut = closed / RAYS as f32;
    let alpha = (open as f32 + swallow) / RAYS as f32;
    let free = if n == 0 { 0.0 } else { 1.1 * path / n as f32 };
    let tail = (13.8 * free / (c * -(1.0 - alpha.min(0.999)).ln())).clamp(0.08, 6.0);
    hits[..n].sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut room = Room { tail, tail_gain: 0.35 * shut.powf(2.5), bright: if n == 0 { 8000.0 } else { bright / n as f32 }, pre: 0.0, ..crate::echoes::OPEN };
    // (The strongest close by and the strongest late each keep half the places: a far wall's echo is heard over many near ones.)
    for late in [false, true, false, true] {
        for (_, tap) in hits[..n].iter().filter(|(_, t)| (t.late >= 0.05) == late) {
            if room.n == TAPS || room.taps[..room.n].iter().filter(|k| (k.late >= 0.05) == late).count() >= TAPS / 2 {
                break;
            }
            if room.taps[..room.n].iter().any(|k| (k.late - tap.late).abs() < 0.003 && k.dir.dot(tap.dir) > 0.7) {
                continue;
            }
            room.taps[room.n] = *tap;
            room.n += 1;
        }
    }
    room.pre = room.taps[..room.n].iter().map(|t| t.late).fold(0.08f32, f32::min);
    room
}
