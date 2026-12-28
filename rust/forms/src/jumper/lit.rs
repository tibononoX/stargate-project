//! The jumper as the displays on its own glass draw it, in light (plan 16's phase 4, the owner, 2026-12-23: "Build them in the game, and respect closely
//! the mockups"): its coarsest level of detail, its small triangles left out, and its sharp edges as lines, each corner told which of its parts it is of,
//! so that its ramp goes down and its pods come out there as they do on the jumper itself. Made once, on any thread.
use std::collections::HashMap;

use super::V3;
use super::hull::Jumper;
use super::mesh::{STRIDE, cross, sub};
use super::pods::places::{PARTS as POD_KINDS, Place, Ways};
use super::ramp::hinge;
use super::trig::{cos, sin};
use base::sums::length;

/// Its parts, in this order: its hull (its weapon bays shut in it), its glass, its ramp, then its pods' moving parts, the port one's first.
pub const HULL: usize = 0;
pub const GLASS: usize = 1;
pub const RAMP: usize = 2;
pub const PODS: usize = 3;
pub const PARTS: usize = PODS + 2 * POD_KINDS;
/// A corner: its place (its own frame, m), its way out, which of its parts it is of.
pub type Corner = [f32; 7];

/// It in light: its corners, its triangles and its edges by them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lit {
    pub corners: Vec<Corner>,
    pub faces: Vec<u32>,
    pub edges: Vec<u32>,
}

/// What no line is drawn for: two faces that meet flatter than this (the cosine between them: some 35 degrees).
const FLAT: f64 = 0.82;
/// Two corners nearer than this are one, m, as its edges are found.
const ONE: f64 = 0.005;

/// How small a triangle of a part is left out (m²), how short an edge (m).
fn least(part: usize) -> [f64; 2] {
    match part {
        HULL => [0.004, 1.0],
        GLASS => [0.0, 0.3],
        RAMP => [0.003, 0.7],
        _ => [0.0016, 0.34],
    }
}

/// A corner told apart from the others by its bits; a place, by which of so many cubes it is in; an edge by its two places', and what is known of
/// it: two of its corners, the ways its faces look.
type Bits = [u32; 7];
type Cube = [i64; 3];
type Edge = (u32, u32, Vec<V3>);

fn at(c: &[f32]) -> V3 {
    [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
}

/// It in light, of its model (the coarsest level is what it is drawn from: some thousands of triangles).
pub fn lit(j: &Jumper) -> Lit {
    let mut l = Lit::default();
    let hull: Vec<f32> = j.weapons.iter().fold(j.outside.clone(), |mut all, w| {
        all.extend_from_slice(&w.data);
        all
    });
    let pods = j.pods.iter().map(|p| (PODS + if p.side > 0.0 { 0 } else { POD_KINDS } + p.part as usize, &p.data[..]));
    for (part, data) in [(HULL, &hull[..]), (GLASS, &j.glass[..]), (RAMP, &j.ramp[..])].into_iter().chain(pods) {
        laid(&mut l, part, data, least(part));
    }
    l
}

/// A part's triangles and its edges, after the others', none of the least ones (m², m).
pub(crate) fn laid(l: &mut Lit, part: usize, data: &[f32], [least_face, least_edge]: [f64; 2]) {
    let (mut seen, mut edges) = (HashMap::<Bits, u32>::new(), Vec::<Edge>::new());
    let mut by = HashMap::<[Cube; 2], usize>::new();
    for t in data.chunks_exact(3 * STRIDE) {
        let p = [0, 1, 2].map(|k| at(&t[k * STRIDE..]));
        let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let twice = length(n);
        if 0.5 * twice < least_face || twice <= 0.0 {
            continue;
        }
        let corners = [0, 1, 2].map(|k| {
            let c = &t[k * STRIDE..];
            let corner: Corner = [c[0], c[1], c[2], c[3], c[4], c[5], part as f32];
            *seen.entry(corner.map(f32::to_bits)).or_insert_with(|| {
                l.corners.push(corner);
                l.corners.len() as u32 - 1
            })
        });
        l.faces.extend(corners);
        for k in 0..3 {
            let ends = [k, (k + 1) % 3];
            let mut cubes = ends.map(|e| p[e].map(|v| (v / ONE).round() as i64));
            cubes.sort_unstable();
            let which = *by.entry(cubes).or_insert_with(|| {
                edges.push((corners[ends[0]], corners[ends[1]], Vec::new()));
                edges.len() - 1
            });
            edges[which].2.push(n.map(|v| v / twice));
        }
    }
    for (a, b, ways) in edges {
        let ends = [a, b].map(|c| at(&l.corners[c as usize]));
        let flat = ways.len() > 1 && ways.iter().all(|u| ways.iter().all(|v| (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]).abs() >= FLAT));
        if !flat && length(sub(ends[1], ends[0])) >= least_edge {
            l.edges.extend([a, b]);
        }
    }
}

/// Where each of its parts is, its ramp turned down so far (radians) and its pods so much of the way out (0 shut, 1 out).
pub fn posed(ways: &Ways, turn: f64, out: f64) -> [Place; PARTS] {
    const HERE: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0; 3] };
    let (pods, (c, s), [high, far]) = (ways.places(out), (cos(turn), sin(turn)), hinge());
    std::array::from_fn(|k| match k {
        HULL | GLASS => HERE,
        // (As `ramp_at` puts a place of it.)
        RAMP => Place { x: [1.0, 0.0, 0.0], y: [0.0, c, -s], z: [0.0, s, c], at: [0.0, high - high * c - far * s, far + high * s - far * c] },
        _ => {
            let k = k - PODS;
            if k < POD_KINDS { pods[k] } else { super::pods::places::across(&pods[k - POD_KINDS]) }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jumper::hull::{make_jumper, pod_at};
    use crate::jumper::pods::places::{POD_PARTS, PodPart, put};
    use crate::jumper::ramp::{ramp_at, ramp_down};
    use crate::jumper::shape::SHAPE;

    /// It is small enough for a display, whole (its two pods, its ramp, its glass), its edges few and long; its parts go where the jumper's go.
    #[test]
    fn the_jumper_in_light_is_small_and_whole_and_its_parts_move() {
        let j = make_jumper(&SHAPE, 3);
        let l = lit(&j);
        assert!((4_000..24_000).contains(&(l.faces.len() / 3)), "{} triangles", l.faces.len() / 3);
        assert!((80..3_000).contains(&(l.edges.len() / 2)), "{} edges", l.edges.len() / 2);
        let most = l.corners.len() as u32;
        assert!(l.faces.iter().chain(&l.edges).all(|c| *c < most));
        // (Its coarsest level has no pinions: they show close by alone.)
        let pinions = |k: usize| k >= PODS && POD_PARTS[(k - PODS) % POD_KINDS] == PodPart::Pinions;
        for part in (0..PARTS).filter(|k| !pinions(*k)) {
            assert!(l.corners.iter().any(|c| c[6] as usize == part), "its part {part}");
        }
        let (ways, down) = (Ways::new(), ramp_down(1.0));
        let shut = posed(&ways, 0.0, 0.0);
        let still = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-9);
        assert!(shut.iter().all(|m| still(put(m, [1.2, 0.7, -2.0]), [1.2, 0.7, -2.0])), "shut, all where it was made");
        let open = posed(&ways, down, 1.0);
        assert!(still(put(&open[RAMP], [0.4, 1.9, -3.9]), ramp_at([0.4, 1.9, -3.9], down)));
        for p in &j.pods {
            let k = PODS + if p.side > 0.0 { 0 } else { POD_KINDS } + p.part as usize;
            assert!(still(put(&open[k], [1.0, 1.0, 1.0]), put(&pod_at(p, &ways.places(1.0)), [1.0, 1.0, 1.0])));
        }
    }
}
