//! Figures of no one thing: arms from a middle, a spiral, an hourglass, a staff, a crystal, two that face, a stack, nails of cuneiform, plates, a tally, a
//! ring with a sign in it, a bent stroke and what lies by it, and a sign of strokes with a solid one.
use std::f64::consts::PI;

use base::sums::sin;

use super::figures::{BODY, SMALL};
use super::pen::{Mark, Pen, at};
use super::{Chance, P};

const C: P = [50.0, 50.0];
const SIDES: [f64; 2] = [-1.0, 1.0];

pub(super) fn arms(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[3, 3, 3, 5, 6]);
    let (few, from) = (n == 3, r.pick(&[-90.0, 90.0]));
    let hub = r.pick(&["none", "none", "disc", "ring", "gap"]);
    let end = r.pick(&["foot", "disc", "wedge", "fork", "hoop"]);
    let between = if few { r.pick(&[None, Some(Mark::Wedge), Some(Mark::Disc), Some(Mark::Gem), Some(Mark::Moon)]) } else { None };
    if hub == "disc" {
        b.disc(C, 14.0);
    }
    if hub == "ring" || (hub == "gap" && !few) {
        b.hoop(C, 11.0, 7.0);
    }
    let start = match hub {
        "none" => 0.0,
        "ring" | "disc" => 11.0,
        _ => {
            if few {
                10.0
            } else {
                23.0
            }
        }
    };
    for i in 0..n {
        let a = from + (f64::from(i) * 360.0) / f64::from(n);
        let far = at(C, if end == "foot" { 44.0 } else { 36.0 }, a);
        b.line_of(&[at(C, start, a), far], if end == "foot" { 2 } else { 0 }, if few { b.w } else { 7.5 });
        match end {
            "disc" => b.disc(at(C, 40.0, a), if few { 10.0 } else { 7.5 }),
            "hoop" => b.hoop(at(C, 43.0, a), 8.5, 6.0),
            "wedge" => b.tri(at(C, 40.0, a), 12.0, a),
            "fork" => b.line_of(&[at(far, 15.0, a - 50.0), far, at(far, 15.0, a + 50.0)], 0, 7.5),
            _ => {}
        }
        let aside = a + 180.0 / f64::from(n);
        match between {
            Some(Mark::Wedge) => b.tri(at(C, 31.0, aside), 9.0, aside + if hub == "none" { 180.0 } else { 0.0 }),
            Some(mark) => b.mark(mark, at(C, 31.0, aside), 0.85),
            None => {}
        }
    }
}

pub(super) fn spiral(b: &mut Pen, r: &mut Chance) {
    if r.under(0.55) {
        let (turns, from) = (r.between(1.35, 1.95), r.between(0.0, 360.0));
        let n = (turns * 16.0 + 0.5).floor();
        let line: Vec<P> = (0..=n as u32).map(|i| at(C, 7.0 + (34.0 * f64::from(i)) / n, from + (turns * 360.0 * f64::from(i)) / n)).collect();
        let (first, wide) = (line[0], [r.between(6.0, 8.0), r.between(8.0, 12.0)]);
        b.put(line, if r.under(0.6) { 2 } else { 0 }, wide);
        if r.under(0.5) {
            b.disc(first, 8.0);
        }
    } else {
        const WAY: [[f64; 2]; 8] = [[0.0, 0.0], [1.0, 0.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0], [2.0, 1.0], [2.0, -2.0], [-1.0, -2.0]];
        let line: Vec<P> = WAY[..r.some(6.0, 8.0) as usize].iter().map(|[x, y]| [50.0 + 17.0 * x, 50.0 + 17.0 * y]).collect();
        b.line_of(&line, 2, 8.0);
        if r.under(0.5) {
            b.block(C, 8.0);
        }
        b.lean = Some(r.pick(&[0.0, 45.0, 90.0, 180.0]));
    }
}

pub(super) fn glass(b: &mut Pen, r: &mut Chance) {
    let full = r.pick(&[[true, false], [false, true], [false, false], [true, true]]);
    let cap = r.under(0.4);
    let side = r.pick(&["none", "none", "disc", "wedge", "line"]);
    let (w, g) = (r.between(24.0, 34.0), r.pick(&[0.0, 0.0, 9.0]));
    for (full, s) in full.into_iter().zip(SIDES) {
        let end = [[50.0 - w, 50.0 + s * 42.0], [50.0 + w, 50.0 + s * 42.0], [50.0, 50.0 + s * g]];
        if full { b.area(&end) } else { b.looped(&end, 8.5) }
    }
    if cap {
        SIDES.iter().for_each(|s| b.line_of(&[[44.0 - w, 50.0 + s * 57.0], [56.0 + w, 50.0 + s * 57.0]], 0, 7.5));
    }
    for s in SIDES {
        match side {
            "line" => b.line_of(&[[50.0 + s * 34.0, 34.0], [50.0 + s * 34.0, 66.0]], 0, 7.5),
            "disc" => b.disc([50.0 + s * 32.0, 50.0], 7.0),
            "wedge" => b.tri([50.0 + s * 30.0, 50.0], 9.0, if s > 0.0 { 180.0 } else { 0.0 }),
            _ => {}
        }
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 90.0, 20.0, -20.0]));
}

pub(super) fn staff(b: &mut Pen, r: &mut Chance) {
    let mut heights = vec![22.0, 40.0, 58.0, 76.0];
    let n = r.some(2.0, 4.0) as u32;
    let ends = r.pick(&["foot", "foot", "disc", "none"]);
    let top = r.pick(&[None, None, Some(Mark::Disc), Some(Mark::Ring), Some(Mark::Gem)]);
    b.ended(&[[50.0, if top.is_none() { 4.0 } else { 10.0 }], [50.0, 96.0]], if top.is_none() { 3 } else { 2 });
    if let Some(top) = top {
        b.mark(top, [50.0, 6.0], 1.2);
    }
    for _ in 0..n {
        let y = heights.remove(r.whole(heights.len()));
        let (s, d) = (r.one(), r.pick(&[-16.0, 16.0, -16.0, 16.0, 0.0]));
        let tip = [50.0 + s * r.between(26.0, 36.0), y + d];
        b.line_of(&[[50.0, y], tip], if ends == "foot" { 2 } else { 0 }, 8.5);
        if ends == "disc" {
            b.disc(tip, 7.5);
        }
    }
}

pub(super) fn crystal(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[3u32, 4, 5, 6]);
    let from = r.pick(&[-90.0, 90.0]);
    let kind = r.pick(&["core", "core", "mark", "cut", "nodes", "rays"]);
    let broad = r.between(0.72, 1.15);
    let corners = |big: f64| -> Vec<P> { (0..n).map(|i| at(C, big, from + (f64::from(i) * 360.0) / f64::from(n))).map(|[x, y]| [50.0 + (x - 50.0) * broad, y]).collect() };
    b.looped(&corners(if kind == "rays" { 28.0 } else { 40.0 }), 8.0);
    match kind {
        "core" => b.area(&corners(if n == 3 { 15.0 } else { 20.0 })),
        "mark" => b.mark(r.pick(&BODY), C, 1.2),
        "cut" => {
            let to = if n % 2 == 1 { [50.0, 50.0 - f64::signum(from) * if n == 3 { 20.0 } else { 32.0 }] } else { corners(40.0)[n as usize / 2] };
            b.line_of(&[corners(40.0)[0], to], 0, 8.0);
        }
        "nodes" => corners(40.0).iter().for_each(|p| b.disc(*p, 9.0)),
        _ => corners(28.0).iter().zip(corners(50.0)).for_each(|(p, q)| b.line_of(&[*p, q], 2, 8.0)),
    }
    if (kind == "nodes" || kind == "rays") && r.under(0.5) {
        b.mark(Mark::Disc, C, 0.9);
    }
}

pub(super) fn facing(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["back", "moons", "peaks"]);
    for s in SIDES {
        let a = if s > 0.0 { 0.0 } else { 180.0 };
        match kind {
            "back" => b.arc([50.0 + s * 40.0, 50.0], 30.0, a + 108.0, a + 252.0),
            "moons" => b.crescent([50.0 + s * 26.0, 50.0], 25.0, a, 0.4),
            _ => b.line(&[[50.0 + s * 46.0, 12.0], [50.0 + s * 14.0, 50.0], [50.0 + s * 46.0, 88.0]]),
        }
    }
    SIDES.iter().for_each(|s| b.mark(r.pick(&SMALL), [50.0, 50.0 + s * 36.0], 0.95));
    b.lean = Some(r.pick(&[0.0, 90.0, 0.0, 30.0]));
}

pub(super) fn stack(b: &mut Pen, r: &mut Chance) {
    let n = r.some(3.0, 6.0);
    let of = if n < 5.0 { r.pick(&["bars", "chevrons", "sags"]) } else { "bars" };
    let kind = r.pick(&["cone", "spindle", "waist", "steps", "odd"]);
    let (step, slant) = (if of == "bars" { 84.0 / n } else { 23.0 }, r.pick(&[0.0, 0.0, 5.0, 9.0]));
    let post = of == "bars" && n < 5.0 && r.under(0.4);
    let (side, k) = (r.one(), step * 0.29);
    let (wide, less) = (r.between(25.0, 43.0), r.between(0.45, 0.8));
    for i in 0..n as u32 {
        let t = f64::from(i) / (n - 1.0);
        let s = match kind {
            "cone" => 1.0 - less * t,
            "spindle" => 0.38 + 0.62 * sin(PI * t),
            "waist" => 1.0 - 0.62 * sin(PI * t),
            "steps" => 0.62,
            _ => {
                if i % 2 == 1 {
                    0.45
                } else {
                    0.95
                }
            }
        };
        let (y, h) = (50.0 + (f64::from(i) - (n - 1.0) / 2.0) * step, f64::max(10.0, wide * s));
        let x = 50.0 + if kind == "steps" { side * (t - 0.5) * 34.0 } else { 0.0 };
        match of {
            "bars" => b.area(&[[x - h, y - k + slant], [x + h, y - k - slant], [x + h * 0.93, y + k - slant], [x - h * 0.93, y + k + slant]]),
            "chevrons" => b.ended(&[[x - h, y + 11.0], [x, y - 9.0], [x + h, y + 11.0]], if r.under(0.5) { 3 } else { 0 }),
            _ => b.line(&[[x - h, y - 4.0], [x - h * 0.3, y + 7.0], [x + h, y - 8.0]]),
        }
    }
    if post {
        b.line_of(&[[50.0, 54.0 - (n / 2.0) * step], [50.0, 68.0 + (n / 2.0) * step]], 2, 9.0);
    } else if r.under(0.45) {
        b.mark(r.pick(&SMALL), [50.0, 74.0 + ((n - 1.0) / 2.0) * step], 1.05);
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 180.0, 14.0, -14.0, 90.0]));
}

/// Nails of cuneiform, their heads as broad as they come.
pub(super) fn nails(b: &mut Pen, r: &mut Chance) {
    let big = 12.0;
    match r.pick(&["fan", "row", "crossed", "ring", "pair", "corner", "long"]) {
        "fan" => {
            let n = r.some(3.0, 4.0);
            for i in 0..n as u32 {
                let a = -90.0 + (f64::from(i) - (n - 1.0) / 2.0) * 38.0;
                b.nail(at([50.0, 92.0], 62.0, a), a + 180.0, 40.0, big);
            }
            if r.under(0.6) {
                b.mark(r.pick(&SMALL), [50.0, 92.0], 1.1);
            }
        }
        "row" => {
            let (n, low) = (r.some(2.0, 4.0), r.under(0.5));
            for i in 0..n as u32 {
                let x = 50.0 + (f64::from(i) - (n - 1.0) / 2.0) * 27.0;
                b.nail([x, 12.0 + if low { f64::from(i) * 7.0 } else { 0.0 }], 90.0, 46.0 + f64::from(i % 2) * 12.0, big);
            }
            if r.under(0.6) {
                b.nail([8.0, 88.0], 0.0, 80.0, big);
            }
        }
        "crossed" => {
            b.nail([8.0, 30.0], 0.0, 84.0, big);
            b.nail([30.0, 46.0], 90.0, 46.0, big);
            b.nail([70.0, 46.0], 90.0, r.between(28.0, 46.0), big);
            if r.under(0.5) {
                b.nail([50.0, 4.0], 90.0, 15.0, big);
            }
        }
        "ring" => {
            let (n, from) = (r.pick(&[3, 5]), r.between(0.0, 360.0));
            for i in 0..n {
                let a = from + (f64::from(i) * 360.0) / f64::from(n);
                b.nail(at(C, 46.0, a), a + 180.0, if n == 3 { 32.0 } else { 24.0 }, big);
            }
        }
        "pair" => {
            b.nail([26.0, 8.0], 78.0, 80.0, big);
            b.nail([74.0, 8.0], 102.0, 80.0, big);
            b.mark(r.pick(&BODY), [50.0, 12.0], 1.0);
        }
        "corner" => {
            b.nail([12.0, 10.0], 90.0, 78.0, big);
            b.nail([28.0, 20.0], 0.0, 66.0, big);
            b.nail([28.0, 52.0], 0.0, 46.0, big);
            if r.under(0.6) {
                b.mark(r.pick(&SMALL), [62.0, 84.0], 1.1);
            }
        }
        _ => {
            b.nail([10.0, 20.0], 24.0, 90.0, big);
            b.nail([36.0, 62.0], 24.0, 52.0, big);
            b.mark(r.pick(&SMALL), [74.0, 16.0], 1.1);
        }
    }
}

pub(super) fn plates(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["shield", "split", "blade", "pair", "notched", "shards"]);
    let d = r.between(-8.0, 8.0);
    let by = match kind {
        "shield" => {
            b.area(&[[18.0, 12.0], [82.0, 12.0], [82.0, 34.0], [18.0, 34.0]]);
            b.area(&[[18.0, 45.0], [82.0, 45.0], [50.0 + d, 96.0]]);
            [50.0, 112.0]
        }
        "split" => {
            b.area(&[[14.0, 20.0], [44.0, 8.0], [44.0, 92.0], [24.0, 78.0]]);
            b.area(&[[56.0, 8.0], [86.0, 20.0], [76.0, 78.0], [56.0, 92.0]]);
            [50.0, 112.0]
        }
        "blade" => {
            b.area(&[[40.0, 4.0], [62.0, 20.0], [58.0, 96.0], [42.0, 96.0]]);
            b.area(&[[14.0, 44.0], [31.0, 32.0], [31.0, 96.0], [20.0, 96.0]]);
            if r.under(0.5) {
                b.area(&[[72.0, 38.0], [88.0, 58.0], [80.0, 96.0], [70.0, 96.0]]);
            }
            [50.0, 112.0]
        }
        "pair" => {
            b.area(&[[10.0, 10.0], [60.0, 24.0], [26.0, 50.0]]);
            b.area(&[[90.0, 90.0], [40.0, 76.0], [74.0, 50.0]]);
            [80.0, 26.0]
        }
        "notched" => {
            b.area(&[[20.0, 10.0], [80.0, 10.0], [90.0, 92.0], [62.0, 92.0], [50.0 + d, 52.0], [38.0, 92.0], [10.0, 92.0]]);
            [50.0, -6.0]
        }
        _ => {
            b.area(&[[50.0, 2.0], [64.0, 40.0], [36.0, 40.0]]);
            b.area(&[[30.0, 50.0], [44.0, 88.0], [8.0, 78.0]]);
            b.area(&[[70.0, 50.0], [92.0, 78.0], [56.0, 88.0]]);
            [50.0, 108.0]
        }
    };
    if r.under(0.45) {
        b.mark(r.pick(&SMALL), by, 1.0);
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 180.0, 12.0, -12.0, 90.0]));
}

pub(super) fn tally(b: &mut Pen, r: &mut Chance) {
    const CUT: [[f64; 2]; 5] = [[0.0, 18.0], [26.0, 0.0], [10.0, 30.0], [34.0, 6.0], [4.0, 24.0]];
    let n = r.some(3.0, 5.0);
    let (kind, many) = (r.pick(&["crossed", "topped", "uneven", "leaning"]), n as usize);
    let x = |i: usize| 50.0 + (i as f64 - (n - 1.0) / 2.0) * if many == 5 { 20.0 } else { 25.0 };
    let d = if kind == "leaning" { 9.0 } else { 0.0 };
    for i in 0..many {
        let [top, foot] = if kind == "uneven" { CUT[i] } else { [0.0; 2] };
        b.line_of(&[[x(i) + d, 14.0 + top], [x(i) - d, 88.0 - foot]], if r.under(0.75) { 3 } else { 0 }, 8.5);
    }
    match kind {
        "crossed" => b.line(&[[x(0) - 16.0, 70.0], [x(many - 1) + 16.0, 34.0]]),
        "topped" => {
            let bare = r.whole(many);
            (0..many).filter(|i| *i != bare).for_each(|i| b.disc([x(i), 2.0], 7.0));
        }
        "uneven" if many < 5 => b.mark(r.pick(&SMALL), [x(1), 8.0], 1.0),
        "leaning" => b.line(&[[x(0) - 14.0, 104.0], [x(many - 1) + 4.0, 104.0]]),
        _ => {}
    }
    b.lean = Some(r.pick(&[0.0, 0.0, 90.0, 12.0]));
}

pub(super) fn seal(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["bar", "moon", "nails", "wave", "roof", "bodies"]);
    if r.under(0.5) {
        b.hoop(C, 40.0, 8.5);
    } else {
        let from = r.pick(&[-60.0, 30.0, 120.0]);
        b.arc(C, 40.0, from, from + 300.0);
    }
    match kind {
        "roof" => {
            b.line_of(&[[28.0, 62.0], [50.0, 36.0], [72.0, 62.0]], 3, 8.5);
            if r.under(0.5) {
                b.mark(r.pick(&SMALL), [50.0, 68.0], 0.9);
            }
        }
        "bodies" => {
            b.mark(r.pick(&BODY), [38.0, 42.0], 1.0);
            b.mark(r.pick(&SMALL), [64.0, 60.0], 0.9);
        }
        "bar" => {
            b.line(&[[28.0, 58.0], [72.0, 58.0]]);
            b.mark(r.pick(&SMALL), [50.0, 36.0], 1.0);
        }
        "moon" => b.crescent(C, 21.0, r.pick(&[-90.0, 0.0, 45.0]), 0.5),
        "nails" => [39.0, 63.0].iter().for_each(|x| b.nail([*x, 30.0], 90.0, 34.0, 12.0)),
        _ => b.curve(&[[24.0, 56.0], [40.0, 42.0], [60.0, 58.0], [76.0, 44.0]]),
    }
}

/// A bent stroke, and the two places it leaves free: the larger, the smaller.
const BENT: [(&[P], [P; 2]); 10] = [
    (&[[20.0, 10.0], [20.0, 86.0], [86.0, 86.0]], [[54.0, 46.0], [78.0, 16.0]]),
    (&[[12.0, 24.0], [52.0, 84.0], [88.0, 14.0]], [[50.0, 24.0], [18.0, 80.0]]),
    (&[[14.0, 20.0], [62.0, 20.0], [38.0, 78.0], [88.0, 78.0]], [[82.0, 44.0], [16.0, 56.0]]),
    (&[[80.0, 10.0], [22.0, 26.0], [22.0, 74.0], [80.0, 90.0]], [[58.0, 50.0], [92.0, 50.0]]),
    (&[[10.0, 62.0], [44.0, 16.0], [92.0, 50.0]], [[50.0, 70.0], [22.0, 96.0]]),
    (&[[10.0, 74.0], [90.0, 30.0]], [[28.0, 28.0], [72.0, 78.0]]),
    (&[[14.0, 84.0], [52.0, 12.0]], [[84.0, 20.0], [22.0, 22.0]]),
    (&[[14.0, 14.0], [48.0, 22.0], [72.0, 50.0], [76.0, 90.0]], [[32.0, 66.0], [84.0, 16.0]]),
    (&[[34.0, 92.0], [30.0, 20.0], [70.0, 12.0], [78.0, 46.0]], [[58.0, 72.0], [8.0, 50.0]]),
    (&[[88.0, 12.0], [40.0, 36.0], [60.0, 62.0], [12.0, 90.0]], [[78.0, 76.0], [20.0, 22.0]]),
];
/// The one of them with a second stroke beside it.
const SLANTS: usize = 6;
pub(super) fn sign(b: &mut Pen, r: &mut Chance) {
    fn uneven(r: &mut Chance, line: &[P]) -> Vec<P> {
        line.iter().map(|[x, y]| [x + r.between(-7.0, 7.0), y + r.between(-7.0, 7.0)]).collect()
    }
    let which = r.whole(BENT.len());
    let (line, [free, less]) = BENT[which];
    b.line(&uneven(r, line));
    match r.pick(&["body", "body", "plate", "nail", "line", "line"]) {
        "body" => b.mark(r.pick(&BODY), free, r.between(1.2, 1.9)),
        "plate" => {
            let a = r.between(0.0, 360.0);
            let plate: Vec<P> = (0..4).map(|i| at(free, r.between(13.0, 22.0), a + f64::from(i) * 90.0)).collect();
            b.area(&plate);
        }
        "nail" => b.nail(at(free, 14.0, 200.0), 20.0, 34.0, 12.0),
        _ => {
            let a = r.between(0.0, 180.0);
            b.line(&[at(free, 19.0, a), at(free, 19.0, a + 180.0)]);
        }
    }
    if which == SLANTS {
        b.line(&uneven(r, &[[48.0, 90.0], [86.0, 48.0]]));
    }
    if r.under(0.6) {
        b.mark(r.pick(&SMALL), less, r.between(0.9, 1.2));
    }
}

/// A sign of strokes and a solid one: over it, under it, or beside.
pub(super) fn pairs(b: &mut Pen, r: &mut Chance) {
    let (line, solid) = (r.whole(17), r.whole(10));
    let kind = r.pick(&["over", "over", "under", "under", "beside"]);
    let (big, small, gap) = (r.between(30.0, 38.0), r.between(17.0, 27.0), r.between(8.0, 13.0));
    strokes(b, line, big, r);
    let c = if kind == "beside" {
        [50.0 + r.one() * (big * 1.25 + small + gap), 50.0 + r.between(-16.0, 16.0)]
    } else {
        [50.0 + r.pick(&[0.0, 0.0, -12.0, 12.0]), 50.0 + if kind == "over" { -1.0 } else { 1.0 } * (big * 0.8 + small + gap)]
    };
    full(b, solid, c, small, r);
    b.lean = Some(r.pick(&[0.0, 0.0, 0.0, 90.0, 14.0, -14.0]));
}
/// The signs of strokes, in the middle, `s` to each side.
fn strokes(b: &mut Pen, which: usize, s: f64, r: &mut Chance) {
    let p = |x: f64, y: f64| -> P { [50.0 + s * x, 50.0 + s * y] };
    match which {
        0 => b.line(&[p(-1.0, 0.6), p(0.0, -0.7), p(1.0, 0.6)]),
        1 => b.line(&[p(-1.0, -0.6), p(0.0, 0.7), p(1.0, -0.6)]),
        2 => b.arc(p(0.0, 0.5), s, 180.0, 360.0),
        3 => b.arc(p(0.0, -0.5), s, 180.0, 0.0),
        4 => b.line(&[p(-1.0, 0.7), p(-0.9, -0.6), p(0.9, -0.6), p(1.0, 0.7)]),
        5 => {
            b.line(&[p(-1.0, -0.9), C, p(1.0, -0.9)]);
            b.ended(&[C, p(0.0, 1.0)], 2);
        }
        6 => {
            b.line(&[p(-1.0, 0.9), C, p(1.0, 0.9)]);
            b.ended(&[C, p(0.0, -1.0)], 2);
        }
        7 => {
            let (left, right) = (r.between(-10.0, 10.0), r.between(-10.0, 10.0));
            b.line(&[[50.0 - s * 1.2, 50.0 + left], [50.0 + s * 1.2, 50.0 + right]]);
        }
        8 => {
            b.line(&[[50.0 - s * 1.2, 39.0], [50.0 + s * 1.2, 39.0]]);
            b.line(&[[50.0 - s * 0.7, 61.0], [50.0 + s * 0.7, 61.0]]);
        }
        9 => b.line(&[p(-1.3, 0.4), p(-0.45, -0.45), p(0.45, 0.45), p(1.3, -0.4)]),
        10 => b.line(&[p(-1.3, 0.4), p(-0.65, -0.5), p(0.0, 0.4), p(0.65, -0.5), p(1.3, 0.4)]),
        11 => {
            b.line(&[p(-1.0, -0.75), p(1.0, 0.75)]);
            b.line(&[p(1.0, -0.75), p(-1.0, 0.75)]);
        }
        12 => b.looped(&[p(0.0, -1.0), p(0.95, 0.0), p(0.0, 1.0), p(-0.95, 0.0)], b.w),
        13 => b.looped(&[p(-1.0, 0.7), p(0.0, -1.0), p(1.0, 0.7)], b.w),
        14 => b.line(&[p(-0.9, -0.9), p(-0.9, 0.7), p(1.0, 0.7)]),
        15 => {
            b.line(&[p(-1.0, -0.7), p(1.0, -0.7)]);
            b.ended(&[p(0.0, -0.7), p(0.0, 1.0)], 2);
        }
        _ => {
            let from = r.between(0.0, 120.0);
            [0.0, 120.0, 240.0].iter().for_each(|a| b.ended(&[C, at(C, s, from + a)], 2));
        }
    }
}
/// The solid ones, about a place, `s` to each side.
fn full(b: &mut Pen, which: usize, c: P, s: f64, r: &mut Chance) {
    let p = |x: f64, y: f64| -> P { [c[0] + s * x, c[1] + s * y] };
    match which {
        0 => b.disc(c, s * 0.8),
        1 => b.hoop(c, s * 0.75, b.w),
        2 => {
            b.hoop(c, s, b.w);
            b.disc(c, s * 0.32);
        }
        3 => b.crescent(c, s, r.pick(&[-90.0, 90.0, 0.0, 180.0]), 0.45),
        4 => b.half(p(0.0, 0.5), s * 1.1, true),
        5 => b.half(p(0.0, -0.5), s * 1.1, false),
        6 => b.area(&[p(-1.0, 0.7), p(0.0, -0.9), p(1.0, 0.7)]),
        7 => b.area(&[p(-1.0, -0.7), p(0.0, 0.9), p(1.0, -0.7)]),
        8 => b.area(&[p(0.0, -1.0), p(0.8, 0.0), p(0.0, 1.0), p(-0.8, 0.0)]),
        _ => {
            let (a, d) = (r.between(0.4, 0.8), r.between(0.5, 0.9));
            let (e, f) = (r.between(0.6, 1.2), r.between(0.5, 1.1));
            b.area(&[p(-1.0, -a), p(0.9, -d), p(e, 0.7), p(-f, 0.6)]);
        }
    }
}

/// P7J-989's, as the show has it: a leaning cone of slanted stripes, broad at its top.
pub(super) fn stripes(b: &mut Pen) {
    for i in 0..6 {
        let t = f64::from(i) / 5.0;
        let (y, h, x) = (8.0 + 84.0 * t, 34.0 - 25.0 * t, 46.0 + 10.0 * t);
        let rise = h * 0.14;
        b.area(&[[x - h, y - 4.9 + rise], [x + h, y - 4.9 - rise], [x + h * 0.93, y + 4.9 - rise], [x - h * 0.93, y + 4.9 + rise]]);
    }
    b.lean = Some(10.0);
}
