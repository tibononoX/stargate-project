use core::f64::consts::PI;

use base::sums;
use serde::Serialize;

use super::volcanoes::{Kind, State, Volcano};
use super::ways::{V3, cross, unit};

/// A live volcano as its map has it: how wide its foot and its crater are (radians), whether it throws ash, its own number, its hot springs (east and
/// north of it and how wide, m; 0: none).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveFire {
    pub at: V3,
    pub wide: f64,
    pub crater: f64,
    pub active: bool,
    pub ashy: bool,
    pub seed: u32,
    pub spring: [f64; 3],
}

fn mix32(n: u32) -> u32 {
    let mut h = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}
/// A volcano's draw `k` for its flow `i`, 0 to 1.
pub fn fire_draw(seed: u32, i: u32, k: u32) -> f64 {
    f64::from(mix32(seed.wrapping_mul(977).wrapping_add(i * 31 + k)) & 0xff_ffff) / 16_777_216.0
}

/// Where its springs may lie: so far from it, of its foot's width; so wide, m; `share` of them, the flattest of so many places.
struct SpringAt {
    from: f64,
    more: f64,
    wide: [f64; 2],
    share: f64,
    tries: u32,
}
const SPRING_AT: SpringAt = SpringAt { from: 0.8, more: 0.35, wide: [110.0, 150.0], share: 0.6, tries: 12 };

/// A place's east and north on the map's frame (any two ways across, the same each time).
pub fn across_at(at: V3) -> (V3, V3) {
    let east = unit(cross(if at[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, at));
    (east, cross(at, east))
}

/// Which volcanoes may be live, of the big ones.
pub fn may_live(v: &Volcano) -> bool {
    v.state != State::Extinct && !v.is_crater() && v.kind != Kind::Seamount
}
/// One of them as its map keeps it, if it stands over its sea or is built up out of it (`high_at`: the map's height a way off, m over its sea).
pub fn live_fire(v: &Volcano, radius_km: f64, high_at: impl Fn(V3) -> f64, water: bool) -> Option<LiveFire> {
    let at = unit(v.at);
    if high_at(at) + 0.5 * v.high <= 0.0 {
        return None;
    }
    let whole = |k: usize| (sums::round(at[k] * 1e6) as i32).cast_unsigned();
    let seed = mix32(whole(0) ^ whole(1).wrapping_mul(7919) ^ whole(2).wrapping_mul(104_729)) & 65_535;
    let springs = water && fire_draw(seed, 10, 0) < SPRING_AT.share;
    let spring = if springs { spring_of(v, at, seed, v.wide * radius_km * 1000.0, high_at) } else { [0.0; 3] };
    let ashy = matches!(v.kind, Kind::Strato | Kind::Caldera | Kind::Swell);
    Some(LiveFire { at, wide: v.wide, crater: v.crater, active: v.state == State::Active, ashy, seed, spring })
}
/// Its springs where the land by its foot lies the flattest, over the sea.
fn spring_of(v: &Volcano, at: V3, seed: u32, wide_m: f64, high_at: impl Fn(V3) -> f64) -> [f64; 3] {
    let (east, north) = across_at(at);
    let to = |o: f64, w: f64| {
        let (s, c) = sums::sin_cos(w);
        high_at(unit(core::array::from_fn(|k| at[k] + o * (c * east[k] + s * north[k]))))
    };
    let (mut least, mut spring) = (f64::INFINITY, [0.0; 3]);
    for i in 0..SPRING_AT.tries {
        let way = (2.0 * PI * (f64::from(i) + fire_draw(seed, 11, i))) / f64::from(SPRING_AT.tries);
        let off = v.wide * (SPRING_AT.from + SPRING_AT.more * fire_draw(seed, 12, i));
        let highs = [to(off, way), to(off * 1.12, way), to(off * 0.88, way), to(off, way + 0.12), to(off, way - 0.12)];
        let (hi, lo) = (highs.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b)), highs.iter().fold(f64::INFINITY, |a, b| a.min(*b)));
        let tilt = hi - lo + if highs[0] < 8.0 { 1e6 } else { 0.0 };
        if tilt < least {
            let (s, c) = sums::sin_cos(way);
            least = tilt;
            spring = [(off / v.wide) * wide_m * c, (off / v.wide) * wide_m * s, SPRING_AT.wide[0] + SPRING_AT.wide[1] * fire_draw(seed, 10, 1)];
        }
    }
    if least >= 1e6 { [0.0; 3] } else { spring }
}
