//! What today's renderer keeps to itself (`glWormhole.ts`): how many of each it draws, its walls, and the tube's mesh as it hands it to the card.
use crate::trip::rings::RINGS;

/// Round the tube, in its drawn mesh.
pub const ROUND: usize = 48;
/// One of its walls, one in the other: how wide, how much of the whole it is, where in the clouds it is read, how slow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    pub wide: f64,
    pub much: f64,
    pub at: [f64; 3],
    pub slow: f64,
}
pub const WALLS: [Shell; 3] = [
    Shell { wide: 1.22, much: 0.5, at: [0.13, 0.71, 0.37], slow: 0.86 },
    Shell { wide: 1.0, much: 1.0, at: [0.0, 0.0, 0.0], slow: 1.0 },
    Shell { wide: 0.84, much: 0.34, at: [0.52, 0.29, 0.81], slow: 1.1 },
];
/// The light's own dashes as one steps in; the specks rushing past one all the way; the stars outside.
pub const STREAKS: usize = 12_000;
pub const SPECKS: usize = 1100;
pub const STARS: usize = 6000;
/// The wall is soft: drawn at so much of the view's resolution, at most so many pixels across.
pub const SOFT: [f64; 2] = [0.6, 1280.0];

/// The tube's mesh (today's `tube`): a ring's number, how far round (two numbers a corner, `RINGS.many` by `ROUND` + 1 of them); its triangles, its
/// far end first, so that what is nearer is laid over it.
pub fn tube() -> (Vec<f32>, Vec<u16>) {
    let corners = (0..RINGS.many).flat_map(|i| (0..=ROUND).flat_map(move |j| [i as f32, (j as f64 / ROUND as f64) as f32])).collect();
    let triangles = (0..RINGS.many - 1)
        .rev()
        .flat_map(|i| {
            (0..ROUND).flat_map(move |j| {
                let a = i * (ROUND + 1) + j;
                let b = a + ROUND + 1;
                [a, b, a + 1, a + 1, b, b + 1].map(|k| k as u16)
            })
        })
        .collect();
    (corners, triangles)
}
