//! The common kind of point of origin: strokes as of stars joined up. Its lines first (`kinds`), then set in its square, then as thick as each star has
//! it (so many corners a piece).
use super::kinds::{Stroke, lines_of};
use super::stroke::{Flare, Piece, far, gap, least, most, on, pieces, stroke_of, way_of};
use super::{Chance, OriginShape, P, ROUND};

/// So many of each in a hundred, as the ring has them, more or less.
const MANY: [(&str, f64); 12] = [
    ("path", 20.0),
    ("branch", 15.0),
    ("loop", 10.0),
    ("arc", 8.0),
    ("wedge", 8.0),
    ("broken", 11.0),
    ("ring", 7.0),
    ("twin", 7.0),
    ("bone", 14.0),
    ("body", 5.0),
    ("wedges", 3.0),
    ("glass", 3.0),
];

/// A stroke out of a solid piece starts well inside it, or it would touch it by a corner alone.
fn rooted(lines: &mut [Stroke], kind: &str) {
    let solids: Vec<Vec<P>> = lines.iter().filter(|l| l.full).map(|l| l.path.clone()).collect();
    for l in lines.iter_mut().filter(|l| !l.full) {
        let q = l.path[0];
        let Some(body) = solids.iter().find(|full| full.iter().any(|p| far(*p, q) < 1e-6) || (kind == "wedge" && q[0] == 0.0 && q[1] == 0.0)) else { continue };
        let (cx, cy) = (body.iter().fold(0.0, |t, p| t + p[0]) / body.len() as f64, body.iter().fold(0.0, |t, p| t + p[1]) / body.len() as f64);
        l.path[0] = [q[0] + (cx - q[0]) * 0.45, q[1] + (cy - q[1]) * 0.45];
    }
}
/// Set in its square, as large as it goes; false: too long and thin a thing.
fn set(lines: &mut [Stroke], kind: &str) -> bool {
    let [x0, y0, x1, y1] = super::stroke::box_of(lines.iter().map(|l| l.path.as_slice()));
    if !["arc", "twin", "wedges"].contains(&kind) && least(x1 - x0, y1 - y0) < 0.3 * most(x1 - x0, y1 - y0) {
        return false;
    }
    let k = least(if kind == "wedges" { 1.1 } else { 9.0 }, 80.0 / most(x1 - x0, y1 - y0));
    for p in lines.iter_mut().flat_map(|l| &mut l.path) {
        *p = [50.0 + (p[0] - (x0 + x1) / 2.0) * k, 50.0 + (p[1] - (y0 + y1) / 2.0) * k];
    }
    true
}
/// Whether two pieces meet, and how sharply: the angle between them, radians; none, they do not.
fn meet(a: Piece, b: Piece) -> Option<f64> {
    for [p, c] in [a, [a[1], a[0]]] {
        for [q, d] in [b, [b[1], b[0]]] {
            if far(p, q) < 1e-6 {
                let w = (way_of(p, c) - way_of(p, d)).abs() % ROUND;
                return Some(least(w, ROUND - w));
            }
        }
    }
    None
}
/// Whether a piece is too near another it does not touch, or too short, or a bend too sharp: blots.
fn blots(lines: &[Stroke], kind: &str) -> bool {
    // (How near two of its pieces may come, and how short one may be.)
    let (near, short) = match kind {
        "twin" => (13.0, 12.0),
        "bone" => (11.0, 8.0),
        "ring" => (13.0, 7.0),
        "broken" => (8.0, 9.0),
        _ => (17.0, 16.0),
    };
    let bits: Vec<Piece> = lines.iter().filter(|l| !l.full && kind != "arc").flat_map(|l| pieces(&l.path, l.closed)).collect();
    let touches = |a: Piece, b: Piece| meet(a, b).map_or_else(|| gap(a, b) < near, |w| w < 0.78);
    bits.iter().enumerate().any(|(i, a)| far(a[0], a[1]) < short || bits[..i].iter().any(|b| touches(*a, *b)))
}
/// As thick as it is at each star, uneven; its ends flared, some cut aslant.
fn thick(lines: &[Stroke], kind: &str, r: &mut Chance) -> Vec<OriginShape> {
    let by = match kind {
        "twin" => 0.85,
        "bone" => 0.75,
        "ring" | "broken" => 0.9,
        _ => 1.0,
    };
    let thick = r.between(9.0, 12.0) * by;
    let mut shapes = Vec::new();
    for l in lines {
        if l.full {
            shapes.push((l.path.clone(), None));
            continue;
        }
        let n = l.path.len();
        let (first, last) = (thick * r.between(0.75, 1.3), thick * r.between(0.75, 1.3));
        // (A curve from one thickness to another, smoothly; else each star its own.)
        let wide: Vec<f64> = (0..n).map(|i| if kind == "arc" { first + ((last - first) * i as f64) / (n as f64 - 1.0) } else { thick * r.between(0.78, 1.3) }).collect();
        let mut end = |w: f64| {
            let big = if r.under(0.8) { most(w / 2.0, r.between(8.0, 10.5)) } else { w / 2.0 };
            Flare { back: 9.0, out: 3.0, big, lean: r.between(-3.5, 3.5) }
        };
        let head = (l.ends & 1 != 0).then(|| end(wide[0]));
        let tail = (l.ends & 2 != 0).then(|| end(wide[n - 1]));
        shapes.push(stroke_of(&l.path, &wide, l.closed, head, tail));
    }
    shapes
}
/// Whether a place is in an area.
fn holds(area: &[P], x: f64, y: f64) -> bool {
    let (n, mut inside) = (area.len(), false);
    for (i, a) in area.iter().enumerate() {
        let b = area[(i + n - 1) % n];
        if (a[1] > y) != (b[1] > y) && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}
fn within(shapes: &[OriginShape], x: f64, y: f64) -> bool {
    shapes.iter().any(|(at, hole)| holds(at, x, y) && !hole.as_ref().is_some_and(|h| holds(h, x, y)))
}
/// A small wedge apart, where there is room.
fn apart(shapes: &mut Vec<OriginShape>, r: &mut Chance) {
    let sides: Vec<Piece> = shapes.iter().flat_map(|(at, hole)| pieces(at, true).into_iter().chain(hole.iter().flat_map(|h| pieces(h, true)))).collect();
    for _ in 0..30 {
        let p = [r.between(12.0, 88.0), r.between(12.0, 88.0)];
        let d = sides.iter().fold(f64::INFINITY, |d, b| least(d, gap([p, p], *b)));
        if d < 15.0 || d > 24.0 || within(shapes, p[0], p[1]) {
            continue;
        }
        let w = r.between(0.0, ROUND);
        let mut wedge = Vec::with_capacity(3);
        for i in 0..3 {
            let way = w + f64::from(i) * 2.094 + r.between(-0.25, 0.25);
            wedge.push(on(p, way, r.between(8.0, 11.0)));
        }
        shapes.push((wedge, None));
        break;
    }
}

/// The common kind's shapes; none: no draw of sixty would do.
pub(super) fn stars_of(r: &mut Chance) -> Option<Vec<OriginShape>> {
    let mut u = r.share() * MANY.iter().fold(0.0, |a, b| a + b.1);
    let pick = |(name, many): &(&'static str, f64)| {
        u -= many;
        (u < 0.0).then_some(*name)
    };
    let kind = MANY.iter().find_map(pick).unwrap_or("path");
    for _ in 0..60 {
        let way = r.between(0.0, ROUND);
        let mut lines = lines_of(kind, r, way);
        rooted(&mut lines, kind);
        if !set(&mut lines, kind) || blots(&lines, kind) {
            continue;
        }
        let mut shapes = thick(&lines, kind, r);
        // One in six: a small wedge apart, where there is room.
        if r.under(1.0 / 6.0) && !["wedges", "broken", "bone"].contains(&kind) {
            apart(&mut shapes, r);
        }
        return Some(shapes);
    }
    None
}
