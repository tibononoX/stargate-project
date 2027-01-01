//! Figures of what makes a place special: its sky (a black hole, a star that beats, several suns, a giant it goes round, three moons, a sun that stands
//! still) and its land (crystals, a volcano, mushrooms, spires, floaters, a sea over it, a cave). Which world has one: `special`.
use super::figures::{BODY, SMALL};
use super::pen::{Mark, Pen, arc_at, at};
use super::{Chance, P};

const C: P = [50.0, 50.0];
const SIDES: [f64; 2] = [-1.0, 1.0];

pub(super) fn hole(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["swirl", "drawn in", "bent light"]);
    let way = r.one();
    if kind == "swirl" {
        let n = r.pick(&[3.0, 5.0]);
        let from = r.between(0.0, 120.0);
        let turn = r.between(70.0, 110.0);
        b.mark(r.pick(&[Mark::Disc, Mark::Ring]), C, 1.15);
        for i in 0..n as u32 {
            let a = from + f64::from(i) * 360.0 / n;
            b.curve_of(&[at(C, 24.0, a), at(C, 30.0, a + way * turn * 0.5), at(C, 46.0, a + way * turn)], 0, [7.0, 11.0]);
        }
    }
    if kind == "drawn in" {
        let low = r.between(84.0, 100.0);
        b.mark(r.pick(&[Mark::Disc, Mark::Disc, Mark::Gem]), [20.0, 24.0], 1.6);
        b.hoop([70.0, 64.0], r.between(11.0, 14.0), 8.5);
        b.curve_of(&[[36.0, 26.0], [68.0, 24.0], [98.0, 42.0], [104.0, 72.0], [84.0, low], [52.0, low - 4.0]], 0, [13.0, 8.0]);
        b.lean = Some(r.pick(&[0.0, 90.0, 180.0, 45.0]));
    }
    if kind == "bent light" {
        b.hoop(C, 15.0, 9.0);
        for s in SIDES {
            b.area(&[[50.0 + s * 27.0, 41.0], [50.0 + s * 27.0, 59.0], [50.0 + s * 66.0, 50.0]]);
            b.arc_of(C, 33.0, [s * 90.0 - 48.0, s * 90.0 + 48.0], 0, 8.5);
        }
        b.lean = Some(r.pick(&[0.0, 20.0, -20.0, 35.0, -35.0]));
    }
}

pub(super) fn beating(b: &mut Pen, r: &mut Chance) {
    let beam = r.pick(&["wedge", "wedge", "lines", "nail"]);
    let beside = r.pick(&["none", "arcs", "dots", "arcs"]);
    b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Gem]), C, 1.15);
    for s in SIDES {
        if beam == "wedge" {
            let wide = r.between(13.0, 19.0);
            b.area(&[[45.0, 50.0 + s * 20.0], [55.0, 50.0 + s * 20.0], [50.0 + wide, 50.0 + s * 54.0], [50.0 - wide, 50.0 + s * 54.0]]);
        }
        if beam == "lines" {
            b.line_of(&[[41.0, 50.0 + s * 21.0], [32.0, 50.0 + s * 52.0]], 2, 8.0);
            b.line_of(&[[59.0, 50.0 + s * 21.0], [68.0, 50.0 + s * 52.0]], 2, 8.0);
        }
        if beam == "nail" {
            b.nail([50.0, 50.0 + s * 54.0], -90.0 * s, 33.0, 13.0);
        }
        if beside == "arcs" {
            b.arc_of(C, 30.0, [90.0 - s * 90.0 - 38.0, 90.0 - s * 90.0 + 38.0], 0, 8.0);
        }
        if beside == "dots" {
            b.disc([50.0 + s * 30.0, 50.0], 7.0);
        }
    }
    b.lean = Some(r.between(-80.0, 80.0));
}

/// Two suns, the one larger and higher or lower than the other, or they are a face.
pub(super) fn suns(b: &mut Pen, r: &mut Chance) {
    two(b, r);
}
pub(super) fn three_suns(b: &mut Pen, r: &mut Chance) {
    let x = two(b, r);
    b.disc([x, r.between(-4.0, 6.0)], 7.0);
}
fn two(b: &mut Pen, r: &mut Chance) -> f64 {
    let ground = r.pick(&["flat", "heavy", "peak", "bound", "joined", "rayed"]);
    let side = r.one();
    let big = r.between(13.0, 18.0);
    let small = r.between(7.5, 9.5);
    let up = r.between(0.0, 24.0);
    let full = r.under(0.6);
    let ends = r.pick(&[0, 2]);
    let mut one = [50.0 - side * 20.0, 62.0 - big];
    let mut other = [50.0 + side * 23.0, 60.0 - small - up];
    if ground == "flat" {
        b.line(&[[2.0, 76.0], [98.0, 76.0]]);
    }
    if ground == "heavy" {
        b.area(&[[2.0, 70.0], [98.0, 70.0], [82.0, 88.0], [18.0, 88.0]]);
    }
    if ground == "peak" {
        b.area(&[[22.0, 96.0], [50.0, 48.0], [78.0, 96.0]]);
        one = [50.0 - side * 30.0, 34.0];
        other = [50.0 + side * 28.0, 26.0 + up];
    }
    if ground == "bound" {
        let from = r.between(0.0, 360.0);
        b.arc(C, 46.0, from, from + r.between(200.0, 290.0));
        one = [50.0 - side * 12.0, 52.0];
        other = [50.0 + side * 20.0, 38.0 + up];
    }
    if ground == "joined" {
        one = [50.0 - side * 22.0, 62.0];
        other = [50.0 + side * 32.0, 22.0 + up * 0.5];
        b.line_of(&[one, other], 0, 8.0);
    }
    if ground == "rayed" {
        one = [50.0 - side * 14.0, 58.0];
        other = [50.0 + side * 36.0, 18.0 + up * 0.5];
        let n = r.pick(&[3.0, 4.0, 5.0]);
        let (from, long) = (r.between(-60.0, 10.0), r.between(20.0, 34.0));
        for i in 0..n as u32 {
            let a = 90.0 + side * (from + 180.0 / n * f64::from(i));
            b.ended(&[at(one, big + 11.0, a), at(one, big + 11.0 + long, a)], ends);
        }
    }
    if full {
        b.disc(one, big);
    } else {
        b.hoop(one, big - 3.0, b.w);
    }
    b.disc(other, small);
    50.0 + side * 4.0
}

pub(super) fn giant(b: &mut Pen, r: &mut Chance) {
    let big = r.between(35.0, 41.0);
    let kind = r.pick(&["even", "belts", "belts", "low", "spot"]);
    if kind == "spot" {
        b.holed(C, big, at(C, big * 0.38, r.between(20.0, 160.0)), r.between(9.0, 13.0));
    }
    if kind == "even" {
        b.band(C, big, -big, -5.0);
        b.band(C, big, 5.0, big);
    }
    if kind == "low" {
        let cut = big * r.between(0.2, 0.45);
        b.band(C, big, -big, cut);
        b.band(C, big, cut + 10.0, big);
    }
    if kind == "belts" {
        let high = big * r.between(0.05, 0.3);
        let low = high + r.between(0.0, 8.0);
        b.band(C, big, -big, -high - 9.0);
        b.band(C, big, -high, low);
        b.band(C, big, low + 9.0, big);
    }
    its_moons(b, r, big + 16.0);
    b.lean = Some(r.between(-40.0, 40.0));
}
pub(super) fn ringed_giant(b: &mut Pen, r: &mut Chance) {
    let big = r.between(24.0, 31.0);
    let out = r.between(16.0, 30.0);
    let kind = r.pick(&["across", "across", "across", "behind", "round", "low", "low", "low"]);
    let ends = r.pick(&[0, 3]);
    if kind == "across" {
        b.half([50.0, 37.0], big, true);
        b.half([50.0, 63.0], big, false);
        b.line_of(&[[50.0 - big - out, 50.0], [50.0 + big + out, 50.0]], ends, 8.0);
    }
    if kind == "low" {
        let cut = big * r.between(0.1, 0.3);
        b.band(C, big, -big, cut - 13.0);
        b.band(C, big, cut + 13.0, big);
        b.line_of(&[[50.0 - big - out, 50.0 + cut], [50.0 + big + out, 50.0 + cut]], ends, 8.0);
    }
    if kind == "behind" {
        b.disc(C, big);
        for s in SIDES {
            b.area(&[[50.0 + s * (big + 9.0), 41.0], [50.0 + s * (big + 13.0 + out), 50.0], [50.0 + s * (big + 9.0), 59.0]]);
        }
    }
    if kind == "round" {
        b.disc(C, big * 0.72);
        let from = r.between(0.0, 360.0);
        b.arc(C, big + 11.0, from, from + r.between(150.0, 290.0));
    }
    its_moons(b, r, big + 27.0);
    b.lean = Some(r.between(12.0, 40.0) * r.one());
}
/// The world itself beside its giant, and now and then another.
fn its_moons(b: &mut Pen, r: &mut Chance, far: f64) {
    let a = r.between(38.0, 80.0) * r.one() + r.pick(&[0.0, 180.0]);
    b.mark(r.pick(&[Mark::Disc, Mark::Disc, Mark::Ring, Mark::Moon, Mark::Gem]), at(C, far, a), r.between(0.8, 1.4));
    if r.under(0.35) {
        b.disc(at(C, far, a + 180.0), 6.5);
    }
}

pub(super) fn moons(b: &mut Pen, r: &mut Chance) {
    let kind = r.pick(&["row", "row", "row", "round", "growing", "growing", "growing", "held", "held", "held"]);
    let way = r.pick(&[-90.0, 0.0, 45.0, 180.0]);
    if kind == "row" {
        let bent = r.between(-26.0, 26.0);
        let least = r.whole(3);
        for i in 0..3 {
            let x = f64::from(i) * 42.0 + 8.0;
            let big = if i as usize == least { r.between(0.8, 1.0) } else { r.between(1.1, 1.9) };
            b.mark(r.pick(&[Mark::Disc, Mark::Disc, Mark::Ring, Mark::Half, Mark::Moon]), [x, 50.0 + if i == 1 { bent } else { 0.0 }], big);
        }
        if r.under(0.5) {
            b.line(&[[-6.0, 92.0], [106.0, 92.0]]);
        } else {
            b.lean = Some(r.between(-90.0, 90.0));
        }
    }
    if kind == "round" {
        for i in 0..3 {
            let a = r.between(-102.0, -78.0) + f64::from(i) * 120.0;
            b.mark(r.pick(&[Mark::Disc, Mark::Disc, Mark::Ring, Mark::Half]), at(C, 36.0, a), r.between(1.0, 2.0));
        }
        b.mark(r.pick(&SMALL), C, 0.8);
    }
    if kind == "growing" {
        b.crescent([42.0, 56.0], 37.0, way, r.between(0.36, 0.48));
        b.disc([84.0, 12.0], 9.0);
        b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Disc]), [r.pick(&[2.0, 60.0]), 4.0], 0.8);
    }
    if kind == "held" {
        b.crescent(C, 38.0, -90.0, r.between(0.35, 0.5));
        b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Gem]), [50.0, 48.0], r.between(0.9, 1.3));
        b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Half]), [50.0 + r.between(-34.0, 34.0), r.between(-4.0, 14.0)], r.between(0.8, 1.1));
        b.lean = Some(r.between(-90.0, 90.0));
    }
}

/// Half in the light for ever, half in the dark.
pub(super) fn halved(b: &mut Pen, r: &mut Chance) {
    let big = r.between(30.0, 36.0);
    let light = r.pick(&["sun", "rays", "wedges", "bar"]);
    let dark = r.pick(&["rim", "rim", "stripes", "small"]);
    b.area(&arc_at([44.0, 50.0], big, 90.0, 270.0, 16));
    if dark == "rim" {
        b.arc_of([54.0, 50.0], big - 4.0, [-90.0, 90.0], r.pick(&[0, 3]), 8.5);
    }
    if dark == "stripes" {
        b.line_of(&[[58.0, 50.0 - big * 0.85], [58.0, 50.0 + big * 0.85]], 0, 8.0);
        b.line_of(&[[75.0, 50.0 - big * 0.5], [75.0, 50.0 + big * 0.5]], 0, 8.0);
    }
    if dark == "small" {
        b.area(&arc_at([56.0, 50.0], big * 0.62, -90.0, 90.0, 12));
    }
    if light == "bar" {
        b.line(&[[28.0 - big, 50.0 - big * 0.7], [28.0 - big, 50.0 + big * 0.7]]);
    }
    if light == "sun" {
        b.mark(r.pick(&[Mark::Disc, Mark::Ring, Mark::Gem]), [26.0 - big, 50.0 + r.between(-22.0, 22.0)], r.between(0.8, 1.5));
    }
    for a in [145.0, 180.0, 215.0] {
        if light == "rays" {
            b.ray([44.0, 50.0], big + 8.0, big + 25.0, a);
        }
        if light == "wedges" {
            b.tri(at([44.0, 50.0], big + 16.0, a), 8.5, a + 180.0);
        }
    }
    b.lean = Some(r.between(-90.0, 90.0));
}

pub(super) fn crystals(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[3.0, 3.0, 4.0]);
    let fan = r.between(9.0, 17.0);
    let highest = r.pick(&[0.0, 1.0, 1.0, 2.0]);
    let wide = r.between(7.5, 10.0);
    for i in 0..n as u32 {
        let k = f64::from(i) - (n - 1.0) / 2.0;
        let a = -90.0 + k * fan;
        let foot = [50.0 + k * 27.0, 92.0];
        let long = if f64::from(i) == highest { r.between(80.0, 92.0) } else { r.between(38.0, 62.0) };
        let neck = at(foot, long - 15.0, a);
        b.area(&[at(foot, wide, a - 90.0), at(neck, wide, a - 90.0), at(foot, long, a), at(neck, wide, a + 90.0), at(foot, wide, a + 90.0)]);
    }
    if r.under(0.4) {
        b.line(&[[2.0, 110.0], [98.0, 110.0]]);
    } else if r.under(0.4) {
        b.companion(r);
    }
}

pub(super) fn volcano(b: &mut Pen, r: &mut Chance) {
    let out = r.pick(&["lines", "stones", "plume", "river"]);
    let foot = r.between(38.0, 48.0);
    if out == "river" {
        b.area(&[[44.0 - foot, 96.0], [20.0, 46.0], [36.0, 46.0], [34.0, 96.0]]);
        b.area(&[[56.0 + foot, 96.0], [80.0, 46.0], [64.0, 46.0], [66.0, 96.0]]);
        b.line_of(&[[50.0, 14.0], [50.0, 96.0]], 1, 9.0);
    } else {
        b.area(&[[50.0 - foot, 92.0], [34.0, 50.0], [50.0, 60.0], [66.0, 50.0], [50.0 + foot, 92.0]]);
    }
    if out == "lines" {
        b.line(&[[50.0, 40.0], [50.0, 0.0]]);
        b.line(&[[30.0, 38.0], [10.0, 12.0]]);
        b.line(&[[70.0, 38.0], [90.0, 12.0]]);
    }
    if out == "stones" {
        b.mark(r.pick(&SMALL), [50.0, 32.0], 1.15);
        b.disc([24.0, 24.0], 7.5);
        b.disc([77.0, 20.0], 7.5);
        b.disc([50.0, 6.0], 7.0);
    }
    if out == "plume" {
        let s = r.one();
        let (wave, top) = (r.between(4.0, 16.0), r.between(-8.0, 14.0));
        b.curve_of(&[[50.0, 44.0], [50.0 - s * wave, 28.0], [50.0 + s * wave, top + 4.0], [50.0 + s * r.between(24.0, 48.0), top]], r.pick(&[0, 2]), [8.0, 12.0]);
        if r.under(0.5) {
            b.mark(r.pick(&SMALL), [50.0 - s * r.between(24.0, 34.0), r.between(8.0, 30.0)], r.between(0.8, 1.2));
        }
    }
}

pub(super) fn mushrooms(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&["two", "two", "three", "one"]);
    let side = r.one();
    if n == "one" {
        mushroom(b, [50.0, 44.0], 40.0, 98.0);
        b.disc([24.0, 72.0], 7.0);
        b.disc([78.0, 64.0], 7.0);
    }
    if n == "two" {
        mushroom(b, [50.0 - side * 18.0, 38.0], 31.0, 98.0);
        mushroom(b, [50.0 + side * 32.0, 70.0], 18.0, 98.0);
    }
    if n == "three" {
        mushroom(b, [50.0, 32.0], 27.0, 98.0);
        mushroom(b, [14.0, 66.0], 17.0, 98.0);
        mushroom(b, [86.0, 66.0], 17.0, 98.0);
    }
    if r.under(0.3) {
        b.mark(r.pick(&SMALL), [50.0 + side * 34.0, 14.0], 1.0);
    }
}
fn mushroom(b: &mut Pen, [x, y]: P, wide: f64, foot: f64) {
    let mut cap = arc_at([x, y], wide, 190.0, 350.0, 12);
    cap.push([x + wide * 0.4, y + 2.0]);
    cap.push([x - wide * 0.4, y + 2.0]);
    b.area(&cap);
    b.area(&[[x - 6.0, y - 4.0], [x + 6.0, y - 4.0], [x + 9.0, foot], [x - 9.0, foot]]);
}

pub(super) fn spires(b: &mut Pen, r: &mut Chance) {
    let n = r.pick(&[2.0, 3.0, 3.0]);
    let highest = r.pick(&[0.0, 1.0]);
    for i in 0..n as u32 {
        let x = 50.0 + (f64::from(i) - (n - 1.0) / 2.0) * 34.0;
        let top = if f64::from(i) == highest { 0.0 } else { r.between(34.0, 58.0) };
        let bent = r.between(-11.0, 11.0);
        b.put(vec![[x, 96.0], [x + bent * 0.3, 96.0 - (96.0 - top) * 0.5], [x + bent, top]], 0, [22.0, 8.0]);
    }
    if r.under(0.5) {
        b.mark(r.pick(&BODY), [50.0 + r.one() * 30.0, 8.0], 1.1);
    }
    if r.under(0.4) {
        b.line(&[[0.0, 112.0], [100.0, 112.0]]);
    }
}

pub(super) fn floaters(b: &mut Pen, r: &mut Chance) {
    let big = r.between(23.0, 30.0);
    let n = r.pick(&[2.0, 3.0]);
    let wave = r.one() * r.between(3.0, 7.0);
    let apart = (2.0 * big - 10.0) / (n - 1.0);
    b.half([40.0, 34.0], big, true);
    for i in 0..n as u32 {
        let k = f64::from(i) - (n - 1.0) / 2.0;
        let x = 40.0 + k * apart;
        let long = 92.0 - r.between(0.0, 18.0);
        b.curve_of(&[[x, 45.0], [x + wave, 60.0], [x - wave * 0.5, 75.0], [x + wave * 0.6, long]], 0, [8.5, 8.0]);
    }
    if r.under(0.6) {
        b.half([88.0, 24.0], 13.0, true);
        b.line_of(&[[88.0, 34.0], [88.0 + wave * 0.5, 56.0]], 0, 8.5);
    } else {
        b.mark(r.pick(&BODY), [86.0, 14.0], 1.0);
    }
}

/// A wavy line from side to side, `high` up and down.
pub(super) fn wavy(y: f64, high: f64) -> Vec<P> {
    vec![[2.0, y + high], [18.0, y - high], [34.0, y + high], [50.0, y - high], [66.0, y + high], [82.0, y - high], [98.0, y + high]]
}
pub(super) fn under_the_sea(b: &mut Pen, r: &mut Chance) {
    let below = r.pick(&["gate", "fish", "body", "peaks"]);
    b.curve(&wavy(8.0, 5.0));
    b.curve(&wavy(31.0, 5.0));
    if below == "gate" {
        b.arc([50.0, 78.0], 24.0, -215.0, 35.0);
    }
    if below == "fish" {
        fish(b, [50.0, 74.0], r.one());
    }
    if below == "body" {
        b.mark(r.pick(&[Mark::Ring, Mark::Gem, Mark::DotRing, Mark::Moon]), [50.0, 76.0], 1.5);
    }
    if below == "peaks" {
        b.area(&[[6.0, 100.0], [30.0, 58.0], [52.0, 100.0]]);
        b.area(&[[62.0, 100.0], [78.0, 72.0], [96.0, 100.0]]);
    }
}
/// A fish, its tail a piece of its own, that swims that way.
pub(super) fn fish(b: &mut Pen, [x, y]: P, way: f64) {
    b.area(&[[x + way * 32.0, y], [x + way * 12.0, y - 15.0], [x - way * 12.0, y - 10.0], [x - way * 20.0, y], [x - way * 12.0, y + 10.0], [x + way * 12.0, y + 15.0]]);
    b.area(&[[x - way * 27.0, y], [x - way * 44.0, y - 15.0], [x - way * 44.0, y + 15.0]]);
}

pub(super) fn cave(b: &mut Pen, r: &mut Chance) {
    let inside = r.pick(&["teeth", "teeth", "body", "person"]);
    vault(b);
    if inside == "teeth" {
        b.area(&[[40.0, 24.0], [60.0, 24.0], [50.0, r.between(54.0, 66.0)]]);
        b.tri([50.0, 84.0], 12.0, -90.0);
    }
    if inside == "body" {
        b.mark(r.pick(&BODY), [50.0, 66.0], 1.35);
    }
    if inside == "person" {
        b.disc([50.0, 54.0], 7.5);
        b.area(&[[44.0, 67.0], [56.0, 67.0], [62.0, 92.0], [38.0, 92.0]]);
    }
}
/// The stone over a cave: a heavy arch, rough outside.
pub(super) fn vault(b: &mut Pen) {
    let mut line = vec![[2.0, 92.0], [6.0, 50.0], [22.0, 18.0], [48.0, 4.0], [76.0, 14.0], [94.0, 46.0], [98.0, 92.0], [82.0, 92.0]];
    line.extend(arc_at([50.0, 58.0], 31.0, 0.0, -180.0, 14));
    line.push([18.0, 92.0]);
    b.area(&line);
}
