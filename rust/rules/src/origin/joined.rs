//! Points of origin in the ring's own manner: a few stars joined up by bent lines, a wedge at an end or apart, as its 38 signs are, and like none of them.
//! (The other half of those are drawn in `stars`.)
use super::pen::{Pen, at};
use super::{Chance, P};

pub(super) fn joined(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["hook", "bent", "bent", "bent", "crossed", "crossed", "crossed", "teeth", "teeth", "teeth", "open", "two", "tail", "tail", "tail", "crook", "crook"]);
    let s = r.one();
    if kind == "hook" {
        // An arc that ends in a wedge, its point to it (the other way it would be an arrow), and another apart.
        let from = r.between(-50.0, 10.0);
        let to = from + r.between(150.0, 215.0);
        let big = r.between(28.0, 38.0);
        b.arc_of([50.0, 50.0], big, [from, to], 1, 9.5);
        b.tri(at([50.0, 50.0], big, to + 14.0), r.between(14.0, 19.0), to - 76.0);
        if r.under(0.6) {
            b.tri(at([50.0, 50.0], r.between(44.0, 54.0), to + r.between(50.0, 75.0)), r.between(11.0, 15.0), r.between(0.0, 360.0));
        }
        b.lean = Some(r.between(-180.0, 180.0));
    }
    if kind == "bent" {
        // A line from star to star, its one end a solid thing.
        let n = r.pick(&[3.0, 4.0]);
        let a = r.between(0.0, 360.0);
        let way = walk(r, n as usize, s, a);
        b.line(&way);
        let (first, next) = (way[0], way[1]);
        let turn = r.between(-35.0, 35.0);
        if r.under(0.55) {
            // (The line goes off from the first at `a`: the wedge's point is that way.)
            b.tri([first[0] + (first[0] - next[0]) * 0.2, first[1] + (first[1] - next[1]) * 0.2], r.between(15.0, 20.0), a + turn * 0.4);
        } else {
            let mid = way[1];
            b.tri([mid[0] + 24.0 * s, mid[1] + r.between(-14.0, 14.0)], r.between(10.0, 14.0), turn);
        }
    }
    if kind == "crossed" {
        // A long line, and a short one that comes to it.
        let x = r.between(28.0, 72.0);
        let long = r.between(26.0, 46.0);
        let lean = r.between(-24.0, 24.0);
        b.line(&[[4.0, 50.0], [x, 50.0 + r.between(-7.0, 7.0)], [96.0, 50.0 + r.between(-16.0, 16.0)]]);
        b.ended(&[[x, 50.0], [x + lean, 50.0 - long]], 2);
        if r.under(0.6) {
            b.ended(&[[x + lean * 0.6, 50.0 - long * 0.6], [x + lean * 0.6 + s * 28.0, 50.0 - long * 0.9]], 2);
        } else {
            b.tri([x - s * 24.0, 50.0 + r.between(20.0, 28.0)], r.between(11.0, 15.0), r.between(0.0, 360.0));
        }
    }
    if kind == "teeth" {
        // A ragged line.
        let mut y = r.between(40.0, 64.0);
        let n = r.pick(&[4.0, 5.0]);
        let mut line = vec![[2.0, y]];
        for i in 1..=n as usize {
            let up = if i % 2 == 0 { 1.0 } else { -1.0 };
            y += up * s * r.between(12.0, 34.0);
            line.push([2.0 + 96.0 / n * i as f64, y]);
        }
        b.line(&line);
        b.lean = Some(r.between(-50.0, 50.0));
    }
    if kind == "open" {
        // A box that one side is missing of, and what is by it.
        let (wide, tall) = (r.between(24.0, 40.0), r.between(26.0, 42.0));
        let out = r.between(-12.0, 14.0);
        b.line(&[
            [50.0 - wide - out, 50.0 - tall],
            [50.0 - wide, 50.0 + tall],
            [50.0 + wide, 50.0 + tall + r.between(-8.0, 8.0)],
            [50.0 + wide + out, 50.0 - tall * r.between(-0.2, 1.0)],
        ]);
        if r.under(0.5) {
            b.tri([50.0 + r.between(-6.0, 6.0), 50.0 - r.between(0.0, 20.0)], r.between(12.0, 17.0), r.between(0.0, 360.0));
        }
        b.lean = Some(r.between(-90.0, 90.0));
    }
    others(b, r, kind, s);
}
/// Two lines, a solid piece that trails one, a staff.
fn others(b: &mut Pen, r: &mut Chance, kind: &str, s: f64) {
    if kind == "two" {
        // Two lines side by side, no more alike than two stars' ways are.
        let far = r.between(24.0, 34.0);
        let (one, other) = (r.between(-14.0, 14.0), r.between(-14.0, 14.0));
        b.line(&[[50.0 - far, 6.0], [50.0 - far + one, 44.0], [50.0 - far + one * 0.3, 94.0]]);
        b.line(&[[50.0 + far * 0.6, r.between(6.0, 36.0)], [50.0 + far * 0.6 + other, 62.0], [50.0 + far, r.between(80.0, 94.0)]]);
        if r.under(0.5) {
            b.tri([50.0 + s * (far + 24.0), r.between(24.0, 76.0)], r.between(11.0, 15.0), r.between(0.0, 360.0));
        }
        b.lean = Some(r.between(-90.0, 90.0));
    }
    if kind == "tail" {
        // A solid piece that trails a line.
        let n = r.pick(&[3.0, 4.0, 5.0]);
        let from = r.between(0.0, 90.0);
        let body: Vec<P> = (0..n as u32).map(|i| at([26.0, 34.0], r.between(15.0, 25.0), from + 360.0 / n * f64::from(i))).collect();
        b.area(&body);
        b.ended(&[[26.0, 34.0], [58.0, 52.0 + r.between(-16.0, 16.0)], [r.between(56.0, 92.0), 96.0]], 2);
        if r.under(0.45) {
            b.ended(&[[26.0, 34.0], [r.between(58.0, 80.0), r.between(2.0, 20.0)]], 2);
        }
    }
    if kind == "crook" {
        // A staff whose head bends over.
        let over = r.between(26.0, 42.0);
        b.line(&[[50.0 - s * 10.0, 98.0], [50.0, 24.0], [50.0 + s * over * 0.6, 6.0], [50.0 + s * over, 24.0], [50.0 + s * over * r.between(0.5, 1.0), 42.0]]);
        if r.under(0.6) {
            b.ended(&[[48.0, 56.0], [50.0 - s * 28.0, r.between(44.0, 74.0)]], 2);
        }
        b.lean = Some(r.between(-60.0, 60.0));
    }
}
/// So many steps from star to star, the first that way, turning one way and the other.
fn walk(r: &mut Chance, n: usize, s: f64, first: f64) -> Vec<P> {
    let mut a = first;
    let mut way = vec![[50.0, 50.0]];
    for i in 0..n {
        let from = way[i];
        way.push(at(from, r.between(26.0, 48.0), a));
        a += s * r.between(35.0, 85.0) * if r.under(0.45) { -1.0 } else { 1.0 };
    }
    way
}
