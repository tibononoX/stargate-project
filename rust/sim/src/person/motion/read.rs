//! A file of recorded motion read (today's `motionOf`): its moments and their mirror images, what each is like (its traits), on one scale.
use super::{AHEAD, KEPT, Moment, Motion, READ, TRAITS, TURN, WIDTH, joint_at};
use base::sums::{cos, length, round, sin, sqrt};
use forms::person::math::{Quat, V3, least, mirrored, most, normal, turn, turn_to, turn_y};
use forms::person::skeleton::{Sided, sided};
use serde_json::Value;

/// A stride that goes round is laid out for so long, s: as far as his way ahead counts, and some.
const LOOPS: f64 = 4.0;
/// How much each trait counts: his feet's places, their speeds, his hips' speed, his way ahead, the way he faces there.
const COUNTS: [f64; 5] = [1.0, 1.0, 1.2, 1.3, 1.1];

/// What the file's head says: so many moments a second; they walk up to so fast, m/s (none said: 1.75); its clips.
struct Head {
    rate: f64,
    walks: Option<f64>,
    clips: Vec<(usize, usize, Option<f64>)>,
}
fn head_of(text: &[u8]) -> Option<Head> {
    let v: Value = serde_json::from_slice(text).ok()?;
    let clips = v.get("clips")?.as_array()?.iter().map(|c| Some((c.get("from")?.as_u64()? as usize, c.get("count")?.as_u64()? as usize, c.get("loop").and_then(Value::as_f64).filter(|l| *l != 0.0))));
    Some(Head { rate: v.get("rate")?.as_f64()?, walks: v.get("walks").and_then(Value::as_f64), clips: clips.collect::<Option<_>>()? })
}
/// A moment of the file, or its mirror image, `on` further along.
fn moment(data: &[i16], mirror: bool, on: f64) -> Moment {
    let n = |k: usize| f64::from(data[k]) / 3000.0;
    let turns: [Quat; KEPT] = std::array::from_fn(|b| {
        let [x, y, z] = [0, 1, 2].map(|k| f64::from(data[7 + b * 3 + k]) / TURN);
        normal([x, y, z, sqrt(most(0.0, 1.0 - x * x - y * y - z * z))])
    });
    let down = [data[6] & 1 > 0, data[6] & 2 > 0];
    if mirror {
        Moment { x: -n(0), z: n(1) + on, heading: -n(2) * 4.0, hips: [-n(4), n(3), n(5)], down: [down[1], down[0]], turns: std::array::from_fn(|b| mirrored(turns[if b < 6 { b } else if b < 14 { b + 8 } else { b - 8 }])) }
    } else {
        Moment { x: n(0), z: n(1) + on, heading: n(2) * 4.0, hips: [n(4), n(3), n(5)], down, turns }
    }
}
/// What is known of every moment as the file is read.
struct Read {
    rate: f64,
    walks: Option<f64>,
    moments: Vec<Moment>,
    last: Vec<usize>,
    from: Vec<usize>,
    loops: Vec<(f64, usize)>,
}
fn read(file: &[u8]) -> Option<Read> {
    let long = u32::from_le_bytes(file.get(..4)?.try_into().ok()?) as usize;
    let head = head_of(file.get(4..4 + long)?)?;
    let data: Vec<i16> = file.get(4 + long..)?.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
    let mut r = Read { rate: head.rate, walks: head.walks, moments: Vec::new(), last: Vec::new(), from: Vec::new(), loops: Vec::new() };
    for mirror in [false, true] {
        for (from, count, round) in &head.clips {
            let first = r.moments.len();
            let rounds = if round.is_some() { ((LOOPS * head.rate) / *count as f64).ceil() as usize } else { 1 };
            let all = count * rounds;
            for i in 0..all {
                let o = (from + (i % count)) * WIDTH;
                r.moments.push(moment(data.get(o..o + WIDTH)?, mirror, round.unwrap_or(0.0) * (i / count) as f64));
                r.last.push(first + all - 1);
                r.from.push(first);
                r.loops.push(round.map_or((0.0, 0), |l| ((l * head.rate) / *count as f64, *count)));
            }
        }
    }
    Some(r)
}
/// What a moment is like, before it is put on one scale: his feet's places and speeds, his hips' speed, his way ahead.
fn traits_of(r: &Read, feet: &[[V3; 2]], i: usize) -> [f64; TRAITS] {
    let Read { rate, moments, last, from, .. } = r;
    let (a, b) = (from[i].max(i.saturating_sub(1)), last[i].min(i + 1));
    let s = rate / most(1.0, b as f64 - a as f64);
    let (m, p, q) = (&moments[i], &moments[a], &moments[b]);
    let local = |x: f64, z: f64| turn(turn_y(-m.heading), [x, 0.0, z]);
    let v = local((q.x - p.x) * s, (q.z - p.z) * s);
    let mut t = [0.0; TRAITS];
    for side in 0..2 {
        t[side * 3..side * 3 + 3].copy_from_slice(&feet[i][side]);
        let (f, g) = (feet[a][side], feet[b][side]);
        // (As he goes: a foot on the ground goes back under him.)
        t[6 + side * 3..9 + side * 3].copy_from_slice(&[(g[0] - f[0]) * s + v[0], (g[1] - f[1]) * s, (g[2] - f[2]) * s + v[2]]);
    }
    t[12..15].copy_from_slice(&[v[0], (q.hips[1] - p.hips[1]) * s, v[2]]);
    for (k, ahead) in AHEAD.iter().enumerate() {
        // (Past the recording's end, he goes on as he went.)
        let j = i + round(ahead * rate) as usize;
        let e = &moments[j.min(last[i])];
        let over = most(0.0, j as f64 - last[i] as f64) / rate;
        let back = from[i].max(last[i].saturating_sub(4));
        let before = &moments[back];
        let by = (over * rate) / most(1.0, (last[i] - back) as f64);
        let end = &moments[last[i]];
        let way = local(e.x + (end.x - before.x) * by - m.x, e.z + (end.z - before.z) * by - m.z);
        let face = turn_to(m.heading, e.heading);
        t[15 + k * 4..19 + k * 4].copy_from_slice(&[way[0], way[2], sin(face), cos(face)]);
    }
    t
}
/// Whether he runs at a moment, or is about to; whether he is gathering speed.
fn paces(r: &Read, runs: &mut [u8], launches: &mut [u8]) {
    let Read { rate, moments, last, from, walks, .. } = r;
    let far = |a: usize, b: usize| length([moments[b].x - moments[a].x, moments[b].z - moments[a].z]);
    for i in 0..moments.len() {
        let mut j = i;
        while (j as f64) < least(last[i] as f64 - 3.0, i as f64 + rate * 1.1) {
            let fast = (far(j, j + 3) * rate) / 3.0;
            runs[i] = runs[i].max(if fast > most(2.3, walks.unwrap_or(0.0)) { 2 } else if fast > walks.unwrap_or(1.75) { 1 } else { 0 });
            j += 3;
        }
    }
    // (Over half a second: a stride's own quickening is no launch.)
    let pace = |i: usize| {
        let (a, b) = (from[i].max(i.saturating_sub(8)), last[i].min(i + 8));
        (far(a, b) * rate) / most(1.0, b as f64 - a as f64)
    };
    for i in 0..moments.len() {
        let mut j = i + 4;
        while (j as f64) <= least(last[i] as f64, i as f64 + rate) {
            if pace(j) > pace(i) + 0.6 {
                launches[i] = 1;
            }
            j += 4;
        }
    }
}
/// Each kind of trait on one scale: as much as it varies.
fn scaled(traits: &mut [f32], means: &mut [f32], weigh: &mut [f32], count: usize) {
    let mut groups = vec![(0, 6, COUNTS[0]), (6, 12, COUNTS[1]), (12, 15, COUNTS[2])];
    for k in 0..AHEAD.len() {
        groups.extend([(15 + k * 4, 17 + k * 4, COUNTS[3]), (17 + k * 4, 19 + k * 4, COUNTS[4])]);
    }
    let n = count as f64;
    for (a, b, counts) in groups {
        let mut spread = 0.0;
        for k in a..b {
            let of = |i: usize| f64::from(traits[i * TRAITS + k]);
            let mean = (0..count).fold(0.0, |mean, i| mean + of(i) / n);
            let varies = (0..count).fold(0.0, |varies, i| varies + (of(i) - mean) * (of(i) - mean) / n);
            means[k] = mean as f32;
            spread += sqrt(varies) / (b - a) as f64;
        }
        for w in &mut weigh[a..b] {
            *w = (counts / spread) as f32;
        }
    }
    for i in 0..count {
        for k in 0..TRAITS {
            traits[i * TRAITS + k] = ((f64::from(traits[i * TRAITS + k]) - f64::from(means[k])) * f64::from(weigh[k])) as f32;
        }
    }
}

/// The file read (as it was made: `forms::person::pack::unpacked`); none: not a file of recorded motion.
pub fn motion_of(file: &[u8]) -> Option<Motion> {
    let r = read(file)?;
    let count = r.moments.len();
    let mut numbers = vec![0f32; count * READ];
    for (m, n) in r.moments.iter().zip(numbers.chunks_exact_mut(READ)) {
        let first = [m.x, m.z, m.heading, m.hips[0], m.hips[1], m.hips[2], f64::from(u8::from(m.down[0]) + 2 * u8::from(m.down[1]))];
        for (to, v) in n.iter_mut().zip(first.iter().chain(m.turns.iter().flatten())) {
            *to = *v as f32;
        }
    }
    let mut speeds: Vec<f64> = Vec::new();
    for (speed, _) in &r.loops {
        let v = f64::from(*speed as f32);
        if v > 0.0 && !speeds.contains(&v) {
            speeds.push(v);
        }
    }
    let ankles = [sided(Sided::Foot, 0), sided(Sided::Foot, 1)];
    let feet: Vec<[V3; 2]> = r.moments.iter().map(|m| ankles.map(|b| joint_at(&m.turns, m.hips, b))).collect();
    let mut traits = vec![0f32; count * TRAITS];
    for (i, t) in traits.chunks_exact_mut(TRAITS).enumerate() {
        for (to, v) in t.iter_mut().zip(traits_of(&r, &feet, i)) {
            *to = v as f32;
        }
    }
    let (mut runs, mut launches) = (vec![0u8; count], vec![0u8; count]);
    paces(&r, &mut runs, &mut launches);
    let (mut means, mut weigh) = (vec![0f32; TRAITS], vec![0f32; TRAITS]);
    scaled(&mut traits, &mut means, &mut weigh, count);
    Some(Motion {
        rate: r.rate,
        round: r.loops.iter().map(|l| l.0 as f32).collect(),
        period: r.loops.iter().map(|l| l.1 as u8).collect(),
        speeds,
        count,
        numbers,
        last: r.last.iter().map(|l| *l as i32).collect(),
        from: r.from.iter().map(|l| *l as i32).collect(),
        runs,
        launches,
        traits,
        means,
        weigh,
    })
}
