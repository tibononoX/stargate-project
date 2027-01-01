//! The field jacket, cut from his measures: a back, two fronts closed by a zip, sleeves gathered into ribbed cuffs, a standing collar, the waist gathered into an elastic band.
use crate::body::Body;
use crate::flat::{Side, curve, long};
use crate::measured::{Measured, ends, mirrored, round_him, round_limb, slack};
use crate::sewn::{Cloth, Lay, Pattern, Piece};
use crate::v::{P, Q};

pub const SHELL: Cloth = Cloth { weight: 0.24, bend: 1.0e-4, give: 1.5e-3 };
const COLLAR: Cloth = Cloth { weight: 0.4, bend: 1.2e-3, give: 1.5e-3 };
pub const RIB: Cloth = Cloth { weight: 0.4, bend: 1e-4, give: 1.2e-2 };

pub fn side(name: &'static str, line: Vec<Q>) -> Side {
    Side { name, line }
}
pub fn mirror(line: &[Q]) -> Vec<Q> {
    line.iter().rev().map(|p| [-p[0], p[1]]).collect()
}
/// The jacket's own measures.
pub struct Cut {
    pub half: f32,
    pub under: f32,
    pub tip: Q,
    pub neck: Q,
    pub drop: f32,
    pub sleeve: f32,
    pub cap: f32,
    pub wide: f32,
    pub wrist: f32,
    pub cuff: Q,
    pub band: Q,
    pub collar: Q,
    /// How far the zip is open from the neck.
    pub open: f32,
}
fn cap(wide: f32, sleeve: f32, high: f32) -> Vec<Q> {
    let h = wide * 0.5;
    curve([h, sleeve], [h * 0.66, sleeve + 0.012], [h * 0.52, sleeve + high], [0.0, sleeve + high])
}
impl Cut {
    pub fn of(m: &Measured) -> Cut {
        let s = m.size;
        let neck = [0.086 * s, m.neck[1] - m.band() + 0.058 * s];
        let tip = [m.tip[0] + 0.03 * s, neck[1] - (m.neck[1] - m.tip[1]) - 0.004];
        let under = tip[1] - 0.262 * s;
        let half = m.chest_round * 0.25 + 0.07 * s;
        let mut cut = Cut { half, under, tip, neck, drop: 0.088 * s, sleeve: 0.0, cap: 0.105 * s, wide: 0.4 * s, wrist: 0.31 * s, cuff: [m.wrist_round + 0.024, 0.065 * s], band: [m.waist_round * 1.03, 0.055 * s], collar: [0.0, 0.06 * s], open: 0.15 * s };
        let hole = 0.5 * (long(&cut.hole(0.0)) + long(&cut.hole(0.012)));
        // (As wide as makes its head a little longer than the hole it goes in.)
        while long(&cap(cut.wide, 0.0, cut.cap)) < hole * 1.02 {
            cut.wide += 0.002;
        }
        let arm = crate::v::length(crate::v::sub(m.arm[1], m.arm[0])) + crate::v::length(crate::v::sub(m.arm[2], m.arm[1]));
        cut.sleeve = arm - 0.018 * s + 0.085 * s - cut.cuff[1] - cut.cap;
        cut.collar[0] = 2.0 * long(&cut.front_neck()) + long(&cut.back_neck());
        cut
    }
    /// The armhole, from under the arm up to the shoulder's end; cut in so much more.
    fn hole(&self, scoop: f32) -> Vec<Q> {
        curve([self.half, self.under], [self.half - 0.06, self.under + 0.004], [self.tip[0] - 0.026 - scoop, self.under + 0.1], self.tip)
    }
    /// How far from the middle each front ends at the neck: worn open, they fall apart.
    fn apart(&self) -> f32 {
        0.3 * self.neck[0]
    }
    /// From the neck's side to the middle.
    fn front_neck(&self) -> Vec<Q> {
        let [u, v] = self.neck;
        curve(self.neck, [u - 0.004, v - self.drop * 0.62], [u * 0.66, v - self.drop], [self.apart(), v - self.drop])
    }
    /// From his right to his left (seen from behind).
    fn back_neck(&self) -> Vec<Q> {
        let [u, v] = self.neck;
        curve(self.neck, [u * 0.5, v - 0.026], [-u * 0.5, v - 0.026], [-u, v])
    }
    fn back(&self) -> Vec<Side> {
        let right = vec![[self.half, 0.0], [self.half, self.under]];
        let hole = self.hole(0.0);
        vec![
            side("hem", vec![[-self.half, 0.0], [self.half, 0.0]]),
            side("side right", right.clone()),
            side("hole right", hole.clone()),
            side("shoulder right", vec![self.tip, self.neck]),
            side("neck", self.back_neck()),
            side("shoulder left", mirror(&[self.tip, self.neck])),
            side("hole left", mirror(&hole)),
            side("side left", mirror(&right)),
        ]
    }
    /// The left front (seen from ahead: on the right).
    fn front(&self) -> Vec<Side> {
        let top = self.neck[1] - self.drop;
        vec![
            side("hem", vec![[0.0, 0.0], [self.half, 0.0]]),
            side("side", vec![[self.half, 0.0], [self.half, self.under]]),
            side("hole", self.hole(0.012)),
            side("shoulder", vec![self.tip, self.neck]),
            side("neck", self.front_neck()),
            side("open", vec![[self.apart(), top], [0.0, top - self.open]]),
            side("zip", vec![[0.0, top - self.open], [0.0, 0.0]]),
        ]
    }
    fn arm(&self) -> Vec<Side> {
        let (w, c) = (self.wrist * 0.5, self.wide * 0.5);
        let under = curve([w, 0.0], [w + 0.02, self.sleeve * 0.4], [c - 0.01, self.sleeve * 0.7], [c, self.sleeve]);
        let head = cap(self.wide, self.sleeve, self.cap);
        vec![side("wrist", vec![[-w, 0.0], [w, 0.0]]), side("under a", under.clone()), side("head a", head.clone()), side("head b", mirror(&head)), side("under b", mirror(&under))]
    }
}
fn strip([l, h]: Q, top: Vec<Side>, bottom: Vec<Side>) -> Vec<Side> {
    let mut all = bottom;
    all.push(side("end a", vec![[l * 0.5, 0.0], [l * 0.5, h]]));
    all.extend(top);
    all.push(side("end b", vec![[-l * 0.5, h], [-l * 0.5, 0.0]]));
    all
}
/// A front's sides mirrored, for the right one.
pub fn other(sides: &[Side]) -> Vec<Side> {
    sides.iter().rev().map(|s| side(s.name, mirror(&s.line))).collect()
}
fn outline(sides: &[Side]) -> Vec<Q> {
    sides.iter().flat_map(|s| s.line[..s.line.len() - 1].to_vec()).collect()
}
/// Where a trunk's pieces are laid: flat before and behind him, their sides meeting beside him; `foot`: how high their lower edge, `[high, half, under]`: how high and half how wide they are, how high his arms leave them.
pub fn trunk<'a>(b: &'a Body, m: &'a Measured, foot: f32, [high, half, under]: P, ahead: f32) -> Lay<'a> {
    let up = m.neck[1] + 0.012 - foot;
    let z = m.arm[0][2];
    let deep = 0.03 + (0..12).map(|i| foot + 0.04 * i as f32).filter(|y| *y < m.neck[1] - 0.06).map(|y| (round_him(b, [0.0, y, z], if ahead > 0.0 { 0.5 } else { 0.0 }, 0.0)[2] - z).abs()).fold(0.0, f32::max);
    Box::new(move |[u, v]| {
        let near = 1.0 - (u.abs() / half).powi(6);
        let over = 1.0 - crate::v::soft(0.8, 1.0, v / high);
        let flat = [u * ahead, ahead * deep * near * (0.25 + 0.75 * over)];
        // (Below his arms it goes round him: two flat pieces would keep a sharp edge down each side.)
        let a = u / half * std::f32::consts::FRAC_PI_2;
        let round = [0.73 * half * a.sin() * ahead, ahead * deep.max(0.5 * half) * a.cos()];
        let k = crate::v::soft(under - 0.03, under - 0.14, v);
        [crate::v::lerp(flat[0], round[0], k), foot + up - slack(high - v, high, up), z + crate::v::lerp(flat[1], round[1], k)]
    })
}
fn sleeve<'a>(m: &'a Measured, c: &Cut, left: bool) -> Lay<'a> {
    let line = outline(&c.arm());
    let all = c.sleeve + c.cap;
    let arm = crate::v::length(crate::v::sub(m.arm[1], m.arm[0])) + crate::v::length(crate::v::sub(m.arm[2], m.arm[1]));
    let down = (arm - 0.018 * m.size - c.cuff[1]) / all;
    Box::new(move |[u, v]| {
        let (lo, hi) = ends(&line, v.min(all - 0.12));
        let wide = hi - lo;
        // (Seen from outside, his left sleeve has its back on the right.)
        let turn = u / wide * std::f32::consts::TAU;
        let p = round_limb(&m.arm, slack(all - v, all, all * down), -turn, wide / std::f32::consts::TAU);
        if left { p } else { mirrored(round_limb(&m.arm, slack(all - v, all, all * down), turn, wide / std::f32::consts::TAU)) }
    })
}
fn cuff<'a>(m: &'a Measured, c: &Cut, left: bool) -> Lay<'a> {
    let l = c.cuff[0];
    let arm = crate::v::length(crate::v::sub(m.arm[1], m.arm[0])) + crate::v::length(crate::v::sub(m.arm[2], m.arm[1]));
    let from = arm - 0.018 * m.size;
    Box::new(move |[u, v]| {
        let turn = u / l * std::f32::consts::TAU;
        let r = l / std::f32::consts::TAU + 0.004;
        if left { round_limb(&m.arm, from - v, -turn, r) } else { mirrored(round_limb(&m.arm, from - v, turn, r)) }
    })
}
pub fn pattern<'a>(b: &'a Body, m: &'a Measured, c: &Cut) -> Pattern<'a> {
    let piece = |name, sides, cloth, lay: Lay<'a>, gathered: &'static [&'static str]| Piece { name, sides, cloth, lay, gathered, pinned: false };
    let [l, h] = c.band;
    let quarter = l * 0.25;
    let band = strip(
        c.band,
        vec![side("front right", vec![[2.0 * quarter, h], [quarter, h]]), side("back", vec![[quarter, h], [-quarter, h]]), side("front left", vec![[-quarter, h], [-2.0 * quarter, h]])],
        vec![side("bottom", vec![[-l * 0.5, 0.0], [l * 0.5, 0.0]])],
    );
    let (n, f) = (c.collar[0] * 0.5, long(&c.front_neck()));
    let high = c.collar[1];
    let collar = strip(c.collar, vec![side("top", vec![[n, high], [-n, high]])], vec![side("front left", vec![[-n, 0.0], [f - n, 0.0]]), side("back", vec![[f - n, 0.0], [n - f, 0.0]]), side("front right", vec![[n - f, 0.0], [n, 0.0]])]);
    let cuffs = || strip(c.cuff, vec![side("top", vec![[c.cuff[0] * 0.5, c.cuff[1]], [-c.cuff[0] * 0.5, c.cuff[1]]])], vec![side("bottom", vec![[-c.cuff[0] * 0.5, 0.0], [c.cuff[0] * 0.5, 0.0]])]);
    let middle: P = [0.0, 0.0, m.leg[0][2]];
    let waist = move |[u, v]: Q| round_him(b, [middle[0], m.band() - h + v, middle[2]], u / l, 0.012);
    let (neck, top, drop) = (m.neck_at, m.neck[1] + 0.012, c.drop);
    let stands = move |[u, v]: Q| {
        let a = u / (2.0 * n) * std::f32::consts::TAU;
        let r = 2.0 * n / std::f32::consts::TAU;
        [-a.sin() * r, top - drop * 0.8 * (0.5 - 0.5 * a.cos()) + v, neck[2] + 0.012 - a.cos() * r]
    };
    Pattern {
        pieces: vec![
            piece("back", c.back(), SHELL, trunk(b, m, m.band(), [c.neck[1], c.half, c.under], -1.0), &["hem"]),
            piece("front left", c.front(), SHELL, trunk(b, m, m.band(), [c.neck[1], c.half, c.under], 1.0), &["hem"]),
            piece("front right", other(&c.front()), SHELL, trunk(b, m, m.band(), [c.neck[1], c.half, c.under], 1.0), &["hem"]),
            piece("sleeve left", c.arm(), SHELL, sleeve(m, c, true), &["wrist", "head a", "head b"]),
            piece("sleeve right", c.arm(), SHELL, sleeve(m, c, false), &["wrist", "head a", "head b"]),
            piece("cuff left", cuffs(), RIB, cuff(m, c, true), &[]),
            piece("cuff right", cuffs(), RIB, cuff(m, c, false), &[]),
            Piece { pinned: true, ..piece("band", band, RIB, Box::new(waist), &[]) },
            piece("collar", collar, COLLAR, Box::new(stands), &[]),
        ],
        seams: vec![
            [("back", "side left"), ("front left", "side")],
            [("back", "side right"), ("front right", "side")],
            [("back", "shoulder left"), ("front left", "shoulder")],
            [("back", "shoulder right"), ("front right", "shoulder")],
            [("front left", "zip"), ("front right", "zip")],
            [("sleeve left", "head a"), ("back", "hole left")],
            [("sleeve left", "head b"), ("front left", "hole")],
            [("sleeve right", "head a"), ("front right", "hole")],
            [("sleeve right", "head b"), ("back", "hole right")],
            [("sleeve left", "under a"), ("sleeve left", "under b")],
            [("sleeve right", "under a"), ("sleeve right", "under b")],
            [("sleeve left", "wrist"), ("cuff left", "top")],
            [("sleeve right", "wrist"), ("cuff right", "top")],
            [("cuff left", "end a"), ("cuff left", "end b")],
            [("cuff right", "end a"), ("cuff right", "end b")],
            [("band", "front right"), ("front right", "hem")],
            [("band", "back"), ("back", "hem")],
            [("band", "front left"), ("front left", "hem")],
            [("band", "end a"), ("band", "end b")],
            [("collar", "front left"), ("front left", "neck")],
            [("collar", "back"), ("back", "neck")],
            [("collar", "front right"), ("front right", "neck")],
        ],
    }
}
