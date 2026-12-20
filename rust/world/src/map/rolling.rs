use super::own::Own;
use super::ways::{V3, long, noise3};

/// What is drawn over its map, by how high that map has it over its sea, m: from where wholly (the rule's `rolled` and `hilled`).
const ROLLS: f64 = 600.0;
const HILLS: f64 = 150.0;
/// How much more a region slopes near its sea's level, where what is drawn over its map grows with that map's height.
pub fn grows(over: f64, mid: f64, relief: f64) -> f64 {
    1.0 + if over < ROLLS { mid.abs() / ROLLS } else { 0.0 } + if over < HILLS { relief.abs() / HILLS } else { 0.0 }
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
/// What is drawn over a planet's map at its gate, the same round every gate: its rolling land there, m, and how much that slopes; its finest bumps' height, m.
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub mid: f64,
    pub tilt: f64,
    pub fine: f64,
}
impl Drawn {
    pub fn new(radius_km: f64, own: &Own) -> Drawn {
        let radius = radius_km * 1000.0;
        let (mid, tilt) = mid_tilt(radius, mid_shift(radius));
        Drawn { mid, tilt, fine: own.fine() }
    }
}
