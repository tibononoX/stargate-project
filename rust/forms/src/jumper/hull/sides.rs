//! Its sides' and roof's plates put on their sunk base, both sides the same, cut to the hull's ends and its foot (today's `ships/jumper.ts`
//! `hullStrips`, `plate`, `sides`); the faces that stand out of two of them, the recess cut in one.
use super::super::laid::Worn;
use super::super::mesh::{Corner, How, Mesh, add, colour, mat, mul, with_holes};
use super::super::pods::SIDE_DEEP;
use super::super::relief::{Surface, along, area2, keep_side, least, most, pieces, sign, triangles};
use super::super::shape::Round;
use super::super::side::{STAND, cut_in, side_surface, standing, tilted};
use super::super::{P2, V3};
use super::measures::{Hull, NoseZone, TailZone, shell_deep, tail_zone};
use super::plates::{AFT_FLAG, AFT_RECESS, AFT_RECESS_DEEP, SHOULDER, SidePlate, face_kept};
use base::sums::length;

/// Between two corners of the section round the hull's side (how far round, m), what is kept of a piece of a plate lying so far off the surface
/// there: up to where the hull ends at its nose (`fore`), from where it ends at its rear (`aft`).
pub struct Strip<'a> {
    hull: &'a Hull,
    a: Round,
    b: Round,
    nose: NoseZone,
    tail: TailZone,
}
impl Strip<'_> {
    fn lo(&self) -> f64 {
        self.a.s
    }
    fn hi(&self) -> f64 {
        self.b.s
    }
    fn brow(&self) -> bool {
        self.nose == NoseZone::Brow
    }
    fn tail(&self) -> bool {
        self.tail != TailZone::Ramp
    }
    fn keep(&self, part: &[P2], h: f64, end: impl Fn(f64) -> f64, sign: f64) -> Vec<P2> {
        let (a, b, rear) = (self.a, self.b, self.hull.e.rear);
        let (ua, ub) = (end(a.p[1] + a.n[1] * h) - rear, end(b.p[1] + b.n[1] * h) - rear);
        keep_side(part, |p| sign * ((p[0] - ua) * (b.s - a.s) - (ub - ua) * (p[1] - a.s)))
    }
    /// At the brow's front where it is under the brow, or if asked (`short`) no further than the face.
    fn fore(&self, part: &[P2], h: f64, short: bool) -> Vec<P2> {
        let zone = if self.brow() && short { NoseZone::Face } else { self.nose };
        self.keep(part, h, |y| if self.a.p[1] < 0.0 { self.hull.skirt_end(y) } else { self.hull.nose_end(y, zone) }, -1.0)
    }
    /// At the tail's end where that is, or if asked no further than the ramp's plane.
    fn aft(&self, part: &[P2], h: f64, short: bool) -> Vec<P2> {
        self.keep(part, h, |y| self.hull.tail_end(y, if short { TailZone::Ramp } else { self.tail }), 1.0)
    }
}
pub fn hull_strips<'a>(hull: &'a Hull, flank: &[Round]) -> Vec<Strip<'a>> {
    flank.windows(2).map(|w| Strip { hull, a: w[0], b: w[1], nose: hull.nose_zone(w[0].p, w[1].p), tail: tail_zone((w[0].s + w[1].s) / 2.0) }).collect()
}

/// Whether an edge of a side plate lies on another plate as high or higher (no edge then shows there).
fn shared(hull: &Hull, ring: &[P2], i: usize, level: f64) -> bool {
    let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
    let l = length([b[0] - a[0], b[1] - a[1]]);
    let l = if l == 0.0 { 1.0 } else { l };
    let n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
    // (Looked at just either side of its middle: a plate there as high on both.)
    [1.0, -1.0].iter().all(|k| hull.level_at([(a[0] + b[0]) / 2.0 + n[0] * 0.004 * k, (a[1] + b[1]) / 2.0 + n[1] * 0.004 * k]) >= level - 1e-9)
}
fn middle(part: &[P2]) -> f64 {
    part.iter().fold(0.0, |m, p| m + p[1]) / part.len() as f64
}
/// Which strip a piece of a plate is on: an edge between two, on the one over it.
fn strip_at<'a, 'b>(strips: &'b [Strip<'a>], r: f64) -> Option<&'b Strip<'a>> {
    strips.iter().find(|q| r >= q.lo() - 1e-4 && r < q.hi() - 1e-4)
}

/// A plate's walls along one of its rings (out of it along its edges, into its holes), cut strip by strip to where the hull ends.
fn walls(mesh: &Mesh, surf: &Surface, strips: &[Strip], ring: &[P2], into: bool, (lo, hi): (f64, f64), col: V3) {
    let right = (area2(ring) > 0.0) != into;
    for i in 0..ring.len() {
        let line = along(ring[i], ring[(i + 1) % ring.len()], &surf.bends);
        for part in line.windows(2) {
            // (At its rear a wall ends where the plate it bounds does: that strip is on the plate's own side of it.)
            let inward = (if right { 1.0 } else { -1.0 }) * sign(part[1][0] - part[0][0]) * 1e-3;
            let (Some(on), Some(own)) = (strip_at(strips, middle(part)), strip_at(strips, middle(part) + inward)) else { continue };
            // (Over the brow and past the ramp a wall runs on to the end only as deep as the shell is thick, so that nothing of it hangs under it.)
            let thick = -shell_deep(middle(part));
            let tiers = if on.brow() || own.tail() { vec![(lo, thick, true), (thick, hi, false)] } else { vec![(lo, hi, false)] };
            for (from, to, short) in tiers {
                let (foot, top) = (own.aft(&on.fore(part, from, short), from, short), own.aft(&on.fore(part, to, short), to, short));
                if foot.len() >= 2 && top.len() >= 2 {
                    mesh.rise(surf, [foot[0], foot[1]], [top[0], top[1]], (from, to), right, mul(col, 0.86), mat::HULL);
                }
            }
        }
    }
}
/// A plate on the hull's side between two levels off it, its top and its walls, all cut strip by strip to where the hull ends.
#[allow(clippy::too_many_arguments)]
fn plate(mesh: &Mesh, hull: &Hull, surf: &Surface, strips: &[Strip], poly: &[P2], (lo, hi): (f64, f64), col: V3, pl: &SidePlate) {
    let outline = with_holes(poly, &pl.holes);
    let kept = |piece: &[P2]| strip_at(strips, middle(piece)).map_or(Vec::new(), |on| on.aft(&on.fore(piece, hi, false), hi, false));
    for [i, j, k] in triangles(&outline) {
        for piece in pieces(&[outline[i], outline[j], outline[k]], &surf.bends) {
            let corners: Vec<Corner> = kept(&piece).iter().map(|&[a, b]| Corner::at(surf.at(a, b, hi), surf.out(a, b))).collect();
            mesh.poly(&corners, col, mat::HULL, How::facing(corners.iter().fold([0.0; 3], |m, c| add(m, c.n))));
        }
    }
    // (What of a rubbed edge is within the hull's ends: not the slivers under a millimetre that a bend by the plate's own edge cuts off.)
    let cut = |piece: Vec<P2>| {
        let round = || piece.iter().map(|p| p[1]);
        if most(round()) - least(round()) > 1e-3 { kept(&piece) } else { Vec::new() }
    };
    // (Its walls, a hand high, nothing from as far as the coarsest level of detail serves.)
    if mesh.level == 3 {
        return;
    }
    for (ring, into) in std::iter::once((poly, false)).chain(pl.holes.iter().map(|h| (&h[..], true))) {
        if !pl.seam {
            mesh.worn(surf, ring, hi, col, Worn { light: None, hole: into, cut: Some(&cut), keep: Some(&|i| !shared(hull, ring, i, hi)) });
        }
        walls(mesh, surf, strips, ring, into, (lo, hi), col);
    }
}

/// Its sides' and roof's plates on their sunk base, both sides the same; the faces that stand out of two of them, the recess cut in one. `flank`:
/// the side's corners from its foot up to the middle of the roof.
pub fn sides(solid: &Mesh, hull: &Hull, flank: &[Round]) {
    let strips = hull_strips(hull, flank);
    let col = colour(mat::HULL);
    let foot = flank[0].s;
    for side in [1.0, -1.0] {
        let surf = side_surface(&hull.s, flank, side);
        for pl in &hull.plates {
            let poly: Vec<P2> = pl.poly.iter().map(|&[u, r]| [u, most([r, foot])]).collect();
            plate(solid, hull, &surf, &strips, &poly, (-SIDE_DEEP, pl.level), col, pl);
        }
        let on = tilted(&surf, |_, _| SHOULDER);
        cut_in(solid, &on, &tilted(&surf, |_, _| AFT_RECESS_DEEP), &AFT_RECESS, mul(col, 0.8), 0.3, &[], false);
        standing(solid, &on, &tilted(&surf, |_, _| SHOULDER + STAND), &AFT_FLAG, mul(col, 0.88), &[]);
        standing(solid, &surf, &tilted(&surf, |_, _| STAND), &face_kept(), col, &[]);
    }
}
