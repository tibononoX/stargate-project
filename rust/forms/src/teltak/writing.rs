//! The writing on the Tel'tak's gold walls: Egyptian hieroglyphs (the owner, 2026-12-27), twenty-six signs drawn by our own hand after the ones everybody knows, not copied from
//! the set's; laid out once as a picture of upright columns, a plain rule either side of each, that the walls show over and over (`script_`, teltak.wgsl).
use crate::jumper::P2;
use base::sums::length;

/// The picture: its size, px; how many columns, how many signs one under another in each; so wide a column is on a wall, m (its height goes with it).
pub const PX: [usize; 2] = [2048, 1756];
pub const COLUMNS: usize = 16;
pub const ROWS: usize = 14;
pub const WIDE: f64 = 0.12;
/// So many of its pixels a sign is wide and high, in a place of its column's `CELL`; so many its raised rules are, either side of a column; so many a byte tells, from as far out of an
/// edge as it goes to as far in from it.
const SIGN: [usize; 2] = [96, 112];
const CELL: usize = PX[0] / COLUMNS;
const RULE: usize = 5;
const REACH: f64 = 12.0;

/// What a sign is laid with, each in a box one wide and one high, up from its foot: a line through places, so thick by half at its start and at its end; a filled outline; a
/// ring (its middle, how far out, how thick by half, how much taller than wide); a disc.
enum Mark {
    Line(&'static [P2], P2),
    Fill(&'static [P2]),
    Ring([f64; 5]),
    Disc([f64; 3]),
}
use Mark::{Disc, Fill, Line, Ring};
/// Whether a mark is laid, or cut out of those before it.
const LAID: bool = false;
const CUT: bool = true;
/// Each sign: whether its corners are rounded, its marks.
type Sign = (bool, &'static [(bool, Mark)]);

/// How far a place is out of a line's one leg, its thickness told.
fn leg(p: P2, [a, b]: [P2; 2], [from, to]: P2) -> f64 {
    let (way, off) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((off[0] * way[0] + off[1] * way[1]) / (way[0] * way[0] + way[1] * way[1]).max(1e-12)).clamp(0.0, 1.0);
    length([off[0] - way[0] * t, off[1] - way[1] * t]) - (from + (to - from) * t)
}
/// Its corners cut off twice over: a quarter of each side from either end.
fn rounded(of: &[P2], open: bool) -> Vec<P2> {
    let mut all = of.to_vec();
    for _ in 0..2 {
        let n = all.len();
        let sides = if open { n - 1 } else { n };
        all = (0..sides)
            .flat_map(|i| {
                let (a, b) = (all[i], all[(i + 1) % n]);
                let at = |t: f64| [0, 1].map(|k| a[k] + (b[k] - a[k]) * t);
                [if open && i == 0 { a } else { at(0.25) }, if open && i == n - 2 { b } else { at(0.75) }]
            })
            .collect();
    }
    all
}
/// How far a place is out of what a mark lays (less than nothing: in it), its corners given.
fn off(p: P2, mark: &Mark, corners: &[P2]) -> f64 {
    let n = corners.len();
    match *mark {
        Line(_, [from, to]) => {
            let thick = |k: usize| from + (to - from) * k as f64 / (n - 1) as f64;
            (0..n - 1).map(|k| leg(p, [corners[k], corners[k + 1]], [thick(k), thick(k + 1)])).fold(f64::INFINITY, f64::min)
        }
        Fill(_) => {
            let (mut far, mut within) = (f64::INFINITY, false);
            for k in 0..n {
                let (a, b) = (corners[k], corners[(k + 1) % n]);
                far = far.min(leg(p, [a, b], [0.0; 2]));
                within ^= (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0];
            }
            if within { -far } else { far }
        }
        Ring([x, y, out, thick, tall]) => (length([p[0] - x, (p[1] - y) / tall]) - out).abs() - thick,
        Disc([x, y, out]) => length([p[0] - x, p[1] - y]) - out,
    }
}
/// A sign's own picture: how far in from its edge each pixel is, half of a byte on that edge, its rows from its foot up.
fn drawn((round, marks): &Sign) -> Vec<u8> {
    let corners: Vec<Vec<P2>> = marks
        .iter()
        .map(|(_, m)| match m {
            Line(c, _) if *round && c.len() > 2 => rounded(c, true),
            Fill(c) if *round => rounded(c, false),
            Line(c, _) | Fill(c) => c.to_vec(),
            Ring(_) | Disc(_) => Vec::new(),
        })
        .collect();
    let [w, h] = SIGN;
    (0..w * h)
        .map(|k| {
            // (A hair smaller than its place, that none is cut off at its edge.)
            let p = [(k % w) as f64 / w as f64, (k / w) as f64 / h as f64].map(|v| 0.5 + (v - 0.5) * 1.06);
            let far = marks.iter().zip(&corners).fold(f64::INFINITY, |d, ((cut, m), c)| if *cut { d.max(-off(p, m, c)) } else { d.min(off(p, m, c)) });
            ((0.5 - far * w as f64 / REACH).clamp(0.0, 1.0) * 255.0) as u8
        })
        .collect()
}
/// The whole picture, a byte a pixel, its rows upward.
pub fn picture() -> Vec<u8> {
    let [w, h] = PX;
    let mut all = vec![0; w * h];
    let signs: Vec<Vec<u8>> = SIGNS.iter().map(drawn).collect();
    for c in 0..COLUMNS {
        for r in 0..ROWS {
            let sign = &signs[(c * 7 + r * 11 + (c * r) % 5 * 3) % SIGNS.len()];
            let (x, y) = (c * CELL + (CELL - SIGN[0]) / 2, (2 * r + 1) * h / (2 * ROWS) - SIGN[1] / 2);
            for (k, row) in sign.chunks_exact(SIGN[0]).enumerate() {
                let at = (y + k) * w + x;
                all[at..at + SIGN[0]].copy_from_slice(row);
            }
        }
    }
    for (k, v) in all.iter_mut().enumerate() {
        let x = k % CELL;
        let from = x.min(CELL - 1 - x) as f64 + 0.5;
        *v = (*v).max(((0.5 + (RULE as f64 - from) / REACH).clamp(0.0, 1.0) * 255.0) as u8);
    }
    all
}

/// The signs.
const SIGNS: [Sign; 26] = [
    // An eye, painted.
    (
        true,
        &[
            (LAID, Line(&[[0.05, 0.52], [0.22, 0.68], [0.48, 0.75], [0.74, 0.68], [0.95, 0.55]], [0.035, 0.05])),
            (LAID, Line(&[[0.05, 0.52], [0.25, 0.4], [0.5, 0.36], [0.72, 0.42], [0.95, 0.55]], [0.03, 0.03])),
            (LAID, Disc([0.49, 0.55, 0.115])),
            (LAID, Line(&[[0.08, 0.74], [0.28, 0.87], [0.55, 0.9], [0.93, 0.78]], [0.035, 0.055])),
            (LAID, Line(&[[0.4, 0.36], [0.36, 0.16]], [0.03, 0.05])),
            (LAID, Line(&[[0.55, 0.36], [0.66, 0.2], [0.82, 0.12], [0.9, 0.2], [0.82, 0.27]], [0.03, 0.025])),
        ],
    ),
    // Water.
    (
        false,
        &[
            (
                LAID,
                Line(
                    &[
                        [0.03, 0.17],
                        [0.108, 0.29],
                        [0.187, 0.17],
                        [0.265, 0.29],
                        [0.343, 0.17],
                        [0.422, 0.29],
                        [0.5, 0.17],
                        [0.578, 0.29],
                        [0.657, 0.17],
                        [0.735, 0.29],
                        [0.813, 0.17],
                        [0.892, 0.29],
                        [0.97, 0.17],
                    ],
                    [0.035, 0.035],
                ),
            ),
            (
                LAID,
                Line(
                    &[
                        [0.03, 0.44],
                        [0.108, 0.56],
                        [0.187, 0.44],
                        [0.265, 0.56],
                        [0.343, 0.44],
                        [0.422, 0.56],
                        [0.5, 0.44],
                        [0.578, 0.56],
                        [0.657, 0.44],
                        [0.735, 0.56],
                        [0.813, 0.44],
                        [0.892, 0.56],
                        [0.97, 0.44],
                    ],
                    [0.035, 0.035],
                ),
            ),
            (
                LAID,
                Line(
                    &[
                        [0.03, 0.71],
                        [0.108, 0.83],
                        [0.187, 0.71],
                        [0.265, 0.83],
                        [0.343, 0.71],
                        [0.422, 0.83],
                        [0.5, 0.71],
                        [0.578, 0.83],
                        [0.657, 0.71],
                        [0.735, 0.83],
                        [0.813, 0.71],
                        [0.892, 0.83],
                        [0.97, 0.71],
                    ],
                    [0.035, 0.035],
                ),
            ),
        ],
    ),
    // A mouth, a bolt.
    (
        true,
        &[
            (LAID, Line(&[[0.03, 0.6], [0.25, 0.73], [0.5, 0.78], [0.75, 0.73], [0.97, 0.6]], [0.03, 0.03])),
            (LAID, Line(&[[0.03, 0.6], [0.25, 0.48], [0.5, 0.43], [0.75, 0.48], [0.97, 0.6]], [0.03, 0.03])),
            (LAID, Line(&[[0.12, 0.14], [0.88, 0.14]], [0.05, 0.05])),
        ],
    ),
    // Two reeds in flower.
    (
        true,
        &[
            (LAID, Fill(&[[0.14, 0.36], [0.11, 0.6], [0.16, 0.84], [0.3, 0.97], [0.36, 0.8], [0.35, 0.52], [0.29, 0.36]])),
            (LAID, Line(&[[0.24, 0.38], [0.22, 0.04]], [0.03, 0.035])),
            (CUT, Line(&[[0.22, 0.44], [0.26, 0.84]], [0.012, 0.012])),
            (LAID, Fill(&[[0.62, 0.36], [0.59, 0.6], [0.64, 0.84], [0.78, 0.97], [0.84, 0.8], [0.83, 0.52], [0.77, 0.36]])),
            (LAID, Line(&[[0.72, 0.38], [0.7, 0.04]], [0.03, 0.035])),
            (CUT, Line(&[[0.7, 0.44], [0.74, 0.84]], [0.012, 0.012])),
        ],
    ),
    // An owl.
    (
        true,
        &[
            (
                LAID,
                Fill(&[
                    [0.2, 0.93],
                    [0.3, 0.99],
                    [0.5, 0.98],
                    [0.58, 0.88],
                    [0.58, 0.76],
                    [0.72, 0.6],
                    [0.86, 0.38],
                    [0.98, 0.14],
                    [0.8, 0.2],
                    [0.62, 0.24],
                    [0.42, 0.24],
                    [0.28, 0.36],
                    [0.22, 0.52],
                    [0.24, 0.68],
                    [0.18, 0.78],
                ]),
            ),
            (LAID, Line(&[[0.42, 0.26], [0.42, 0.08], [0.26, 0.05]], [0.03, 0.03])),
            (LAID, Line(&[[0.56, 0.26], [0.58, 0.08], [0.42, 0.04]], [0.03, 0.03])),
            (CUT, Disc([0.29, 0.85, 0.035])),
            (CUT, Disc([0.46, 0.85, 0.035])),
            (CUT, Line(&[[0.38, 0.8], [0.37, 0.72]], [0.015, 0.01])),
            (CUT, Line(&[[0.52, 0.62], [0.66, 0.44], [0.84, 0.26]], [0.014, 0.01])),
            (CUT, Line(&[[0.4, 0.56], [0.54, 0.38], [0.7, 0.28]], [0.014, 0.01])),
        ],
    ),
    // A quail chick.
    (
        true,
        &[
            (
                LAID,
                Fill(&[
                    [0.24, 0.86],
                    [0.32, 0.96],
                    [0.46, 0.95],
                    [0.52, 0.84],
                    [0.5, 0.72],
                    [0.66, 0.66],
                    [0.82, 0.54],
                    [0.86, 0.38],
                    [0.72, 0.28],
                    [0.5, 0.24],
                    [0.32, 0.32],
                    [0.26, 0.5],
                    [0.32, 0.68],
                ]),
            ),
            (LAID, Line(&[[0.27, 0.86], [0.1, 0.8]], [0.04, 0.008])),
            (LAID, Line(&[[0.46, 0.28], [0.44, 0.08], [0.26, 0.05]], [0.03, 0.028])),
            (LAID, Line(&[[0.62, 0.28], [0.62, 0.08], [0.46, 0.04]], [0.03, 0.028])),
            (LAID, Line(&[[0.8, 0.5], [0.95, 0.58]], [0.05, 0.01])),
            (CUT, Disc([0.37, 0.86, 0.026])),
            (CUT, Line(&[[0.48, 0.56], [0.62, 0.46], [0.76, 0.46]], [0.014, 0.01])),
        ],
    ),
    // A falcon.
    (
        true,
        &[
            (
                LAID,
                Fill(&[
                    [0.16, 0.8],
                    [0.22, 0.92],
                    [0.36, 0.97],
                    [0.48, 0.9],
                    [0.52, 0.76],
                    [0.66, 0.58],
                    [0.84, 0.34],
                    [0.97, 0.06],
                    [0.84, 0.1],
                    [0.66, 0.26],
                    [0.48, 0.28],
                    [0.32, 0.36],
                    [0.24, 0.54],
                    [0.26, 0.7],
                ]),
            ),
            (LAID, Line(&[[0.2, 0.82], [0.1, 0.72]], [0.05, 0.01])),
            (LAID, Line(&[[0.42, 0.3], [0.4, 0.08], [0.22, 0.05]], [0.035, 0.03])),
            (LAID, Line(&[[0.54, 0.28], [0.54, 0.08], [0.38, 0.04]], [0.035, 0.03])),
            (CUT, Disc([0.31, 0.84, 0.028])),
            (CUT, Line(&[[0.31, 0.8], [0.3, 0.7]], [0.013, 0.008])),
            (CUT, Line(&[[0.46, 0.66], [0.62, 0.48], [0.84, 0.2]], [0.014, 0.01])),
            (CUT, Line(&[[0.38, 0.56], [0.52, 0.4], [0.68, 0.3]], [0.014, 0.01])),
        ],
    ),
    // Life: a knotted strap.
    (
        false,
        &[
            (LAID, Ring([0.5, 0.76, 0.17, 0.05, 0.78])),
            (LAID, Line(&[[0.5, 0.58], [0.5, 0.04]], [0.05, 0.075])),
            (LAID, Line(&[[0.16, 0.52], [0.84, 0.52]], [0.07, 0.07])),
            (LAID, Line(&[[0.5, 0.52], [0.14, 0.52]], [0.045, 0.075])),
            (LAID, Line(&[[0.5, 0.52], [0.86, 0.52]], [0.045, 0.075])),
        ],
    ),
    // The sun, a stroke.
    (false, &[(LAID, Ring([0.5, 0.66, 0.27, 0.045, 1.0])), (LAID, Disc([0.5, 0.66, 0.075])), (LAID, Line(&[[0.5, 0.26], [0.5, 0.04]], [0.05, 0.05]))]),
    // A scarab.
    (
        true,
        &[
            (LAID, Ring([0.5, 0.42, 0.25, 0.03, 1.22])),
            (LAID, Disc([0.5, 0.42, 0.215])),
            (LAID, Fill(&[[0.36, 0.7], [0.3, 0.8], [0.4, 0.88], [0.6, 0.88], [0.7, 0.8], [0.64, 0.7]])),
            (CUT, Line(&[[0.5, 0.58], [0.5, 0.16]], [0.012, 0.012])),
            (CUT, Line(&[[0.3, 0.62], [0.5, 0.58], [0.7, 0.62]], [0.012, 0.012])),
            (LAID, Line(&[[0.32, 0.74], [0.14, 0.84], [0.2, 0.97]], [0.03, 0.02])),
            (LAID, Line(&[[0.68, 0.74], [0.86, 0.84], [0.8, 0.97]], [0.03, 0.02])),
            (LAID, Line(&[[0.27, 0.5], [0.08, 0.56], [0.05, 0.44]], [0.025, 0.018])),
            (LAID, Line(&[[0.73, 0.5], [0.92, 0.56], [0.95, 0.44]], [0.025, 0.018])),
            (LAID, Line(&[[0.3, 0.26], [0.13, 0.18], [0.16, 0.03]], [0.025, 0.018])),
            (LAID, Line(&[[0.7, 0.26], [0.87, 0.18], [0.84, 0.03]], [0.025, 0.018])),
        ],
    ),
    // A horned viper, a bolt.
    (
        true,
        &[
            (LAID, Line(&[[0.18, 0.62], [0.3, 0.6], [0.42, 0.5], [0.56, 0.42], [0.7, 0.48], [0.82, 0.42], [0.97, 0.34]], [0.065, 0.015])),
            (LAID, Line(&[[0.18, 0.62], [0.08, 0.6]], [0.065, 0.045])),
            (LAID, Line(&[[0.17, 0.66], [0.08, 0.82]], [0.02, 0.012])),
            (LAID, Line(&[[0.23, 0.67], [0.24, 0.84]], [0.02, 0.012])),
            (LAID, Line(&[[0.1, 0.12], [0.9, 0.12]], [0.045, 0.045])),
        ],
    ),
    // A cobra.
    (
        true,
        &[
            (LAID, Line(&[[0.26, 0.82], [0.36, 0.9], [0.46, 0.8], [0.46, 0.62], [0.38, 0.44], [0.42, 0.26], [0.6, 0.16], [0.8, 0.2], [0.93, 0.08]], [0.05, 0.018])),
            (LAID, Fill(&[[0.4, 0.84], [0.56, 0.72], [0.58, 0.54], [0.46, 0.36], [0.36, 0.46], [0.34, 0.62]])),
            (LAID, Line(&[[0.28, 0.84], [0.14, 0.8]], [0.05, 0.025])),
            (CUT, Line(&[[0.47, 0.74], [0.49, 0.58], [0.44, 0.46]], [0.014, 0.012])),
        ],
    ),
    // A foot and its leg.
    (
        true,
        &[(
            LAID,
            Fill(&[
                [0.44, 0.96],
                [0.66, 0.96],
                [0.64, 0.62],
                [0.7, 0.4],
                [0.66, 0.2],
                [0.66, 0.05],
                [0.1, 0.05],
                [0.12, 0.14],
                [0.3, 0.18],
                [0.46, 0.24],
                [0.44, 0.44],
                [0.4, 0.64],
            ]),
        )],
    ),
    // A hand, a pellet, a loaf.
    (
        true,
        &[
            (LAID, Fill(&[[0.03, 0.6], [0.3, 0.7], [0.62, 0.72], [0.97, 0.7], [0.97, 0.5], [0.66, 0.48], [0.34, 0.46], [0.1, 0.44], [0.04, 0.5]])),
            (LAID, Line(&[[0.38, 0.7], [0.24, 0.82], [0.12, 0.8]], [0.045, 0.03])),
            (CUT, Line(&[[0.05, 0.545], [0.36, 0.58]], [0.012, 0.012])),
            (LAID, Disc([0.24, 0.16, 0.1])),
            (LAID, Fill(&[[0.55, 0.08], [0.9, 0.08], [0.84, 0.24], [0.72, 0.29], [0.61, 0.24]])),
        ],
    ),
    // A basket, strokes.
    (
        false,
        &[
            (LAID, Fill(&[[0.04, 0.56], [0.96, 0.56], [0.88, 0.34], [0.7, 0.2], [0.5, 0.16], [0.3, 0.2], [0.12, 0.34]])),
            (CUT, Line(&[[0.14, 0.46], [0.86, 0.46]], [0.014, 0.014])),
            (LAID, Line(&[[0.12, 0.8], [0.12, 0.66]], [0.045, 0.045])),
            (LAID, Line(&[[0.38, 0.86], [0.38, 0.66]], [0.045, 0.045])),
            (LAID, Line(&[[0.62, 0.86], [0.62, 0.66]], [0.045, 0.045])),
            (LAID, Line(&[[0.88, 0.8], [0.88, 0.66]], [0.045, 0.045])),
        ],
    ),
    // The sky, a mat, a loaf.
    (
        false,
        &[
            (LAID, Fill(&[[0.03, 0.96], [0.97, 0.96], [0.97, 0.7], [0.86, 0.82], [0.14, 0.82], [0.03, 0.7]])),
            (LAID, Fill(&[[0.1, 0.1], [0.44, 0.1], [0.44, 0.5], [0.1, 0.5]])),
            (CUT, Line(&[[0.1, 0.23], [0.44, 0.23]], [0.01, 0.01])),
            (CUT, Line(&[[0.1, 0.36], [0.44, 0.36]], [0.01, 0.01])),
            (LAID, Fill(&[[0.56, 0.1], [0.92, 0.1], [0.88, 0.3], [0.74, 0.4], [0.6, 0.3]])),
        ],
    ),
    // A feather.
    (
        true,
        &[
            (
                LAID,
                Fill(&[
                    [0.4, 0.06],
                    [0.6, 0.06],
                    [0.64, 0.4],
                    [0.7, 0.7],
                    [0.66, 0.88],
                    [0.54, 0.98],
                    [0.38, 0.97],
                    [0.27, 0.88],
                    [0.27, 0.78],
                    [0.36, 0.8],
                    [0.44, 0.86],
                    [0.46, 0.74],
                    [0.4, 0.44],
                ]),
            ),
            (CUT, Line(&[[0.51, 0.12], [0.55, 0.5], [0.57, 0.82]], [0.012, 0.012])),
            (CUT, Line(&[[0.42, 0.26], [0.62, 0.32]], [0.009, 0.009])),
            (CUT, Line(&[[0.42, 0.42], [0.64, 0.48]], [0.009, 0.009])),
            (CUT, Line(&[[0.44, 0.58], [0.67, 0.64]], [0.009, 0.009])),
        ],
    ),
    // A pillar of bound stalks.
    (
        false,
        &[
            (LAID, Fill(&[[0.3, 0.04], [0.7, 0.04], [0.63, 0.14], [0.6, 0.56], [0.4, 0.56], [0.37, 0.14]])),
            (LAID, Line(&[[0.2, 0.62], [0.8, 0.62]], [0.036, 0.036])),
            (LAID, Line(&[[0.2, 0.72], [0.8, 0.72]], [0.036, 0.036])),
            (LAID, Line(&[[0.2, 0.82], [0.8, 0.82]], [0.036, 0.036])),
            (LAID, Line(&[[0.2, 0.92], [0.8, 0.92]], [0.036, 0.036])),
            (LAID, Line(&[[0.5, 0.56], [0.5, 0.89]], [0.09, 0.09])),
            (CUT, Line(&[[0.22, 0.67], [0.78, 0.67]], [0.008, 0.008])),
            (CUT, Line(&[[0.22, 0.77], [0.78, 0.77]], [0.008, 0.008])),
            (CUT, Line(&[[0.22, 0.87], [0.78, 0.87]], [0.008, 0.008])),
            (CUT, Line(&[[0.46, 0.14], [0.46, 0.52]], [0.01, 0.01])),
            (CUT, Line(&[[0.54, 0.14], [0.54, 0.52]], [0.01, 0.01])),
        ],
    ),
    // A sceptre, a small sign.
    (
        false,
        &[
            (LAID, Line(&[[0.52, 0.84], [0.52, 0.14]], [0.035, 0.035])),
            (LAID, Line(&[[0.52, 0.14], [0.4, 0.03]], [0.035, 0.025])),
            (LAID, Line(&[[0.52, 0.14], [0.64, 0.03]], [0.035, 0.025])),
            (LAID, Line(&[[0.52, 0.84], [0.4, 0.92], [0.26, 0.84], [0.16, 0.8]], [0.05, 0.025])),
            (LAID, Line(&[[0.46, 0.9], [0.6, 0.99]], [0.04, 0.015])),
            (LAID, Ring([0.8, 0.3, 0.08, 0.03, 1.6])),
            (LAID, Line(&[[0.8, 0.17], [0.8, 0.05]], [0.03, 0.03])),
        ],
    ),
    // A house, strokes.
    (
        false,
        &[
            (LAID, Line(&[[0.36, 0.52], [0.08, 0.52], [0.08, 0.92], [0.92, 0.92], [0.92, 0.52], [0.64, 0.52]], [0.045, 0.045])),
            (LAID, Line(&[[0.5, 0.36], [0.5, 0.04]], [0.05, 0.05])),
            (LAID, Line(&[[0.24, 0.3], [0.24, 0.1]], [0.04, 0.04])),
            (LAID, Line(&[[0.76, 0.3], [0.76, 0.1]], [0.04, 0.04])),
        ],
    ),
    // A wick of twisted flax.
    (
        false,
        &[
            (LAID, Ring([0.5, 0.8, 0.105, 0.032, 1.15])),
            (LAID, Ring([0.5, 0.54, 0.105, 0.032, 1.15])),
            (LAID, Ring([0.5, 0.28, 0.105, 0.032, 1.15])),
            (LAID, Line(&[[0.44, 0.92], [0.34, 0.99]], [0.032, 0.03])),
            (LAID, Line(&[[0.56, 0.92], [0.66, 0.99]], [0.032, 0.03])),
            (LAID, Line(&[[0.46, 0.16], [0.3, 0.03]], [0.032, 0.032])),
            (LAID, Line(&[[0.54, 0.16], [0.7, 0.03]], [0.032, 0.032])),
        ],
    ),
    // One seated.
    (
        true,
        &[
            (LAID, Disc([0.42, 0.84, 0.105])),
            (LAID, Fill(&[[0.33, 0.92], [0.42, 0.98], [0.56, 0.94], [0.62, 0.76], [0.54, 0.7], [0.52, 0.86]])),
            (LAID, Fill(&[[0.34, 0.7], [0.56, 0.72], [0.66, 0.52], [0.66, 0.3], [0.84, 0.18], [0.84, 0.06], [0.18, 0.06], [0.18, 0.14], [0.4, 0.22], [0.36, 0.44]])),
            (LAID, Line(&[[0.38, 0.64], [0.22, 0.48], [0.1, 0.62]], [0.045, 0.03])),
            (LAID, Line(&[[0.38, 0.4], [0.2, 0.34], [0.22, 0.14]], [0.055, 0.045])),
            (CUT, Line(&[[0.42, 0.44], [0.56, 0.3], [0.7, 0.2]], [0.012, 0.01])),
        ],
    ),
    // A folded cloth, a cross, a bolt.
    (
        false,
        &[
            (LAID, Line(&[[0.3, 0.05], [0.3, 0.92], [0.4, 0.97], [0.5, 0.92], [0.5, 0.52]], [0.045, 0.04])),
            (LAID, Line(&[[0.66, 0.8], [0.94, 0.8]], [0.04, 0.04])),
            (LAID, Line(&[[0.8, 0.66], [0.8, 0.94]], [0.02, 0.02])),
            (LAID, Line(&[[0.62, 0.24], [0.96, 0.24]], [0.03, 0.03])),
            (LAID, Disc([0.72, 0.24, 0.05])),
            (LAID, Disc([0.86, 0.24, 0.05])),
        ],
    ),
    // A forearm, two strokes.
    (
        false,
        &[
            (LAID, Line(&[[0.03, 0.62], [0.05, 0.84]], [0.045, 0.05])),
            (LAID, Line(&[[0.04, 0.64], [0.36, 0.6], [0.7, 0.62]], [0.055, 0.04])),
            (LAID, Fill(&[[0.68, 0.66], [0.84, 0.72], [0.97, 0.66], [0.97, 0.58], [0.68, 0.57]])),
            (LAID, Line(&[[0.08, 0.3], [0.92, 0.3]], [0.03, 0.03])),
            (LAID, Line(&[[0.08, 0.16], [0.92, 0.16]], [0.03, 0.03])),
        ],
    ),
    // A god's flag, strokes.
    (
        false,
        &[
            (LAID, Line(&[[0.36, 0.04], [0.36, 0.97]], [0.035, 0.035])),
            (LAID, Fill(&[[0.36, 0.97], [0.8, 0.9], [0.82, 0.76], [0.36, 0.8]])),
            (CUT, Line(&[[0.42, 0.88], [0.78, 0.83]], [0.01, 0.01])),
            (LAID, Line(&[[0.62, 0.52], [0.62, 0.1]], [0.04, 0.04])),
            (LAID, Line(&[[0.84, 0.52], [0.84, 0.1]], [0.04, 0.04])),
        ],
    ),
    // A sieve, a loaf.
    (
        false,
        &[
            (LAID, Ring([0.5, 0.62, 0.28, 0.04, 1.0])),
            (LAID, Line(&[[0.328, 0.538], [0.672, 0.438]], [0.02, 0.02])),
            (LAID, Line(&[[0.28, 0.67], [0.72, 0.57]], [0.02, 0.02])),
            (LAID, Line(&[[0.328, 0.802], [0.672, 0.702]], [0.02, 0.02])),
            (LAID, Fill(&[[0.28, 0.05], [0.72, 0.05], [0.66, 0.17], [0.5, 0.23], [0.34, 0.17]])),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    /// Each sign is there whole, clear of its place's edges, and none of them is another.
    #[test]
    fn each_sign_is_whole_and_its_own() {
        let all: Vec<Vec<u8>> = SIGNS.iter().map(drawn).collect();
        let [w, h] = SIGN;
        for (n, s) in all.iter().enumerate() {
            let raised = s.iter().filter(|v| **v > 127).count() as f64 / (w * h) as f64;
            assert!((0.08..0.6).contains(&raised), "sign {n}: {raised}");
            assert!((0..w * h).all(|k| (k / w > 0 && k / w < h - 1 && k % w > 0 && k % w < w - 1) || s[k] < 146), "sign {n}: cut off");
            for (m, other) in all.iter().enumerate().skip(n + 1) {
                let apart = s.iter().zip(other).filter(|(a, b)| (**a > 127) != (**b > 127)).count() as f64 / (w * h) as f64;
                assert!(apart > 0.06, "signs {n} and {m}: {apart}");
            }
        }
        assert_eq!(picture().len(), PX[0] * PX[1]);
    }
}
