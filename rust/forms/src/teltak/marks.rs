//! What is laid on the Tel'tak's sheets, in shares of each: its gold inlays, its engraved lines, its seams, its windows. Their places are the owner's pictures',
//! cast on the sheets through the cameras worked out for them; their curves are drawn clean, and the inlays' pattern is the game's own (teltak.wgsl).
use super::line::{Line, Over, mix};
use super::low::PANES;
use super::paint::{BELLY, DARK, EDGE, FRAME, GOLD, NOSE, PALE, SIGNS};
use super::shape::{CUT, NOSE_BLUE, NOSE_FOOT, NOSE_GOLD, NOSE_SEAM, OPEN, OPEN_LOW, SIDE_PANE, SIDE_PANE_AFT, found, placed};
use super::sheet::{Laid, Mark, Sheet};
use crate::jumper::mesh::{Level, mat};
use crate::jumper::{P2, V3};

/// How deep an inlay is let in at each level (0: laid flush); how wide an engraved line is, the dark round an inlay, a seam.
const DEEP: [f64; 4] = [0.05, 0.05, 0.0, 0.0];
const LINE: f64 = 0.07;
const RIM: f64 = 0.035;
const SEAM: f64 = 0.05;
/// How many places a curve is drawn by at each level.
const ALONG: [usize; 4] = [20, 12, 8, 5];

/// A smooth curve through some places of a sheet.
fn curve(through: &[P2], level: Level) -> Vec<P2> {
    let line = Line::through(&through.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<V3>>());
    let n = ALONG[level];
    (0..=n).map(|k| line.at(k as f64 / n as f64)).map(|p| [p[0], p[1]]).collect()
}
/// An outline of several curves, each from where the last ended.
fn outline(of: &[&[P2]], level: Level) -> Vec<P2> {
    let mut all: Vec<P2> = Vec::new();
    for part in of {
        let next = if part.len() > 2 { curve(part, level) } else { part.to_vec() };
        all.extend(next.into_iter().filter(|q| q.iter().all(|v| v.is_finite())));
    }
    all.dedup_by(|a, b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-6);
    while all.len() > 1 && (0..2).all(|k| (all[0][k] - all[all.len() - 1][k]).abs() < 1e-6) {
        all.pop();
    }
    all
}
/// The marks of one sheet, being told.
pub struct Marks<'a> {
    pub sheet: &'a Sheet,
    pub level: Level,
    pub all: Vec<Mark>,
}
impl<'a> Marks<'a> {
    pub fn of(sheet: &'a Sheet, level: Level) -> Marks<'a> {
        Marks { sheet, level, all: Vec::new() }
    }
    /// A gold inlay, dark round it: of bent strokes and bars, or of plates.
    fn inlay(&mut self, of: &[&[P2]]) {
        self.gold(of, mat::GOLD);
    }
    fn plates(&mut self, of: &[&[P2]]) {
        self.gold(of, mat::PLATES);
    }
    fn gold(&mut self, of: &[&[P2]], what: f64) {
        let o = outline(of, self.level);
        self.all.push(self.sheet.filled(&o, Laid::Sunk(GOLD, what, DEEP[self.level])));
        if self.level < 2 {
            let mut round = o.clone();
            round.push(o[0]);
            self.all.push(self.sheet.ruled(&round, 2.0 * RIM, Laid::Painted(EDGE, mat::STONE)));
        }
    }
    fn line(&mut self, through: &[P2], wide: f64, col: V3) {
        // (Thinner than a pixel from as far as the coarsest serves.)
        if self.level < 3 {
            let line = if through.len() > 2 {
                curve(through, self.level)
            } else {
                (0..=8).map(|k| f64::from(k) / 8.0).map(|t| [0, 1].map(|n| through[0][n] + (through[1][n] - through[0][n]) * t)).collect()
            };
            self.all.push(self.sheet.ruled(&line, wide, Laid::Painted(col, if col == DARK { mat::GAP } else { mat::STONE })));
        }
    }
    fn lines(&mut self, all: &[&[P2]]) {
        for l in all {
            self.line(l, LINE, PALE);
        }
    }
    fn filled(&mut self, of: &[&[P2]], col: V3) {
        let o = outline(of, self.level);
        self.all.push(self.sheet.filled(&o, Laid::Painted(col, mat::STONE)));
    }
    /// A long dark hollow, a rim round it.
    pub fn hollow(&mut self, of: &[Vec<P2>; 2], deep: f64) {
        let o = outline(&[&of[0], &of[1]], self.level);
        self.all.push(self.sheet.filled(&o, Laid::Sunk(DARK, mat::GAP, if self.level < 2 { deep } else { 0.0 })));
        if self.level < 2 {
            let round: Vec<P2> = o.iter().chain([&o[0]]).copied().collect();
            self.all.push(self.sheet.ruled(&round, 0.11, Laid::Painted(FRAME, mat::STONE)));
        }
    }
    fn window(&mut self, over: &Over, corners: &[V3], what: Laid) {
        let o: Vec<P2> = corners.iter().map(|p| found(over, *p)).collect();
        self.all.push(self.sheet.filled(&o, what));
    }
}

pub fn flank(m: &mut Marks) {
    // (The crescent; the one along the ridge from the top; the lens in the back corner.)
    m.inlay(&[
        &[
            [0.22, 0.292],
            [0.30, 0.333],
            [0.36, 0.386],
            [0.411, 0.446],
            [0.455, 0.51],
            [0.486, 0.575],
            [0.495, 0.645],
            [0.485, 0.70],
            [0.452, 0.735],
            [0.39, 0.77],
            [0.28, 0.807],
            [0.15, 0.835],
            [0.0, 0.852],
        ],
        &[[0.0, 0.812], [0.11, 0.786], [0.21, 0.75], [0.30, 0.708], [0.367, 0.657], [0.402, 0.60], [0.402, 0.54], [0.382, 0.475], [0.34, 0.41], [0.28, 0.341], [0.22, 0.292]],
    ]);
    m.plates(&[
        &[[0.80, 0.0], [0.784, 0.05], [0.777, 0.104], [0.784, 0.16], [0.805, 0.217], [0.842, 0.27], [0.887, 0.32], [0.935, 0.37], [0.985, 0.42]],
        &[[0.985, 0.42], [0.962, 0.37], [0.95, 0.314], [0.944, 0.244], [0.944, 0.183], [0.95, 0.123], [0.957, 0.058], [0.957, 0.0]],
    ]);
    m.inlay(&[&[[0.965, 0.872], [0.92, 0.888], [0.86, 0.916], [0.80, 0.948], [0.752, 0.972]], &[[0.752, 0.972], [0.965, 0.972]]]);
    m.filled(&[&[[0.972, 0.0], [1.0, 0.0]], &[[1.0, 1.0], [0.972, 1.0]]], PALE);
    m.lines(&[
        &[[0.80, 0.173], [0.583, 0.184], [0.349, 0.20], [0.0, 0.228]],
        &[[0.80, 0.191], [0.589, 0.202], [0.354, 0.218], [0.0, 0.25]],
        &[[0.076, 0.26], [0.064, 0.34], [0.058, 0.435], [0.062, 0.533], [0.085, 0.60], [0.213, 0.645], [0.385, 0.667]],
        &[[0.046, 0.26], [0.026, 0.34], [0.019, 0.446], [0.026, 0.547], [0.052, 0.627], [0.189, 0.666], [0.37, 0.69]],
        &[[0.503, 0.0], [0.520, 0.114], [0.554, 0.21], [0.588, 0.343], [0.607, 0.488], [0.609, 0.62], [0.598, 0.711], [0.575, 0.83], [0.533, 1.0]],
        &[[0.935, 0.375], [0.829, 0.446], [0.752, 0.518], [0.676, 0.604], [0.596, 0.711], [0.499, 0.85], [0.40, 1.0]],
        &[[0.49, 0.691], [0.684, 0.712], [0.848, 0.732], [0.972, 0.744]],
        &[[0.485, 0.715], [0.65, 0.734], [0.814, 0.753], [0.972, 0.765]],
    ]);
}
pub fn brow(m: &mut Marks, over: &Over) {
    m.inlay(&[&[[0.0, 0.525], [0.04, 0.52], [0.075, 0.507], [0.108, 0.475], [0.141, 0.411], [0.172, 0.27], [0.195, 0.09], [0.20, 0.0]], &[[0.0, 0.0], [0.0, 0.525]]]);
    m.inlay(&[
        &[
            [0.145, 0.955],
            [0.165, 0.895],
            [0.20, 0.825],
            [0.25, 0.745],
            [0.31, 0.667],
            [0.374, 0.603],
            [0.44, 0.556],
            [0.505, 0.536],
            [0.565, 0.552],
            [0.624, 0.612],
            [0.692, 0.706],
            [0.755, 0.80],
            [0.812, 0.955],
        ],
        &[[0.812, 0.955], [0.145, 0.955]],
    ]);
    // (The seam it is cut in, straight along the ship; the groove its foot ends at, over the hinge.)
    let seam: Vec<P2> = (0..=10)
        .map(|k| {
            let v = f64::from(k) / 10.0;
            let (mut lo, mut hi) = (0.2, 0.9);
            for _ in 0..30 {
                let mid = (lo + hi) / 2.0;
                if over(mid, v)[0] < placed([CUT, 0.0, 0.0])[0] { lo = mid } else { hi = mid }
            }
            [lo, v]
        })
        .collect();
    // (Over the inlays too, on their floor there: laid before them.)
    let from = m.all.len();
    m.line(&seam, SEAM, DARK);
    if m.all.len() > from {
        let floor = Laid::Sunk(DARK, mat::GAP, DEEP[m.level]);
        let crossed: Vec<Mark> = m.all[..from].iter().filter(|i| matches!(i.what, Laid::Sunk(..))).map(|i| m.all[from].within(i, floor)).collect();
        m.all[..].rotate_right(1);
        m.all.splice(0..0, crossed);
    }
    m.line(&[[0.962, 0.0], [0.957, 0.25], [0.956, 0.5], [0.964, 0.75], [0.988, 1.0]], SEAM * 0.6, DARK);
    m.lines(&[
        &[[0.0, 0.59], [0.09, 0.645], [0.179, 0.69], [0.267, 0.694], [0.349, 0.663], [0.42, 0.62]],
        &[[0.08, 0.535], [0.187, 0.553], [0.268, 0.525], [0.333, 0.418], [0.385, 0.256], [0.425, 0.0]],
        &[[0.165, 0.437], [0.234, 0.442], [0.311, 0.36], [0.366, 0.209], [0.40, 0.0]],
        &[[0.735, 0.0], [0.773, 0.127], [0.86, 0.298], [0.95, 0.499]],
    ]);
}
/// The side before the wing: the bright edge it stands over the nose by.
pub fn side(m: &mut Marks) {
    m.line(&[[0.008, 0.0], [0.008, 0.5], [0.008, 1.0]], SEAM, PALE);
}
pub fn back(m: &mut Marks) {
    // (The eye in its middle, the gable at its top, the lens in its corner.)
    m.plates(&[&[[0.0, 0.537], [0.2, 0.545], [0.4, 0.565], [0.575, 0.592]], &[[0.575, 0.592], [0.50, 0.618], [0.36, 0.647], [0.19, 0.668], [0.0, 0.679]]]);
    m.plates(&[&[[0.0, 0.025], [0.915, 0.025]], &[[0.915, 0.34], [0.86, 0.315], [0.78, 0.29], [0.65, 0.265], [0.35, 0.251], [0.0, 0.25]]]);
    m.plates(&[&[[0.262, 0.952], [0.385, 0.912], [0.512, 0.877], [0.673, 0.851], [0.847, 0.842], [0.968, 0.85]], &[[0.968, 0.962], [0.262, 0.962]]]);
    m.filled(&[&[[0.976, 0.0], [1.0, 0.0]], &[[1.0, 1.0], [0.976, 1.0]]], PALE);
    m.line(&[[0.0, 0.285], [0.35, 0.286], [0.65, 0.30], [0.80, 0.33], [0.92, 0.385], [0.976, 0.46]], 0.12, PALE);
    m.line(&[[0.615, 0.295], [0.592, 0.40], [0.578, 0.55], [0.571, 0.70]], 0.14, PALE);
    m.lines(&[
        &[[0.571, 0.692], [0.68, 0.70], [0.80, 0.714], [0.976, 0.736]],
        &[[0.571, 0.715], [0.68, 0.722], [0.80, 0.736], [0.976, 0.758]],
        &[[0.0, 0.43], [0.25, 0.425], [0.50, 0.41], [0.75, 0.375], [0.92, 0.345]],
        &[[0.976, 0.50], [0.86, 0.57], [0.72, 0.62], [0.571, 0.65]],
        &[[0.0, 0.72], [0.16, 0.712], [0.34, 0.685], [0.47, 0.64], [0.571, 0.59]],
        &[[0.34, 0.69], [0.42, 0.80], [0.50, 0.876]],
    ]);
}
pub fn wing_fore(m: &mut Marks) {
    m.inlay(&[
        &[[0.486, 0.95], [0.52, 0.86], [0.575, 0.765], [0.655, 0.68], [0.76, 0.605], [0.895, 0.555]],
        &[[0.895, 0.555], [0.91, 0.70], [0.915, 0.83], [0.92, 0.95]],
        &[[0.92, 0.95], [0.486, 0.95]],
    ]);
    m.lines(&[
        &[[0.48, 0.0], [0.32, 0.13], [0.15, 0.29], [0.0, 0.42]],
        &[[0.575, 0.0], [0.605, 0.20], [0.64, 0.40], [0.69, 0.62]],
        &[[0.14, 1.0], [0.22, 0.86], [0.327, 0.745], [0.49, 0.665], [0.677, 0.592], [0.93, 0.515], [1.0, 0.50]],
    ]);
}
pub fn wing_aft(m: &mut Marks) {
    m.inlay(&[&[[0.03, 0.565], [0.122, 0.605], [0.215, 0.70], [0.332, 0.85], [0.40, 0.95]], &[[0.40, 0.95], [0.03, 0.95]]]);
    m.lines(&[&[[0.0, 0.355], [0.197, 0.44], [0.44, 0.56], [0.74, 0.88], [0.80, 1.0]]]);
}
pub fn nose(m: &mut Marks, over: &Over) {
    // (Open under the canopy: the cockpit is there.)
    let mut open: Vec<P2> = Vec::new();
    for w in OPEN.windows(2) {
        open.extend((0..3).map(|k| f64::from(k) / 3.0).map(|t| found(over, mix(w[0], w[1], t))));
    }
    for w in OPEN_LOW.windows(2) {
        open.extend((0..3).map(|k| f64::from(k) / 3.0).map(|t| found(over, mix(w[0], w[1], t))));
    }
    let last = found(over, OPEN_LOW[OPEN_LOW.len() - 1]);
    open[0][1] = 0.0;
    open.extend([[last[0], 1.0], [1.0, 1.0], [1.0, 0.0]]);
    m.all.push(m.sheet.filled(&open, Laid::Hole));
    let of = |line: &[V3]| line.iter().map(|p| found(over, *p)).collect::<Vec<P2>>();
    let [gold, mut seam, mut foot, mut blue] = [&NOSE_GOLD[..], &NOSE_SEAM, &NOSE_FOOT, &NOSE_BLUE].map(of);
    // (Its rim itself; a bright line along that, over its gold's foot.)
    foot.iter_mut().for_each(|q| q[1] = 0.498);
    seam[NOSE_SEAM.len() - 1] = foot[0];
    m.line(&foot, SEAM, EDGE);
    let fore = [foot[foot.len() - 1], gold[0]];
    m.plates(&[&gold, &seam, &foot, &fore]);
    let last = blue.len() - 1;
    (blue[0][1], blue[last][1]) = (0.0, 1.0);
    let end = [blue[last], [0.0, 1.0]];
    m.filled(&[&[[0.0, 0.0], blue[0]], &blue, &end], NOSE);
    // (Under its rim, aft of its blue tip, as dark as the belly it goes on into.)
    m.filled(&[&[[0.0, 0.505], [1.0, 0.505]], &[[1.0, 0.505], [1.0, 1.0]], &[[1.0, 1.0], [0.0, 1.0]], &[[0.0, 1.0], [0.0, 0.505]]], BELLY);
}
/// One of the underside's two barred panes: the one in the pan's side, the one in the keel's.
pub fn barred(m: &mut Marks, over: &Over, which: usize) {
    let pane = PANES[which];
    m.window(over, pane, Laid::Sunk(SIGNS, mat::SIGNS, DEEP[m.level]));
    let mut round: Vec<P2> = pane.iter().map(|p| found(over, *p)).collect();
    round.push(round[0]);
    if m.level < 2 {
        m.all.push(m.sheet.ruled(&round, 0.09, Laid::Painted(FRAME, mat::STONE)));
    }
}
/// A skid's teeth: pale panes let in between its posts, round at their tops, a rail across them.
pub fn teeth(m: &mut Marks) {
    let many = [30, 24, 12, 0][m.level];
    let deep = DEEP[m.level];
    for k in 0..many {
        let at = |t: f64| (f64::from(k) + t) / f64::from(many);
        let arch = [[0.20, 0.34], [0.20, 0.22], [0.27, 0.12], [0.40, 0.06], [0.60, 0.06], [0.73, 0.12], [0.80, 0.22], [0.80, 0.34]].map(|[t, v]| [at(t), v]);
        let low = [[0.20, 0.42], [0.80, 0.42], [0.80, 0.93], [0.20, 0.93]].map(|[t, v]| [at(t), v]);
        for of in [&arch[..], &low[..]] {
            m.all.push(m.sheet.filled(of, Laid::Sunk(EDGE, mat::STONE, deep)));
        }
    }
}
/// The windshield's pane, see-through; the signs in the side's two windows.
pub fn shield(m: &mut Marks, _: &Over) {
    m.all.push(m.sheet.filled(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], Laid::Pane(0.0, 0.0)));
}
pub fn side_fore(m: &mut Marks, over: &Over) {
    m.window(over, &SIDE_PANE, Laid::Sunk(SIGNS, mat::SIGNS, 0.05));
}
pub fn side_aft(m: &mut Marks, over: &Over) {
    m.window(over, &SIDE_PANE_AFT, Laid::Sunk(SIGNS, mat::SIGNS, 0.05));
}
