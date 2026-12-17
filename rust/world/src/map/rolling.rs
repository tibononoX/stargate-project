use base::sums::smooth;

use super::own::{OWN_AT, Own};
use super::ways::{V3, long, noise3};

/// What is drawn over its map, by how high that map has it over its sea, m: from where wholly, over it and under it.
const ROLLS: f64 = 600.0;
const HILLS: f64 = 150.0;
const BUMPS: f64 = 40.0;
const UNDER: f64 = 1000.0;
const DEEP: f64 = 3000.0;
fn by_sea(over: f64, whole: f64, deep: f64) -> f64 {
    if over > 0.0 { (over / whole).min(1.0) } else { smooth(0.0, 1.0, -over / deep) }
}
pub fn rolled(over: f64) -> f64 {
    by_sea(over, ROLLS, UNDER)
}
pub fn bumped(over: f64) -> f64 {
    by_sea(over, BUMPS, UNDER)
}
/// How much more a region slopes near its sea's level, where what is drawn over its map grows with that map's height.
pub fn grows(over: f64, mid: f64, relief: f64) -> f64 {
    1.0 + if over < ROLLS { mid.abs() / ROLLS } else { 0.0 } + if over < HILLS { relief.abs() / HILLS } else { 0.0 }
}
/// Its beaches: what its waves heap up along its shores, m, and what they dig before them.
fn beached(h: f64) -> f64 {
    if h > 0.0 { 0.8 * (h / 0.06).min(1.0) * (1.0 - h / 40.0).max(0.0) } else { (4.0 * h) / (1.0 - h) }
}
/// How much its rolling land `mid` and its own `relief` add to its map's height `over` its sea, m, its beaches with them: never down to its sea. `mean`: what
/// that relief rises about.
pub fn shored(over: f64, mid: f64, relief: f64, mean: f64) -> f64 {
    let own = relief - mean;
    let off = 0.04 * (1.0 - over.abs() / (if over > 0.0 { 40.0 } else { 12.0 })).max(0.0) * own;
    let o = over + off;
    let x = rolled(o) * mid + by_sea(o, HILLS, DEEP) * (if o > 0.0 { relief } else { own });
    let adds = off + if o > 0.0 && x < -0.5 * o { -o - (o * o) / (4.0 * x) } else { x };
    adds + beached(over + adds)
}

/// Its rolling uplands and lowlands over some tens of km, m.
pub const MIDS: i32 = 4;
pub fn mid_of(d: V3, radius: f64, o: V3) -> f64 {
    let (mut sum, mut k, mut a) = (0.0, radius / 80_000.0, 700.0);
    for i in 0..MIDS {
        sum += a * (noise3(d[0] * k + o[0], d[1] * k + o[1], d[2] * k + o[2], 60 + i) - 0.5);
        k *= 2.1;
        a *= 0.5;
    }
    sum
}
const UP: V3 = [0.0, 1.0, 0.0];
/// Its rolling land at the gate, m, and how much that slopes there (rise over run).
fn mid_tilt(radius: f64, o: V3) -> (f64, f64) {
    const E: f64 = 200.0;
    let off = |x: f64, z: f64| {
        let l = long([x / radius, 1.0, z / radius]);
        [x / radius / l, 1.0 / l, z / radius / l]
    };
    let mid = mid_of(UP, radius, o);
    (mid, long([mid_of(off(E, 0.0), radius, o) - mid, mid_of(off(0.0, E), radius, o) - mid]) / E)
}
/// Where in its noise its rolling land is read, by the planet's size, m: the first of so many places where it slopes least under the gate.
pub fn mid_shift(radius: f64) -> V3 {
    let mut best: Option<(V3, f64)> = None;
    for t in 0..256 {
        let t = f64::from(t);
        let o = [5.3 + 37.1 * t, 1.9 + 23.3 * t, 8.1 + 51.7 * t];
        let tilt = mid_tilt(radius, o).1;
        if best.is_none_or(|b| tilt < b.1) {
            best = Some((o, tilt));
        }
        // (Under a twentieth of a degree: enough.)
        if tilt < 0.0009 {
            break;
        }
    }
    best.map_or([0.0; 3], |b| b.0)
}
/// How much its land the way d is cut into hills and valleys, 0 to 1, so high over its sea, on a planet of that radius, m.
pub fn rugged_of(d: V3, over: f64, radius: f64) -> f64 {
    let k = radius / 350_000.0;
    (smooth(0.42, 0.68, noise3(d[0] * k + 4.4, d[1] * k + 4.4, d[2] * k + 4.4, 76)) + 0.5 * smooth(500.0, 2000.0, over)).min(1.0)
}

/// What is drawn over a planet's map at its gate, the same round every gate: its rolling land there, m, and how much that slopes; its finest bumps' height, m.
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub mid: f64,
    pub tilt: f64,
    pub fine: f64,
    radius: f64,
}
impl Drawn {
    pub fn new(radius_km: f64, own: &Own) -> Drawn {
        let radius = radius_km * 1000.0;
        let (mid, tilt) = mid_tilt(radius, mid_shift(radius));
        Drawn { mid, tilt, fine: own.fine(OWN_AT), radius }
    }
    /// How cut its land is there, by how high its map has it, m.
    pub fn rugged(&self, above: f64) -> f64 {
        rugged_of(UP, above, self.radius)
    }
}

/// How its climate forms its slopes: how far its crests are rounded, m either side, where it is wet; its slopes' feet worn back where it is dry, falling only so
/// much as steeply under what they rise about. By its year's warmth, °C, its rain, m a year, what its rain's season adds to its dry edge.
pub struct Formed {
    pub round: f64,
    pub foot: f64,
}
pub fn formed_by(mean: f64, rain: f64, term: f64) -> Formed {
    let to = |from: f64, whole: f64, v: f64| smooth(0.0, 1.0, (v - from) / (whole - from));
    let wets = rain / (0.02 * mean + term).max(0.02);
    let wet = to(1.0, 2.0, wets) * to(-2.0, 2.0, mean);
    let dry = 1.0 - to(0.4, 0.9, wets);
    Formed { round: 15.0 * wet, foot: 1.0 - (1.0 - 0.2) * dry }
}
impl Formed {
    pub fn footed(&self, relief: f64, about: f64) -> f64 {
        if relief >= about { relief } else { about - (about - relief) * self.foot }
    }
}
