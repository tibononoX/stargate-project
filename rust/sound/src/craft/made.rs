//! The jumper's sounds made as recordings are, once, as the game begins: from what was written of them (`made.txt`: notes, and noise by sixths of an octave), each
//! for its two sides, their noise and their notes' phases never the same in both.
use std::f32::consts::TAU;

use super::Ship;
use crate::RATE;
use crate::dsp::{Biquad, Kind, Noise, gain, smooth};

const TOLD: &str = include_str!("made.txt");
/// The Tel'tak's, written the same way, the first line says from what; with two lines more: `g`, a note that glides at its own pace (from which fortieth of a second, then a letter
/// and its Hz each tenth), and `c`, a tick (when, s; how loud, dB; round how many Hz; how long it takes to die by 60 dB, s).
const TELTAK: &str = include_str!("teltak.txt");
/// How many there are to be made, each by itself (`recording`): some give two, one a side.
pub const MADE: usize = 12 + 13;
/// So many of them are the jumper's.
const JUMPER: usize = 12;
/// A lasting sound goes round in so many samples, some 5.5 s: its noise made whole at once, so that it has no seam.
const ROUND: usize = 1 << 18;
/// A letter's time, s.
const STEP: f32 = 0.025;

/// The k-th made: each of its sides under its name.
pub fn recording(k: usize) -> Vec<(String, Vec<f32>)> {
    if k >= JUMPER {
        return written(Ship::Teltak, TELTAK, 0, k - JUMPER, k as u32).unwrap_or_default();
    }
    // (Its first two say how the others are written.)
    if let Some(own) = written(Ship::Jumper, TOLD, 2, k, k as u32) {
        return own;
    }
    let (name, notes) = match k {
        8 => ("lamps aft", roof(1.0, 59.0, 1.0)),
        9 => ("lamps fore", roof(1.12, 66.0, 1.012)),
        10 => ("lamps side", SIDES.to_vec()),
        _ => ("lamps dash", dash()),
    };
    vec![(format!("jumper/{name}"), rung(&notes, k as u32))]
}
/// The k-th written on a page, so many of its heads left out.
fn written(ship: Ship, page: &str, but: usize, k: usize, seed: u32) -> Option<Vec<(String, Vec<f32>)>> {
    let lines: Vec<&str> = page.lines().collect();
    let heads: Vec<usize> = (0..lines.len()).filter(|k| lines[*k].starts_with(['=', '~'])).skip(but).collect();
    let from = *heads.get(k)?;
    let page = &lines[from + 1..heads.get(k + 1).copied().unwrap_or(lines.len())];
    let head = lines[from][1..].trim();
    let name = ship.recording(head.split('|').next().unwrap_or(head));
    let [l, r] = if lines[from].starts_with('~') { lasting(page, seed) } else { once(head, page, seed) };
    Some(vec![(format!("{name} 0"), l), (format!("{name} 1"), r)])
}
/// The middles of its bands of noise, Hz: a sixth of an octave apart from 50.
fn band(hz: f32) -> f32 {
    6.0 * (hz / 50.0).max(1e-6).log2()
}
/// Between two bands of a row, as its first under it, nothing over its last.
fn between(row: &[f32], u: f32) -> f32 {
    if u <= 0.0 {
        return row.first().copied().unwrap_or(0.0);
    }
    let (i, f) = (u as usize, u.fract());
    let of = |k: usize| row.get(k).copied().unwrap_or(0.0);
    of(i) + (of(i + 1) - of(i)) * f
}

/// In place: the inverse discrete Fourier transform, unscaled, of so many points, a power of two.
fn fft(x: &mut [[f32; 2]]) {
    let n = x.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            x.swap(i, j);
        }
    }
    let turns: Vec<[f32; 2]> = (0..n / 2).map(|k| (std::f64::consts::TAU * k as f64 / n as f64).sin_cos()).map(|(s, c)| [c as f32, s as f32]).collect();
    let mut half = 1;
    while half < n {
        let step = n / (2 * half);
        for part in x.chunks_exact_mut(2 * half) {
            let (a, b) = part.split_at_mut(half);
            for (k, (a, b)) in a.iter_mut().zip(b).enumerate() {
                let [c, s] = turns[k * step];
                let v = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                (*b, *a) = ([a[0] - v[0], a[1] - v[1]], [a[0] + v[0], a[1] + v[1]]);
            }
        }
        half *= 2;
    }
}

/// One that lasts, for its two sides: its noise as steady as it was on the whole, its notes wandering as far as they did, all of it back where it began in `ROUND`.
fn lasting(lines: &[&str], seed: u32) -> [Vec<f32>; 2] {
    let mut noise = Noise::new(701 + seed);
    let (mut row, mut notes) = (Vec::new(), Vec::new());
    for l in lines {
        let of: Vec<f32> = l.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
        match l.as_bytes().first() {
            Some(b'n') => row = of.into_iter().map(gain).collect(),
            Some(b't') if of.len() == 3 => notes.push(([of[0], of[1], of[2]], false)),
            // (The same from both its sides: so deep a note, apart, goes out where they meet.)
            Some(b'T') if of.len() == 3 => notes.push(([of[0], of[1], of[2]], true)),
            _ => {}
        }
    }
    // (Both sides at once: a spectrum whose two halves know nothing of each other is one noise in its real part, another in its other.)
    let scale = (4.0 / (3.0 * ROUND as f32)).sqrt() * std::f32::consts::SQRT_2;
    let mut x = vec![[0.0f32; 2]; ROUND];
    for k in 1..ROUND / 2 {
        let a = scale * between(&row, band(k as f32 * RATE / ROUND as f32));
        if a > 0.0 {
            for at in [k, ROUND - k] {
                let (s, c) = (TAU * noise.share()).sin_cos();
                x[at] = [a * c, a * s];
            }
        }
    }
    fft(&mut x);
    let mut sides = [Vec::with_capacity(ROUND), Vec::with_capacity(ROUND)];
    for v in &x {
        sides[0].push(v[0]);
        sides[1].push(v[1]);
    }
    drop(x);
    let long = ROUND as f32 / RATE;
    for out in &mut sides {
        for (k, ([hz, db, wanders], same)) in notes.iter().enumerate() {
            let mut alike = Noise::new(977 + seed + k as u32);
            let noise = if *same { &mut alike } else { &mut noise };
            // (Its pitch and its loudness go by turns that end where they began.)
            let turns: [[f32; 3]; 6] = std::array::from_fn(|k| [1.0 + (k % 3) as f32 * 4.0 + (4.0 * noise.share()).floor(), noise.share(), 0.6 + 0.4 * noise.share()]);
            let mut whole = (hz * long).round() / long;
            let (mut at, a) = (noise.share(), 1.414 * gain(*db));
            const BY: usize = 64;
            let of = |b: usize, r: &[[f32; 3]]| r.iter().map(|[n, p, d]| d * (TAU * (n * (b * BY) as f32 / ROUND as f32 + p)).sin()).sum::<f32>() / 1.4;
            // (What its wandering leaves of a round at its end is taken off all along it: it meets its beginning.)
            let left = (0..ROUND.div_ceil(BY)).map(|b| f64::from(wanders * of(b, &turns[..3])) * BY as f64).sum::<f64>() / f64::from(RATE);
            whole -= (left - left.round()) as f32 / long;
            for (b, part) in out.chunks_mut(BY).enumerate() {
                let (f, loud) = (whole + wanders * of(b, &turns[..3]), a * (1.0 + 0.3 * of(b, &turns[3..])));
                let (ds, dc) = (TAU * f / RATE).sin_cos();
                let (mut s, mut c) = (TAU * at).sin_cos();
                for o in part.iter_mut() {
                    *o += loud * s;
                    (s, c) = (s * dc + c * ds, c * dc - s * ds);
                }
                at = (at + f * part.len() as f32 / RATE).fract();
            }
        }
    }
    sides
}

/// A level written as its letter.
fn letter(c: u8) -> f32 {
    let k = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        _ => 63,
    };
    if k == 0 { 0.0 } else { gain(-1.25 * f32::from(k - 1)) }
}
/// One heard once, for its two sides (the web's `synthMade`): its noise frame by frame, long under some 400 Hz and short over, its notes from step to step.
fn once(head: &str, lines: &[&str], seed: u32) -> [Vec<f32>; 2] {
    let long = head.split('|').nth(1).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
    let n = (long * RATE) as usize;
    let mut noise = Noise::new(911 + seed);
    let (mut rows, mut notes): (Vec<Vec<f32>>, Vec<(usize, Vec<f32>, Vec<f32>)>) = (Vec::new(), Vec::new());
    for l in lines {
        let mut words = l.split_whitespace();
        match words.next() {
            Some("n") => rows.push(words.next().unwrap_or("").bytes().map(letter).collect()),
            Some("t") => {
                let from = words.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                notes.push((from, words.next().unwrap_or("").bytes().map(letter).collect(), words.filter_map(|v| v.parse().ok()).collect()));
            }
            _ => {}
        }
    }
    let mut sides = [vec![0.0f32; n], vec![0.0f32; n]];
    for (size, low) in [(8192usize, true), (2048, false)] {
        let hop = size / 4;
        let share = |hz: f32| {
            let w = (smooth_line((hz.log2() - 300f32.log2()) / (500f32.log2() - 300f32.log2())) * 0.25 * TAU).cos();
            if low { w } else { (1.0 - w * w).max(0.0).sqrt() }
        };
        let place: Vec<(f32, f32)> = (0..size / 2).map(|k| k as f32 * RATE / size as f32).map(|hz| (band(hz.max(1.0)), if hz > 0.0 { share(hz) } else { 0.0 })).collect();
        let window: Vec<f32> = (0..size).map(|k| 0.5 - 0.5 * (TAU * k as f32 / size as f32).cos()).collect();
        let scale = (2.0 / size as f32).sqrt() / 1.5 * std::f32::consts::SQRT_2;
        let mut x = vec![[0.0f32; 2]; size];
        let mut from = -(size as i64) / 2;
        while from < n as i64 {
            let u = (((from + size as i64 / 2) as f32 / RATE).max(0.0)) / STEP;
            let now: Vec<f32> = rows.iter().map(|r| at_step(r, u)).collect();
            x.fill([0.0; 2]);
            for (k, (b, w)) in place.iter().enumerate().skip(1) {
                let a = if *w > 0.0 { scale * w * between(&now, *b) } else { 0.0 };
                if a > 0.0 {
                    for at in [k, size - k] {
                        let (s, c) = (TAU * noise.share()).sin_cos();
                        x[at] = [a * c, a * s];
                    }
                }
            }
            fft(&mut x);
            for (k, v) in x.iter().enumerate() {
                let j = from + k as i64;
                if (0..n as i64).contains(&j) {
                    sides[0][j as usize] += v[0] * window[k];
                    sides[1][j as usize] += v[1] * window[k];
                }
            }
            from += hop as i64;
        }
    }
    for (from, levels, hz) in &notes {
        for (side, out) in sides.iter_mut().enumerate() {
            let start = (*from as f32 * STEP * RATE) as usize;
            let end = (start + (levels.len() as f32 * STEP * RATE) as usize).min(n);
            // (Its other side a hair higher, in its own time.)
            let (mut at, over) = (noise.share(), 1.0 + 0.0012 * side as f32);
            for j in start..end {
                let u = (j - start) as f32 / RATE / STEP;
                at += at_step(hz, u) * over / RATE;
                at -= at.floor();
                out[j] += at_step(levels, u) * (TAU * at).sin();
            }
        }
    }
    for l in lines {
        match l.as_bytes().first() {
            Some(b'g') => glides(&mut sides, l, &mut noise),
            Some(b'c') => ticks(&mut sides, l, &mut noise),
            _ => {}
        }
    }
    for out in &mut sides {
        let f = ((0.02 * RATE) as usize).min(n);
        for k in 0..f {
            out[n - 1 - k] *= k as f32 / f as f32;
        }
    }
    sides
}
/// A note that glides, a tenth of a second at a time, added to both sides: its other side a hair higher, in its own time.
fn glides(sides: &mut [Vec<f32>; 2], line: &str, noise: &mut Noise) {
    const BY: usize = 48;
    let mut words = line.split_whitespace().skip(1);
    let from: f32 = words.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let levels: Vec<f32> = words.next().unwrap_or("").bytes().map(letter).collect();
    let hz: Vec<f32> = words.filter_map(|v| v.parse().ok()).collect();
    let (start, tenth) = ((from * STEP * RATE) as usize, 0.1 * RATE);
    for (side, out) in sides.iter_mut().enumerate() {
        let (mut at, over) = (noise.share(), 1.0 + 0.0012 * side as f32);
        let end = (start + (levels.len() as f32 * tenth) as usize).min(out.len());
        for (b, part) in out.get_mut(start..end).unwrap_or_default().chunks_mut(BY).enumerate() {
            let u = (b * BY) as f32 / tenth;
            let (f, a, b) = (at_step(&hz, u) * over, at_step(&levels, u), at_step(&levels, u + BY as f32 / tenth));
            let (ds, dc) = (TAU * f / RATE).sin_cos();
            let (mut s, mut c) = (TAU * at).sin_cos();
            for (k, o) in part.iter_mut().enumerate() {
                *o += (a + (b - a) * k as f32 / BY as f32) * s;
                (s, c) = (s * dc + c * ds, c * dc - s * ds);
            }
            at = (at + f * part.len() as f32 / RATE).fract();
        }
    }
}
/// A tick: noise round its Hz, at its loudest at once, dying.
fn ticks(sides: &mut [Vec<f32>; 2], line: &str, noise: &mut Noise) {
    let of: Vec<f32> = line.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
    let [when, db, hz, dies] = of[..] else { return };
    for out in sides {
        let mut round = Biquad::new(Kind::Band, hz, 0.7, RATE);
        let one: Vec<f32> = (0..(dies * RATE) as usize).map(|_| round.run(noise.white())).collect();
        let loud = (one.iter().map(|v| v * v).sum::<f32>() / one.len().max(1) as f32).sqrt().max(1e-6);
        for (k, (o, v)) in out.iter_mut().skip((when * RATE) as usize).zip(&one).enumerate() {
            *o += v / loud * gain(db - 60.0 * k as f32 / RATE / dies);
        }
    }
}
fn smooth_line(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}
/// Between two steps of a row, held past its last.
fn at_step(row: &[f32], u: f32) -> f32 {
    let Some(last) = row.last() else { return 0.0 };
    let i = u as usize;
    if i + 1 >= row.len() { *last } else { row[i] + (row[i + 1] - row[i]) * u.fract() }
}

/// A note of its lamps: from when, s; its Hz; dB under the loudest; how long it rises, holds, dies, s; its Hz at its end; how it wavers, a share of its Hz.
type Note = [f32; 8];
const fn note(at: f32, hz: f32, under: f32, [rises, holds, dies]: [f32; 3], to: f32, wavers: f32) -> Note {
    [at, hz, under, rises, holds, dies, to, wavers]
}
/// Its lamps overhead (the web's `roofOf`): the ship's hum first, then close notes swelling, a touch over them near their height.
fn roof(pitch: f32, hum: f32, spread: f32) -> Vec<Note> {
    let mut all = vec![
        note(0.0, hum, 0.0, [0.3, 0.25, 0.35], hum, 0.0),
        note(0.0, 2.0 * hum, 8.0, [0.3, 0.2, 0.35], 1.9 * hum, 0.0),
        note(0.05, 188.0 * pitch, 14.0, [0.25, 0.25, 0.3], 199.0 * pitch, 0.0),
        note(0.38, 1939.0 * pitch, 22.0, [0.08, 0.1, 0.25], 1939.0 * pitch, 0.0),
    ];
    let close = [[270.0, 10.0], [334.0, 12.0], [445.0, 9.0], [533.0, 11.0], [580.0, 14.0], [668.0, 13.0], [768.0, 15.0], [826.0, 18.0], [920.0, 20.0f32]];
    all.extend(close.iter().enumerate().map(|(i, [hz, under])| {
        let (hz, i) = (hz * pitch * spread.powi(i as i32), i as f32);
        note(0.08 + 0.02 * i, hz, *under, [0.32 - 0.02 * i, 0.15, 0.35], 1.03 * hz, 0.003)
    }));
    all
}
/// Its side lamps (the web's `SIDES`): the hum rising, stepping up and back; close notes over it from 0.8 to 1.4 kHz.
const SIDES: &[Note] = &[
    note(0.03, 53.0, 0.0, [0.25, 0.35, 0.06], 53.0, 0.0),
    note(0.6, 76.0, 4.0, [0.05, 0.3, 0.1], 76.0, 0.0),
    note(0.95, 53.0, 9.0, [0.05, 0.12, 0.22], 53.0, 0.0),
    note(0.03, 105.0, 6.0, [0.3, 0.05, 0.1], 100.0, 0.0),
    note(0.95, 135.0, 20.0, [0.05, 0.1, 0.1], 135.0, 0.0),
    note(0.2, 158.0, 12.0, [0.15, 0.25, 0.15], 170.0, 0.0),
    note(0.1, 211.0, 14.0, [0.3, 0.35, 0.35], 223.0, 0.0),
    note(0.05, 305.0, 12.0, [0.45, 0.25, 0.5], 322.0, 0.0),
    note(0.25, 422.0, 19.0, [0.2, 0.15, 0.2], 422.0, 0.0),
    note(0.2, 527.0, 20.0, [0.25, 0.2, 0.25], 533.0, 0.0),
    note(0.38, 1096.0, 21.0, [0.08, 0.1, 0.2], 1102.0, 0.003),
    note(0.4, 1160.0, 16.0, [0.08, 0.1, 0.15], 1150.0, 0.003),
    note(0.45, 1230.0, 23.0, [0.1, 0.3, 0.4], 1248.0, 0.003),
    note(0.5, 814.0, 14.0, [0.15, 0.05, 0.2], 814.0, 0.003),
    note(0.5, 896.0, 4.0, [0.15, 0.05, 0.25], 902.0, 0.003),
    note(0.55, 955.0, 12.0, [0.12, 0.05, 0.3], 949.0, 0.003),
    note(0.6, 1025.0, 14.0, [0.15, 0.05, 0.35], 1031.0, 0.003),
    note(0.7, 1137.0, 13.0, [0.1, 0.1, 0.3], 1154.0, 0.003),
    note(0.85, 1072.0, 16.0, [0.1, 0.05, 0.3], 1061.0, 0.003),
    note(0.9, 990.0, 16.0, [0.08, 0.05, 0.3], 1000.0, 0.003),
    note(0.9, 1389.0, 20.0, [0.1, 0.1, 0.2], 1377.0, 0.003),
    note(0.62, 1840.0, 19.0, [0.03, 0.05, 0.1], 1834.0, 0.0),
    note(0.78, 2004.0, 24.0, [0.03, 0.02, 0.08], 2004.0, 0.0),
    note(1.1, 2021.0, 30.0, [0.05, 0.1, 0.1], 2027.0, 0.0),
];
/// Its dashboard (the web's `DASH`): the hum stepping up, notes over it, a sweep to 3 kHz.
fn dash() -> Vec<Note> {
    let mut all = vec![
        note(0.1, 47.0, 0.0, [0.25, 0.15, 0.3], 47.0, 0.0),
        note(0.48, 64.0, 8.0, [0.02, 0.05, 0.05], 64.0, 0.0),
        note(0.62, 88.0, 8.0, [0.03, 0.1, 0.05], 82.0, 0.0),
        note(0.77, 70.0, 12.0, [0.02, 0.03, 0.35], 64.0, 0.0),
        note(0.1, 117.0, 7.0, [0.1, 0.25, 0.05], 199.0, 0.0),
        note(0.36, 129.0, 5.0, [0.04, 0.27, 0.05], 141.0, 0.0),
        note(0.48, 182.0, 9.0, [0.03, 0.1, 0.05], 182.0, 0.0),
        note(0.55, 275.0, 8.0, [0.05, 0.2, 0.35], 287.0, 0.0),
        note(0.25, 240.0, 17.0, [0.05, 0.4, 0.1], 223.0, 0.0),
        note(0.15, 393.0, 20.0, [0.05, 0.45, 0.1], 393.0, 0.0),
        note(0.15, 533.0, 20.0, [0.05, 0.5, 0.15], 533.0, 0.0),
        note(0.45, 697.0, 14.0, [0.05, 0.25, 0.3], 715.0, 0.0),
        note(0.48, 422.0, 15.0, [0.05, 0.22, 0.3], 422.0, 0.0),
    ];
    for [k, under] in [[0.93, 10.0], [1.0, 7.0], [1.07, 9.0]] {
        all.push(note(0.15, 510.0 * k, under, [0.08, 0.35, 0.03], 2800.0 * k, 0.0));
        all.push(note(0.58, 2750.0 * k, under + 2.0, [0.02, 0.1, 0.3], 3200.0 * k, 0.0));
    }
    all
}
fn rung(notes: &[Note], seed: u32) -> Vec<f32> {
    let mut noise = Noise::new(431 + seed);
    let long = notes.iter().map(|[at, _, _, a, b, c, ..]| at + a + b + c).fold(0.0, f32::max) + 0.02;
    let mut out = vec![0.0f32; (long * RATE) as usize];
    for [from, hz, under, rises, holds, dies, to, wavers] in notes {
        let (lasts, loud) = (rises + holds + dies, 0.2 * gain(-under));
        let (mut at, wave) = (noise.share(), 5.0 + 2.0 * noise.share());
        for (k, o) in out[(from * RATE) as usize..].iter_mut().enumerate() {
            let t = k as f32 / RATE;
            if t >= lasts {
                break;
            }
            let f = hz * (to / hz).powf(t / lasts) * (1.0 + wavers * (TAU * wave * t).sin());
            at += f / RATE;
            at -= at.floor();
            *o += loud * smooth(0.0, *rises, t) * (1.0 - smooth(rises + holds, lasts, t)) * (TAU * at).sin();
        }
    }
    out
}
