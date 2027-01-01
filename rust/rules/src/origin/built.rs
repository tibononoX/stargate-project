//! Figures of what is made: a comb, a gate, a ladder, scales, a fork, a cup, steps, an axe, standing stones.
use super::figures::{BODY, SMALL};
use super::pen::{Mark, Pen};
use super::{Chance, P};

const SIDES: [f64; 2] = [-1.0, 1.0];

pub(super) fn comb(b: &mut Pen, r: &mut Chance) {
    use base::sums::sin;
    use std::f64::consts::PI;
    let n = r.some(3.0, 5.0);
    let kind = r.pick(&["even", "middle", "slope", "other", "valley"]);
    let end = r.pick(&["foot", "none", "disc"]);
    let y = r.pick(&[22.0, 34.0]);
    let (many, gap) = (n as u32, [32.0, 24.0, 20.0][n as usize - 3]);
    let half = ((n - 1.0) * gap) / 2.0 + 6.0;
    b.ended(&[[50.0 - half, y], [50.0 + half, y]], if r.under(0.5) { 3 } else { 0 });
    for i in 0..many {
        let t = f64::from(i) / (n - 1.0);
        let x = 50.0 + (f64::from(i) - (n - 1.0) / 2.0) * gap;
        let long = match kind {
            "even" => 46.0,
            "middle" => 30.0 + 32.0 * sin(PI * t),
            "slope" => 24.0 + 42.0 * t,
            "other" => {
                if i % 2 == 1 {
                    56.0
                } else {
                    32.0
                }
            }
            _ => 58.0 - 32.0 * sin(PI * t),
        };
        b.line_of(&[[x, y], [x, y + long]], if end == "foot" { 2 } else { 0 }, if many == 5 { 7.5 } else { 8.5 });
        if end == "disc" {
            b.disc([x, y + long + 3.0], if many == 5 { 6.5 } else { 8.0 });
        }
    }
    if y == 34.0 {
        b.mark(r.pick(&BODY), [50.0, 11.0], 1.1);
    } else if r.under(0.4) {
        b.ended(&[[50.0, y], [50.0, 2.0]], 2);
    }
}

pub(super) fn gate(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["round", "flat", "pointed", "leaning", "solid"]);
    let x = r.between(20.0, 28.0);
    match kind {
        "round" => b.curve(&[[x, 90.0], [x, 46.0], [50.0, 16.0], [100.0 - x, 46.0], [100.0 - x, 90.0]]),
        "flat" => {
            b.ended(&[[x + 4.0, 90.0], [x + 4.0, 22.0]], 1);
            b.ended(&[[96.0 - x, 90.0], [96.0 - x, 22.0]], 1);
            b.line(&[[x - 12.0, 22.0], [112.0 - x, 22.0]]);
        }
        "pointed" => b.line(&[[x, 90.0], [x, 46.0], [50.0, 14.0], [100.0 - x, 46.0], [100.0 - x, 90.0]]),
        "leaning" => {
            b.ended(&[[14.0, 90.0], [34.0, 20.0]], 1);
            b.ended(&[[86.0, 90.0], [66.0, 20.0]], 1);
            b.line(&[[20.0, 18.0], [80.0, 18.0]]);
        }
        _ => b.area(&[[x - 6.0, 90.0], [x + 4.0, 20.0], [96.0 - x, 20.0], [106.0 - x, 90.0], [66.0, 90.0], [62.0, 48.0], [38.0, 48.0], [34.0, 90.0]]),
    }
    let inside = r.pick(&["mark", "mark", "line", "none", "two"]);
    if kind == "solid" {
        b.mark(r.pick(&SMALL), [50.0, 74.0], 1.0);
    } else if inside == "mark" {
        b.mark(r.pick(&BODY), [50.0, if kind == "leaning" { 62.0 } else { 58.0 }], r.between(1.0, 1.3));
    } else if inside == "line" {
        b.ended(&[[50.0, 90.0], [50.0, 46.0]], 2);
    } else if inside == "two" {
        b.mark(r.pick(&SMALL), [50.0, 48.0], 0.85);
        b.mark(r.pick(&SMALL), [50.0, 76.0], 0.85);
    }
    if r.under(0.35) {
        b.line(&[[6.0, 106.0], [94.0, 106.0]]);
    }
}

pub(super) fn ladder(b: &mut Pen, r: &mut Chance) {
    let n = r.some(2.0, 4.0);
    let lean = r.pick(&[0.0, 0.0, 8.0, -8.0]);
    let kind = r.pick(&["two", "two", "zigzag", "split"]);
    b.line(&[[30.0 - lean, 92.0], [30.0 + lean, 8.0]]);
    b.line(&[[70.0 + lean, 92.0], [70.0 - lean, 8.0]]);
    for i in 0..n as u32 {
        let y = 50.0 + (f64::from(i) - (n - 1.0) / 2.0) * (66.0 / n);
        let d = if i % 2 == 1 { -28.0 / n } else { 28.0 / n };
        match kind {
            "two" => b.line_of(&[[30.0, y], [70.0, y]], 0, 7.5),
            "zigzag" => b.line_of(&[[30.0, y - d], [70.0, y + d]], 0, 7.5),
            _ => b.disc([50.0, y], 6.5),
        }
    }
    if r.under(0.3) {
        b.mark(r.pick(&BODY), [50.0, -10.0], 1.0);
    }
}

pub(super) fn scales(b: &mut Pen, r: &mut Chance) {
    let tilt = r.pick(&[0.0, 0.0, 9.0, -9.0, 14.0]);
    let foot = r.pick(&["foot", "peak", "bar"]);
    b.line(&[[10.0, 26.0 + tilt], [90.0, 26.0 - tilt]]);
    if foot == "foot" {
        b.ended(&[[50.0, 26.0], [50.0, 96.0]], 2)
    } else {
        b.ended(&[[50.0, 26.0], [50.0, 84.0]], 0)
    }
    match foot {
        "peak" => b.area(&[[30.0, 96.0], [50.0, 64.0], [70.0, 96.0]]),
        "bar" => b.line(&[[24.0, 88.0], [76.0, 88.0]]),
        _ => {}
    }
    let (one, two) = (r.pick(&BODY), r.pick(&BODY));
    let same = r.under(0.5);
    b.mark(one, [18.0, 52.0 + tilt], 1.05);
    b.mark(if same { one } else { two }, [82.0, 52.0 - tilt], 1.05);
    if r.under(0.5) {
        b.mark(r.pick(&SMALL), [50.0, 6.0], 0.95);
    }
}

pub(super) fn fork(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["round", "bent", "square", "four"]);
    let foot = r.pick(&["foot", "bar", "peak", "disc", "ring", "chevron"]);
    let middle = kind != "four" && r.under(0.55);
    match kind {
        "round" => b.curve(&[[18.0, 8.0], [22.0, 40.0], [50.0, 56.0], [78.0, 40.0], [82.0, 8.0]]),
        "bent" => b.line(&[[12.0, 12.0], [50.0, 54.0], [88.0, 12.0]]),
        "square" => b.line(&[[20.0, 8.0], [20.0, 48.0], [80.0, 48.0], [80.0, 8.0]]),
        _ => {
            b.line(&[[12.0, 8.0], [12.0, 46.0], [88.0, 46.0], [88.0, 8.0]]);
            [37.0, 63.0].iter().for_each(|x| b.line_of(&[[*x, 46.0], [*x, 16.0]], 2, 8.0));
        }
    }
    let ends = u8::from(middle) + 2 * u8::from(foot == "foot");
    b.ended(&[[50.0, if middle { 8.0 } else { 48.0 }], [50.0, if foot == "foot" { 96.0 } else { 84.0 }]], ends);
    match foot {
        "bar" => b.line(&[[24.0, 88.0], [76.0, 88.0]]),
        "peak" => b.area(&[[32.0, 98.0], [50.0, 70.0], [68.0, 98.0]]),
        "disc" => b.disc([50.0, 88.0], 11.0),
        "ring" => b.hoop([50.0, 92.0], 10.0, 7.5),
        "chevron" => b.line(&[[28.0, 98.0], [50.0, 78.0], [72.0, 98.0]]),
        _ => {}
    }
    if !middle && kind != "four" {
        b.mark(r.pick(&BODY), [50.0, if kind == "bent" { 16.0 } else { 22.0 }], r.between(1.0, 1.3));
    }
}

pub(super) fn cup(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["bowl", "deep", "bent", "solid"]);
    match kind {
        "bowl" => b.arc([50.0, 30.0], 34.0, 170.0, 10.0),
        "deep" => b.line(&[[18.0, 16.0], [28.0, 62.0], [72.0, 62.0], [82.0, 16.0]]),
        "bent" => b.line(&[[12.0, 18.0], [50.0, 66.0], [88.0, 18.0]]),
        _ => b.half([50.0, 38.0], 32.0, false),
    }
    b.ended(&[[50.0, if kind == "solid" { 66.0 } else { 62.0 }], [50.0, 86.0]], 0);
    if r.under(0.6) {
        b.line(&[[26.0, 90.0], [74.0, 90.0]])
    } else {
        b.area(&[[32.0, 98.0], [50.0, 74.0], [68.0, 98.0]])
    }
    let three = r.pick(&[1, 1, 3]) == 3;
    if kind != "solid" {
        b.mark(r.pick(&BODY), [50.0, 30.0], if kind == "bent" { 1.0 } else { 1.2 });
        if three {
            b.mark(r.pick(&SMALL), [50.0, 4.0], 0.85);
        }
    } else if three {
        [[26.0, 22.0], [50.0, 14.0], [74.0, 22.0]].iter().for_each(|p| b.mark(Mark::Disc, *p, 0.75));
    } else {
        b.mark(r.pick(&BODY), [50.0, 16.0], 1.3);
    }
}

pub(super) fn steps(b: &mut Pen, r: &mut Chance) {
    let n = r.some(3.0, 4.0);
    let (s, solid) = (72.0 / n, r.under(0.45));
    let mut line: Vec<P> = Vec::new();
    for i in 0..n as u32 {
        let (x, y) = (12.0 + f64::from(i) * s, 92.0 - f64::from(i) * s - if solid { s } else { 0.0 });
        line.extend([[x, y], [x + s, y]]);
    }
    if solid {
        line.insert(0, [12.0, 92.0]);
        line.push([84.0, 92.0]);
        b.area(&line);
    } else {
        b.line_of(&line, 3, 9.0);
    }
    b.mark(r.pick(&BODY), [26.0, 26.0], r.between(1.1, 1.6));
    if !solid && r.under(0.4) {
        b.mark(r.pick(&SMALL), [76.0, 82.0], 1.0);
    }
}

pub(super) fn axe(b: &mut Pen, r: &mut Chance) {
    let two = r.under(0.35);
    let top = r.pick(&[None, Some(Mark::Disc), Some(Mark::Peak)]);
    b.ended(&[[50.0, if top.is_none() { 0.0 } else { 8.0 }], [50.0, 98.0]], if top.is_none() { 3 } else { 2 });
    if let Some(top) = top {
        b.mark(top, [50.0, 2.0], 1.1);
    }
    for s in &SIDES[usize::from(!two)..] {
        b.area(&[[50.0, 26.0], [50.0 + s * 24.0, 14.0], [50.0 + s * 36.0, 32.0], [50.0 + s * 24.0, 56.0], [50.0, 42.0]]);
    }
    if !two {
        match r.whole(3) {
            0 => b.ended(&[[50.0, 34.0], [22.0, 34.0]], 2),
            1 => b.mark(r.pick(&BODY), [24.0, 36.0], 1.0),
            _ => b.tri([28.0, 34.0], 11.0, 180.0),
        }
    }
    if r.under(0.4) {
        b.line_of(&[[30.0, 74.0], [70.0, 74.0]], 0, 8.0);
    }
}

pub(super) fn stones(b: &mut Pen, r: &mut Chance) {
    let two = r.pick(&[2, 2, 3]) == 2;
    let cap = r.pick(&["slab", "slab", "line", "lens"]);
    let feet: &[f64] = if two { &[28.0, 72.0] } else { &[18.0, 50.0, 82.0] };
    for (i, x) in feet.iter().enumerate() {
        b.area(&[[x - 9.0, 38.0], [x + 8.0, 36.0], [x + 11.0 + (i % 2) as f64 * 2.0, 94.0], [x - 11.0, 94.0]]);
    }
    match cap {
        "slab" => b.area(&[[4.0, 10.0], [92.0, 6.0], [98.0, 25.0], [6.0, 27.0]]),
        "line" => b.line_of(&[[2.0, 20.0], [98.0, 20.0]], 3, 11.0),
        _ => b.area(&[[2.0, 24.0], [50.0, 4.0], [98.0, 24.0]]),
    }
    if two && r.under(0.7) {
        b.mark(r.pick(&BODY), [50.0, 66.0], 1.1);
    }
    if r.under(0.35) {
        b.mark(r.pick(&[Mark::Disc, Mark::Moon, Mark::Ring]), [50.0, -12.0], 1.2);
    }
}
