//! How the Tel'tak's parts lie over and in one another, its port half (the owner, 2026-12-28: "the "shells" layers should come above one another"; "it shows how parts can get inside each
//! others properly"): its rear shell's edge over the brow, that goes on in under it; the brow's strip over the wing's top; the wing's halves, one in the other; its root in the side's end.
//! Their lines were moved by a search until they lay on the model's own in four of its pictures, a pixel or so off at the most (docs/teltak-plan/measured.md).
use super::line::{Line, Over, between, mix, smooth, straight};
use super::shape::{
    BAND_LOW, BROW, BROW_LOW, BROW_MIDDLE, EDGE_AFT, FRONT, LAPS, LIP, SCALE, SIDE_FOOT, SIDE_IN, SIDE_SEAM, STRIP_LOW, WING_AFT, WING_FOOT, WING_FRONT, WING_SEAM, canopy_ends,
    cut_at, flank, found, metres, moved, nose, placed, roofed, told,
};
use crate::jumper::mesh::{add, cross, dot, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::length;
use std::f64::consts::PI;
use std::rc::Rc;

/// How thick the rear shell shows by its front edge: by its head, down to the brow it is over; by the lip; the way in from that, along its front, then down by the lip.
const RIM: [f64; 2] = [0.42, 0.177];
const INTO: [V3; 2] = [[-0.55, -0.8, 0.0], [-0.95, -0.3, 0.0]];
/// How far short of that edge its face stops, to go over into it, by its head and by the band: as round as the brow's, for as thick (the owner, 2026-12-28, that edge drawn round in red:
/// "a similar roundess should appear on the bigger part"; it is flat on the model). By the band and the lip, that are whole to their ends, how far fore it comes out instead.
const ROLLS: [f64; 2] = [0.17, 0.10];
const ROLL: f64 = 0.05;
/// How much of its way down the brow's face stops short of its fore edge, to go over into it (the owner, 2026-12-28, with a still of it, then a sketch: "edges of the "shells" should be a
/// rounder/less sharp at places").
const TURNS: f64 = 0.03;
/// How far aft of that edge one sees in under it, by its head and by the lip: from there it is shut.
const DEEP: [f64; 2] = [0.80, 0.42];
/// How far under that shell the brow goes on: by its middle, by the band.
const SEAT: [f64; 2] = [0.32, 0.26];
/// How thick the brow is by its fore edge, as in that still, and by the wing's root, where the side is right under it; how much of that it is further back.
const EDGE: [f64; 2] = [0.17, 0.045];
const THINNER: f64 = 0.7;
/// How far in under its strip the wing's top goes; under the lip.
const TUCK: V3 = [-0.10, 0.055, 0.0];
const UNDER_LIP: V3 = [-0.1, 0.08, 0.0];
/// How round the wing is along its front: by its root, how much more there than at eight tenths, how much more again by its tip; along its foot, at the tip and aft.
const ROUND: [f64; 3] = [0.085, 0.085, 0.04];
const ROUND_FOOT: [f64; 2] = [0.125, 0.05];
/// How deep the groove between its halves is; how thick its fore half is there; how far apart they are, a little more by their foot.
const GROOVE: f64 = 0.05;
const APART: V3 = [-0.012, -0.025, -0.085];
/// The socket its root goes into, in the side's end: its middle's head, how round it is.
const SOCKET: V3 = [3.79, -1.495, 1.425];
const SOCKET_ROUND: f64 = 0.20;

fn held(p: V3) -> V3 {
    [p[0].max(0.0), p[1], p[2]]
}
/// The way out of a sheet at a place of it, on the side `to` is on.
fn way(over: &Over, [u, v]: [f64; 2], to: V3) -> V3 {
    let (e, u, v) = (0.004, u.clamp(0.006, 0.994), v.clamp(0.006, 0.994));
    let n = unit(cross(sub(over(u + e, v), over(u - e, v)), sub(over(u, v + e), over(u, v - e))));
    if dot(n, to) < 0.0 { mul(n, -1.0) } else { n }
}

/// The rear shell's front edge: along its front, then on past the band and the lip to that one's corner.
struct Shell {
    edge: Line,
    /// How much of it is its front.
    front: f64,
    flank: Over,
}
impl Shell {
    fn new() -> Shell {
        let edge = Line::through(&FRONT.into_iter().chain([LIP[0]]).collect::<Vec<V3>>());
        Shell { front: Line::through(&FRONT).long() / edge.long(), edge, flank: flank() }
    }
    /// (Straight down on the ship's middle: its two halves are one there.)
    fn within(&self, t: f64, p: V3) -> V3 {
        let [x, y, z] = mix(INTO[0], INTO[1], ((t - 0.86) / 0.14).clamp(0.0, 1.0));
        // (To a point at the lip's own corner: no open end.)
        let thick = (RIM[0] + (RIM[1] - RIM[0]) * (t / 0.7).min(1.0)) * (1.0 - 0.92 * ((t - 0.93) / 0.07).max(0.0));
        held(add(p, mul(unit([x * (t / 0.35).min(1.0), y, z]), thick)))
    }
    /// The way aft along that shell from its edge.
    fn aft(&self, t: f64) -> V3 {
        let p = self.edge.at(t);
        unit(if t < self.front { sub(told((self.flank)(0.1, t / self.front)), p) } else { [0.03, 0.0, -1.0] })
    }
    /// How much of the round is its face's, at a place of its edge: none from the band on.
    fn turns(&self, t: f64) -> f64 {
        ((self.front - t) / (0.08 * self.front)).clamp(0.0, 1.0)
    }
    /// Where along that shell its face begins, by how far along its front.
    fn from(&self, v: f64) -> f64 {
        let [a, b] = [0.0, 0.05].map(|u| (self.flank)(u, v));
        (ROLLS[0] + (ROLLS[1] - ROLLS[0]) * v) * self.turns(self.front * v) * SCALE * 0.05 / length(sub(b, a))
    }
    /// That place.
    fn top(&self, t: f64) -> V3 {
        if t < self.front {
            return told((self.flank)(self.from(t / self.front), t / self.front));
        }
        // (By the band and the lip, that are set in under the face: from as far in.)
        add(self.edge.at(t), mul([-0.09, -0.02, -0.08], ((t - self.front) / (0.15 * (1.0 - self.front))).min(1.0)))
    }
    /// Its edge at a place of it, round from its face, `v` down to its lining.
    fn rolled(&self, t: f64, p: V3, v: f64) -> V3 {
        let (a, top) = (PI * v, self.top(t));
        let fore = add(sub(p, top), mul(self.aft(t), -ROLL * (1.0 - self.turns(t))));
        held(add(mix(top, self.within(t, top), (1.0 - cos(a)) / 2.0), mul(fore, sin(a))))
    }
    fn deep(t: f64) -> f64 {
        DEEP[0] + (DEEP[1] - DEEP[0]) * t
    }
    /// Where what is seen in under it ends: at its own lining, at the brow.
    fn ends(&self, t: f64, brow: &Line) -> [V3; 2] {
        let (way, far) = (self.aft(t), Shell::deep(t));
        let low = unit(mix(way, [0.0, 0.12, -1.0], 0.45 * (1.0 - t)));
        [self.within(t, add(self.edge.at(t), mul(way, far))), held(add(brow.at(t), mul(low, far)))]
    }
}
/// The rear shell's face, port's half, as far fore as it is not yet round.
pub fn face() -> Over {
    let s = Shell::new();
    Box::new(move |u, v| {
        let from = s.from(v);
        (s.flank)(from + (1.0 - from) * u, v)
    })
}
/// The rear shell's thickness along its front, then on by the band and the lip.
pub fn rim() -> [Over; 2] {
    let (front, s, t) = (Line::through(&FRONT), Rc::new(Shell::new()), Rc::new(Shell::new()));
    [
        metres(Box::new(move |u, v| s.rolled(s.front * u, front.at(u), v))),
        metres(Box::new(move |u, v| {
            let at = t.front + (1.0 - t.front) * u;
            t.rolled(at, t.edge.at(at), v)
        })),
    ]
}
/// Its lining, aft from there; what shuts what is seen in under it.
pub fn under() -> [Over; 2] {
    let (s, t, brow) = (Shell::new(), Shell::new(), Line::through(&brow_seat()));
    let other = brow.clone();
    [
        metres(Box::new(move |u, v| mix(s.within(u, s.top(u)), s.ends(u, &brow)[0], v))),
        metres(Box::new(move |u, v| {
            let [a, b] = t.ends(u, &other);
            mix(a, b, v)
        })),
    ]
}
/// The places the brow goes in under that shell by: aft of its edge, that this is not seen under its round.
fn brow_seat() -> Vec<V3> {
    let last = (FRONT.len() - 1) as f64;
    let by = |i: usize| i as f64 / last;
    let aft = |t: f64| add(mul(INTO[0], SEAT[0] + (SEAT[1] - SEAT[0]) * t), mul([0.0, 0.02, -0.2], 1.0 - t));
    let mut all: Vec<V3> = FRONT.iter().enumerate().map(|(i, p)| add(*p, aft(by(i)))).collect();
    all[0] = BROW_MIDDLE[0];
    all[1][0] = 0.16;
    all.push(BROW_LOW[5]);
    all
}
/// The brow going on aft under it, from its own line.
pub fn tail() -> Over {
    let (s, brow) = (Shell::new(), Line::through(&brow_seat()));
    metres(Box::new(move |u, v| mix(brow.at(u), s.ends(u, &brow)[1], v)))
}
/// How much of its strip's line the brow's outer end is: the rest is in under the lip.
fn shown() -> f64 {
    Line::through(&BROW_LOW[..6]).long() / Line::through(&BROW_LOW).long()
}
/// How much fuller the brow is between that shell and its fore edge, over the hatch: how much at the most, how far out that is, how far either way it goes.
const FULL: V3 = [0.11, 2.1, 1.6];
fn brow_told() -> Over {
    let (low, cut) = (Line::through(&BROW_LOW), shown());
    let over = between(smooth(&brow_seat()), smooth(&BROW), smooth(&BROW_MIDDLE), Box::new(move |t| low.at(cut * (1.0 - t))));
    Box::new(move |u, v| {
        let p = over(u, v);
        let off = (p[0] - FULL[1]) / FULL[2];
        add(p, [0.0, FULL[0] * 4.0 * v * (1.0 - v) * (1.0 - off * off).max(0.0).powi(2), 0.0])
    })
}
/// How far down its own way its face goes, so far out: from there it is round.
pub fn face_to(u: f64) -> f64 {
    1.0 - TURNS * thick_brow(u) / EDGE[0]
}
pub fn brow() -> Over {
    let over = brow_told();
    metres(Box::new(move |u, v| over(u, v * face_to(u))))
}
/// Its underside, as its lining is made.
pub fn brow_under() -> Over {
    let over = brow_told();
    metres(Box::new(move |u, v| {
        let at = [u, v * face_to(u)];
        sub(over(at[0], at[1]), mul(way(&over, at, [0.5, 1.0, 0.5]), thick_within(u, v)))
    }))
}
/// How thick it is by its fore edge, so far out.
pub fn thick_brow(u: f64) -> f64 {
    EDGE[0] + (EDGE[1] - EDGE[0]) * ((u - 0.70) / 0.25).clamp(0.0, 1.0)
}
/// Anywhere: less so further back from that.
pub fn thick_within(u: f64, v: f64) -> f64 {
    thick_brow(u) * (THINNER + (1.0 - THINNER) * ((v - 0.75) / 0.25).clamp(0.0, 1.0))
}
/// Its fore edge, round from its face to its underside, as far fore as its line.
pub fn brow_edge() -> Over {
    let over = brow_told();
    metres(Box::new(move |u, v| {
        let (to, round, a) = (face_to(u), thick_brow(u) / 2.0, PI * v);
        let p = over(u, to);
        let fore = sub(over(u, 1.0), p);
        // (Straight fore on the ship's middle: its two halves are one arch there.)
        let n = way(&over, [u, to], [0.5, 1.0, 0.5]);
        let n = [n[0] * (u / 0.06).min(1.0), n[1], n[2]];
        let up = unit(sub(n, mul(fore, dot(n, fore) / dot(fore, fore))));
        held(add(p, add(mul(up, round * (cos(a) - 1.0)), mul(fore, sin(a)))))
    }))
}
/// The fore edge of the side before the wing, over the nose: as round.
pub fn side_edge(thick: f64) -> Over {
    let over = side();
    Box::new(move |u, v| {
        let (p, round, a) = (over(0.0, u), thick * SCALE / 2.0, PI * v);
        let fore = unit(sub(p, over(0.012, u)));
        let n = way(&over, [0.0, u], [1.0, 0.3, 0.6]);
        let up = unit(sub(n, mul(fore, dot(n, fore))));
        add(p, add(mul(up, round * (cos(a) - 1.0)), mul(fore, round * sin(a))))
    })
}
/// How far under the brow's face what shuts it ends: under what is let into that too.
const HIDES: f64 = 0.11;
/// How far back the hollow under its fore edge goes, by the ship's middle, from the arch that one is there.
const BACK: f64 = 1.0;
/// Its face right over a place, by how far out and how far along that is.
fn brow_over(brow: &Over, x: f64, z: f64) -> V3 {
    let half = |[mut a, mut b]: [f64; 2], less: &dyn Fn(f64) -> bool| {
        for _ in 0..24 {
            let m = (a + b) / 2.0;
            if less(m) { a = m } else { b = m }
        }
        a
    };
    let out = |v: f64| half([0.0, 0.9], &|u| brow(u, v)[0] < x);
    let v = half([0.05, 1.0], &|v| brow(out(v), v)[2] < z);
    brow(out(v), v)
}
/// What shuts that hollow, over the canopy's roof: round from far back on the ship's middle to that roof's end by its side.
pub fn neck() -> Over {
    const MANY: usize = 10;
    let (brow, [eave, _]) = (brow_told(), canopy_ends());
    let from = BROW[0][2] - BACK;
    let line: Vec<[V3; 2]> = (0..=MANY)
        .map(|k| PI / 2.0 * k as f64 / MANY as f64)
        .map(|a| [eave[0] * sin(a), eave[2] + (from - eave[2]) * cos(a)])
        .map(|[x, z]| [add(brow_over(&brow, x, z), [0.0, -HIDES, 0.0]), [x, roofed(x, z) - 0.003, z]])
        .collect();
    let [head, foot] = [0, 1].map(|i| Line::through(&line.iter().map(|l| l[i]).collect::<Vec<V3>>()));
    metres(Box::new(move |u, v| mix(head.at(u), foot.at(u), v)))
}
/// Then on from there to where the nose begins: by the aft end of the canopy's side, that goes on in under the brow.
pub fn cheeks() -> [[V3; 3]; 4] {
    let (c, [eave, low]) = (Collar::new(), canopy_ends());
    let (on, nose, head) = (add(brow_over(&brow_told(), eave[0], eave[2]), [0.0, -HIDES, 0.0]), c.foot.at(0.0), c.head.at(0.0));
    // (The last from its lower corner, down in the nose.)
    let within = add(low, [0.03, -0.12, 0.0]);
    [[on, low, eave], [on, nose, low], [on, head, nose], [low, nose, within]].map(|t| t.map(placed))
}
/// Beside the canopy the nose goes on up in under the brow, out to where the hull is cut: from a line on it under the brow's edge, to well within that. (Nothing dark is there on the model
/// but its shadow: the owner, 2026-12-28.)
struct Collar {
    foot: Line,
    head: Line,
}
impl Collar {
    fn new() -> Collar {
        const FROM: f64 = 1.86;
        let (brow, nose) = (brow_told(), nose());
        let out = |x: &dyn Fn(V3) -> f64| {
            let (mut a, mut b) = (0.2, 0.9);
            for _ in 0..30 {
                let m = (a + b) / 2.0;
                if brow(m, 1.0)[0] < x(brow(m, 1.0)) { a = m } else { b = m }
            }
            a
        };
        // (A little within the cut: the bay's rim is there.)
        let (from, to) = (out(&|_| FROM), out(&|p| cut_at([p[2], p[1]]) - 0.07));
        let line = |of: &dyn Fn(f64) -> V3| Line::through(&(0..=8).map(|k| of(from + (to - from) * f64::from(k) / 8.0)).collect::<Vec<V3>>());
        let foot = line(&|u| {
            let [a, b] = found(&nose, add(brow(u, 1.0), [0.0, -0.08, 0.0]));
            // (Outward, by the seam, further down in it: the next sheet goes on from there across its round.)
            let by = (u - from) / (to - from);
            add(told(nose(a, b)), [-0.01 - 0.08 * by, -0.03 - 0.05 * by, 0.0])
        });
        let head = line(&|u| sub(brow(u, 0.80), mul(way(&brow, [u, 0.80], [0.5, 1.0, 0.5]), HIDES)));
        Collar { foot, head }
    }
}
/// Where the nose's end is, in under the side over it, by where that one's edge is, along the ship and up: as far under at its round foot no more.
pub fn nose_end([z, y]: P2) -> P2 {
    [z - LAPS * ((y - SIDE_SEAM[8][1]) / 0.25).clamp(0.0, 1.0), y]
}
/// That; and out from its end, then from within the nose's own side, to the edge of the side before the wing: nothing is open behind their seam.
pub fn collar() -> [Over; 3] {
    /// How far down that seam its first bit begins, in under the brow, and goes, to the collar's own end.
    const HEAD: f64 = 0.03;
    const BY_IT: f64 = 0.25;
    const UP_IT: f64 = -0.45;
    let (c, nose) = (Collar::new(), nose());
    // (As far aft as the bay's rim round it, at its foot no further than that; as far in as the brow over it is cut, by its head behind that one's own rim.)
    let seam = Line::through(&SIDE_SEAM.map(|p| nose_end([p[2], p[1]])).map(|[z, y]| [cut_at([z, y]) - 0.05 - 0.05 * ((y - UP_IT) / 0.1).clamp(0.0, 1.0), y, z]));
    let (foot, head) = (c.foot.at(1.0), c.head.at(1.0));
    let within = (1..=12).map(|k| f64::from(k) / 12.0).map(|t| {
        let [a, b] = found(&nose, add(seam.at(BY_IT + (1.0 - BY_IT) * t), [-0.10, -0.04, 0.10]));
        // (Up in it at its foot: it would hang out under its belly there.)
        add(told(nose(a, b)), [-0.09, -0.05 + 0.13 * ((t - 0.75) / 0.25).max(0.0), 0.0])
    });
    let within: Vec<V3> = std::iter::once(foot).chain(within).collect();
    let (within, first) = (straight_through(within), seam.clone());
    [
        metres(Box::new(move |u, v| mix(c.foot.at(u), c.head.at(u), v))),
        metres(Box::new(move |u, v| mix(first.at(HEAD + (BY_IT - HEAD) * u), mix(head, foot, u), v))),
        metres(Box::new(move |u, v| mix(seam.at(BY_IT + (1.0 - BY_IT) * u), within(u), v))),
    ]
}
/// A line through places evenly shared along it, straight from each to the next.
fn straight_through(all: Vec<V3>) -> impl Fn(f64) -> V3 {
    let last = all.len() - 1;
    move |t| {
        let at = t.clamp(0.0, 1.0) * last as f64;
        let k = (at as usize).min(last - 1);
        mix(all[k], all[k + 1], at - k as f64)
    }
}
/// How far up in under the brow the little wing goes on, and how far under its face.
const FLAP: [f64; 2] = [0.09, 0.04];
/// The little wing over the wing's top, one with the panel it is on the outer corner of (the owner, 2026-12-28: "the little wings I told you about are actually fixed"): from the brow's
/// outer end down over that; then on in under the lip, that nothing is open behind its edge.
pub fn flap() -> [Over; 2] {
    let shown = shown();
    [[0.0, shown], [shown, 1.0]].map(|[from, to]| {
        let ([top, foot], brow) = ([Line::through(&BROW_LOW), Line::through(&STRIP_LOW)], brow_told());
        metres(Box::new(move |u, v| {
            let a = from + (to - from) * u;
            let (head, low) = (top.at(a), foot.at(a));
            // (Nothing of it by the wing's root, where it comes to a point. As the brow itself lies there, and under the lip as it lay at its end.)
            let (much, along) = ((a / 0.12).min(1.0), (1.0 - a / shown).clamp(0.0, 1.0));
            let e = 0.004;
            let within = mul(unit(sub(brow(1.0 - e, along), brow(1.0, along))), FLAP[0] * much);
            let up = sub(add(head, within), mul(way(&brow, [1.0 - e, along], [0.8, 0.6, 0.0]), FLAP[1] * much));
            add(mix(up, low, v), mul([0.8, 0.6, 0.0], 0.03 * v + 0.012 * sin(PI * v)))
        }))
    })
}

/// The wing's fore half: its top's line, in under that strip; the one edge that goes round it, along its front, its tip and its foot; how much of that is its front.
struct Fore {
    net: Over,
    top: Line,
    round: Line,
    tip: f64,
}
impl Fore {
    fn new() -> Rc<Fore> {
        let mut top = vec![WING_FRONT[0]];
        top.extend(STRIP_LOW[1..6].iter().map(|p| add(*p, TUCK)));
        top.push(add(WING_SEAM[0], TUCK));
        let seam: Vec<V3> = [add(WING_SEAM[0], TUCK)].into_iter().chain(WING_SEAM[1..].iter().copied()).collect();
        let round = Line::through(&WING_FRONT.iter().chain(&WING_FOOT[1..]).copied().collect::<Vec<V3>>());
        let tip = Line::through(&WING_FRONT).long() / round.long();
        let [front, foot] = [round.clone(), round.clone()];
        let net = between(smooth(&top), Box::new(move |u| foot.at(tip + (1.0 - tip) * u)), Box::new(move |v| front.at(tip * v)), smooth(&seam));
        Rc::new(Fore { net, top: Line::through(&top), round, tip })
    }
    fn way(&self, u: f64, v: f64) -> V3 {
        way(&self.net, [u, v], [1.0, 0.8, 0.0])
    }
    /// Its face: down a little toward its front and its foot, and aft but for the rim it ends in.
    fn at(&self, u: f64, v: f64) -> V3 {
        let ease = |a: f64, b: f64| {
            let t = ((u - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let (fore, foot) = ((1.0 - u / 0.13).max(0.0), (1.0 - (1.0 - v) / 0.12).max(0.0));
        let low = 0.045 * fore * fore + 0.03 * foot * foot + 0.05 * sin(PI * v) * ease(0.55, 0.88) * (1.0 - ease(0.905, 0.955));
        if low > 0.0 { sub((self.net)(u, v), mul(self.way(u, v), low)) } else { (self.net)(u, v) }
    }
    /// The shares of its face so far along its edge.
    fn shares(&self, s: f64) -> [f64; 2] {
        if s < self.tip { [0.0, s / self.tip] } else { [(s - self.tip) / (1.0 - self.tip), 1.0] }
    }
    fn round(&self, s: f64) -> f64 {
        let [u, v] = self.shares(s);
        if s < self.tip {
            let (root, tip) = (1.0 - (v / 0.8).min(1.0), ((v - 0.62) / 0.38).max(0.0));
            ROUND[0] + ROUND[1] * root * root + ROUND[2] * tip * tip
        } else {
            let left = 1.0 - (1.8 * u).min(1.0);
            ROUND_FOOT[0] + (ROUND_FOOT[1] - ROUND_FOOT[0]) * (1.0 - left * left)
        }
    }
    /// Its edge there: where, the way out of its face, the way off its edge, the way along it.
    fn frame(&self, s: f64) -> [V3; 4] {
        let e = 0.006;
        let [u, v] = self.shares(s);
        let p = self.at(u, v);
        let along = unit(sub(self.round.at((s + e).min(1.0)), self.round.at((s - e).max(0.0))));
        let within = sub(self.at(u.max(0.04), v.min(0.96)), p);
        let up = unit(cross(within, along));
        let up = if up[1] < 0.0 { mul(up, -1.0) } else { up };
        let off = unit(cross(up, along));
        [p, up, if dot(off, within) > 0.0 { mul(off, -1.0) } else { off }, along]
    }
    /// Its edge rolled under there, `v` from its face to its underside.
    fn rolled(&self, s: f64, v: f64) -> V3 {
        rolled(self.frame(s), self.round(s), v, 1.0)
    }
}
/// Half a round from an edge, so wide of its own.
fn rolled([p, up, off, _]: [V3; 4], round: f64, v: f64, wide: f64) -> V3 {
    let a = PI * v;
    add(add(p, mul(up, round * (wide * cos(a) - 1.0))), mul(off, round * wide * sin(a)))
}
pub fn wing_fore() -> Over {
    let f = Fore::new();
    metres(Box::new(move |u, v| f.at(u, v)))
}
/// That edge rolled under: along its front from the root to the tip, then along its foot.
pub fn wing_roll() -> [Over; 2] {
    let (f, g) = (Fore::new(), Fore::new());
    [metres(Box::new(move |u, v| f.rolled(f.tip * u, v))), metres(Box::new(move |u, v| g.rolled(g.tip + (1.0 - g.tip) * u, v)))]
}
/// Its underside, from where those end.
pub fn wing_below() -> Over {
    const MANY: usize = 14;
    let f = Fore::new();
    let of = |at: &dyn Fn(f64) -> V3| (0..=MANY).map(|k| at(k as f64 / MANY as f64)).collect::<Vec<V3>>();
    let last = f.rolled(1.0, 1.0);
    let mut aft = of(&|v| sub(f.at(1.0, v), mul(f.way(1.0, v), GROOVE)));
    aft[MANY] = last;
    let off = [sub(f.rolled(0.0, 1.0), f.top.at(0.0)), sub(aft[0], f.top.at(1.0))];
    let top = of(&|u| add(f.top.at(u), mix(off[0], off[1], u)));
    let (foot, front) = (f.clone(), f.clone());
    metres(between(smooth(&top), Box::new(move |u| foot.rolled(foot.tip + (1.0 - foot.tip) * u, 1.0)), Box::new(move |v| front.rolled(front.tip * v, 1.0)), smooth(&aft)))
}
/// Its aft edge, and the groove's floor on from there into the aft half.
pub fn groove() -> [Over; 2] {
    let (f, g) = (Fore::new(), Fore::new());
    [
        metres(Box::new(move |u, v| sub(f.at(1.0, u), mul(f.way(1.0, u), GROOVE * v)))),
        metres(Box::new(move |u, v| add(sub(g.at(1.0, u), mul(g.way(1.0, u), GROOVE)), mul([-0.05, 0.1, -1.0], 0.25 * v)))),
    ]
}
/// What shuts its root's round; the pin that goes on from it into the side.
pub fn root() -> [Over; 2] {
    let (f, g) = (Fore::new(), Fore::new());
    [
        metres(Box::new(move |u, v| {
            let of = |a: f64| f.rolled(0.0, a);
            mix(of(u), mix(of(0.0), of(1.0), u), v)
        })),
        metres(Box::new(move |u, v| {
            let at = g.frame(0.0);
            add(rolled(at, g.round(0.0), u, 0.78), mul(at[3], 0.03 - 0.26 * v))
        })),
    ]
}
/// The round of the side's end, so wide of its own, so far on along the wing.
fn socket_at(f: &Fore, v: f64, wide: f64, by: f64) -> V3 {
    let [_, up, off, along] = f.frame(0.0);
    add(rolled([SOCKET, up, off, along], SOCKET_ROUND, v, wide), mul(along, by))
}
/// The socket that root goes into: its lip, its wall, what shuts it.
pub fn socket() -> [Over; 3] {
    const LIP: f64 = 0.82;
    const FAR: f64 = -0.16;
    let [f, g, h] = [0; 3].map(|_| Fore::new());
    [
        metres(Box::new(move |u, v| mix(socket_at(&f, u, 1.0, 0.0), socket_at(&f, u, LIP, 0.0), v))),
        metres(Box::new(move |u, v| socket_at(&g, u, LIP, FAR * v))),
        metres(Box::new(move |u, v| mix(socket_at(&h, u, LIP, FAR), mix(socket_at(&h, 0.0, LIP, FAR), socket_at(&h, 1.0, LIP, FAR), u), v))),
    ]
}
/// The side before the wing: from its seam with the nose back to that socket, in under the brow.
pub fn side() -> Over {
    let f = Fore::new();
    let to = |line: &[V3], v: f64| smooth(&line.iter().copied().chain([socket_at(&f, v, 1.0, 0.0)]).collect::<Vec<V3>>());
    let (top, foot) = (to(&SIDE_IN, 0.0), to(&SIDE_FOOT, 1.0));
    let over = between(top, foot, smooth(&SIDE_SEAM), Box::new(move |v| socket_at(&f, v, 1.0, 0.0)));
    metres(Box::new(move |u, v| add(over(u, v), mul([0.62, 0.35, 0.70], 0.06 * sin(PI * v) * (3.0 * u).min(1.0) * (1.0 - u * u)))))
}
/// The wing's aft half: its top in under the lip, its fore edge over the other's.
pub fn wing_aft() -> Over {
    let mut top = moved(LIP, UNDER_LIP);
    top[0][2] -= 0.12;
    let mut fore = vec![top[0]];
    fore.extend(WING_SEAM[1..].iter().enumerate().map(|(i, p)| add(add(*p, APART), [0.0, 0.0, 0.012 * i as f64])));
    fore[WING_SEAM.len() - 1] = WING_AFT[0];
    let over = between(smooth(&top), smooth(&WING_AFT), smooth(&fore), straight(top[6], WING_AFT[5]));
    metres(Box::new(move |u, v| add(over(u, v), mul([0.75, 0.65, -0.1], 0.02 * (1.0 - u) + 0.64 * sin(PI * v) * u * (1.0 - u) * (1.0 - 0.45 * v)))))
}
/// Its fore edge's thickness: dark, as all of the groove.
pub fn wing_aft_edge() -> Over {
    let over = wing_aft();
    Box::new(move |u, v| sub(over(0.0, u), mul(way(&over, [0.0, u], [1.0, 0.8, 0.0]), EDGE_AFT * SCALE * v)))
}
/// How thick it is: more, within its edges, for the fore half to have its place in it.
pub fn thick_aft(u: f64, v: f64) -> f64 {
    const HOLDS: f64 = 0.16;
    let within = |t: f64, wide: f64| {
        let k = (t / wide).min(1.0);
        k * k * (3.0 - 2.0 * k)
    };
    EDGE_AFT + 0.8 * u * (1.0 - u) * v * (1.0 - v) * (1.6 - v) + HOLDS * within(u.min(1.0 - u), 0.15) * within(v, 0.05) * within(1.0 - v, 0.15)
}
/// The band's lower line, and its lip's upper one: their fore ends in behind the shell's edge.
pub fn band_low() -> Vec<V3> {
    let mut all = moved(LIP, BAND_LOW).to_vec();
    all[0] = [3.900, -1.450, -2.125];
    all
}
