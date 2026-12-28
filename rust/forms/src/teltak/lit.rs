//! The Tel'tak as its own HUD shows it, in light: its coarsest level of detail, its small triangles left out, its sharp edges as lines, each corner told which of its parts it is of, so that its
//! wings, its skids and its hatch go there as they do on the ship itself (`moves`). Its rooms are not in it. Made once, on any thread, as the jumper's is (`jumper::lit`).
use super::make_teltak;
use super::moves::{Moves, place_of};
use crate::jumper::lit::{GLASS, HULL, Lit, laid};
use crate::jumper::pods::Place;

/// Its parts after its hull and its glass. (Its hatch is its housing's fore half alone: its leaves, and the sleeve that comes after it, are too small to be seen.)
const MOVES: [Moves; 12] = [
    Moves::Wing(1.0),
    Moves::Wing(-1.0),
    Moves::WingFore(1.0),
    Moves::WingFore(-1.0),
    Moves::Panel(1.0),
    Moves::Panel(-1.0),
    Moves::Tongue(1.0),
    Moves::Tongue(-1.0),
    Moves::Skid(1.0),
    Moves::Skid(-1.0),
    Moves::Keel,
    Moves::Frame,
];
pub const PARTS: usize = 2 + MOVES.len();
/// Which of them its hatch is, which are its wings.
pub const HATCH: usize = PARTS - 1;
pub const WINGS: core::ops::Range<usize> = 2..6;
/// How small a triangle of its hull, its glass, its other parts is left out (m²), how short an edge (m).
const LEAST: [[f64; 2]; 3] = [[0.02, 1.6], [0.0, 0.9], [0.01, 1.1]];

pub fn lit() -> Lit {
    let (t, mut l) = (make_teltak(3), Lit::default());
    laid(&mut l, HULL, &t.outside, LEAST[0]);
    laid(&mut l, GLASS, &t.glass, LEAST[1]);
    for (k, what) in MOVES.iter().enumerate() {
        t.moved.iter().filter(|m| m.what == *what).for_each(|m| laid(&mut l, 2 + k, &m.data, LEAST[2]));
    }
    l
}
/// Where each of its parts is, its way in so far open (its sliding part aft in the first half of that, its hatch out in the other), its wings so far out (each 0 to 1).
pub fn posed(way_in: f64, wings: f64) -> [Place; PARTS] {
    const HERE: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0; 3] };
    std::array::from_fn(|k| if k < 2 { HERE } else { place_of(MOVES[k - 2], [wings, (2.0 * way_in).min(1.0), (2.0 * way_in - 1.0).max(0.0), 0.0, 0.0]) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is small enough for a display and whole, its edges few; every part of it that moves is in it.
    #[test]
    fn it_is_small_and_whole() {
        let l = lit();
        let (faces, edges) = (l.faces.len() / 3, l.edges.len() / 2);
        let ends = |k: usize| l.corners.iter().fold([f32::INFINITY, f32::NEG_INFINITY], |e, c| [e[0].min(c[k]), e[1].max(c[k])]);
        println!("{faces} triangles, {edges} edges, {:?}", [0, 1, 2].map(ends));
        assert!((1_000..24_000).contains(&faces) && (60..3_000).contains(&edges), "{faces} triangles, {edges} edges");
        for part in 0..PARTS {
            assert!(l.corners.iter().any(|c| c[6] as usize == part), "its part {part}");
        }
        assert!(posed(0.0, 1.0)[WINGS.start].at != posed(0.0, 0.0)[WINGS.start].at, "its wings go in");
    }
}
