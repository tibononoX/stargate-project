//! Figures of what lives: an eye, a bird, horns, a person, a plant, claws, a tree, a serpent, a scarab, a fan of petals, a beast, a hand.
use std::f64::consts::PI;

use base::sums::sin;

use super::figures::{BODY, SMALL};
use super::pen::{Mark, Pen, at};
use super::{Chance, P};

const SIDES: [f64; 2] = [-1.0, 1.0];

pub(super) fn eye(b: &mut Pen, r: &mut Chance) {
    let h = r.between(20.0, 30.0);
    let lid = |i: u32, up: f64| -> P { [8.0 + f64::from(i) * 10.5, 50.0 - up * h * sin((PI * f64::from(i)) / 8.0)] };
    let line: Vec<P> = (0..9).map(|i| lid(i, 1.0)).chain((1..8).rev().map(|i| lid(i, -1.0))).collect();
    b.looped(&line, 8.0);
    b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Gem, Mark::Block, Mark::Wedge]), [50.0, 50.0], 1.0);
    let foot = 50.0 + h;
    match r.pick(&["none", "tear", "lashes", "brow", "rays"]) {
        "tear" => {
            b.line_of(&[[40.0, foot], [36.0, 96.0]], 2, 8.0);
            b.line_of(&[[60.0, foot], [74.0, 92.0]], 2, 8.0);
        }
        "lashes" => [(28.0, 2.0), (50.0, 9.0), (72.0, 2.0)].iter().for_each(|(x, d)| b.line_of(&[[*x, foot + d], [x + (x - 50.0) * 0.35, foot + d + 16.0]], 0, 7.5)),
        "brow" => b.arc([50.0, 68.0], 62.0, -128.0, -52.0),
        "rays" => [-130.0, -90.0, -50.0].iter().for_each(|a| b.tri(at([50.0, 56.0], h + 20.0, *a), 8.0, *a)),
        _ => {}
    }
}

pub(super) fn bird(b: &mut Pen, r: &mut Chance) {
    let wings = r.pick(&[
        [[4.0, 44.0], [26.0, 24.0], [50.0, 46.0], [74.0, 24.0], [96.0, 44.0]],
        [[6.0, 12.0], [20.0, 40.0], [50.0, 52.0], [80.0, 40.0], [94.0, 12.0]],
        [[6.0, 72.0], [24.0, 42.0], [50.0, 36.0], [76.0, 42.0], [94.0, 72.0]],
        [[2.0, 34.0], [30.0, 38.0], [50.0, 52.0], [70.0, 38.0], [98.0, 34.0]],
    ]);
    let body = r.pick(&["wedge", "line", "fork", "short"]);
    let head = r.pick(&[Some(Mark::Disc), Some(Mark::Ring), None, Some(Mark::Gem), Some(Mark::Peak)]);
    if r.under(0.5) {
        b.curve(&wings)
    } else {
        b.line(&wings)
    }
    let y = wings[2][1];
    match body {
        "wedge" => b.area(&[[41.0, y], [59.0, y], [50.0, 96.0]]),
        "line" => b.ended(&[[50.0, y], [50.0, 94.0]], 2),
        "fork" => {
            b.ended(&[[50.0, y], [50.0, 74.0]], 0);
            b.line(&[[34.0, 94.0], [50.0, 72.0], [66.0, 94.0]]);
        }
        _ => b.area(&[[40.0, y], [60.0, y], [50.0, y + 26.0]]),
    }
    if let Some(head) = head {
        b.mark(head, [50.0, y - 24.0], 1.05);
    }
}

pub(super) fn horns(b: &mut Pen, r: &mut Chance) {
    let (wide, y) = (r.between(32.0, 42.0), 52.0);
    let kind = r.pick(&["round", "round", "lyre", "straight"]);
    for s in SIDES {
        let out = |k: f64, up: f64| -> P { [50.0 + s * wide * k, y - up] };
        match kind {
            "round" => b.curve_of(&[out(0.0, -6.0), out(0.7, 4.0), out(1.0, 26.0), out(0.8, 46.0)], 0, [12.0, 6.0]),
            "lyre" => b.curve_of(&[out(0.0, -4.0), out(0.8, 8.0), out(0.45, 28.0), out(1.0, 46.0)], 0, [12.0, 6.0]),
            _ => b.curve_of(&[out(0.0, -4.0), out(0.6, 2.0), out(1.0, 44.0)], 0, [12.0, 6.0]),
        }
    }
    match r.pick(&["wedge", "line", "gem", "ring", "bar"]) {
        "wedge" => b.area(&[[35.0, y + 2.0], [65.0, y + 2.0], [50.0, 94.0]]),
        "line" => b.ended(&[[50.0, y + 4.0], [50.0, 94.0]], 2),
        "gem" => b.area(&[[50.0, y - 4.0], [64.0, y + 16.0], [50.0, 92.0], [36.0, y + 16.0]]),
        "ring" => b.hoop([50.0, y + 20.0], 12.0, 8.0),
        _ => {
            b.ended(&[[50.0, y + 4.0], [50.0, 78.0]], 0);
            b.line(&[[28.0, 80.0], [72.0, 80.0]]);
        }
    }
    if r.under(0.7) {
        b.mark(r.pick(&BODY), [50.0, y - 24.0], r.between(1.0, 1.4));
    }
}

pub(super) fn person(b: &mut Pen, r: &mut Chance) {
    let arms = r.pick(&["up", "down", "cross", "bow"]);
    let legs = r.pick(&["open", "skirt", "foot", "bar"]);
    b.mark(r.pick(&[Mark::Disc, Mark::Disc, Mark::Ring, Mark::Gem, Mark::Moon]), [50.0, 13.0], 1.25);
    match arms {
        "up" => b.line(&[[12.0, 22.0], [26.0, 46.0], [74.0, 46.0], [88.0, 22.0]]),
        "down" => b.line(&[[14.0, 68.0], [30.0, 42.0], [70.0, 42.0], [86.0, 68.0]]),
        "cross" => b.line(&[[14.0, 26.0], [50.0, 46.0], [86.0, 60.0]]),
        _ => b.arc([50.0, 8.0], 40.0, 150.0, 30.0),
    }
    match legs {
        "open" => {
            b.ended(&[[50.0, 44.0], [50.0, 66.0]], 0);
            b.line(&[[24.0, 96.0], [50.0, 62.0], [76.0, 96.0]]);
        }
        "skirt" => b.area(&[[46.0, 42.0], [54.0, 42.0], [72.0, 96.0], [28.0, 96.0]]),
        "foot" => b.ended(&[[50.0, 44.0], [50.0, 96.0]], 2),
        _ => {
            b.ended(&[[50.0, 44.0], [50.0, 92.0]], 0);
            b.line(&[[24.0, 92.0], [76.0, 92.0]]);
        }
    }
    if r.under(0.3) {
        [22.0, 78.0].iter().for_each(|x| b.mark(Mark::Disc, [*x, if arms == "down" { 90.0 } else { 72.0 }], 0.75));
    }
}

pub(super) fn plant(b: &mut Pen, r: &mut Chance) {
    let leaf = r.pick(&["line", "curve", "solid"]);
    // (Three pairs of bowed ones are a lampstand.)
    let n = r.some(1.0, if leaf == "curve" { 2.0 } else { 3.0 }) as u32;
    let tops = [None, Some(Mark::Gem), Some(Mark::Moon), Some(Mark::Peak), Some(Mark::Disc), Some(Mark::Ring)];
    let top = r.pick(if n > 1 { &tops } else { &tops[..4] });
    let root = r.pick(&["foot", "bulb", "bar", "roots"]);
    let up = if r.under(0.75) { 1.0 } else { -1.0 };
    b.ended(&[[50.0, if top.is_none() { 2.0 } else { 16.0 }], [50.0, if root == "foot" { 96.0 } else { 86.0 }]], u8::from(top.is_none()) + 2 * u8::from(root == "foot"));
    if let Some(top) = top {
        b.mark(top, [50.0, 8.0], 1.25);
    }
    for i in 0..n {
        let y = if n == 1 { 56.0 } else { 74.0 - f64::from(i) * if n == 2 { 28.0 } else { 21.0 } };
        let long = 38.0 - f64::from(i) * 7.0;
        for s in SIDES {
            let out = |k: f64, d: f64| -> P { [50.0 + s * long * k, y - up * d] };
            match leaf {
                "line" => b.line_of(&[[50.0, y], out(1.0, 20.0)], 2, 8.0),
                "curve" => b.curve_of(&[[50.0, y], out(0.7, 3.0), out(1.0, 24.0)], 2, [8.0; 2]),
                _ => b.area(&[[50.0, y + 3.0], out(0.55, 2.0), out(1.0, 20.0), out(0.4, 15.0)]),
            }
        }
    }
    match root {
        "bulb" => b.disc([50.0, 88.0], 11.0),
        "bar" => b.line(&[[24.0, 90.0], [76.0, 90.0]]),
        "roots" => b.line(&[[28.0, 100.0], [50.0, 84.0], [72.0, 100.0]]),
        _ => {}
    }
}

pub(super) fn claws(b: &mut Pen, r: &mut Chance) {
    let (n, fan, bar, bend) = (r.some(2.0, 4.0), r.under(0.5), r.under(0.45), r.between(10.0, 22.0));
    for i in 0..n as u32 {
        let k = f64::from(i) - (n - 1.0) / 2.0;
        let (x, out, short) = (50.0 + k * 23.0, if fan { k * 9.0 } else { 0.0 }, if fan { k.abs() * 7.0 } else { 0.0 });
        b.curve_of(&[[x, 12.0], [x + bend + out * 0.5, 44.0], [x + out, 90.0 - short]], 0, [12.0, 6.0]);
    }
    if bar {
        b.line(&[[46.0 - n * 12.0, 10.0], [54.0 + n * 12.0, 10.0]]);
    } else if r.under(0.5) {
        b.mark(r.pick(&SMALL), [50.0, -10.0], 1.0);
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 180.0, 90.0, -20.0]));
}

pub(super) fn tree(b: &mut Pen, r: &mut Chance) {
    let (deep, y) = (r.under(0.5), r.between(46.0, 58.0));
    b.ended(&[[50.0, 98.0], [50.0, y]], 1);
    for s in SIDES {
        b.ended(&[[50.0, y + 3.0], [50.0 + s * 24.0, y - 18.0], [50.0 + s * if deep { 40.0 } else { 30.0 }, 4.0]], 2);
        if deep {
            b.line_of(&[[50.0 + s * 24.0, y - 18.0], [50.0 + s * 12.0, 6.0]], 2, 8.0);
        }
    }
    if !deep {
        b.mark(r.pick(&BODY), [50.0, 20.0], 1.1);
    }
    match r.pick(&["none", "bar", "two", "ring"]) {
        "bar" => b.line_of(&[[22.0, 82.0], [78.0, 82.0]], 0, 8.0),
        "two" => [22.0, 78.0].iter().for_each(|x| b.mark(r.pick(&SMALL), [*x, 74.0], 0.9)),
        "ring" => b.hoop([50.0, 70.0], 11.0, 7.5),
        _ => {}
    }
}

pub(super) fn serpent(b: &mut Pen, r: &mut Chance) {
    let n = r.some(2.0, 3.0) as u32;
    let (high, side) = (r.between(11.0, 15.0), r.one());
    let line = (0..=n * 6).map(|i| [50.0 + side * high * sin((f64::from(i) * PI) / 6.0), 98.0 - (f64::from(i) * 90.0) / f64::from(n * 6)]).collect();
    b.put(line, 0, [8.0, 11.0]);
    let a = -90.0 + side * if n % 2 == 1 { -1.0 } else { 1.0 } * 40.0;
    if r.under(0.6) {
        b.tri([50.0, 3.0], 15.0, a)
    } else {
        b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Gem, Mark::Moon]), [50.0, 0.0], 1.35)
    }
    match r.pick(&["none", "sun", "two"]) {
        "sun" => b.mark(r.pick(&BODY), [50.0 - side * 30.0, r.pick(&[14.0, 88.0])], 1.1),
        "two" => {
            b.mark(Mark::Disc, [50.0 - side * 26.0, 30.0], 0.8);
            b.mark(Mark::Disc, [50.0 + side * 26.0, 76.0], 0.8);
        }
        _ => {}
    }
    b.lean = Some(r.pick(&[0.0, 90.0, -45.0, 60.0, 20.0]));
}

pub(super) fn scarab(b: &mut Pen, r: &mut Chance) {
    let body = r.pick(&["oval", "gem", "split"]);
    let out = r.pick(&[true, false]);
    match body {
        "oval" => b.oval([50.0, 56.0], [16.0, 25.0]),
        "gem" => b.area(&[[50.0, 28.0], [67.0, 56.0], [50.0, 88.0], [33.0, 56.0]]),
        _ => b.capsule([50.0, 56.0], [19.0, 27.0], 8.0),
    }
    b.mark(r.pick(&[Mark::Disc, Mark::Half, Mark::Moon, Mark::Ring, Mark::Peak]), [50.0, 14.0], 1.2);
    for s in SIDES {
        let leg = |x: f64, y: f64| -> P { [50.0 + s * x, y] };
        if out {
            b.line_of(&[leg(8.0, 46.0), leg(42.0, 26.0)], 2, 8.0);
            b.line_of(&[leg(8.0, 66.0), leg(42.0, 86.0)], 2, 8.0);
        } else {
            b.line_of(&[leg(8.0, 48.0), leg(36.0, 40.0), leg(40.0, 10.0)], 2, 8.0);
            b.line_of(&[leg(8.0, 64.0), leg(36.0, 72.0), leg(40.0, 102.0)], 2, 8.0);
        }
    }
}

pub(super) fn fan(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[3, 4, 5]);
    let kind = r.pick(&["wedges", "lines", "petals"]);
    let base = r.pick(&["disc", "bar", "cup", "peak"]);
    let (wide, c) = (if n == 5 { 33.0 } else { 40.0 }, [50.0, 78.0]);
    for i in 0..n {
        let a = -90.0 + (f64::from(i) - (f64::from(n) - 1.0) / 2.0) * wide;
        let (p, m, q) = (at(c, 24.0, a), at(c, 50.0, a), at(c, 76.0, a));
        match kind {
            "lines" => b.ended(&[p, q], 2),
            "wedges" => b.area(&[at(p, 4.5, a - 90.0), at(q, 11.0, a - 90.0), at(q, 11.0, a + 90.0), at(p, 4.5, a + 90.0)]),
            _ => b.area(&[p, at(m, 10.0, a - 90.0), q, at(m, 10.0, a + 90.0)]),
        }
    }
    match base {
        "disc" => b.disc([50.0, 80.0], 12.0),
        "bar" => b.line(&[[14.0, 92.0], [86.0, 92.0]]),
        "cup" => b.half([50.0, 80.0], 20.0, false),
        _ => b.area(&[[32.0, 98.0], [50.0, 72.0], [68.0, 98.0]]),
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 180.0, -35.0, 35.0]));
}

pub(super) fn beast(b: &mut Pen, r: &mut Chance) {
    let horn = r.pick(&["two", "back", "branch", "none"]);
    let four = r.pick(&[2, 2, 4]) == 4;
    let (y, head) = (48.0, r.pick(&["wedge", "disc", "line"]));
    b.line_of(&[[14.0, y + 4.0], [72.0, y]], 0, 11.0);
    let legs: &[f64] = if four { &[16.0, 32.0, 56.0, 72.0] } else { &[18.0, 68.0] };
    for (i, x) in legs.iter().enumerate() {
        b.line_of(&[[*x, y], [x + if i % 2 == 1 { 5.0 } else { -5.0 }, 92.0]], 2, 8.5);
    }
    b.line_of(&[[70.0, y + 1.0], [84.0, 26.0]], 0, 10.0);
    match head {
        "wedge" => b.tri([90.0, 26.0], 12.0, 20.0),
        "disc" => b.disc([88.0, 24.0], 9.5),
        _ => b.ended(&[[82.0, 26.0], [102.0, 34.0]], 2),
    }
    match horn {
        "two" => {
            b.curve_of(&[[84.0, 22.0], [70.0, 8.0], [76.0, -12.0]], 0, [8.5, 8.0]);
            b.curve_of(&[[88.0, 18.0], [96.0, 2.0], [90.0, -14.0]], 0, [8.5, 8.0]);
        }
        "back" => b.curve_of(&[[86.0, 22.0], [66.0, -2.0], [36.0, 4.0], [26.0, 22.0]], 0, [10.0, 8.0]),
        "branch" => {
            b.line_of(&[[86.0, 22.0], [80.0, -12.0]], 2, 8.5);
            b.line_of(&[[84.0, 8.0], [62.0, -6.0]], 2, 8.5);
        }
        _ => {}
    }
    if r.under(0.5) {
        b.line_of(&[[16.0, y + 3.0], [2.0, y - 14.0]], 2, 8.5);
    }
    if horn != "back" && r.under(0.55) {
        b.mark(r.pick(&BODY), [34.0, 14.0], r.between(1.1, 1.5));
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 10.0, -10.0]));
}

pub(super) fn hand(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[3, 4, 4]);
    let palm = r.pick(&["solid", "ring", "bar"]);
    match palm {
        "solid" => b.area(&[[24.0, 56.0], [76.0, 56.0], [66.0, 96.0], [34.0, 96.0]]),
        "ring" => b.hoop([50.0, 76.0], 20.0, 9.0),
        _ => {
            b.ended(&[[18.0, 60.0], [82.0, 60.0]], 0);
            b.ended(&[[50.0, 60.0], [50.0, 98.0]], 2);
        }
    }
    for i in 0..n {
        let k = f64::from(i) - (f64::from(n) - 1.0) / 2.0;
        let x = 50.0 + k * if palm == "ring" { 11.0 } else { 52.0 / f64::from(n) };
        let tip = [50.0 + k * if n == 3 { 27.0 } else { 23.0 }, 12.0 + k * k * 7.0];
        b.line_of(&[[x, 60.0], tip], if r.under(0.5) { 2 } else { 0 }, 8.5);
    }
    if r.under(0.5) {
        b.line_of(&[[if palm == "ring" { 68.0 } else { 72.0 }, 76.0], [98.0, 54.0]], 2, 8.5);
    }
}
