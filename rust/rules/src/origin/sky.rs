//! Figures of the sky and the land: a body over the horizon, a sun, a crescent, an orbit, a ringed planet, stars joined, a comet, peaks, a world, waves.
use std::f64::consts::PI;

use base::sums::sin;

use super::figures::{BODY, SMALL};
use super::pen::{Mark, Pen, at};
use super::{Chance, P};

const C: P = [50.0, 50.0];

/// A wavy line's places, two waves of it from side to side.
fn wave(y: f64, x0: f64, x1: f64, high: f64) -> Vec<P> {
    (0..9).map(|i| [x0 + ((x1 - x0) * f64::from(i)) / 8.0, y - high * sin((f64::from(i) * PI) / 2.0)]).collect()
}

pub(super) fn horizon(b: &mut Pen, r: &mut Chance) {
    let y = 68.0;
    let ground = r.pick(&["flat", "flat", "hill", "dip", "double", "wave", "broken", "heavy"]);
    let big = r.between(12.0, 24.0);
    let body = r.pick(&["disc", "ring", "half", "moon", "dot ring", "two", "three", "gem", "rays"]);
    // (Not always over the middle, where the ground is flat.)
    let by = r.pick(&[0.0, 0.0, -20.0, 20.0]);
    let x = if ["hill", "dip", "wave"].contains(&ground) { 50.0 } else { 50.0 + by };
    let top = match ground {
        "flat" => {
            b.line(&[[6.0, y], [94.0, y]]);
            y - 12.0
        }
        "heavy" => {
            b.area(&[[6.0, y - 6.0], [94.0, y - 6.0], [80.0, y + 9.0], [20.0, y + 9.0]]);
            y - 15.0
        }
        "hill" => {
            b.arc([50.0, y + 64.0], 66.0, -132.0, -48.0);
            y - 13.0
        }
        "dip" => {
            b.arc([50.0, y - 60.0], 66.0, 130.0, 50.0);
            y - 4.0
        }
        "double" => {
            b.line(&[[6.0, y], [94.0, y]]);
            b.ended(&[[24.0, y + 18.0], [76.0, y + 18.0]], 0);
            y - 12.0
        }
        "wave" => {
            b.curve(&wave(y, 8.0, 92.0, 6.0));
            y - 18.0
        }
        _ => {
            b.line(&[[4.0, y], [40.0, y]]);
            b.line(&[[60.0, y], [96.0, y]]);
            y - 12.0
        }
    };
    match body {
        "two" => {
            b.disc([30.0, top - 13.0], 13.0);
            let full = r.under(0.5);
            let c = [68.0, top - 11.0 - r.between(0.0, 8.0)];
            if full { b.disc(c, 9.0) } else { b.hoop(c, 9.0, b.w) }
        }
        "three" => [(26.0, 0.0, 7.5), (50.0, 14.0, 10.0), (74.0, 0.0, 7.5)].iter().for_each(|(x, up, big)| b.disc([*x, top - 9.0 - up], *big)),
        "rays" => {
            b.half([50.0, top], 16.0, true);
            [-150.0, -115.0, -65.0, -30.0].iter().for_each(|a| b.ray([50.0, top], 25.0, 40.0, *a));
        }
        "half" => b.half([x, top], big + 4.0, true),
        _ => {
            let mark = match body {
                "disc" => Mark::Disc,
                "ring" => Mark::Ring,
                "moon" => Mark::Moon,
                "gem" => Mark::Gem,
                _ => Mark::DotRing,
            };
            b.mark(mark, [x, top - big], big / 9.0);
        }
    }
    if ground != "double" && r.under(0.4) {
        if r.under(0.5) { b.mark(r.pick(&SMALL), [50.0, y + 21.0], 0.9) } else { [32.0, 68.0].iter().for_each(|x| b.mark(Mark::Disc, [*x, y + 20.0], 0.7)) }
    }
}

pub(super) fn sun(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[5, 6, 7, 8, 9]);
    let from = if r.under(0.6) { -90.0 } else { r.between(0.0, 72.0) };
    let rays = r.pick(&["lines", "wedges", "discs", "uneven", "feet"]);
    let some = [Some(Mark::Disc), Some(Mark::Ring), Some(Mark::Gem), None];
    let core = r.pick(if rays == "discs" || rays == "lines" { &some[..3] } else { &some });
    if let Some(core) = core {
        b.mark(core, C, if core == Mark::Disc { r.between(1.2, 1.9) } else { 1.5 });
    }
    let near = if core.is_none() { 14.0 } else { 25.0 };
    for i in 0..n {
        let a = from + (f64::from(i) * 360.0) / f64::from(n);
        match rays {
            "lines" => b.ray(C, near, 42.0, a),
            "feet" => b.line_of(&[at(C, near, a), at(C, 43.0, a)], 2, 7.0),
            "uneven" => b.ray(C, near, if i % 2 == 1 { 33.0 } else { 45.0 }, a),
            "wedges" => b.tri(at(C, 36.0, a), 9.5, a),
            _ => b.disc(at(C, 36.0, a), if n > 7 { 5.5 } else { 7.0 }),
        }
    }
}

pub(super) fn crescent(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["free", "free", "stood", "dots", "pair"]);
    let way = if kind == "stood" { -90.0 } else { r.pick(&[-90.0, 0.0, 45.0, -45.0, 180.0]) };
    let (big, c) = (r.between(33.0, 40.0), [50.0, 46.0]);
    b.crescent(c, big, way, r.between(0.3, 0.5));
    if kind == "dots" {
        // (The middle one further out: in a row under it they are a smile's eyes.)
        [(-38.0, 0.62), (0.0, 1.05), (38.0, 0.62)].iter().for_each(|(d, out)| b.disc(at(c, big * out, way + d * 1.5), 5.5));
    } else {
        b.mark(r.pick(&BODY), at(c, big * 0.42, way), r.between(0.9, 1.3));
    }
    if kind == "stood" {
        b.ended(&[[50.0, 80.0], [50.0, 100.0]], 2);
    }
    if kind == "pair" {
        b.mark(r.pick(&SMALL), at(c, big + 17.0, way + 180.0), 1.0);
    }
}

pub(super) fn orbit(b: &mut Pen, r: &mut Chance) {
    let (open, from) = (r.under(0.5), r.between(0.0, 360.0));
    let (n, far) = (r.some(1.0, 3.0) as u32, 34.0);
    if open {
        b.arc(C, far, from, from + r.between(230.0, 310.0))
    } else {
        b.hoop(C, far, 7.5)
    }
    b.mark(r.pick(&[Mark::Disc, Mark::Moon, Mark::Half, Mark::Gem, Mark::Wedge, Mark::Peak, Mark::Ring]), C, r.between(1.0, 1.6));
    if !open {
        let mut a = from;
        for _ in 0..n {
            b.disc(at(C, far, a), r.between(8.0, 11.0));
            a += r.between(50.0, 130.0);
        }
    }
}

pub(super) fn planet(b: &mut Pen, r: &mut Chance) {
    let (big, g) = (r.between(23.0, 30.0), 9.5);
    let kind = r.pick(&["both", "both", "up", "bars", "small"]);
    b.half([50.0, 50.0 - g], big, true);
    match kind {
        "both" => b.half([50.0, 50.0 + g], big, false),
        "small" => b.half([50.0, 50.0 + g], big * 0.6, false),
        "bars" => {
            b.line_of(&[[24.0, 67.0], [76.0, 67.0]], 0, 8.0);
            b.line_of(&[[36.0, 83.0], [64.0, 83.0]], 0, 8.0);
        }
        _ => b.mark(r.pick(&SMALL), [50.0, 72.0], 1.1),
    }
    b.line_of(&[[4.0, 50.0], [96.0, 50.0]], r.pick(&[3, 3, 0]), 7.5);
    if r.under(0.5) {
        b.mark(r.pick(&SMALL), [r.pick(&[14.0, 86.0]), r.pick(&[18.0, 82.0])], 0.9);
    }
    b.lean = Some(r.pick(&[-28.0, -20.0, 20.0, 28.0]));
}

/// Stars of their own sky, joined up.
pub(super) fn chart(b: &mut Pen, r: &mut Chance) {
    let n = r.some(4.0, 6.0) as usize;
    let mut stars = vec![[r.between(10.0, 30.0), r.between(8.0, 30.0)]];
    let mut a = r.between(0.0, 90.0);
    for i in 1..n {
        a += r.one() * r.between(35.0, 95.0);
        stars.push(at(stars[i - 1], r.between(24.0, 38.0), a));
    }
    b.line_of(&stars, 0, 7.0);
    for (i, p) in stars.iter().enumerate() {
        if i % 2 == 0 && r.under(0.3) { b.hoop(*p, 7.5, 6.0) } else { b.disc(*p, r.pick(&[7.0, 8.0, 10.0, 12.0])) }
    }
    if r.under(0.5) {
        let p = stars[1 + r.whole(n - 2)];
        let q = at(p, r.between(24.0, 34.0), r.between(0.0, 360.0));
        b.line_of(&[p, q], 0, 7.0);
        b.disc(q, 8.0);
    }
}

pub(super) fn comet(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[2, 3, 3]);
    let big = r.between(12.0, 18.0);
    b.mark(r.pick(&[Mark::Disc, Mark::Disc, Mark::Ring, Mark::Gem]), [50.0, 22.0], big / 9.0);
    for i in 0..n {
        let k = f64::from(i) - (f64::from(n) - 1.0) / 2.0;
        let long = if n == 3 && i == 1 { 98.0 } else { 82.0 };
        b.put(vec![[50.0 + k * 16.0, 30.0 + big - k.abs() * 4.0], [50.0 + k * 24.0, long]], 0, [10.0, 6.5]);
    }
    if r.under(0.35) {
        b.mark(Mark::Disc, [r.pick(&[14.0, 86.0]), 30.0], 0.7);
    }
    b.lean = Some(r.pick(&[45.0, 45.0, -45.0, 135.0, 65.0, -110.0]));
}

pub(super) fn peak(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["open", "nested", "filled", "twin", "split", "cut", "capped", "layers", "range"]);
    let x = r.between(10.0, 24.0);
    let over = r.pick(&["body", "body", "two", "bar", "none"]);
    match kind {
        "open" | "nested" => {
            b.line(&[[x, 90.0], [50.0 + r.between(-9.0, 9.0), 36.0], [100.0 - x, 90.0]]);
            if kind == "nested" {
                b.area(&[[36.0, 90.0], [50.0, 68.0], [64.0, 90.0]]);
            }
        }
        "filled" => {
            b.area(&[[x, 90.0], [50.0, 38.0], [100.0 - x, 90.0]]);
            b.line(&[[x - 8.0, 104.0], [108.0 - x, 104.0]]);
        }
        "twin" => b.line(&[[6.0, 90.0], [32.0, 46.0], [50.0, 72.0], [68.0, 36.0], [94.0, 90.0]]),
        "split" => {
            b.line(&[[x - 4.0, 90.0], [38.0, 42.0]]);
            b.line(&[[104.0 - x, 90.0], [62.0, 42.0]]);
            b.mark(r.pick(&SMALL), [50.0, 78.0], 1.0);
        }
        "cut" => {
            b.area(&[[x, 90.0], [45.0, 38.0], [45.0, 90.0]]);
            b.area(&[[100.0 - x, 90.0], [56.0, 38.0], [56.0, 90.0]]);
        }
        "capped" => {
            b.area(&[[38.0, 54.0], [50.0, 34.0], [62.0, 54.0]]);
            b.area(&[[32.0, 64.0], [68.0, 64.0], [82.0, 90.0], [18.0, 90.0]]);
        }
        "layers" => {
            for i in [0.0, 1.0, 2.0] {
                let (h, y) = (12.0 + i * 13.0, 40.0 + i * 19.0);
                b.area(&[[50.0 - h, y], [50.0 + h, y], [54.0 + h, y + 12.0], [46.0 - h, y + 12.0]]);
            }
        }
        _ => {
            b.area(&[[2.0, 90.0], [24.0, 56.0], [46.0, 90.0]]);
            b.area(&[[52.0, 90.0], [72.0, 42.0], [98.0, 90.0]]);
        }
    }
    let middle = match kind {
        "twin" => 32.0,
        "range" => 26.0,
        _ => 50.0,
    };
    if over == "body" || kind == "open" {
        b.mark(r.pick(&BODY), [middle, 17.0], r.between(1.0, 1.6));
    } else if over == "two" {
        b.mark(Mark::Disc, [32.0, 24.0], 0.9);
        b.mark(r.pick(&SMALL), [68.0, 16.0], 1.0);
    } else if over == "bar" {
        b.line(&[[24.0, 20.0], [76.0, 20.0]]);
    }
    if kind == "open" && r.under(0.6) {
        b.mark(r.pick(&SMALL), [50.0, 76.0], 1.0);
    }
}

pub(super) fn world(b: &mut Pen, r: &mut Chance) {
    let big = 36.0;
    match r.pick(&["slits", "slits", "shifted", "holed", "split", "rising"]) {
        "slits" => {
            let (n, g) = (r.some(1.0, 3.0), 10.0);
            let h = (2.0 * big - g * n) / (n + 1.0);
            let low = r.under(0.5);
            let mut y = -big;
            for i in 0..=n as u32 {
                let tall = h * if low { 1.45 - (0.9 * f64::from(i)) / n } else { 1.0 };
                b.band(C, big, y, if i == n as u32 { big } else { y + tall });
                y += tall + g;
            }
        }
        "shifted" => {
            let d = r.between(8.0, 15.0);
            b.half([50.0 - d, 45.0], big, true);
            b.half([50.0 + d, 55.0], big, false);
        }
        "holed" => {
            let hole = at(C, r.between(8.0, 15.0), r.between(0.0, 360.0));
            b.holed(C, big, hole, r.between(10.0, 15.0));
        }
        "split" => {
            b.half([50.0, 45.0], big, true);
            [(22.0, 80.0), (50.0, 92.0), (78.0, 80.0)].iter().for_each(|(x, y)| b.ended(&[[*x, 58.0], [50.0 + (x - 50.0) * 0.8, *y]], 2));
        }
        _ => {
            b.half(C, big, true);
            b.line(&[[6.0, 62.0], [94.0, 62.0]]);
            b.ended(&[[26.0, 80.0], [74.0, 80.0]], 0);
        }
    }
    match r.pick(&["none", "none", "foot", "body", "two"]) {
        "foot" => b.ended(&[[50.0, 82.0], [50.0, 112.0]], 2),
        "body" => b.mark(r.pick(&SMALL), [50.0, -2.0], 1.0),
        "two" => [-4.0, 104.0].iter().for_each(|x| b.mark(r.pick(&SMALL), [*x, 50.0], 0.9)),
        _ => {}
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 90.0, -30.0, 30.0, 45.0]));
}

pub(super) fn waves(b: &mut Pen, r: &mut Chance) {
    let n = r.some(2.0, 3.0) as u32;
    let kind = r.pick(&["round", "sharp", "short"]);
    let high = r.between(6.0, 9.0);
    for i in 0..n {
        let (y, x) = (44.0 + f64::from(i) * 24.0, if kind == "short" { 8.0 + f64::from(i) * 12.0 } else { 8.0 });
        let wide = (100.0 - 2.0 * x) / 4.0;
        let line: Vec<P> = (0..5).map(|k| [x + f64::from(k) * wide, y + if k % 2 == 1 { -high } else { high }]).collect();
        if kind == "sharp" { b.line_of(&line, 3, 8.5) } else { b.curve_of(&line, 3, [8.5; 2]) }
    }
    let x = r.pick(&[50.0, 50.0, 26.0, 74.0]);
    b.mark(r.pick(&BODY), [x, 8.0], r.between(1.2, 1.8));
    if x != 50.0 && r.under(0.5) {
        b.mark(Mark::Disc, [100.0 - x, 14.0], 0.8);
    }
}
