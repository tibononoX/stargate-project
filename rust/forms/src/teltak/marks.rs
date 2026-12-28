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
/// How many places a curve is drawn by at each level; one round its gold, whose bends are seen from by it (the owner, 2026-12-28: "less rugged").
const ALONG: [usize; 4] = [20, 12, 8, 5];
const ROUND: [usize; 4] = [24, 12, 8, 5];

/// A smooth curve through some places of a sheet, by so many pieces: shorter ones where it bends more.
fn curve(through: &[P2], n: usize) -> Vec<P2> {
    const FINE: usize = 240;
    let line = Line::through(&through.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<V3>>());
    let all: Vec<P2> = (0..=FINE).map(|k| line.at(k as f64 / FINE as f64)).map(|p| [p[0], p[1]]).collect();
    // (How long it is, and how far it turns, up to each: a piece's worth is half the one, half the other.)
    let way = |k: usize| (all[k + 1][1] - all[k][1]).atan2(all[k + 1][0] - all[k][0]);
    let mut far = vec![[0.0; 2]; FINE + 1];
    for k in 1..=FINE {
        let turns = if k < FINE { (way(k) - way(k - 1)).sin().abs() } else { 0.0 };
        far[k] = [far[k - 1][0] + (all[k][0] - all[k - 1][0]).hypot(all[k][1] - all[k - 1][1]), far[k - 1][1] + turns];
    }
    let [long, turned] = far[FINE].map(|v| v.max(1e-9));
    let worth = |k: usize| 0.5 * far[k][0] / long + 0.5 * if turned > 0.05 { far[k][1] / turned } else { far[k][0] / long };
    (0..=n).map(|i| (0..FINE).find(|k| worth(*k) >= i as f64 / n as f64 - 1e-9).unwrap_or(FINE)).map(|k| all[k]).collect()
}
/// An outline of several curves, each from where the last ended.
fn outline(of: &[&[P2]], n: usize) -> Vec<P2> {
    let mut all: Vec<P2> = Vec::new();
    for part in of {
        let next = if part.len() > 2 { curve(part, n) } else { part.to_vec() };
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
    /// A gold inlay, dark round it: of strokes that run in bundles, or of plates.
    fn inlay(&mut self, of: &[&[P2]]) {
        self.gold(of, mat::GOLD);
    }
    fn plates(&mut self, of: &[&[P2]]) {
        self.gold(of, mat::PLATES);
    }
    /// One of both, as most of the model's are (the owner, 2026-12-28: "There's actually two different patterns of gold outside"): of strokes, but of plates in all that `past` goes round; a dark line
    /// between, along the first of its sides.
    fn parted(&mut self, of: &[&[P2]], past: &[P2]) {
        let (from, deep) = (self.all.len(), DEEP[self.level]);
        self.inlay(of);
        let whole = &self.all[from];
        let plates = Laid::Sunk(GOLD, mat::PLATES, deep);
        let plates = self.sheet.filled(past, plates).within(whole, plates);
        let seam = Laid::Sunk(DARK, mat::GAP, deep);
        let seam = self.sheet.ruled(&past[..2], SEAM, seam).within(whole, seam);
        self.all.splice(from..from, [seam, plates]);
    }
    fn gold(&mut self, of: &[&[P2]], what: f64) {
        let mut round = self.floor(of, what);
        round.push(round[0]);
        self.rim(&round);
    }
    /// One of plates that goes on past its sheet's own edges, from its first curve's start to that one's end: no rim but along that.
    fn through(&mut self, of: &[&[P2]]) {
        let round = self.floor(of, mat::PLATES);
        let first = curve(of[0], ROUND[self.level]).len();
        self.rim(&round[..first.min(round.len())]);
    }
    fn floor(&mut self, of: &[&[P2]], what: f64) -> Vec<P2> {
        let o = outline(of, ROUND[self.level]);
        self.all.push(self.sheet.filled(&o, Laid::Sunk(GOLD, what, DEEP[self.level])));
        o
    }
    fn rim(&mut self, round: &[P2]) {
        if self.level < 2 {
            self.all.push(self.sheet.ruled(round, 2.0 * RIM, Laid::Painted(EDGE, mat::RIDGE)));
        }
    }
    fn line(&mut self, through: &[P2], wide: f64, col: V3) {
        // (Thinner than a pixel from as far as the coarsest serves.)
        if self.level < 3 {
            let line = if through.len() > 2 {
                curve(through, ALONG[self.level])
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
        let o = outline(of, ALONG[self.level]);
        self.all.push(self.sheet.filled(&o, Laid::Painted(col, mat::STONE)));
    }
    /// A long dark hollow.
    pub fn hollow(&mut self, of: &[Vec<P2>; 2], deep: f64) {
        let o = outline(&[&of[0], &of[1]], ALONG[self.level]);
        self.all.push(self.sheet.filled(&o, Laid::Sunk(DARK, mat::GAP, if self.level < 2 { deep } else { 0.0 })));
    }
}

pub fn flank(m: &mut Marks) {
    // (The crescent; the one along the ridge from the top; the lens in the back corner.)
    m.parted(
        &[
            &[
                [0.218, 0.293],
                [0.303, 0.329],
                [0.365, 0.381],
                [0.415, 0.441],
                [0.458, 0.505],
                [0.494, 0.569],
                [0.504, 0.638],
                [0.494, 0.695],
                [0.46, 0.731],
                [0.394, 0.769],
                [0.278, 0.807],
                [0.146, 0.835],
                [0.0, 0.85],
            ],
            &[
                [0.0, 0.804],
                [0.111, 0.781],
                [0.217, 0.743],
                [0.307, 0.703],
                [0.379, 0.653],
                [0.424, 0.593],
                [0.422, 0.531],
                [0.396, 0.466],
                [0.349, 0.403],
                [0.285, 0.337],
                [0.224, 0.288],
            ],
        ],
        &[[0.332, 0.665], [0.53, 0.693], [0.527, 0.886], [0.0, 0.888], [0.0, 0.757], [0.246, 0.697]],
    );
    m.parted(
        &[
            &[[0.802, 0.0], [0.792, 0.049], [0.788, 0.102], [0.792, 0.157], [0.81, 0.214], [0.848, 0.266], [0.897, 0.314], [0.948, 0.362], [0.999, 0.413]],
            &[[0.993, 0.417], [0.966, 0.37], [0.94, 0.323], [0.923, 0.272], [0.917, 0.219], [0.917, 0.165], [0.92, 0.111], [0.93, 0.055], [0.946, 0.0]],
        ],
        &[[0.745, 0.166], [0.998, 0.201], [0.996, 0.467], [0.734, 0.474]],
    );
    m.inlay(&[
        &[[0.966, 0.875], [0.94, 0.883], [0.913, 0.891], [0.887, 0.901], [0.86, 0.912], [0.834, 0.924], [0.807, 0.937], [0.781, 0.95], [0.755, 0.964]],
        &[[0.754, 0.963], [0.965, 0.97]],
    ]);
    m.filled(&[&[[0.972, 0.0], [1.0, 0.0]], &[[1.0, 1.0], [0.972, 1.0]]], PALE);
    m.lines(&[
        &[[0.8, 0.173], [0.64, 0.181], [0.479, 0.192], [0.319, 0.206], [0.158, 0.224], [0.0, 0.245]],
        &[[0.8, 0.193], [0.64, 0.2], [0.479, 0.211], [0.32, 0.219], [0.161, 0.221], [0.0, 0.217]],
        &[[0.085, 0.258], [0.062, 0.365], [0.053, 0.454], [0.059, 0.526], [0.088, 0.58], [0.133, 0.615], [0.197, 0.637], [0.282, 0.651], [0.393, 0.659]],
        &[[0.032, 0.261], [0.004, 0.377], [0.003, 0.471], [0.024, 0.544], [0.06, 0.598], [0.106, 0.636], [0.175, 0.658], [0.267, 0.671], [0.38, 0.679]],
        &[[0.504, 0.0], [0.52, 0.126], [0.554, 0.239], [0.589, 0.351], [0.614, 0.465], [0.628, 0.582], [0.619, 0.707], [0.584, 0.845], [0.527, 1.0]],
        &[[0.932, 0.372], [0.849, 0.427], [0.771, 0.488], [0.705, 0.556], [0.645, 0.63], [0.588, 0.71], [0.525, 0.798], [0.461, 0.894], [0.4, 1.0]],
        &[[0.493, 0.689], [0.588, 0.7], [0.682, 0.712], [0.777, 0.726], [0.873, 0.738], [0.967, 0.751]],
        &[[0.488, 0.714], [0.589, 0.717], [0.69, 0.722], [0.788, 0.731], [0.881, 0.747], [0.971, 0.765]],
    ]);
}
/// Where the panel's seam crosses the brow, or what of that goes on under the rear shell.
fn seam(over: &Over) -> Vec<P2> {
    let across = |v: f64| {
        let (mut lo, mut hi) = (0.2, 0.9);
        for _ in 0..30 {
            let mid = (lo + hi) / 2.0;
            let p = told(over(mid, v));
            if p[0] < cut_at([p[2], p[1]]) { lo = mid } else { hi = mid }
        }
        lo
    };
    (0..=24).map(|k| f64::from(k) / 24.0).map(|v| [across(v), v]).collect()
}
pub fn tail(m: &mut Marks, over: &Over) {
    m.line(&seam(over), SEAM, DARK);
}
pub fn brow(m: &mut Marks, over: &Over) {
    let seam = seam(over);
    m.through(&[
        &[[0.0, 0.612], [0.035, 0.597], [0.064, 0.562], [0.089, 0.512], [0.119, 0.441], [0.145, 0.3], [0.156, 0.121], [0.147, 0.045], [0.145, 0.0]],
        &[[0.0, 0.0], [0.0, 0.612]],
    ]);
    // (Strokes over the seam, plates under it.)
    let past: Vec<P2> = [[0.995, 1.0], [0.995, 0.5]].into_iter().chain(seam.iter().copied().filter(|q| q[1] >= 0.5)).collect();
    m.parted(
        &[
            &[
                [0.15, 0.994],
                [0.17, 0.939],
                [0.205, 0.871],
                [0.256, 0.793],
                [0.313, 0.711],
                [0.373, 0.634],
                [0.438, 0.572],
                [0.505, 0.534],
                [0.571, 0.541],
                [0.638, 0.6],
                [0.711, 0.702],
                [0.773, 0.807],
                [0.817, 0.958],
            ],
            &[[0.822, 0.957], [0.146, 0.988]],
        ],
        &past,
    );
    // (Over the inlays too, on their floor there: laid before them.)
    // (Wider there: that floor is seen aslant past the edge over it.)
    let from = m.all.len();
    m.line(&seam, 2.2 * SEAM, DARK);
    if m.all.len() > from {
        let floor = Laid::Sunk(DARK, mat::GAP, DEEP[m.level]);
        let crossed: Vec<Mark> = m.all[..from].iter().filter(|i| matches!(i.what, Laid::Sunk(..))).map(|i| m.all[from].within(i, floor)).collect();
        m.all.truncate(from);
        m.line(&seam, SEAM, DARK);
        m.all[..].rotate_right(1);
        m.all.splice(0..0, crossed);
    }
    m.line(&[[1.0, 0.0], [1.0, 0.5], [1.0, 1.0]], SEAM, DARK);
    m.lines(&[
        &[[0.0, 0.66], [0.056, 0.667], [0.11, 0.672], [0.165, 0.675], [0.218, 0.684], [0.271, 0.685], [0.32, 0.665], [0.365, 0.628], [0.411, 0.592]],
        &[[0.072, 0.597], [0.15, 0.617], [0.217, 0.599], [0.272, 0.55], [0.317, 0.476], [0.351, 0.383], [0.375, 0.272], [0.387, 0.145], [0.395, 0.03], [0.398, 0.0]],
        &[[0.149, 0.468], [0.197, 0.465], [0.239, 0.443], [0.276, 0.404], [0.307, 0.353], [0.333, 0.288], [0.354, 0.21], [0.366, 0.117], [0.377, 0.031], [0.381, 0.0]],
        &[[0.735, 0.0], [0.764, 0.068], [0.794, 0.135], [0.824, 0.2], [0.852, 0.258], [0.880, 0.317], [0.911, 0.383], [0.951, 0.468], [0.992, 0.557]],
    ]);
}
/// Round its fore edge, that seam goes on.
pub fn brow_edge(m: &mut Marks, over: &Over) {
    let at = seam(over)[24][0];
    m.line(&[[at, 0.0], [at, 0.5], [at, 1.0]], SEAM, DARK);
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
    m.parted(
        &[
            &[[0.455, 0.985], [0.487, 0.9], [0.54, 0.805], [0.62, 0.725], [0.735, 0.65], [0.895, 0.585]],
            &[[0.895, 0.585], [0.905, 0.72], [0.905, 0.86], [0.905, 0.985]],
            &[[0.905, 0.985], [0.455, 0.985]],
        ],
        &[[0.38, 0.78], [0.95, 0.752], [0.95, 1.0], [0.38, 1.0]],
    );
    // (The pale rim it ends in by its other half, a thin crease before that.)
    m.line(&[[0.918, 0.03], [0.918, 0.35], [0.918, 0.70], [0.918, 0.985]], 0.028, DARK);
    m.line(&[[0.962, 0.0], [0.962, 0.35], [0.962, 0.70], [0.962, 1.0]], 0.13, PALE);
    m.lines(&[
        &[[0.37, 0.0], [0.322, 0.051], [0.235, 0.15], [0.13, 0.265], [0.036, 0.362], [0.0, 0.395]],
        &[[0.455, 0.0], [0.472, 0.05], [0.505, 0.172], [0.537, 0.297], [0.562, 0.423], [0.588, 0.547], [0.614, 0.66]],
        &[[0.1, 1.0], [0.125, 0.965], [0.165, 0.905], [0.235, 0.825], [0.335, 0.75], [0.45, 0.686], [0.575, 0.622], [0.7, 0.605], [0.84, 0.585], [1.0, 0.572]],
    ]);
}
pub fn wing_aft(m: &mut Marks) {
    m.parted(
        &[
            &[[0.015, 0.59], [0.057, 0.61], [0.098, 0.634], [0.142, 0.662], [0.184, 0.697], [0.231, 0.74], [0.277, 0.795], [0.331, 0.862], [0.392, 0.955]],
            &[[0.392, 0.955], [0.015, 0.955]],
        ],
        &[[0.0, 0.757], [0.43, 0.737], [0.44, 0.98], [0.0, 0.98]],
    );
    m.lines(&[&[[0.0, 0.366], [0.18, 0.455], [0.42, 0.555], [0.735, 0.82], [0.81, 1.0]]]);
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
    // (Its rim itself: a bright line along that; its gold's foot over it, higher than that is let in, or its floor would come out under the belly.)
    foot.iter_mut().for_each(|q| q[1] = 0.498);
    m.line(&foot, SEAM, EDGE);
    for q in &mut foot {
        let high = |v: f64| told(over(q[0], v))[1];
        let (mut a, mut b, rim) = (0.3, 0.498, high(0.498));
        for _ in 0..20 {
            let mid = (a + b) / 2.0;
            if high(mid) > rim + 0.06 { a = mid } else { b = mid }
        }
        q[1] = a;
    }
    seam[NOSE_SEAM.len() - 1] = foot[0];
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
