//! The wormhole's tube as one travels in it (today's `web/src/lib/wormhole/tunnel.ts`): its middle line is the way the address draws through the
//! galaxy. It makes every turn of that way, in their order and to their side, each as wide as the tube bears, and what runs straight between them is
//! drawn shorter; the longest ways are eased, as little as it takes, their small zigzags first. Lengths in the tube's own radii. Pure.
//! Its places are kept in 32 bits as today's are (a `Float32Array` each), its sums made in 64.
//! What is drawn of it round the eye, its rings, its sway: `rings`.
use super::vectors::or_one;
pub use super::vectors::{V3, cross, dot, least, less, most, scaled, smooth, unit};
use base::sums::{asin, exp, length, sin};
use std::f64::consts::PI;

/// Heights over the galaxy's disc drawn that many times as high.
pub const HEIGHTS: f64 = 5.0;
/// Places the way is read at, evenly along it; places kept along the tube.
const READ: usize = 512;
pub const PLACES: usize = 1024;
/// The way's corners eased away over so many places, whatever the tube bears.
const CORNERS: f64 = 3.0;

/// What the tube bears, its own radii: its tightest bend's radius; how long what runs straight is, in all; how long it may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bears {
    pub tightest: f64,
    pub runs: f64,
    pub most: f64,
}
/// The tube's middle line, evenly from the gate left to the one dialled, its whole length 1 (`PLACES` + 1 places, 3 numbers each): where it is, which
/// way it goes, its two sides (no twist between them); where on the way through the galaxy each of its places is (heights as drawn); how long it is,
/// radii; the sharpest bend's radius, as a share of its length (infinite: straight); how much it turns in all, radians.
#[derive(Clone, Debug, PartialEq)]
pub struct Tunnel {
    pub at: Vec<f32>,
    pub goes: Vec<f32>,
    pub side: Vec<f32>,
    pub over: Vec<f32>,
    pub on: Vec<f32>,
    pub long: f64,
    pub sharpest: f64,
    pub turns: f64,
}

fn mirrored(a: V3, by: V3) -> V3 {
    let k = dot(by, by);
    if k < 1e-18 { a } else { less(a, scaled(by, (2.0 * dot(by, a)) / k)) }
}
fn between(a: V3, b: V3) -> f64 {
    2.0 * asin(least(1.0, length(less(a, b)) / 2.0))
}
fn three<T: Copy + Into<f64>>(of: &[T], at: usize) -> V3 {
    [of[at].into(), of[at + 1].into(), of[at + 2].into()]
}
fn set(to: &mut [f32], at: usize, v: V3) {
    for j in 0..3 {
        to[at + j] = v[j] as f32;
    }
}

/// A line's points set evenly along it, `n` + 1 of them, 3 numbers each.
fn even(points: &[f64], n: usize) -> Vec<f64> {
    let many = points.len() / 3;
    let mut far = vec![0.0; many];
    for i in 1..many {
        far[i] = far[i - 1] + length(less(three(points, 3 * i), three(points, 3 * i - 3)));
    }
    let long = far[many - 1];
    let mut line = vec![0.0; 3 * (n + 1)];
    let mut i = 1;
    for k in 0..=n {
        let d = (k as f64 / n as f64) * long;
        while i < many - 1 && far[i] < d {
            i += 1;
        }
        let f = (d - far[i - 1]) / or_one(far[i] - far[i - 1]);
        for j in 0..3 {
            line[3 * k + j] = points[3 * i - 3 + j] + (points[3 * i + j] - points[3 * i - 3 + j]) * f;
        }
    }
    line
}

/// Half a turn's sines, `READ` of them, and the other half's: a wave's at each place.
fn sines() -> Vec<f64> {
    (0..2 * READ).map(|i| sin((PI * i as f64) / READ as f64)).collect()
}
/// The straight way between an even line's two ends, at each of its places.
fn straight(line: &[f64], i: usize, j: usize) -> f64 {
    line[j] + (line[3 * READ + j] - line[j]) * (i as f64 / READ as f64)
}
/// What an even line is off from the straight way between its two ends, as waves that are nothing at either (its sine transform): one wave over its
/// whole length, then two, and so on; 3 numbers each.
fn waves_of(line: &[f64], sines: &[f64]) -> Vec<f64> {
    let n = READ;
    let mut off = vec![0.0; 3 * n];
    for i in 1..n {
        for j in 0..3 {
            off[3 * i + j] = line[3 * i + j] - straight(line, i, j);
        }
    }
    let mut out = vec![0.0; 3 * n];
    for k in 1..n {
        let mut sum = [0.0; 3];
        for i in 1..n {
            let s = sines[(i * k) % (2 * n)];
            for j in 0..3 {
                sum[j] += s * off[3 * i + j];
            }
        }
        for j in 0..3 {
            out[3 * k + j] = (2.0 * sum[j]) / n as f64;
        }
    }
    out
}
/// The line eased over so many of its places each way, its two ends where they are: its long waves stay, the shorter ones go.
fn eased(line: &[f64], waves: &[f64], wide: f64, sines: &[f64]) -> Vec<f64> {
    let n = READ;
    let mut out = vec![0.0; line.len()];
    for i in 0..=n {
        for j in 0..3 {
            out[3 * i + j] = straight(line, i, j);
        }
    }
    for k in 1..n {
        let turn = (PI * k as f64 * wide) / n as f64;
        let stays = exp(-0.5 * (turn * turn));
        if stays < 1e-5 {
            break;
        }
        let wave = [stays * waves[3 * k], stays * waves[3 * k + 1], stays * waves[3 * k + 2]];
        for i in 1..n {
            let s = sines[(i * k) % (2 * n)];
            for j in 0..3 {
                out[3 * i + j] += s * wave[j];
            }
        }
    }
    out
}

/// How sharply an even line bends at its sharpest (radians over its whole length), and how much it turns in all.
fn bends<T: Copy + Into<f64>>(line: &[T]) -> (f64, f64) {
    let n = line.len() / 3 - 1;
    let (mut sharpest, mut turns) = (0.0, 0.0);
    let mut was: Option<V3> = None;
    for i in 1..=n {
        let way = unit(less(three(line, 3 * i), three(line, 3 * i - 3)));
        if let Some(was) = was {
            let turn = between(way, was);
            sharpest = most(sharpest, turn * n as f64);
            turns += turn;
        }
        was = Some(way);
    }
    (sharpest, turns)
}

/// The tube along that way through the galaxy (two points of it at the least), every turn of it made; a way that would take too long eased first,
/// as little as it takes.
pub fn tunnel_of(way: &[V3], Bears { tightest, runs, most: longest }: Bears) -> Tunnel {
    let points: Vec<f64> = way.iter().flat_map(|p| [p[0], p[1], p[2] * HEIGHTS]).collect();
    let sines = sines();
    let line = even(&points, READ);
    let waves = waves_of(&line, &sines);
    let as_line = |wide: f64| even(&eased(&line, &waves, wide, &sines), READ);
    let straight = least(runs, longest);
    let fits = |l: &[f64]| straight + tightest * bends(l).1 <= longest;
    let mut on = as_line(CORNERS);
    if !fits(&on) {
        let (mut lo, mut hi) = (CORNERS, 2.0 * CORNERS);
        while hi < READ as f64 && !fits(&as_line(hi)) {
            (lo, hi) = (hi, hi * 2.0);
        }
        for _ in 0..8 {
            let mid = (lo + hi) / 2.0;
            if fits(&as_line(mid)) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        on = as_line(hi);
    }
    laid(&on, tightest, straight)
}

/// The tube that makes each turn of an even line no tighter than that, in their order and to their side: so much of it for each, the more the more
/// it turns; `runs` shared out along it all.
fn laid(line: &[f64], tightest: f64, runs: f64) -> Tunnel {
    let n = line.len() / 3 - 1;
    let ways: Vec<V3> = (0..n).map(|i| unit(less(three(line, 3 * i + 3), three(line, 3 * i)))).collect();
    // How far along the tube each of those ways is taken, radii.
    let mut taken = vec![0.0; n];
    for i in 1..n {
        taken[i] = taken[i - 1] + runs / (n - 1) as f64 + tightest * between(ways[i], ways[i - 1]);
    }
    let long = taken[n - 1];
    let [mut at, mut goes, mut side, mut over, mut on] = [(); 5].map(|()| vec![0f32; 3 * (PLACES + 1)]);
    let mut place = [0.0; 3];
    let mut was: Option<V3> = None;
    let mut i = 1;
    for k in 0..=PLACES {
        let far = (k as f64 / PLACES as f64) * long;
        while i < n - 1 && taken[i] < far {
            i += 1;
        }
        let f = least(1.0, (far - taken[i - 1]) / or_one(taken[i] - taken[i - 1]));
        let (a, b) = (ways[i - 1], ways[i]);
        // (Evenly round from one way to the next.)
        let turn = between(a, b);
        let (sa, sb) = (sin((1.0 - f) * turn), sin(f * turn));
        let now = if turn < 1e-6 { a } else { unit([a[0] * sa + b[0] * sb, a[1] * sa + b[1] * sb, a[2] * sa + b[2] * sb]) };
        if let Some(was) = was {
            let mid = unit([was[0] + now[0], was[1] + now[1], was[2] + now[2]]);
            for j in 0..3 {
                place[j] += mid[j] / PLACES as f64;
            }
        }
        set(&mut at, 3 * k, place);
        set(&mut goes, 3 * k, now);
        // (Where on the line it is: round the corner it turns at, from half way along the stretch before to half way along the one after.)
        let x = if k == 0 {
            0.0
        } else if k == PLACES {
            n as f64
        } else {
            least(n as f64, most(0.0, i as f64 - 0.5 + f))
        };
        let p = (n - 1).min(x.floor() as usize);
        for j in 0..3 {
            on[3 * k + j] = (line[3 * p + j] + (line[3 * p + 3 + j] - line[3 * p + j]) * (x - p as f64)) as f32;
        }
        was = Some(now);
    }
    sides(&at, &goes, &mut side, &mut over);
    let (sharpest, turns) = bends(&at);
    Tunnel { at, goes, side, over, on, long, sharpest: if sharpest > 0.0 { 1.0 / sharpest } else { f64::INFINITY }, turns }
}

/// Its sides, carried along it without a twist (by two mirrors, Wang and others' double reflection).
fn sides(at: &[f32], goes: &[f32], side: &mut [f32], over: &mut [f32]) {
    let t0 = three(goes, 0);
    // (Over it at first: the galaxy's north, or the way out of its centre where it goes straight up.)
    let up = if t0[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let mut r = cross(t0, up);
    r = scaled(r, 1.0 / length(r));
    set(side, 0, r);
    set(over, 0, cross(r, t0));
    for i in 1..=PLACES {
        let (t, next) = (three(goes, 3 * i - 3), three(goes, 3 * i));
        let v = less(three(at, 3 * i), three(at, 3 * i - 3));
        let r1 = mirrored(r, v);
        r = mirrored(r1, less(next, mirrored(t, v)));
        set(side, 3 * i, r);
        set(over, 3 * i, cross(r, next));
    }
}

/// A place of it, `u` of the way along (0 to 1; straight on past its ends): where, which way, its side, its over; 12 numbers.
pub fn place_along(tunnel: &Tunnel, u: f64) -> [f64; 12] {
    let within = least(1.0, most(0.0, u));
    let x = within * PLACES as f64;
    let i = (PLACES - 1).min(x.floor() as usize);
    let f = x - i as f64;
    let mut out = [0.0; 12];
    for (k, of) in [&tunnel.at, &tunnel.goes, &tunnel.side, &tunnel.over].into_iter().enumerate() {
        for j in 0..3 {
            out[3 * k + j] = f64::from(of[3 * i + j]) * (1.0 - f) + f64::from(of[3 * i + 3 + j]) * f;
        }
    }
    let past = u - within;
    if past != 0.0 && !past.is_nan() {
        for j in 0..3 {
            out[j] += past * out[3 + j];
        }
    }
    out
}
