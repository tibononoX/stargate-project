//! Its lows: born in families, each on the last one's cold front; where each is, how deep and how far wound at any moment, in closed form
//! (docs/rust-weather-plan/19: how many was counted first, `a_low_passes_every_three_to_four_days`).
use std::f64::consts::PI;

use base::stream::{Stream, cell};
use base::sums::{cos, mix, sin, smooth, sqrt};

use super::shape::{self, COLD};
use super::tracks::{GOES, Ring, Tracks, way};
use crate::map::ways::{RAD, V3, dot};

/// How likely a slot's family is born, and each of its next two waves after the one before.
const ODDS: [f64; 3] = [0.95, 0.75, 0.52];
/// The shortest and the longest life on an Earth, h.
const LIVES: [f64; 2] = [62.0, 140.0];
/// No two nearer than this, of the larger one's radius, over the life they share.
const NEAR: f64 = 0.75;
/// Waves a family.
const WAVES: usize = 3;
/// From here on in its life it pales.
pub const PALES: f64 = 0.8;

/// One low's whole life, drawn at its birth.
#[derive(Clone, Copy, Debug)]
pub struct Low {
    /// Its ring's place in `Tracks::rings`, its slot, its family's number, its place in it.
    pub id: (usize, i32, i32, usize),
    pub born: f64,
    pub life: f64,
    /// Radians: where it is born; how far poleward it goes; km/h.
    from: [f64; 2],
    up: f64,
    goes: f64,
    /// 0 to 1; km.
    pub strong: f64,
    pub radius: f64,
    parent: Option<usize>,
    child: Option<usize>,
    lives: bool,
}
/// A low at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub at: V3,
    /// Downstream there, along the ground; which hand poleward is of it.
    pub down: V3,
    pub hand: f64,
    /// How much of its life is over.
    pub age: f64,
    pub radius: f64,
    pub strong: f64,
    /// 1, then fading as it dies: nothing else of it changes then.
    pub shown: f64,
    /// How far wound, radians; how far its fronts have left its middle, how long its cold one is, radii.
    pub wound: f64,
    pub off: f64,
    pub tail: f64,
    /// hPa under the air round it.
    pub deep: f64,
    pub id: (usize, i32, i32, usize),
}
impl Low {
    /// Latitude and longitude at a moment, radians.
    fn place(&self, r: &Ring, of: &Tracks, t: f64) -> [f64; 2] {
        let age = t - self.born;
        let a = age / self.life;
        let on = self.goes * (age - 0.35 * age * a * a) / (of.radius * cos(r.band * RAD));
        [self.from[0] + r.half * self.up * smooth(0.0, 0.9, a), self.from[1] + of.turns * on]
    }
    fn way(&self, r: &Ring, of: &Tracks, t: f64) -> V3 {
        let [lat, lon] = self.place(r, of, t);
        way(lat, lon)
    }
    fn wound(&self, a: f64) -> f64 {
        shape::WOUND * smooth(0.0, 0.65, a) * (0.75 + 0.25 * self.strong)
    }
    /// The place on its cold front so many radii back along it, at a moment.
    fn on_front(&self, r: &Ring, of: &Tracks, t: f64, back: f64) -> [f64; 2] {
        let a = (t - self.born) / self.life;
        let [x, y] = shape::laid(-back, self.wound(a), shape::off(a));
        let [lat, lon] = self.place(r, of, t);
        [lat + r.half * y * self.radius / of.radius, lon + of.turns * x * self.radius / of.radius / cos(lat)]
    }
}

/// The lows of a moment, and the room they are worked out in.
#[derive(Debug, Default)]
pub struct Lows {
    all: Vec<Low>,
}
impl Lows {
    pub fn new() -> Lows {
        Lows { all: Vec::with_capacity(512) }
    }
    /// Every one alive at `t` (h since the epoch), told to `each`. Whether one is born hangs on those before it alone: any moment gives the same, at one cost.
    pub fn at(&mut self, of: &Tracks, t: f64, mut each: impl FnMut(Now)) {
        for (k, r) in of.rings.iter().enumerate() {
            self.all.clear();
            let longest = LIVES[1] * r.slow;
            let first = ((t - 2.0 * longest) / r.every).floor() as i32 - 3;
            let last = (t / r.every).floor() as i32 + 1;
            for g in first..=last {
                for slot in 0..r.slots {
                    self.family(of, (k, r), slot as i32, g);
                }
            }
            for i in 0..self.all.len() {
                // (Parents come before their children.)
                self.all[i].lives = self.lives(of, r, i, t - longest);
            }
            for i in 0..self.all.len() {
                let l = self.all[i];
                if l.lives && t >= l.born && t < l.born + l.life {
                    each(self.now(of, r, &l, t));
                }
            }
        }
    }
    fn family(&mut self, of: &Tracks, (ring, r): (usize, &Ring), slot: i32, g: i32) {
        let mut own = Stream::new(cell(slot, g, 0, r.salt(of.seed).cast_signed()), 1);
        let across = of.radius * cos(r.band * RAD);
        let mut born = (f64::from(g) + 0.25 * (2.0 * own.share() - 1.0)) * r.every;
        let spread = (own.share() - 0.5) * 900.0 * r.large / across;
        let mut lon = r.angle(of, born) + 2.0 * PI * f64::from(slot) / r.slots as f64 + spread;
        let mut lat = r.line(of, born, lon) + r.half * RAD;
        let mut goes = GOES * (1.0 + 0.15 * (2.0 * own.share() - 1.0));
        let mut was: Option<usize> = None;
        for m in 0..WAVES {
            // (All it draws is drawn whether it lives or not, so that one's odds move no other's life.)
            let [late, back, quick, odds, strong, life, up, wide] = core::array::from_fn(|_| own.share());
            if let Some(p) = was {
                let before = self.all[p];
                born += (0.34 + 0.16 * late) * r.every;
                if born > before.born + 0.85 * before.life {
                    break;
                }
                [lat, lon] = before.on_front(r, of, born, 1.35 + 0.6 * back);
                goes = before.goes * (0.97 + 0.08 * quick);
            }
            let winter = of.winter(r.half, born);
            let likely = if m == 0 { ODDS[0] * (0.75 + 0.5 * winter) * r.favours(lon) } else { ODDS[m] * (0.8 + 0.4 * winter) };
            if odds > likely {
                break;
            }
            // (Many weak ones and a few strong: some one in six of the Earth's winter ones, which bring a third to a half of all their rain.)
            let strong = (0.3 + 0.7 * strong * strong) * (0.7 + 0.3 * winter);
            let here = self.all.len();
            if let Some(p) = was {
                self.all[p].child = Some(here);
            }
            self.all.push(Low {
                id: (ring, slot, g, m),
                born,
                life: mix(LIVES[0], LIVES[1], life) * r.slow,
                from: [lat, lon],
                up: (7.0 + 5.0 * up) * RAD * r.large.min(1.4),
                goes,
                strong,
                radius: (480.0 + 900.0 * wide) * (0.75 + 0.35 * strong) * r.large,
                parent: was,
                child: None,
                lives: true,
            });
            was = Some(here);
        }
    }
    /// Whether it is born at all: not where one born before it would lie too near while both live. (Those before it count whether they were born themselves
    /// or not: so no low hangs on a chain of others.) One dead before `from` matters to nobody asked for.
    fn lives(&self, of: &Tracks, r: &Ring, i: usize, from: f64) -> bool {
        let l = self.all[i];
        if l.born + l.life < from {
            return true;
        }
        if l.parent.is_some_and(|p| !self.all[p].lives) {
            return false;
        }
        for (j, e) in self.all.iter().enumerate() {
            if j == i || (e.born, e.id) >= (l.born, l.id) || e.born + e.life <= l.born {
                continue;
            }
            let end = (e.born + e.life).min(l.born + l.life);
            let near = cos(NEAR * e.radius.max(l.radius) / of.radius);
            for k in 0..=4 {
                let t = mix(l.born, end, f64::from(k) / 4.0);
                if dot(l.way(r, of, t), e.way(r, of, t)) > near {
                    return false;
                }
            }
        }
        true
    }
    fn now(&self, of: &Tracks, r: &Ring, l: &Low, t: f64) -> Now {
        let a = (t - l.born) / l.life;
        let [lat, lon] = l.place(r, of, t);
        // (Its cold front ends where the next wave runs along it.)
        let next = l.child.map(|c| self.all[c]).filter(|c| c.lives && t > c.born);
        let shorter = next.map_or(0.0, |c| (COLD - 1.5) * smooth(0.0, 0.35, (t - c.born) / c.life));
        let shown = 1.0 - smooth(PALES, 1.0, a);
        Now {
            at: way(lat, lon),
            down: [of.turns * cos(lon), 0.0, -of.turns * sin(lon)],
            hand: r.half * of.turns,
            age: a,
            radius: l.radius,
            strong: l.strong,
            shown,
            wound: l.wound(a),
            off: shape::off(a),
            tail: COLD - shorter,
            deep: 62.0 * l.strong * smooth(0.0, 0.4, a) * shown * sqrt(of.air).min(4.0),
            id: l.id,
        }
    }
}
