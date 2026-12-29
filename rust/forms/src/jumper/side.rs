//! The puddle jumper's side as a surface (today's `ships/side.ts`): so far along it from the roof's rear end, so far round it from the floor's
//! middle, so far off it (m). What stands on it or is cut in it at a slant (`tilted`): a face of its own, with walls between the two where they part
//! (`standing`, `cut_in`). In the hull's own frame, its port side (+x). Sums in today's order, to the bit.
use super::cells::cells;
use super::laid::Worn;
use super::mesh::{CELLS, Corner, How, Mesh, WALL, add, colour, cross, dot, mat, mul, sub, unit, with_holes};
use super::relief::{Surface, along, area2, inset, least, most, triangles};
use super::shape::{Round, SKIRT, Shape, ends, half_at};
use super::{P2, V3};
use base::sums::length;
use std::rc::Rc;

/// Its side alone, as `section`'s corners: from the foot of what runs on under its floor's edge up to the middle of its roof.
pub fn flank_of(s: &Shape, half: &[Round]) -> Vec<Round> {
    let keel = half.iter().enumerate().fold(0, |k, (i, c)| if c.p[1] == 0.0 { i } else { k });
    let mut under = Vec::new();
    let mut last = half[keel];
    for k in 1..=4 {
        let y = (-SKIRT * f64::from(k)) / 4.0;
        let p = [half_at(y, s), y];
        let n = unit([1.0, -(half_at(y + 1e-4, s) - half_at(y - 1e-4, s)) / 2e-4, 0.0]);
        last = Round { p, n: [n[0], n[1]], s: last.s - length([p[0] - last.p[0], p[1] - last.p[1]]) };
        under.push(last);
    }
    under.reverse();
    under.extend(&half[keel..]);
    under
}

/// A place so far round it: across, up, the way out of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rounded {
    pub x: f64,
    pub y: f64,
    pub n: V3,
}
pub fn round_at(flank: &[Round], r: f64) -> Rounded {
    let mut k = 1;
    while k < flank.len() - 1 && flank[k].s < r {
        k += 1;
    }
    let (a, b) = (flank[k - 1], flank[k]);
    let gap = b.s - a.s;
    let t = most([0.0, least([1.0, (r - a.s) / if gap == 0.0 { 1.0 } else { gap }])]);
    let n = unit([a.n[0] + (b.n[0] - a.n[0]) * t, a.n[1] + (b.n[1] - a.n[1]) * t, 0.0]);
    Rounded { x: a.p[0] + (b.p[0] - a.p[0]) * t, y: a.p[1] + (b.p[1] - a.p[1]) * t, n }
}

/// How far round it is so high up.
pub fn round_to(flank: &[Round], y: f64) -> f64 {
    let mut k = 1;
    while k < flank.len() - 1 && flank[k].p[1] < y {
        k += 1;
    }
    let (a, b) = (flank[k - 1], flank[k]);
    let gap = b.p[1] - a.p[1];
    a.s + ((y - a.p[1]) / if gap == 0.0 { 1.0 } else { gap }) * (b.s - a.s)
}

/// Its port side (or, `side` -1, its starboard one) as a surface.
pub fn side_surface<'a>(s: &Shape, flank: &'a [Round], side: f64) -> Surface<'a> {
    let rear = ends(s).rear;
    Surface::new(
        move |u, r, h| {
            let q = round_at(flank, r);
            [side * (q.x + q.n[0] * h), q.y + q.n[1] * h, rear + u]
        },
        move |_, r| {
            let q = round_at(flank, r);
            [side * q.n[0], q.n[1], 0.0]
        },
        flank.iter().map(|c| c.s).collect(),
    )
}

/// How high a slanted face lies at each place, flat between three corners: (along, round, off the surface) each.
pub fn slant(a: V3, b: V3, c: V3) -> impl Fn(f64, f64) -> f64 + Copy {
    let n = cross(sub(b, a), sub(c, a));
    move |u, r| a[2] - (n[0] * (u - a[0]) + n[1] * (r - a[1])) / n[2]
}

/// A surface with another's height on it, its ways out turned as that slopes.
pub fn tilted<'a>(on: &'a Surface<'_>, high: impl Fn(f64, f64) -> f64 + 'a) -> Surface<'a> {
    const E: f64 = 1e-3;
    let high = Rc::new(high);
    let level = high.clone();
    Surface::new(
        move |a, b, h| on.at(a, b, level(a, b) + h),
        move |a, b| {
            let n = on.out(a, b);
            let ta = unit(sub(on.at(a + E, b, 0.0), on.at(a - E, b, 0.0)));
            let tb = cross(n, ta);
            let right = if dot(tb, sub(on.at(a, b + E, 0.0), on.at(a, b - E, 0.0))) > 0.0 { tb } else { mul(tb, -1.0) };
            let (da, db) = ((high(a + E, b) - high(a - E, b)) / (2.0 * E), (high(a, b + E) - high(a, b - E)) / (2.0 * E));
            unit(add(n, add(mul(ta, -da), mul(right, -db))))
        },
        on.bends.clone(),
    )
}

/// How little two faces part where no wall, and no rubbed edge, is worth drawing between them (m); how far apart they are, at a place.
const PART: f64 = 1e-3;
fn apart(low: &Surface, high: &Surface, [u, r]: P2) -> f64 {
    most([0.0, dot(sub(high.at(u, r, 0.0), low.at(u, r, 0.0)), low.out(u, r))])
}
/// Each edge's way out of an outline (or, of one cut in, its wall's way: into it), along the surface.
fn ways_of(poly: &[P2], into: bool) -> Vec<P2> {
    let right = (area2(poly) > 0.0) != into;
    (0..poly.len())
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let l = length([b[0] - a[0], b[1] - a[1]]);
            let l = if l == 0.0 { 1.0 } else { l };
            if right { [(b[1] - a[1]) / l, -(b[0] - a[0]) / l] } else { [-(b[1] - a[1]) / l, (b[0] - a[0]) / l] }
        })
        .collect()
}
/// Facing the nose, a wall catches the light: its paint is worn pale; the others are dark.
fn faces(way: P2) -> bool {
    way[0] > 0.35
}
/// The walls between two faces along an outline, where they part: from `low` up to `high`, facing away from the outline's inside (or into it).
fn walls(mesh: &Mesh, low: &Surface, high: &Surface, poly: &[P2], col: V3, into: bool) {
    let ways = ways_of(poly, into);
    for (i, &from) in poly.iter().enumerate() {
        let line = along(from, poly[(i + 1) % poly.len()], &low.bends);
        let o = ways[i];
        for l in line.windows(2) {
            let (a, b) = (l[0], l[1]);
            let (ta, tb) = (apart(low, high, a), apart(low, high, b));
            if most([ta, tb]) < PART || length([b[0] - a[0], b[1] - a[1]]) < 1e-9 {
                continue;
            }
            // (The way it faces, along the surface, then square to itself.)
            let (u, r) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
            let out = sub(low.at(u + o[0] * 1e-3, r + o[1] * 1e-3, 0.0), low.at(u - o[0] * 1e-3, r - o[1] * 1e-3, 0.0));
            let quad = [low.at(a[0], a[1], 0.0), low.at(b[0], b[1], 0.0), high.at(b[0], b[1], 0.0), high.at(a[0], a[1], 0.0)];
            let square = unit(cross(sub(quad[1], quad[0]), sub(if ta > tb { quad[3] } else { quad[2] }, quad[0])));
            let n = if dot(square, out) >= 0.0 { square } else { mul(square, -1.0) };
            let tall = most([ta, tb]);
            // (Its own height measured down from its top: that is where its paint is rubbed.)
            let corners: Vec<Corner> =
                (0..4).map(|q| Corner { p: quad[q], n, l: Some([0.0, if q > 1 { tall } else { tall - if q == 0 { ta } else { tb } }]), lit: None }).collect();
            let kept: Vec<Corner> = (0..4).filter(|&q| length(sub(corners[q].p, corners[(q + 3) % 4].p)) > 1e-9).map(|q| corners[q]).collect();
            mesh.poly(&kept, mul(col, if faces(o) { 1.55 } else { 0.8 }), mat::HULL, How { facing: Some(n), size: Some([1.0, tall]), edges: Some(WALL) });
        }
    }
}
/// Which of an outline's edges two faces part along (each by its first corner): the others have no edge to rub.
fn parted(low: &Surface, high: &Surface, poly: &[P2], i: usize) -> bool {
    [poly[i], poly[(i + 1) % poly.len()]].iter().any(|p| apart(low, high, *p) > 6.0 * PART)
}

/// How far the faces that stand out of the sides' plates stand out of them (m): flat on them, as high all round.
pub const STAND: f64 = 0.03;
/// How wide the shadow along a step's foot is (m), where the step is at least as high.
const SHADE: f64 = 0.02;
/// A face that stands out of a surface: itself (holes cut in it), its edges rubbed, its walls, and along their foot, but by those that face the
/// nose, a dark line, as narrow as the step is low.
pub fn standing(mesh: &Mesh, on: &Surface, face: &Surface, poly: &[P2], col: V3, holes: &[Vec<P2>]) {
    // (A few centimetres proud, nothing from as far as the coarsest level of detail serves.)
    if mesh.level == 3 {
        return;
    }
    mesh.laid(face, &with_holes(poly, holes), 0.0, col, mat::HULL, false, None);
    mesh.worn(face, poly, 0.0, col, Worn { keep: Some(&|i| parted(on, face, poly, i)), ..Worn::default() });
    walls(mesh, on, face, poly, col, false);
    let (ways, off) = (ways_of(poly, false), inset(poly, -SHADE));
    let foot: Vec<P2> = (0..poly.len())
        .map(|i| {
            let p = poly[i];
            let k = least([1.0, apart(on, face, p) / SHADE]);
            [p[0] + (off[i][0] - p[0]) * k, p[1] + (off[i][1] - p[1]) * k]
        })
        .collect();
    for (i, &a) in poly.iter().enumerate() {
        let j = (i + 1) % poly.len();
        if faces(ways[i]) || !parted(on, face, poly, i) {
            continue;
        }
        for tri in [[a, poly[j], foot[j]], [a, foot[j], foot[i]]] {
            mesh.laid(on, &tri, 0.0025, colour(mat::GAP), mat::GAP, false, None);
        }
    }
}
/// How far apart the shade on such a floor is painted, m.
const FLOOR_CELL: f64 = 0.07;
/// A face cut in a surface: its floor (holes cut in it), hammered, darker the nearer a wall that stands over it (`dark`: how much light is left there: too shallow a cut for `nooks`, it is in its paint);
/// its walls; the edge it is cut in rubbed (`rub`).
#[allow(clippy::too_many_arguments)]
pub fn cut_in(mesh: &Mesh, from: &Surface, floor: &Surface, poly: &[P2], col: V3, dark: f64, holes: &[Vec<P2>], rub: bool) {
    if mesh.level == 3 {
        return;
    }
    let ways = ways_of(poly, true);
    let edges = (0..poly.len()).map(|i| (ways[i], [poly[i], poly[(i + 1) % poly.len()]]));
    let over: Vec<[P2; 2]> = edges.filter(|(way, edge)| !faces(*way) && way[1] < 0.5 && edge.iter().any(|p| apart(floor, from, *p) > 6.0 * PART)).map(|(_, edge)| edge).collect();
    let light = |[u, r]: P2| {
        let near = over.iter().fold(1.0, |m, [a, b]| {
            let (du, dr) = (b[0] - a[0], b[1] - a[1]);
            let t = most([0.0, least([1.0, ((u - a[0]) * du + (r - a[1]) * dr) / (du * du + dr * dr)])]);
            least([m, length([u - a[0] - du * t, r - a[1] - dr * t])])
        });
        dark + (0.95 - dark) * least([1.0, near / 0.14])
    };
    let whole = with_holes(poly, holes);
    let pieces: Vec<Vec<P2>> = triangles(&whole).iter().map(|t| t.iter().map(|&i| whole[i]).collect()).collect();
    for piece in cells(&pieces, FLOOR_CELL * CELLS[mesh.level]) {
        let c: Vec<Corner> = piece.iter().map(|&[a, b]| Corner { p: floor.at(a, b, 0.0), n: floor.out(a, b), l: None, lit: Some(light([a, b])) }).collect();
        mesh.poly(&c, col, mat::ROUGH, How::facing(c[0].n));
    }
    if rub {
        mesh.worn(from, poly, 0.0, col, Worn { hole: true, keep: Some(&|i| parted(floor, from, poly, i)), ..Worn::default() });
    }
    // (Their foot a hair under the floor.)
    walls(mesh, &tilted(floor, |_, _| -0.002), from, poly, col, true);
}
