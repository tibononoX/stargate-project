//! What is laid on the Tel'tak's sheets, in shares of each: its gold inlays, its engraved lines, its seams, its windows. Their places are the owner's pictures',
//! cast on the sheets through the cameras worked out for them; their curves are drawn clean, and the inlays' pattern is the game's own (teltak.wgsl).
use super::line::{Line, Over, mix};
use super::low::PANES;
use super::paint::{BELLY, DARK, EDGE, FRAME, GOLD, NOSE, PALE, SIGNS};
use super::shape::{NOSE_BLUE, NOSE_FOOT, NOSE_GOLD, NOSE_SEAM, OPEN, OPEN_LOW, cut_at, found, told};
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
            self.all.push(self.sheet.ruled(&round, 2.0 * RIM, Laid::Painted(EDGE, mat::RIDGE)));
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
            self.all.push(self.sheet.ruled(&line, wide, Laid::Painted(col, if col == DARK { mat::GAP } else { mat::RIDGE })));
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
            self.all.push(self.sheet.ruled(&round, 0.11, Laid::Painted(FRAME, mat::RIDGE)));
        }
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
        &[[0.985, 0.42], [0.9701, 0.3702], [0.9582, 0.3196], [0.9495, 0.2681], [0.9441, 0.2159], [0.9423, 0.1629], [0.9441, 0.1092], [0.9492, 0.0548], [0.957, 0.0]],
    ]);
    m.inlay(&[
        &[[0.965, 0.872], [0.9386, 0.8823], [0.9123, 0.8931], [0.8859, 0.9045], [0.8594, 0.9165], [0.8328, 0.9292], [0.806, 0.9428], [0.7791, 0.957], [0.752, 0.972]],
        &[[0.752, 0.972], [0.965, 0.972]],
    ]);
    m.filled(&[&[[0.972, 0.0], [1.0, 0.0]], &[[1.0, 1.0], [0.972, 1.0]]], PALE);
    m.lines(&[
        &[[0.8, 0.173], [0.64, 0.1801], [0.4802, 0.189], [0.3205, 0.1998], [0.1605, 0.2127], [0.0, 0.228]],
        &[[0.8, 0.191], [0.6399, 0.1987], [0.4798, 0.2083], [0.3198, 0.2199], [0.1601, 0.2336], [0.0, 0.25]],
        &[[0.076, 0.26], [0.0569, 0.3667], [0.0542, 0.454], [0.0629, 0.5243], [0.0852, 0.5788], [0.1248, 0.6188], [0.186, 0.6453], [0.272, 0.6604], [0.385, 0.667]],
        &[[0.046, 0.26], [0.0192, 0.3756], [0.0147, 0.4692], [0.0248, 0.5438], [0.0507, 0.6009], [0.0957, 0.6418], [0.1629, 0.6682], [0.2541, 0.683], [0.37, 0.69]],
        &[[0.503, 0.0], [0.5177, 0.1273], [0.5481, 0.2431], [0.5816, 0.3561], [0.6063, 0.471], [0.6164, 0.59], [0.6084, 0.7159], [0.58, 0.8519], [0.533, 1.0]],
        &[[0.935, 0.375], [0.8555, 0.4335], [0.7819, 0.4968], [0.7135, 0.5649], [0.649, 0.6381], [0.5866, 0.7174], [0.5244, 0.8037], [0.4615, 0.8981], [0.4, 1.0]],
        &[[0.49, 0.691], [0.5876, 0.6995], [0.6848, 0.7089], [0.7821, 0.7194], [0.878, 0.7312], [0.972, 0.744]],
        &[[0.485, 0.715], [0.5846, 0.7228], [0.6836, 0.7315], [0.782, 0.7415], [0.878, 0.7527], [0.972, 0.765]],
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
    // (The seam it is cut in, straight along the ship but for its arch over the hatch; the groove its foot ends at, over the hinge.)
    let seam: Vec<P2> = (0..=24)
        .map(|k| {
            let v = f64::from(k) / 24.0;
            let (mut lo, mut hi) = (0.2, 0.9);
            for _ in 0..30 {
                let mid = (lo + hi) / 2.0;
                let p = told(over(mid, v));
                if p[0] < cut_at([p[2], p[1]]) { lo = mid } else { hi = mid }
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
    m.line(
        &[[0.962, 0.0], [0.9576, 0.1172], [0.955, 0.2362], [0.9543, 0.3572], [0.9557, 0.4803], [0.9594, 0.6057], [0.9657, 0.7339], [0.9751, 0.8652], [0.988, 1.0]],
        SEAM * 0.6,
        DARK,
    );
    m.lines(&[
        &[[0.0, 0.59], [0.0662, 0.6521], [0.1222, 0.6799], [0.1745, 0.6892], [0.2254, 0.6886], [0.2754, 0.6801], [0.3245, 0.665], [0.3727, 0.6447], [0.42, 0.62]],
        &[[0.08, 0.535], [0.1555, 0.5655], [0.2191, 0.5514], [0.2737, 0.5083], [0.3197, 0.4415], [0.3575, 0.3551], [0.3873, 0.2516], [0.4095, 0.1326], [0.425, 0.0]],
        &[[0.165, 0.437], [0.2117, 0.4384], [0.2536, 0.4204], [0.2909, 0.3859], [0.3232, 0.3363], [0.3504, 0.2726], [0.3724, 0.1951], [0.3888, 0.1042], [0.4, 0.0]],
        &[[0.735, 0.0], [0.7596, 0.0665], [0.7849, 0.1323], [0.8107, 0.1965], [0.8373, 0.2602], [0.8646, 0.3226], [0.8924, 0.383], [0.9206, 0.4411], [0.95, 0.499]],
    ]);
}
/// The side before the wing: the bright edge it stands over the nose by.
pub fn side(m: &mut Marks) {
    m.line(&[[0.008, 0.0], [0.008, 0.5], [0.008, 1.0]], SEAM, PALE);
}
pub fn back(m: &mut Marks) {
    // (The eye in its middle, the gable at its top, the lens in its corner.)
    m.plates(&[&[[0.0, 0.537], [0.2, 0.545], [0.4, 0.565], [0.575, 0.592]], &[[0.575, 0.592], [0.50, 0.618], [0.36, 0.647], [0.19, 0.668], [0.0, 0.679]]]);
    m.plates(&[
        &[[0.0, 0.025], [0.915, 0.025]],
        &[[0.915, 0.34], [0.8697, 0.3174], [0.8115, 0.2971], [0.7355, 0.2794], [0.6351, 0.2652], [0.5058, 0.2551], [0.3508, 0.2496], [0.1795, 0.2482], [0.0, 0.25]],
    ]);
    m.plates(&[&[[0.262, 0.952], [0.385, 0.912], [0.512, 0.877], [0.673, 0.851], [0.847, 0.842], [0.968, 0.85]], &[[0.968, 0.962], [0.262, 0.962]]]);
    m.filled(&[&[[0.976, 0.0], [1.0, 0.0]], &[[1.0, 1.0], [0.976, 1.0]]], PALE);
    m.line(&[[0.0, 0.285], [0.2396, 0.2825], [0.4625, 0.2871], [0.644, 0.3008], [0.7701, 0.3229], [0.8536, 0.3511], [0.9101, 0.3837], [0.9491, 0.4202], [0.976, 0.46]], 0.12, PALE);
    m.line(&[[0.615, 0.295], [0.5989, 0.3746], [0.588, 0.4553], [0.5805, 0.5368], [0.5751, 0.6184], [0.571, 0.7]], 0.14, PALE);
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
        &[[0.48, 0.0], [0.3806, 0.0841], [0.2839, 0.1664], [0.1912, 0.2465], [0.0963, 0.3306], [0.0, 0.42]],
        &[[0.575, 0.0], [0.5894, 0.1284], [0.6062, 0.2557], [0.6262, 0.3817], [0.6542, 0.5036], [0.69, 0.62]],
        &[[0.14, 1.0], [0.2066, 0.8895], [0.2879, 0.7963], [0.3873, 0.7202], [0.4989, 0.6564], [0.6183, 0.6044], [0.7428, 0.5619], [0.8708, 0.526], [1.0, 0.5]],
    ]);
}
pub fn wing_aft(m: &mut Marks) {
    m.inlay(&[
        &[[0.03, 0.565], [0.0751, 0.5909], [0.1202, 0.6198], [0.1652, 0.6538], [0.2104, 0.6941], [0.2559, 0.7414], [0.3019, 0.7975], [0.3495, 0.8663], [0.4, 0.95]],
        &[[0.40, 0.95], [0.03, 0.95]],
    ]);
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
    // (Straight between its corners in space, whatever the sheet does there.)
    let pane = PANES[which];
    let mut round: Vec<P2> = Vec::new();
    for (k, p) in pane.iter().enumerate() {
        round.extend([0.0, 0.5].map(|t| found(over, mix(*p, pane[(k + 1) % pane.len()], t))));
    }
    m.all.push(m.sheet.filled(&round, Laid::Sunk(SIGNS, mat::SIGNS, DEEP[m.level])));
    round.push(round[0]);
    if m.level < 2 {
        m.all.push(m.sheet.ruled(&round, 0.09, Laid::Painted(FRAME, mat::RIDGE)));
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
/// The windshield's pane, see-through.
pub fn shield(m: &mut Marks, _: &Over) {
    m.all.push(m.sheet.filled(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], Laid::Pane(0.0, 0.0)));
}
