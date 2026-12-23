//! The chollas (docs/plant-maker-plan/04-cacti.md; docs/flora/21-sources.md F176, F232 to F236): five ways of growing (`HABITS`: teddy-bear, jumping,
//! cane, staghorn, pencil), a kind's by its seed among those that live through its place's cold. A plant is grown joint on joint: its trunks first, then
//! each joint from another's end, at its habit's angle, into what room its crown has left, wide apart first, closer and closer until it has its joints:
//! a limbed skeleton, then a full crown over it. What carries many is old wood, thick, dark, its spines gone. A kind is four plants, as a bush's is: a young
//! one, a grown one, one amid what has rooted of its dropped joints, an old one, taller and barer at its foot.
use std::f64::consts::LN_2;

use super::shapes::{Ring, Skin, bud, narrowing, side_of, smooth, turn};
use super::*;
use crate::mesh::mat::{CHAIN, COAT, JOINT};

/// Triangles a cholla's plant at most, in full and at its middle level: a bush's.
pub const CHOLLA_MOST: [usize; 2] = [4000, 1000];
/// What a cholla bears after its flowers: chains of fruit that hang for years, each from the last (a jumping one's); fruit on its last joints till the
/// next spring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fruit {
    Chains,
    Ends,
}
/// A way of growing: its height, m; a joint's length and its stem's thickness, m; how far its spines stand out of it, m, and how much of it they hide
/// (0.7: all of it); how long its tubercles are, m; how many joints, of its form's range, a
/// small one's and a tall one's; how many trunks; where its crown begins and how wide it is, of its height, where it is widest, of its crown; how far a joint stands
/// off the one it grew from, degrees; how many grow on one; how they rise (under 0: they hang); its trunk's radius, of its height; its dropped joints;
/// the coldest hours it lives through, °C; its fruit and their colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habit {
    pub name: &'static str,
    pub tall: [f64; 2],
    pub joint: [f64; 2],
    pub thick: [f64; 2],
    pub coat: [f64; 2],
    pub cover: [f64; 2],
    pub tubercle: f64,
    pub many: [f64; 2],
    pub trunks: [f64; 2],
    pub bare: [f64; 2],
    pub wide: [f64; 2],
    pub widest: f64,
    pub angle: [f64; 2],
    pub kids: u32,
    pub rise: f64,
    pub trunk: f64,
    pub dropped: [f64; 2],
    pub cold: f64,
    pub fruit: Fruit,
    pub fruits: V3,
}
pub const HABITS: [Habit; 5] = [
    // One dark trunk, its low branches fallen, a dense crown of near-level joints hidden whole under pale spines; its dropped joints all round it.
    Habit {
        name: "teddy-bear",
        tall: [0.5, 1.8],
        joint: [0.09, 0.17],
        thick: [0.032, 0.045],
        coat: [0.018, 0.026],
        cover: [0.6, 0.7],
        tubercle: 0.011,
        many: [0.5, 1.0],
        trunks: [1.0, 1.4],
        bare: [0.3, 0.48],
        wide: [0.62, 0.95],
        widest: 0.45,
        angle: [42.0, 82.0],
        kids: 5,
        rise: 0.16,
        trunk: 0.034,
        dropped: [6.0, 12.0],
        cold: -9.0,
        fruit: Fruit::Ends,
        fruits: [0.68, 0.66, 0.3],
    },
    // A small tree: a trunk up to 25 cm that forks low into heavy limbs, a wide crown whose last joints hang, chains of green fruit under them.
    Habit {
        name: "jumping",
        tall: [1.6, 4.0],
        joint: [0.12, 0.2],
        thick: [0.028, 0.038],
        coat: [0.02, 0.027],
        cover: [0.45, 0.65],
        tubercle: 0.013,
        many: [0.86, 1.0],
        trunks: [1.0, 1.0],
        bare: [0.16, 0.28],
        wide: [0.85, 1.25],
        widest: 0.5,
        angle: [28.0, 66.0],
        kids: 4,
        rise: -0.12,
        trunk: 0.036,
        dropped: [5.0, 11.0],
        cold: -8.0,
        fruit: Fruit::Chains,
        fruits: [0.36, 0.45, 0.22],
    },
    // Its branches in whorls round each stem's end, upright canes, ropy: a candelabrum as wide as high; its yellow fruit on their ends all winter.
    Habit {
        name: "cane",
        tall: [0.8, 3.0],
        joint: [0.13, 0.26],
        thick: [0.024, 0.036],
        coat: [0.01, 0.018],
        cover: [0.2, 0.42],
        tubercle: 0.026,
        many: [0.45, 0.95],
        trunks: [1.0, 2.4],
        bare: [0.12, 0.26],
        wide: [0.9, 1.25],
        widest: 0.72,
        angle: [30.0, 58.0],
        kids: 5,
        rise: 0.34,
        trunk: 0.034,
        dropped: [0.0, 3.0],
        cold: -24.0,
        fruit: Fruit::Ends,
        fruits: [0.8, 0.7, 0.2],
    },
    // From the ground a few trunks, long thin joints forking like antlers, open.
    Habit {
        name: "staghorn",
        tall: [1.0, 3.2],
        joint: [0.16, 0.3],
        thick: [0.017, 0.028],
        coat: [0.01, 0.018],
        cover: [0.25, 0.45],
        tubercle: 0.024,
        many: [0.35, 0.85],
        trunks: [3.0, 6.0],
        bare: [0.05, 0.12],
        wide: [0.8, 1.2],
        widest: 0.75,
        angle: [22.0, 46.0],
        kids: 3,
        rise: 0.22,
        trunk: 0.02,
        dropped: [0.0, 3.0],
        cold: -13.0,
        fruit: Fruit::Ends,
        fruits: [0.62, 0.5, 0.24],
    },
    // A tangle of stems a finger thin or less, a long lone spine here and there; red fruit all along it in winter.
    Habit {
        name: "pencil",
        tall: [0.5, 1.7],
        joint: [0.09, 0.18],
        thick: [0.007, 0.011],
        coat: [0.012, 0.03],
        cover: [0.12, 0.2],
        tubercle: 0.022,
        many: [0.55, 0.95],
        trunks: [3.0, 7.0],
        bare: [0.03, 0.1],
        wide: [0.9, 1.35],
        widest: 0.62,
        angle: [30.0, 62.0],
        kids: 4,
        rise: 0.12,
        trunk: 0.013,
        dropped: [0.0, 2.0],
        cold: -16.0,
        fruit: Fruit::Ends,
        fruits: [0.76, 0.13, 0.08],
    },
];

/// Its habit's genes, drawn within its form's ranges: which; its joints' stem and coat, m; its trunks, where its crown begins, how wide it is, of its
/// height; its old wood's colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cholla {
    pub habit: usize,
    pub thick: f64,
    pub coat: f64,
    pub trunks: u32,
    pub bare: f64,
    pub wide: f64,
    pub dropped: u32,
    pub old: V3,
}
impl Cholla {
    pub fn habit(&self) -> &'static Habit {
        &HABITS[self.habit]
    }
    /// Its genes by its shape's draws, at a place whose coldest hours are `frost` (or the way of growing asked for), each length `stretch` times the Earth's.
    pub(super) fn drawn(sh: &mut Stream, way: Option<usize>, frost: f64, stretch: f64) -> Cholla {
        let can: Vec<usize> = (0..HABITS.len()).filter(|h| HABITS[*h].cold <= frost).collect();
        // (Where none would live, asked for by its name: the hardiest.)
        let nth = ((sh.share() * can.len() as f64) as usize).min(can.len().saturating_sub(1));
        let habit = way.unwrap_or_else(|| can.get(nth).copied().unwrap_or(CANE)).min(HABITS.len() - 1);
        let h = &HABITS[habit];
        let (thick, coat) = (sh.between(h.thick[0], h.thick[1]) * stretch, sh.between(h.coat[0], h.coat[1]) * stretch);
        let trunks = round(sh.between(h.trunks[0], h.trunks[1])) as u32;
        let (bare, wide) = (sh.between(h.bare[0], h.bare[1]), sh.between(h.wide[0], h.wide[1]));
        let dropped = round(sh.between(h.dropped[0], h.dropped[1])) as u32;
        let own = sh.share();
        Cholla { habit, thick, coat, trunks, bare, wide, dropped, old: core::array::from_fn(|i| lerp(OLD[0][i], OLD[1][i], own)) }
    }
}
/// A spine's sheath, papery, a cholla's alone: what is seen of its spines from any way off is it, white to golden, over their own colour.
pub(super) const SHEATH: V3 = [0.88, 0.82, 0.66];
/// The thickest trunk measured, its radius, m (F233: 25 cm across): none is thicker, however tall.
const THICKEST: f64 = 0.125;
/// The hardiest of the five.
const CANE: usize = 2;
/// Its old wood's colour, the darkest and the palest.
const OLD: [V3; 2] = [[0.2, 0.165, 0.135], [0.36, 0.31, 0.26]];

/// A joint: from a to b, its stem's radius and its coat's over it; which it grew from; how many it carries, itself with them; how worn it is (0 its young
/// one's green under its whole coat, 1 bark, no spine left); lying on the ground.
#[derive(Clone, Copy, Debug)]
pub(super) struct Joint {
    pub(super) a: V3,
    pub(super) b: V3,
    pub(super) r: f64,
    pub(super) coat: f64,
    from: usize,
    kids: u32,
    carries: f64,
    worn: f64,
    lying: bool,
}
const NONE: usize = usize::MAX;
/// How much longer a joint may be drawn, for its plant to stand as high as asked: a small one of a few joints stands lower.
const DRAWN_OUT: f64 = 1.2;

/// One of its plants as it is grown: its height, m; its joints; where its crown begins, how wide it is, of its height; its trunks; its dropped joints,
/// and how many of them have rooted into plants of their own.
struct Stand {
    high: f64,
    most: usize,
    bare: f64,
    wide: f64,
    trunks: u32,
    dropped: u32,
    rooted: u32,
}

impl LowCactus {
    fn stand(&self, c: &Cholla, nth: usize) -> Stand {
        let grown = Stand { high: self.long, most: self.parts as usize, bare: c.bare, wide: c.wide, trunks: c.trunks, dropped: c.dropped, rooted: 0 };
        let of = |share: f64| (share * grown.most as f64) as usize;
        match nth {
            0 => Stand { high: 0.52 * grown.high, most: of(0.42), bare: 0.5 * c.bare, wide: 0.92 * c.wide, dropped: c.dropped / 4, ..grown },
            2 => Stand { high: 0.86 * grown.high, most: of(0.72), rooted: if c.dropped > 4 { 3 } else { 1 }, ..grown },
            3 => Stand { high: 1.06 * grown.high, bare: (1.45 * c.bare).min(0.58), wide: 1.1 * c.wide, dropped: c.dropped + c.dropped / 2, ..grown },
            _ => grown,
        }
    }
    /// One of its plants' joints.
    pub(super) fn grown(&self, nth: usize) -> Vec<Joint> {
        let Some(c) = &self.cholla else { return Vec::new() };
        let (h, stand) = (c.habit(), self.stand(c, nth));
        let mut s = Stream::new(seed_in(self.seed, nth as u32), MODEL);
        let mut joints = plant(&mut s, h, c, &stand, self.part);
        // (Its dropped joints round its foot, some of them rooted: small plants of a few joints, none in its trunk.)
        let spread = joints.iter().map(|j| length([j.b[0], 0.0, j.b[2]])).fold(2.0 * self.part, f64::max);
        for i in 0..stand.rooted {
            // (No lower than its first joints, no higher than so many build.)
            let most = (stand.most / 12).clamp(6, 22);
            let high = (stand.high * s.between(0.16, 0.34)).max(1.5 * self.part).min(0.8 * self.part * (1.0 + log(most as f64) / LN_2));
            let small = Stand { high, most, bare: 0.05, wide: 1.1, trunks: 1, dropped: 0, rooted: 0 };
            let (az, far) = (TAU * (f64::from(i) + s.share()) / f64::from(stand.rooted), spread * s.between(0.65, 1.0));
            let (foot, first) = ([far * cos(az), 0.0, far * sin(az)], joints.len());
            joints.extend(plant(&mut s, h, c, &small, self.part).into_iter().map(|j| {
                Joint { a: add(j.a, foot), b: add(j.b, foot), from: if j.from == NONE { NONE } else { j.from + first }, ..j }
            }));
        }
        for _ in 0..stand.dropped {
            let (az, d, far, long) = (s.share() * TAU, s.share() * TAU, spread * sqrt(s.between(0.03, 1.1)), self.part * s.between(0.55, 0.95));
            let r = 0.5 * c.thick;
            let half = mul([cos(d), 0.14 * (s.share() - 0.5), sin(d)], 0.5 * long);
            let mid = [far * cos(az), r + 0.45 * c.coat, far * sin(az)];
            let worn = if s.share() < 0.3 { 0.625 } else { 0.125 };
            joints.push(Joint { a: sub(mid, half), b: add(mid, half), r, coat: c.coat, from: NONE, kids: 0, carries: 1.0, worn, lying: true });
        }
        joints
    }
}

/// How wide a crown may be at a height of it (0 its foot, 1 its top), of its widest.
fn outline(t: f64, widest: f64) -> f64 {
    if !(-0.12..=1.0).contains(&t) {
        return 0.0;
    }
    if t < widest { 0.42 + 0.58 * sin(FRAC_PI_2 * (t / widest).max(0.0)) } else { sqrt((1.0 - ((t - widest) / (1.0 - widest)).powi(2)).max(0.0)) }
}

/// A joint from `a` its way, so long, from another.
fn joint(a: V3, dir: V3, far: f64, from: usize) -> Joint {
    Joint { a, b: add(a, mul(dir, far)), r: 0.0, coat: 0.0, from, kids: 0, carries: 1.0, worn: 0.0, lying: false }
}
/// A plant's trunks up to where its crown begins, so high (`base`), a joint `long`, its crown `half` as wide: each one's last joint, its crown's first.
fn trunks(s: &mut Stream, st: &Stand, (base, long, half): (f64, f64, f64), out: &mut Vec<Joint>) -> Vec<usize> {
    // (One near upright, several each leaning its own way.)
    let turned = s.share() * TAU;
    let mut bases = Vec::new();
    for i in 0..st.trunks.max(1) {
        let az = turned + TAU * (f64::from(i) + 0.3 * (s.share() - 0.5)) / f64::from(st.trunks.max(1));
        let lean = if st.trunks > 1 { s.between(0.22, 0.75) } else { s.between(0.0, 0.14) };
        let dir = [sin(lean) * cos(az), cos(lean), sin(lean) * sin(az)];
        let mut at = if st.trunks > 1 { mul([cos(az), 0.0, sin(az)], 0.02 * st.high) } else { [0.0; 3] };
        let pieces = (round(base / long) as usize).clamp(1, 6);
        let mut from = NONE;
        for _ in 0..pieces {
            let way = unit(add(dir, [0.2 * (s.share() - 0.5), 0.0, 0.2 * (s.share() - 0.5)]));
            // (It ends within its crown's foot, however tall and bare: from outside it, nothing would grow.)
            let far = (base / pieces as f64).max(0.5 * long);
            let end = add(at, mul(way, far));
            let within = (0.3 * half / end[0].hypot(end[2]).max(1e-9)).min(1.0);
            out.push(joint(at, unit(sub([end[0] * within, end[1], end[2] * within], at)), far, from));
            if from != NONE {
                out[from].kids += 1;
            }
            from = out.len() - 1;
            at = out[from].b;
        }
        bases.push(from);
    }
    bases
}
/// A plant grown to its height, its foot at 0: its trunks, then its crown filled (this page's head).
fn plant(s: &mut Stream, h: &Habit, c: &Cholla, st: &Stand, part: f64) -> Vec<Joint> {
    let most = st.most.max(4);
    let long = part.min(0.62 * st.high);
    // (Its crown never too narrow for a joint.)
    let (base, half, tip) = (st.bare * st.high, (0.5 * st.wide * st.high).max(1.05 * long), 0.5 * c.thick + c.coat);
    let top = (st.high - tip).max(base + long);
    let mut out: Vec<Joint> = Vec::with_capacity(most);
    let bases = trunks(s, st, (base, long, half), &mut out);
    // Its crown: each joint in turn bears another where there is room, first so far apart that they are its limbs.
    let (least, mut gap) = (1.15 * (c.thick + 0.6 * c.coat), (0.42 * half).max(1.2 * long));
    let mut order = vec![0u32; out.len()];
    while out.len() < most && gap > least {
        let (before, mut i) = (out.len(), bases[0].min(out.len() - 1));
        while i < out.len() && out.len() < most {
            let on = out[i];
            let is_base = bases.contains(&i);
            if (i < before && !is_base && order[i] == 0) || on.kids >= if is_base { h.kids.max(4) } else { h.kids } {
                i += 1;
                continue;
            }
            let dir = unit(sub(on.b, on.a));
            // (Its own limb under it, as far down as the gap reaches, is no crowd: a limb runs up to its crown's edge, whatever the gap between limbs.)
            let mut limb = vec![i];
            let (mut under, mut far) = (on.from, 0.0);
            while under != NONE && far < gap + long {
                limb.push(under);
                far += length(sub(out[under].b, out[under].a));
                under = out[under].from;
            }
            for _ in 0..5 {
                // (The first straight on, or nearly: what makes a limb; the rest off it, round it by the golden angle.)
                let leads = on.kids == 0 && !is_base;
                let off = if leads { s.between(4.0, 0.5 * h.angle[0] + 6.0) } else { s.between(h.angle[0], h.angle[1]) } * PI / 180.0;
                // (A trunk's first any way round: one fixed might always lead out of its crown.)
                let round = if is_base && on.kids == 0 { TAU } else { 1.6 };
                let az = GOLDEN * f64::from(on.kids) + 1.7 * i as f64 + round * (s.share() - 0.5);
                let side = turn(side_of(dir), dir, az);
                let bent = add(mul(dir, cos(off)), mul(side, sin(off)));
                // (Its limbs rise and spread whatever its last joints do; those hang once their crown is all but filled, never curled under.)
                let rise = match (gap > 1.7 * long, h.rise < 0.0) {
                    (true, _) => h.rise.max(0.2),
                    (false, true) if dir[1] < -0.3 => 0.0,
                    (false, true) => 2.6 * h.rise,
                    _ => h.rise,
                };
                let way = unit([bent[0], bent[1] + rise, bent[2]]);
                let new = joint(sub(on.b, mul(dir, 0.06 * long * f64::from(on.kids))), way, long * s.between(0.72, 1.1), i);
                let t = (new.b[1] - base) / (top - base);
                let wide = half * outline(t, h.widest);
                let wide = if (-0.12..=1.0).contains(&t) { wide.max(0.8 * long) } else { wide };
                if new.b[1] > top || new.b[1] < 0.12 * long + tip || new.b[0].hypot(new.b[2]) > wide {
                    continue;
                }
                let mid = mul(add(new.a, new.b), 0.5);
                let near = |p: V3, q: V3, d: f64| {
                    let v = sub(p, q);
                    dot(v, v) < d * d
                };
                let crowded = out.iter().enumerate().any(|(k, o)| {
                    let kin = limb.contains(&k) || o.from == i;
                    let d = if kin { least.max(0.34 * long) } else { gap };
                    (k != i && near(new.b, o.b, d)) || (!kin && (near(new.b, mul(add(o.a, o.b), 0.5), 0.8 * d) || near(mid, o.b, 0.6 * d)))
                });
                if !crowded {
                    out[i].kids += 1;
                    order.push(order[i] + 1);
                    out.push(new);
                    break;
                }
            }
            i += 1;
        }
        if out.len() == before {
            gap *= 0.84;
        }
    }
    dress(&mut out, c, st, (h.trunk * st.high).min(THICKEST));
    // (Laid out to its height, or as near it as its joints reach without being drawn out: what tops it, its coat with it.)
    let k = (st.high / topped(&out)).min(DRAWN_OUT);
    for j in &mut out {
        (j.a, j.b) = (mul(j.a, k), mul(j.b, k));
    }
    out
}

/// How high joints stand, m, their coats with them.
fn topped(joints: &[Joint]) -> f64 {
    joints.iter().map(|j| j.b[1] + 0.8 * (j.r + j.coat)).fold(1e-6, f64::max)
}

/// How thick each is and how worn, by what it carries: a young stem in its whole coat, a trunk as thick as its plant is high, all bark.
fn dress(out: &mut [Joint], c: &Cholla, st: &Stand, trunk: f64) {
    for i in (0..out.len()).rev() {
        if out[i].from != NONE {
            let n = out[i].carries;
            out[out[i].from].carries += n;
        }
    }
    let all = out.iter().map(|j| j.carries).fold(1.0, f64::max);
    let young = 0.5 * c.thick;
    for j in out.iter_mut() {
        let much = ((j.carries - 1.0) / (all - 1.0).max(1.0)).max(0.0);
        j.r = young + (trunk - young).max(0.0) * pow(much, 0.62);
        // (Bark by what it carries; low down on an old one sooner.)
        let worn = clamp(1.5 * pow(much, 0.4) - 0.12 + 0.3 * clamp(1.0 - 2.0 * j.b[1] / st.high) * clamp(st.high));
        j.worn = round(8.0 * if j.carries < 1.5 { 0.0 } else { worn }) / 8.0;
        j.coat = c.coat * (1.0 - 0.75 * j.worn);
    }
}

/// uv.x of a point so far along a joint so worn: its eighths worn twice over, and a half, so that no rounding tells it another's.
fn told(worn: f64, along: f64) -> f64 {
    2.0 * round(8.0 * worn) + 0.5 + along
}
/// A coat's card: along a joint and past its end by its spines, `across` it, as wide as they reach.
fn coat(m: &mut Mesh, j: &Joint, across: V3, (open, own): (f64, f64), much: f64, look: V3) {
    let way = unit(sub(j.b, j.a));
    let wide = (j.r + j.coat) * much;
    let side = mul(across, wide);
    let (a, b) = (j.a, add(j.b, mul(way, j.coat + 0.4 * j.r)));
    let (u0, u1) = (told(j.worn, 0.0), told(j.worn, 1.0));
    m.quad([sub(a, side), add(a, side), add(b, side), sub(b, side)], [[u0, -1.0], [u0, 1.0], [u1, 1.0], [u1, -1.0]], [open, own, 0.0], COAT + 0.449 * j.r / wide, Some([look; 4]));
}

/// How open to the sky a crown is at a place of it, from its middle: a tree's leaves' (draw/shaders/made/flora `crownShade`).
struct Crown {
    middle: V3,
    half: [f64; 2],
}
impl Crown {
    fn of(joints: &[Joint], bare: f64) -> Crown {
        let up = joints.iter().filter(|j| !j.lying);
        let (high, wide) = up.fold((0.01f64, 0.01f64), |(h, w), j| (h.max(j.b[1]), w.max(j.b[0].hypot(j.b[2]))));
        Crown { middle: [0.0, 0.5 * (1.0 + bare) * high, 0.0], half: [wide, 0.5 * (1.0 - bare) * high] }
    }
    fn open(&self, p: V3) -> f64 {
        let t = clamp((length([p[0] / self.half[0], (p[1] - self.middle[1]) / self.half[1], p[2] / self.half[0]]) - 0.2) / 0.75);
        0.5 + 0.5 * t * t * (3.0 - 2.0 * t)
    }
}

/// A cholla's plant: its old wood in tubes, its young joints each a stem in two crossed cards of its coat; its flowers at its ends, its fruit on them or in
/// chains under them. Its middle level: a card a joint, its old wood three-sided. A joint's corners tell its paint, where a colour is told, how open to the
/// sky it is and its own share; a card's own number how much of it its stem is.
pub(super) fn cholla(g: &LowCactus, nth: usize, l: &mut Level) -> Mesh {
    let mut m = Mesh { out: Vec::new(), bark: g.skin };
    let Some(c) = &g.cholla else { return m };
    let (h, joints) = (c.habit(), g.grown(nth));
    let crown = Crown::of(&joints, c.bare);
    let thin = h.cover[1] < 0.3;
    let mut s = Stream::new(g.seed ^ nth as u32, FLOWERS);
    let mut ends = 0;
    for (i, j) in joints.iter().enumerate() {
        let way = unit(sub(j.b, j.a));
        let side = side_of(way);
        let mid = mul(add(j.a, j.b), 0.5);
        // (Lit as one mass, a little by its own side: a crown's.)
        let out = if j.lying { [0.0, 1.0, 0.0] } else { unit(add(sub(mid, crown.middle), [0.0, 0.5 * crown.half[1], 0.0])) };
        let look = (if j.lying { 0.9 } else { crown.open(mid) }, s.share());
        let end = j.kids == 0;
        let old = j.worn > 0.6;
        if old || !l.mid {
            stem(&mut m, (j, joints.get(j.from)), side, look, (out, thin, l.mid));
        }
        if !old {
            // (The one that faces out of its crown first; its middle level's only one, now that one, now across it.)
            let flat = cross(way, out);
            let face = if length(flat) > 0.2 { unit(flat) } else { side };
            let across = cross(way, face);
            if l.mid {
                coat(&mut m, j, if i % 3 == 2 && !j.lying { across } else { face }, look, 1.12, out);
            } else {
                coat(&mut m, j, face, look, 1.0, out);
                if !thin || end {
                    coat(&mut m, j, across, look, 1.0, unit(add(out, mul(face, 0.4))));
                }
            }
        }
        if !end || j.lying {
            continue;
        }
        ends += 1;
        if h.fruit == Fruit::Chains && ends % 3 == 0 && j.b[1] > 0.6 * crown.middle[1] {
            chain(&mut m, &mut s, j, out, (g, look.0), l.mid);
        } else if ends % if l.mid { 4 } else { 2 } == 0 {
            let f = if thin { 0.014 } else { 0.022 };
            let at = add(j.b, mul(way, 0.5 * (j.r + j.coat)));
            bud(&mut m, l, (sub(at, mul(side, 1.5 * f)), add(at, mul(side, 1.5 * f))), f, cross(way, side));
        }
    }
    m
}
/// A joint's own stem: from the one it grew from (as thick there, if it is wood), its end closed where nothing grows on it.
fn stem(m: &mut Mesh, (j, from): (&Joint, Option<&Joint>), side: V3, (open, own): (f64, f64), (out, thin, mid): (V3, bool, bool)) {
    let (way, long, old, end) = (unit(sub(j.b, j.a)), length(sub(j.b, j.a)), j.worn > 0.6, j.kids == 0);
    let ring = |at: V3, r: f64, along: f64| Ring { at, way, side, r, along, narrows: 0.0 };
    let foot = match from {
        Some(f) if old => f.r.min(1.25 * j.r),
        None if old => 1.12 * j.r,
        _ => 0.84 * j.r,
    };
    let last = if end { 1.0 - 0.8 * j.r / long } else { 1.0 };
    let mut rings = vec![ring(j.a, foot, 0.0), ring(add(j.a, mul(sub(j.b, j.a), last)), j.r, long * last)];
    if end {
        rings.push(ring(add(j.b, mul(way, 0.15 * j.r)), 0.0, long + 0.15 * j.r));
    }
    narrowing(&mut rings);
    let sides = match (mid, old) {
        (false, true) if j.r > 0.035 => 6,
        (false, true) => 4,
        _ => 3,
    };
    let laid = m.out.len();
    smooth(m, &rings, sides, Skin::Ribs(if thin { 3.0 } else { 5.0 }), [open, own, 0.0]);
    for c in m.out[laid..].chunks_exact_mut(STRIDE) {
        let n = unit(add(mul([c[3], c[4], c[5]], 0.75), mul(out, if old { 0.15 } else { 0.5 })));
        c[3..6].copy_from_slice(&n);
        (c[9], c[10], c[11]) = (JOINT, told(j.worn, (c[11] / long).min(1.0)), c[10]);
    }
}

/// A chain of fruit hung from a joint's end, each from the last, for years: two crossed cards (one at its middle level), so many fruit along.
fn chain(m: &mut Mesh, s: &mut Stream, j: &Joint, out: V3, (g, open): (&LowCactus, f64), mid: bool) {
    let (many, one) = (round(s.between(3.0, 8.0)), s.between(0.026, 0.036));
    let az = s.share() * PI;
    let from = add(j.b, [0.0, -0.4 * j.r, 0.0]);
    let to = add(from, [0.03 * out[0], -(many * one).min(from[1] - 0.05).max(one), 0.03 * out[2]]);
    for k in 0..if mid { 1 } else { 2 } {
        let a = az + FRAC_PI_2 * f64::from(k);
        let side = mul([cos(a), 0.0, sin(a)], 0.5 * one * if mid { 1.3 } else { 1.0 });
        m.quad([sub(from, side), add(from, side), add(to, side), sub(to, side)], [[0.0, -1.0], [0.0, 1.0], [many, 1.0], [many, -1.0]], mul(g.fruit, open), CHAIN, Some([out; 4]));
    }
}

impl LowCactus {
    /// A cholla's numbers as its own paint reads them (draw/shaders/chollas.wgsl): how long a coat's card is for its half-width, how many rows of tubercles
    /// a joint has, how much its spines hide, whether they stand alone; their colour, how many tubercles round it. Then its old wood's colour.
    pub fn painted(&self) -> ([f64; 12], [f64; 12]) {
        let (mut skin, mut wood) = ([0.0; 12], [0.0; 12]);
        let Some(c) = &self.cholla else { return (skin, wood) };
        let long = (self.part + c.coat + 0.2 * c.thick) / (0.5 * c.thick + c.coat);
        let rows = round(self.part / c.habit().tubercle).clamp(3.0, 22.0);
        let lone = c.habit().cover[1] < 0.3;
        let [r, g, b] = self.spine;
        skin[..8].copy_from_slice(&[long, rows, self.spines / 0.7, f64::from(u8::from(lone)), r, g, b, if lone { 3.0 } else { 5.0 }]);
        wood[..3].copy_from_slice(&c.old);
        (skin, wood)
    }
}
