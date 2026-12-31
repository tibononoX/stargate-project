//! The trousers, cut from his measures: two fronts and two backs, a waistband that stays under the belt, their hems gathered in the boots' tops and hanging over them.
use crate::body::Body;
use crate::flat::{Side, curve};
use crate::jacket::RIB;
use crate::measured::{Measured, Quarter, ends, mirrored, round_him, slack};
use crate::sewn::{Cloth, Lay, Pattern, Piece};
use crate::v::{P, Q, mix, soft};

pub const TWILL: Cloth = Cloth { weight: 0.26, bend: 1.0e-4, give: 1.2e-3 };
/// Half of one, its middle seam at 0 and its outer one so far aside.
pub struct Half {
    pub knee: f32,
    pub crotch: f32,
    pub waist: f32,
    /// Its outer seam, how far it goes under him, half its hem and half its knee.
    pub hip: f32,
    pub goes: f32,
    pub hem: f32,
    pub at_knee: f32,
    pub at_waist: f32,
}
impl Half {
    pub fn of(m: &Measured, back: bool) -> Half {
        let s = m.size;
        let leg = m.crotch - m.boot + 0.052 * s;
        let pick = |a: f32, b: f32| if back { b } else { a };
        Half {
            knee: m.leg[1][1] - m.boot + 0.05 * s,
            crotch: leg,
            waist: leg + (m.belted() - m.crotch) + pick(0.006, 0.02) * s,
            hip: m.hip_round * 0.25 + pick(0.011, 0.02) * s,
            goes: pick(0.05, 0.105) * s,
            hem: pick(0.112, 0.122) * s,
            at_knee: pick(0.124, 0.136) * s,
            at_waist: m.waist_round * 0.25 + 0.012 * s,
        }
    }
    /// How far aside the middle of the leg is.
    pub fn middle(&self) -> f32 {
        (self.hip - self.goes) * 0.5
    }
    fn sides(&self) -> Vec<Side> {
        let c = self.middle();
        let (hem, knee) = (self.hem, self.at_knee);
        let side = |name, line| Side { name, line };
        let mut out = curve([c + hem, 0.0], [c + hem, self.knee * 0.5], [c + knee, self.knee * 0.8], [c + knee, self.knee]);
        out.pop();
        out.extend(curve([c + knee, self.knee], [c + knee + 0.004, self.knee + 0.18], [self.hip - 0.012, self.crotch - 0.03], [self.hip, self.crotch + 0.13]));
        out.pop();
        out.extend(curve([self.hip, self.crotch + 0.13], [self.hip - 0.003, self.crotch + 0.165], [self.at_waist + 0.018, self.waist - 0.06], [self.at_waist, self.waist]));
        let rise = curve([0.0, self.crotch + 0.1], [0.0, self.crotch + 0.04], [-self.goes * 0.35, self.crotch], [-self.goes, self.crotch]);
        let mut front = vec![[0.0, self.waist]];
        front.extend(rise);
        let mut within = curve([-self.goes, self.crotch], [c - knee - 0.012, self.crotch - 0.12], [c - knee, self.knee + 0.1], [c - knee, self.knee]);
        within.pop();
        within.extend(curve([c - knee, self.knee], [c - knee, self.knee * 0.8], [c - hem, self.knee * 0.5], [c - hem, 0.0]));
        vec![side("hem", vec![[c - hem, 0.0], [c + hem, 0.0]]), side("out", out), side("waist", vec![[self.at_waist, self.waist], [0.0, self.waist]]), side("rise", front), side("in", within)]
    }
}
fn mirror(sides: &[Side]) -> Vec<Side> {
    sides.iter().rev().map(|s| Side { name: s.name, line: s.line.iter().rev().map(|p| [-p[0], p[1]]).collect() }).collect()
}
/// The middle of his left leg so high, and how far round it cloth is laid.
fn leg(m: &Measured, y: f32) -> P {
    let [hip, knee, foot] = m.leg;
    if y > knee[1] { mix(knee, hip, (y - knee[1]) / (hip[1] - knee[1])) } else { mix(knee, foot, (knee[1] - y) / (knee[1] - foot[1])) }
}
/// Laid round his left leg and hip; `ahead`: 1 for the front, -1 for the back.
fn laid<'a>(b: &'a Body, m: &'a Measured, h: &Half, ahead: f32) -> impl Fn(Q) -> P + Sync + Send + Clone + 'a {
    let line: Vec<Q> = h.sides().iter().flat_map(|s| s.line[..s.line.len() - 1].to_vec()).collect();
    let (crotch, waist) = (h.crotch, h.waist);
    // (From the middle ahead, or behind, to his left side.)
    let from = if ahead > 0.0 { [0.5, 0.75] } else { [1.0, 0.75] };
    let hips = std::sync::Arc::new(Quarter::of(b, [m.crotch - 0.03, m.belted() + 0.01], m.leg[0][2], from, 0.02));
    move |[u, v]| {
        let y = if v < crotch { m.crotch - 0.012 - slack(crotch - v, crotch, m.crotch - 0.012 - m.boot) } else { m.crotch - 0.012 + (m.belted() - m.crotch + 0.012) * (v - crotch) / (waist - crotch) };
        let (lo, hi) = ends(&line, v.min(crotch - 0.002));
        let s = ((u - lo) / (hi - lo)).clamp(0.0, 1.0) * std::f32::consts::PI;
        let (c, r) = (leg(m, y), (hi - lo) / std::f32::consts::PI);
        let r = r.min(c[0] - 0.004 + 0.03);
        let mut round = [c[0] - r * s.cos(), y, c[2] + ahead * r * s.sin()];
        // (Out of his leg, if it is in it; not past the middle.)
        let way = [-s.cos(), 0.0, ahead * s.sin()];
        while b.far.at(round).0 < 0.01 && round[0] > 0.004 && (round[0] - c[0]).hypot(round[2] - c[2]) < 0.2 {
            round = crate::v::add_k(round, way, 0.002);
        }
        let (_, side) = ends(&line, v.max(crotch + 0.005));
        let hip = hips.at(y, u / side);
        mix(round, hip, soft(crotch - 0.01, crotch + 0.19, v))
    }
}
pub fn pattern<'a>(b: &'a Body, m: &'a Measured) -> Pattern<'a> {
    let halves = [Half::of(m, false), Half::of(m, true)];
    let (front, back) = (halves[0].sides(), halves[1].sides());
    let [f, k] = [laid(b, m, &halves[0], 1.0), laid(b, m, &halves[1], -1.0)];
    let (f2, k2) = (f.clone(), k.clone());
    let piece = |name, sides, cloth, lay: Lay<'a>, gathered: &'static [&'static str], pinned| Piece { name, sides, cloth, lay, gathered, pinned };
    // The waistband, its ends ahead; its lower side sewn to each of the four.
    let (l, h) = (m.waist_round * 1.02, 0.04 * m.size);
    let q = l * 0.25;
    let line = |name, a: Q, b: Q| Side { name, line: vec![a, b] };
    let band = vec![
        line("front left", [-2.0 * q, 0.0], [-q, 0.0]),
        line("back left", [-q, 0.0], [0.0, 0.0]),
        line("back right", [0.0, 0.0], [q, 0.0]),
        line("front right", [q, 0.0], [2.0 * q, 0.0]),
        line("end a", [2.0 * q, 0.0], [2.0 * q, h]),
        line("top", [2.0 * q, h], [-2.0 * q, h]),
        line("end b", [-2.0 * q, h], [-2.0 * q, 0.0]),
    ];
    let belt = move |[u, v]: Q| round_him(b, [0.0, m.belted() + v, m.leg[0][2]], (u / l).rem_euclid(1.0), 0.006);
    // The boots' tops: a band round each shin.
    let (round, tall) = (m.calf_round + 0.115, 0.03);
    let top = |name_in: &'static str, name_out: &'static str| {
        vec![line("bottom", [-round * 0.5, 0.0], [round * 0.5, 0.0]), line("end a", [round * 0.5, 0.0], [round * 0.5, tall]), line(name_in, [round * 0.5, tall], [0.0, tall]), line(name_out, [0.0, tall], [-round * 0.5, tall]), line("end b", [-round * 0.5, tall], [-round * 0.5, 0.0])]
    };
    // (Its ends at the inner seam; seen from outside: on his left leg the back is on the right.)
    let boot = move |[u, v]: Q| {
        let a = u / round * std::f32::consts::TAU;
        let c = leg(m, m.boot - tall + v);
        let r = round / std::f32::consts::TAU;
        [c[0] + r * a.cos(), m.boot - tall + v, c[2] - r * a.sin()]
    };
    Pattern {
        pieces: vec![
            piece("front left", front.clone(), TWILL, Box::new(f), &["hem"], false),
            piece("front right", mirror(&front), TWILL, Box::new(move |[u, v]| mirrored(f2([-u, v]))), &["hem"], false),
            piece("back left", mirror(&back), TWILL, Box::new(move |[u, v]| k([-u, v])), &["hem"], false),
            piece("back right", back, TWILL, Box::new(move |q| mirrored(k2(q))), &["hem"], false),
            piece("waistband", band, RIB, Box::new(belt), &[], true),
            piece("boot left", top("back", "front"), RIB, Box::new(boot), &[], true),
            piece("boot right", top("front", "back"), RIB, Box::new(move |[u, v]| mirrored(boot([-u, v]))), &[], true),
        ],
        seams: vec![
            [("front left", "out"), ("back left", "out")],
            [("front right", "out"), ("back right", "out")],
            [("front left", "in"), ("back left", "in")],
            [("front right", "in"), ("back right", "in")],
            [("front left", "rise"), ("front right", "rise")],
            [("back left", "rise"), ("back right", "rise")],
            [("waistband", "front left"), ("front left", "waist")],
            [("waistband", "back left"), ("back left", "waist")],
            [("waistband", "back right"), ("back right", "waist")],
            [("waistband", "front right"), ("front right", "waist")],
            [("waistband", "end a"), ("waistband", "end b")],
            [("boot left", "end a"), ("boot left", "end b")],
            [("boot right", "end a"), ("boot right", "end b")],
            [("boot left", "front"), ("front left", "hem")],
            [("boot left", "back"), ("back left", "hem")],
            [("boot right", "front"), ("front right", "hem")],
            [("boot right", "back"), ("back right", "hem")],
        ],
    }
}
