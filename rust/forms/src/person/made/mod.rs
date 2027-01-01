//! A person made of a few numbers (`Looks`): MakeHuman's body (CC0, `body.pack`, cut out of their files by `tools/body.mjs`) with the shapes those numbers ask for, in a plain shirt, shorts and
//! shoes of ours, on our skeleton, as the model every figure is (`Model`). The same numbers make the same person, anywhere: the game makes whoever it needs, in a few hundredths of a second.
//! **Never without a garment, and grown up**: the pack holds no body under the shirt, the shorts and the shoes, `made` always lays them, and it knows no shape younger than a young adult's.
mod body;

use super::math::{V3, about, add, add_k, clamp, cross, ease, mix3, scale, sub, turn, unit};
use super::model::corners::{Corner, packed, rounds_of};
use super::model::skeleton_of::stands;
use super::model::{Model, ModelNode, Part, Triangles};
use super::skeleton::{bone, bone_of};
use body::Body;

/// What a place of him is of, as the pack numbers them (`tools/body.mjs`, `KINDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Skin,
    Lips,
    Brows,
    Hair,
    White,
    Iris,
    Shirt,
    Shorts,
    Shoes,
    /// A fingerless glove, on the hand itself: his skin's colour where he wears none.
    Glove,
    /// The line of his lashes, along the upper lid.
    Lash,
}
pub const KINDS: [Kind; 11] = [Kind::Skin, Kind::Lips, Kind::Brows, Kind::Hair, Kind::White, Kind::Iris, Kind::Shirt, Kind::Shorts, Kind::Shoes, Kind::Glove, Kind::Lash];
/// How each shines (0 to 1), in the order of `KINDS`; two of them say what the light does there as well (`person_person`, the shader): living skin, and an eye.
const SKIN: f64 = 0.22;
const EYE: f64 = 0.4;
const SHINES: [f64; 11] = [SKIN, SKIN, SKIN, 0.3, EYE, EYE, 0.0, 0.0, 0.1, 0.5, SKIN];

/// Whom one makes. Each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Looks {
    pub name: &'static str,
    /// A woman at 0, a man at 1.
    pub man: f64,
    /// Some 25 years old at 0, old at 1.
    pub old: f64,
    /// 0.5: as most are.
    pub muscle: f64,
    pub weight: f64,
    pub height: f64,
    /// How near the proportions a sculptor would give him; 0.5: as most are.
    pub proportions: f64,
    /// How much of each ancestry: African, Asian, European; together 1.
    pub from: [f64; 3],
    /// The colour of each of `KINDS`, as the screen shows it, 0 to 1.
    pub colours: [V3; 11],
    /// How much of a beard shows, shaven; 0: none grows.
    pub beard: f64,
}
const fn c(r: u8, g: u8, b: u8) -> V3 {
    [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0]
}
const PLAIN: [V3; 11] =
    [c(207, 157, 126), c(170, 106, 92), c(66, 47, 35), c(61, 44, 33), c(206, 198, 188), c(84, 72, 48), c(98, 104, 84), c(62, 66, 72), c(52, 45, 40), c(52, 54, 47), c(44, 30, 24)];
const HERS: [V3; 11] =
    [c(220, 171, 141), c(190, 116, 106), c(92, 60, 42), c(122, 75, 46), c(212, 205, 196), c(78, 88, 72), c(98, 104, 84), c(62, 66, 72), c(52, 45, 40), c(52, 54, 47), c(40, 27, 22)];
pub const HIM: Looks = Looks { name: "man", man: 1.0, old: 0.34, muscle: 0.7, weight: 0.48, height: 0.5, proportions: 0.75, from: [0.0, 0.0, 1.0], colours: PLAIN, beard: 0.4 };
pub const HER: Looks = Looks { name: "woman", man: 0.0, old: 0.18, muscle: 0.58, weight: 0.48, height: 0.52, proportions: 0.75, from: [0.0, 0.0, 1.0], colours: HERS, beard: 0.0 };

/// How much of the least, the middle and the most a number asks.
fn thirds(v: f64) -> [f64; 3] {
    let v = clamp(v, 0.0, 1.0);
    [(1.0 - 2.0 * v).max(0.0), 1.0 - (2.0 * v - 1.0).abs(), (2.0 * v - 1.0).max(0.0)]
}
/// How much of each shape these looks ask, by its name in the pack.
fn shapes(l: &Looks) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let man = clamp(l.man, 0.0, 1.0);
    let old = clamp(l.old, 0.0, 1.0);
    for (sex, s) in [("female", 1.0 - man), ("male", man)] {
        for (age, a) in [("young", 1.0 - old), ("old", old)] {
            let by = s * a;
            out.extend(["african", "asian", "caucasian"].iter().zip(l.from).map(|(from, f)| (format!("{from}-{sex}-{age}"), by * f)));
            for (muscle, m) in ["min", "average", "max"].iter().zip(thirds(l.muscle)) {
                out.extend(["min", "average", "max"].iter().zip(thirds(l.weight)).map(|(weight, w)| (format!("universal-{sex}-{age}-{muscle}muscle-{weight}weight"), by * m * w)));
            }
            let ([low, _, tall], [odd, _, fine]) = (thirds(l.height), thirds(l.proportions));
            out.extend([("min", low), ("max", tall)].map(|(h, v)| (format!("{sex}-{age}-averagemuscle-averageweight-{h}height"), by * v)));
            out.extend([("uncommon", odd), ("ideal", fine)].map(|(p, v)| (format!("{sex}-{age}-averagemuscle-averageweight-{p}proportions"), by * v)));
        }
    }
    // (The middle build is the body as it is: it has no shape.)
    out.retain(|(name, v)| *v > 0.0 && !name.ends_with("-averagemuscle-averageweight"));
    out
}

/// So many times a garment's points are drawn towards their neighbours, one time in, one time out (Taubin's way, which does not shrink it): it hangs over what it hugged.
const EASES: usize = 60;
/// A garment's points eased: which, how much of each hangs, its neighbours.
fn eased(at: &mut [V3], cloth: &[(usize, f64, Vec<u32>)]) {
    let mut to: Vec<V3> = cloth.iter().map(|(i, ..)| at[*i]).collect();
    for k in 0..EASES {
        let by = if k % 2 == 0 { 0.5 } else { -0.52 };
        for ((i, hangs, next), to) in cloth.iter().zip(&mut to) {
            let sum = next.iter().fold([0.0; 3], |s, j| add(s, at[*j as usize]));
            *to = mix3(at[*i], scale(sum, 1.0 / next.len() as f64), by * hangs);
        }
        for ((i, ..), to) in cloth.iter().zip(&to) {
            at[*i] = *to;
        }
    }
}
/// Which way out each corner looks: the mean of its triangles', by their size.
fn ways(at: &[V3], triangles: &[u16]) -> Vec<V3> {
    let mut out = vec![[0.0; 3]; at.len()];
    for t in triangles.as_chunks::<3>().0 {
        let [a, b, c] = t.map(usize::from);
        let way = cross(sub(at[b], at[a]), sub(at[c], at[a]));
        for i in [a, b, c] {
            out[i] = add(out[i], way);
        }
    }
    out.iter().map(|w| unit(*w)).collect()
}

/// How far each upper lid is let down over its eye from where MakeHuman has it, radians: at rest, not staring.
const LID: f64 = 0.035;
/// The colour of a corner: its own, redder by how red he is there, and a shaven beard's shadow; brows, lips and lashes let into the skin round them.
fn coloured(c: &body::Drawing, looks: &Looks) -> [V3; 2] {
    let of = |k: Kind| looks.colours[k as usize];
    let soft = matches!(c.past, Kind::Lips | Kind::Brows | Kind::Lash);
    let mut own = of(c.of);
    if c.of == Kind::Skin {
        let by = |v: V3, m: V3, t: f64| mix3(v, [v[0] * m[0], v[1] * m[1], v[2] * m[2]], t);
        own = by(own, [1.0, 0.8, 0.77], c.red);
        own = by(own, [0.72, 0.74, 0.8], c.beard * looks.beard);
        if soft {
            own = mix3(own, of(c.past), 1.0 - ease((c.edge - 0.35) / 0.4));
        }
    }
    [own, if soft { own } else { of(c.past) }]
}
/// Whoever these looks are, in a plain shirt, shorts and shoes.
pub fn made(looks: &Looks) -> Result<Model, String> {
    of(looks, false)
}
/// The same, his hands in fingerless gloves or not: what is worn over it is `worn`'s.
pub(in crate::person) fn of(looks: &Looks, gloved: bool) -> Result<Model, String> {
    // (No glove on a bare hand: its colour is the skin's.)
    let mut looks = *looks;
    if !gloved {
        looks.colours[Kind::Glove as usize] = looks.colours[Kind::Skin as usize];
    }
    let looks = &looks;
    let body = Body::read()?;
    let points = body.shaped(&shapes(looks))?;
    // His joints, each in the middle of its cubes.
    let middle = |cubes: &[Vec<usize>]| {
        let all = cubes.iter().flatten();
        scale(all.clone().fold([0.0; 3], |s, i| add(s, points[*i])), 1.0 / all.count().max(1) as f64)
    };
    let mut nodes: Vec<ModelNode> = body.joints.iter().map(|j| ModelNode { name: j.name.clone(), parent: j.parent, at: middle(&j.cubes), by: if j.extra.is_some() { None } else { bone_of(&j.name) }, extra: j.extra }).collect();
    let ankle = |nodes: &[ModelNode]| nodes.iter().find(|n| n.name == "leftFoot").map(|n| n.at[1]).ok_or("no foot");
    // (Where his hips are over his feet, his soles on the ground: as far under his ankles as his steps are reckoned from.)
    let (_, _, size) = stands(&nodes)?;
    let from = [0.0, ankle(&nodes)? - SOLE * size, nodes[bone::HIPS].at[2]];
    for n in &mut nodes {
        n.at = sub(n.at, from);
    }
    let (offsets, turned, size) = stands(&nodes)?;

    let mut at: Vec<V3> = body.corners.iter().map(|c| sub(mix3(points[c.a], points[c.b], c.share), from)).collect();
    lids(&body, &nodes, &mut at);
    let hangs = |c: &body::Drawing| match c.of {
        Kind::Shirt => Some(c.edge),
        Kind::Shorts | Kind::Shoes => Some(1.0),
        _ => None,
    };
    let next = body.neighbours().into_iter().zip(&body.corners).enumerate().filter(|(_, (n, _))| !n.is_empty());
    let cloth: Vec<(usize, f64, Vec<u32>)> = next.filter_map(|(i, (n, c))| Some((i, hangs(c)?, n))).collect();
    eased(&mut at, &cloth);
    let out = ways(&at, &body.triangles);
    for ((p, way), c) in at.iter_mut().zip(out).zip(&body.corners) {
        *p = add_k(*p, way, c.out);
        if c.of == Kind::Shoes {
            p[1] *= 1.0 - c.edge;
        }
    }
    let out = ways(&at, &body.triangles);
    let corners: Vec<Corner> = (0..at.len())
        .map(|i| {
            let c = &body.corners[i];
            let mut to: Corner = [0.0; 25];
            to[..3].copy_from_slice(&at[i]);
            to[3..6].copy_from_slice(&out[i]);
            let [own, past] = coloured(c, looks);
            to[6..9].copy_from_slice(&own);
            to[9..12].copy_from_slice(&past);
            to[12] = if own == past { 1.0 } else { c.edge };
            to[13] = c.dark;
            to[14] = SHINES[c.of as usize];
            for (k, (joint, share)) in body.held(c).into_iter().enumerate() {
                (to[15 + k], to[19 + k]) = (joint as f64, share);
            }
            to
        })
        .collect();
    let tall = at.iter().fold(0.0, |y: f64, p| y.max(p[1]));
    let parts = body.parts.iter().map(|p| Part { name: p.name.clone(), from: p.from, count: p.count }).collect();
    Ok(Model { name: looks.name.into(), offsets, made: turned, size, tall, rounds: rounds_of(&corners, nodes.len()), nodes, corners: packed(&corners), triangles: Triangles::Short(body.triangles), parts })
}
/// His upper lids let down.
fn lids(body: &Body, nodes: &[ModelNode], at: &mut [V3]) {
    for (lid, node) in nodes.iter().enumerate().filter(|(_, n)| n.name.ends_with("Lid")) {
        for (p, c) in at.iter_mut().zip(&body.corners) {
            let share = body.held(c).iter().filter(|h| h.0 == lid).map(|h| h.1).sum::<f64>();
            if share > 0.0 {
                *p = add(node.at, turn(about([1.0, 0.0, 0.0], LID * share), sub(*p, node.at)));
            }
        }
    }
}
/// How far under his ankles his soles are, m, on the average man (`sim::person::feet::BODY`).
const SOLE: f64 = 0.095;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::person::math::length;
    use crate::person::model::{MOST_JOINTS, STRIDE};

    fn at(m: &Model, i: usize) -> V3 {
        std::array::from_fn(|k| f64::from(f32::from_le_bytes(m.corners[i * STRIDE + 4 * k..][..4].try_into().expect("four"))))
    }
    /// The places of a part's corners.
    fn of_part(m: &Model, name: &str) -> impl Iterator<Item = V3> {
        let part = m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
        let Triangles::Short(t) = &m.triangles else { panic!("short") };
        t[part.from..part.from + part.count].iter().map(|i| at(m, usize::from(*i)))
    }
    /// He and she stand on their soles, as tall as people are, every bone of the skeleton theirs, no more joints than the card holds; the same numbers make the same person.
    #[test]
    fn a_person_is_made_of_numbers() {
        for (looks, tall) in [(HIM, 1.70..1.95), (HER, 1.58..1.80)] {
            let from = std::time::Instant::now();
            let m = made(&looks).expect("made");
            println!("{}: {:.3} m tall, legs {:.3} of the average man's, {} joints, {} corners, {} triangles, in {:?}", m.name, m.tall, m.size, m.nodes.len(), m.corners.len() / STRIDE, m.triangles.len() / 3, from.elapsed());
            assert!(tall.contains(&m.tall) && m.nodes.len() <= MOST_JOINTS);
            assert!((0..super::super::skeleton::BONES).all(|b| m.node_of(b).is_some()), "every bone");
            let low = (0..m.corners.len() / STRIDE).map(|i| at(&m, i)[1]).fold(f64::INFINITY, f64::min);
            assert!(low.abs() < 0.002, "on their soles: {low}");
            assert!(m == made(&looks).expect("made"), "the same again");
        }
    }
    /// A joint is in the middle of its cube: his knees between his hips and his ankles, his eyes in his head, his left side the mirror of his right.
    #[test]
    fn his_joints_are_where_a_person_s_are() {
        let m = made(&HIM).expect("made");
        let j = |n: &str| m.nodes.iter().find(|j| j.name == n).unwrap_or_else(|| panic!("no {n}")).at;
        assert!((0.8..1.2).contains(&(length(sub(j("leftUpperLeg"), j("leftLowerLeg"))) / length(sub(j("leftLowerLeg"), j("leftFoot"))))));
        assert!(j("leftEye")[1] > j("head")[1] && j("leftEye")[2] > j("head")[2] + 0.05 && j("leftEye")[0] > 0.02);
        for (l, r) in [("leftHand", "rightHand"), ("leftFoot", "rightFoot"), ("leftLittle3", "rightLittle3")] {
            let (l, r) = (j(l), j(r));
            assert!((l[0] + r[0]).abs() < 0.002 && (l[1] - r[1]).abs() < 0.002 && (l[2] - r[2]).abs() < 0.002, "{l:?} {r:?}");
        }
    }
    /// A shape asked for changes him as it says; none is of a child, and the looks that ask less than a young adult's age are taken for one.
    #[test]
    fn a_shape_is_applied() {
        let of = |l: Looks| made(&l).expect("made");
        let as_he_is = of(HIM);
        assert!(of(Looks { height: 1.0, ..HIM }).tall > as_he_is.tall + 0.1 && of(Looks { height: 0.0, ..HIM }).tall < as_he_is.tall - 0.1);
        // (His shirt's own width, his arms and hands left out.)
        let wide = |m: &Model| of_part(m, "shirt").filter(|p| (1.0..1.15).contains(&p[1])).fold(0.0, |w: f64, p| w.max(p[0]));
        // (Of little muscle: on a strong man what is added goes ahead of him more than aside.)
        let slack = Looks { muscle: 0.2, ..HIM };
        assert!(wide(&of(Looks { weight: 1.0, ..slack })) > wide(&of(Looks { weight: 0.0, ..slack })) + 0.03);
        assert!(of(Looks { old: -1.0, ..HIM }) == of(Looks { old: 0.0, ..HIM }));
        let names = Body::read().expect("the body").shapes;
        assert!(names.iter().all(|n| ["young", "old"].iter().any(|a| n.contains(&format!("male-{a}")))), "grown-ups' alone");
    }
    /// Nobody is ever without a garment: the shirt, the shorts and the shoes are laid on every build, the shorts half way to the knees, and of the body itself there is nothing over their legs' hem (but
    /// the 12 cm tucked in it) up to the shirt's neck but arms.
    #[test]
    fn nobody_is_without_a_garment() {
        for looks in [HIM, HER, Looks { weight: 1.0, ..HER }, Looks { weight: 0.0, muscle: 0.0, ..HIM }, Looks { muscle: 1.0, old: 1.0, ..HIM }] {
            let m = made(&looks).expect("made");
            let [neck, hip, knee, arm] = ["upperChest", "hips", "leftLowerLeg", "leftUpperArm"].map(|n| m.nodes.iter().find(|j| j.name == n).unwrap_or_else(|| panic!("no {n}")).at);
            let hem = of_part(&m, "shorts").fold(f64::INFINITY, |y, p| y.min(p[1]));
            assert!(hem < hip[1] + 0.45 * (knee[1] - hip[1]) && of_part(&m, "shirt").any(|p| p[1] > neck[1]) && of_part(&m, "shoes").count() > 1000);
            assert!(of_part(&m, "shirt").fold(f64::INFINITY, |y, p| y.min(p[1])) < of_part(&m, "shorts").fold(0.0, |y: f64, p| y.max(p[1])), "no gap at the waist");
            for p in ["head", "hands", "arms", "legs"].iter().flat_map(|n| of_part(&m, n)) {
                let trunk = p[1] < neck[1] && p[1] > hip[1] && p[0].abs() < arm[0];
                let thigh = p[1] <= hip[1] && p[1] > hem + 0.12 && p[0].abs() < 2.0 * arm[0];
                assert!(!trunk && !thigh, "{}, {} of weight: skin at {p:?}, the hem at {hem:.3}", looks.name, looks.weight);
            }
        }
    }
}
