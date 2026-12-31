//! What a person wears (docs/rust-plan/30-the-person/02-the-model.md, "How he is dressed"): a list of garments (`GARMENTS`), each with the skin it hides, and the sets they make (`SETS`). Each
//! garment is held by the body under it, corner by corner (`cloth.rs`), so it goes on any body there is (`follow.rs`). **What no garment hides wears the plain shirt, shorts and shoes**
//! (`made::made`): with a garment missing, or none at all, nobody is without.
//! **To add one**: its mesh in a cut's file (`cut.rs`, `tools/garments.mjs`) and its line in `GARMENTS`; then its name in a set.
pub mod cloth;
mod follow;
pub mod picture;
pub mod stood;

use super::made::{HER, HIM, Looks};
use super::model::corners::{Corner, packed, rounds_of};
use super::model::skeleton_of::stands;
use super::model::{Model, ModelNode, Part, Triangles};
use super::pack::unpacked;
use cloth::Cut;
pub use picture::Picture;
use stood::Stood;

/// Where on him a garment goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Head,
    Face,
    Trunk,
    Back,
    Waist,
    Hands,
    Wrist,
    Legs,
    Feet,
}
/// A garment: its name, which is its parts' in a cut's file; where it goes; its layer there (the more, the farther out: hair 10, clothes 50, what goes over them 60); which of the body's
/// parts it hides, plain clothes and skin alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Garment {
    pub name: &'static str,
    pub place: Place,
    pub layer: u8,
    pub hides: &'static [&'static str],
}
const fn worn(name: &'static str, place: Place, layer: u8, hides: &'static [&'static str]) -> Garment {
    Garment { name, place, layer, hides }
}
/// The gloves have no mesh: they are the hand's own, in their colour (`made::Kind::Glove`).
const GLOVES: &str = "gloves";
/// The jacket with a vest over it.
const UNDER: &str = "jacket under a vest";
pub const GARMENTS: [Garment; 13] = [
    worn("hair", Place::Head, 10, &[]),
    worn("cap", Place::Head, 50, &[]),
    // (What of a black shirt an open collar shows; the jacket as it hangs, and as a vest over it presses it.)
    worn("undershirt", Place::Trunk, 40, &["shirt"]),
    worn("jacket", Place::Trunk, 50, &["shirt", "arms"]),
    worn(UNDER, Place::Trunk, 50, &["shirt", "arms"]),
    worn("vest", Place::Trunk, 60, &[]),
    worn("pack", Place::Back, 60, &[]),
    worn("belt", Place::Waist, 60, &[]),
    worn("holster", Place::Waist, 61, &[]),
    worn(GLOVES, Place::Hands, 50, &[]),
    worn("gdo", Place::Wrist, 60, &[]),
    worn("trousers", Place::Legs, 50, &["shorts", "legs"]),
    worn("boots", Place::Feet, 50, &["shoes"]),
];
/// What is worn together, by the garments' names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Set {
    pub name: &'static str,
    pub worn: &'static [&'static str],
}
/// What one goes through the gate in.
pub const UNIFORM: Set = Set { name: "uniform", worn: &["hair", "cap", "undershirt", UNDER, "vest", "pack", "belt", "holster", "gdo", "trousers", "boots"] };
/// The same with nothing carried.
pub const FATIGUES: Set = Set { name: "fatigues", worn: &["hair", "undershirt", "jacket", "belt", "trousers", "boots"] };
/// The plain layer alone.
pub const PLAIN: Set = Set { name: "plain", worn: &["hair"] };
pub const SETS: [Set; 3] = [UNIFORM, FATIGUES, PLAIN];

/// A cut: the body it was made on, its file.
struct On {
    looks: Looks,
    file: &'static [u8],
    picture: &'static [u8],
}
const CUTS: [On; 2] = [
    On { looks: HIM, file: include_bytes!("man.pack"), picture: include_bytes!("man.dots") },
    On { looks: HER, file: include_bytes!("woman.pack"), picture: include_bytes!("woman.dots") },
];
/// Whether two bodies have one shape.
fn one_shape(a: &Looks, b: &Looks) -> bool {
    let shape = |l: &Looks| ([l.man, l.old, l.muscle, l.weight, l.height, l.proportions], l.from);
    shape(a) == shape(b)
}

/// What he wears as it was cut, or what she does: `tailor` makes the clothes anew on the same legs, under the same hair.
pub fn cut_of(her: bool) -> Result<Cut, String> {
    Cut::read(&unpacked(CUTS[usize::from(her)].file).ok_or("a garment's file cannot be opened")?)
}
/// Which cut goes on a body, by its place here: the man's or the woman's, whichever is the nearer.
pub fn which(looks: &Looks) -> usize {
    usize::from(looks.man < 0.5)
}
/// The picture a cut's garments wear.
pub fn picture(cut: usize) -> Option<Picture> {
    Picture::read(CUTS.get(cut)?.picture)
}
/// Whoever these looks are, wearing this set.
pub fn dressed(looks: &Looks, set: &Set) -> Result<Model, String> {
    let On { looks: on, file, .. } = &CUTS[which(looks)];
    let cut = Cut::read(&unpacked(file).ok_or("a garment's file cannot be opened")?)?;
    let him = Stood::new(looks, set.worn.contains(&GLOVES), &cut.legs)?;
    let (stitched, joints) = if one_shape(looks, on) { (cut.corners.iter().map(|s| s.corner).collect(), cut.joints.clone()) } else { follow::followed(&cut, &Stood::new(on, false, &cut.legs)?, &him) };
    let put: Vec<&Garment> = GARMENTS.iter().filter(|g| set.worn.contains(&g.name) && cut.parts.iter().any(|p| p.name == g.name)).collect();
    let mut all = Gathered::default();
    for p in him.parts.iter().filter(|p| !put.iter().any(|g| g.hides.contains(&p.name.as_str()))) {
        all.part(p, &him.triangles, (&him.corners, 0))?;
    }
    let mut nodes = him.nodes;
    let number = joined(&mut nodes, &joints)?;
    let held: Vec<Corner> = stitched
        .into_iter()
        .map(|mut c| {
            (15..19).for_each(|k| c[k] = number[c[k] as usize] as f64);
            c
        })
        .collect();
    for p in cut.parts.iter().filter(|p| put.iter().any(|g| g.name == p.name)) {
        all.part(p, &cut.triangles, (&held, him.corners.len()))?;
    }
    let Gathered { corners, triangles, parts, .. } = all;
    let (offsets, made, size) = stands(&nodes)?;
    let tall = corners.iter().fold(0.0, |y: f64, c| y.max(c[1]));
    Ok(Model { name: him.name, offsets, made, size, tall, rounds: rounds_of(&corners, nodes.len()), nodes, corners: packed(&corners), triangles: Triangles::Short(triangles), parts })
}
/// What is drawn, each corner of it once.
#[derive(Default)]
struct Gathered {
    corners: Vec<Corner>,
    triangles: Vec<u16>,
    parts: Vec<Part>,
    kept: std::collections::HashMap<usize, u16>,
}
impl Gathered {
    /// A part of a mesh added: its corners are numbered from `first` among all there are.
    fn part(&mut self, p: &Part, triangles: &[u16], (corners, first): (&[Corner], usize)) -> Result<(), String> {
        self.parts.push(Part { from: self.triangles.len(), ..p.clone() });
        for t in &triangles[p.from..p.from + p.count] {
            let i = usize::from(*t);
            let next = u16::try_from(self.corners.len()).map_err(|_| "too many corners")?;
            let at = *self.kept.entry(first + i).or_insert(next);
            if at == next {
                self.corners.push(corners[i]);
            }
            self.triangles.push(at);
        }
        Ok(())
    }
}
/// The garments' own joints (half ways round a shoulder, a knee; the pack, her hair) added to his, his toes put where the boots bend; which of his each of theirs is now.
fn joined(nodes: &mut Vec<ModelNode>, joints: &[ModelNode]) -> Result<Vec<usize>, String> {
    let mut number: Vec<usize> = Vec::with_capacity(joints.len());
    for n in joints {
        if let Some(k) = nodes.iter().position(|o| o.name == n.name) {
            if n.name.ends_with("Toes") {
                nodes[k].at = n.at;
            }
            number.push(k);
            continue;
        }
        let parent = n.parent.map(|p| number.get(p).copied().ok_or_else(|| format!("{} comes before what carries it", n.name))).transpose()?;
        nodes.push(ModelNode { parent, by: None, ..n.clone() });
        number.push(nodes.len() - 1);
    }
    Ok(number)
}

#[cfg(test)]
mod tests {
    use super::super::math::{V3, length, sub};
    use super::super::model::corners::read_back;
    use super::super::model::{MOST_JOINTS, STRIDE, read_model};
    use super::super::skeleton::{BONES, Sided, bone_of, sided};
    use super::super::{FIGURES, made};
    use super::stood::place;
    use super::*;

    fn figure(who: usize) -> Model {
        let file = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(FIGURES[who].1)).expect("the figure's file");
        read_model(&file).expect("the figure")
    }
    fn cut(who: usize) -> Cut {
        Cut::read(&unpacked(CUTS[who].file).expect("a pack")).expect("a cut")
    }
    /// The places of a part's corners.
    fn part(m: &Model, name: &str) -> Vec<V3> {
        let corners = read_back(&m.corners);
        let Triangles::Short(t) = &m.triangles else { panic!("short") };
        m.parts.iter().filter(|p| p.name == name).flat_map(|p| &t[p.from..p.from + p.count]).map(|i| place(&corners[usize::from(*i)])).collect()
    }
    fn least(l: &[V3], k: usize) -> f64 {
        l.iter().fold(f64::INFINITY, |a, p| a.min(p[k]))
    }
    fn most(l: &[V3], k: usize) -> f64 {
        l.iter().fold(f64::NEG_INFINITY, |a, p| a.max(p[k]))
    }
    /// Slim and broad, short and tall, of either sex, old and strong: the ends of what looks may ask.
    fn builds() -> Vec<Looks> {
        let of = |l: Looks, weight: f64, muscle: f64, height: f64| Looks { weight, muscle, height, ..l };
        let mut all = vec![HIM, HER, Looks { man: 0.5, ..HIM }, Looks { old: 1.0, ..HIM }];
        all.extend([HIM, HER].iter().flat_map(|l| [of(*l, 0.0, 0.0, 0.5), of(*l, 1.0, 0.2, 0.5), of(*l, 1.0, 1.0, 1.0), of(*l, 0.0, 0.5, 0.0), of(*l, 0.5, 0.5, 1.0)]));
        all
    }

    /// The uniform goes on both: whole, no joint more than the card holds, the boots on the ground, the cap round the head, the sleeves over the wrists, and of him his head and his hands alone.
    #[test]
    fn the_uniform_fits_him_and_her() {
        for (who, looks) in [HIM, HER].iter().enumerate() {
            let theirs = figure(who);
            let from = std::time::Instant::now();
            let m = dressed(looks, &UNIFORM).expect("dressed");
            println!("{}: {:.3} m tall, {} joints, {} corners, {} triangles, in {:?}", m.name, m.tall, m.nodes.len(), m.corners.len() / STRIDE, m.triangles.len() / 3, from.elapsed());
            assert!(m.nodes.len() <= MOST_JOINTS && (0..BONES).all(|b| m.node_of(b).is_some()));
            let mut bare: Vec<&str> = m.parts.iter().map(|p| p.name.as_str()).filter(|n| !GARMENTS.iter().any(|g| g.name == *n)).collect();
            bare.sort_unstable();
            assert_eq!(bare, ["eyes", "hands", "head"], "of him");
            // (As long a thigh, a shin and a foot as the recorded steps were put on.)
            for b in [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot].map(|b| sided(b, 0)) {
                let long = |m: &Model| length(m.offsets[b + 1]) / m.size;
                assert!((long(&m) - long(&theirs)).abs() < 0.001, "a leg's bone {b}: {} for {}", long(&m), long(&theirs));
            }
        }
    }
    /// The uniform on every build: the boots on the ground, the cap over the head and round it, the sleeves down to the wrists, the whole of it there.
    #[test]
    fn the_uniform_goes_on_every_build() {
        for looks in builds() {
            let from = std::time::Instant::now();
            let m = dressed(&looks, &UNIFORM).expect("dressed");
            let who = format!("{}, weight {}, muscle {}, height {}", looks.name, looks.weight, looks.muscle, looks.height);
            let [boots, cap, head] = ["boots", "cap", "head"].map(|n| part(&m, n));
            println!("{who}: {:.3} m tall, the boots' soles at {:.4}, in {:?}", m.tall, least(&boots, 1), from.elapsed());
            assert!(m.nodes.len() <= MOST_JOINTS && least(&boots, 1).abs() < 0.012, "{who}: on the ground: {}", least(&boots, 1));
            // (His skull alone: a strong neck goes farther back.)
            let head: Vec<V3> = head.into_iter().filter(|p| p[1] > least(&cap, 1)).collect();
            assert!(most(&cap, 1) > most(&head, 1) && least(&cap, 2) < least(&head, 2), "{who}: the cap round the head: {:.4} over {:.4}, back to {:.4} for {:.4}", most(&cap, 1), most(&head, 1), least(&cap, 2), least(&head, 2));
            let hand = m.nodes.iter().find(|n| n.by == bone_of("leftHand")).expect("a hand").at;
            assert!(part(&m, UNDER).iter().any(|p| length(sub(*p, hand)) < 0.095), "{who}: a sleeve down to the wrist");
            assert!(read_back(&m.corners).iter().all(|c| c.iter().all(|v| v.is_finite()) && (0.9..1.1).contains(&length([c[3], c[4], c[5]]))), "{who}: every corner somewhere");
        }
    }
    /// No garment goes under the skin of any body farther than it is on the one it was cut on (whose skin there is hidden: the figure the uniform is off was slimmer here and there): cloth not at
    /// all, a stiff piece, which goes whole, by a millimetre or two.
    #[test]
    fn no_garment_is_under_the_skin() {
        for looks in builds() {
            let on = which(&looks);
            let cut = cut(on);
            let [was, now] = [&CUTS[on].looks, &looks].map(|l| Stood::new(l, false, &cut.legs).expect("a body"));
            let (to, _) = follow::followed(&cut, &was, &now);
            for p in &cut.parts {
                let of: std::collections::BTreeSet<u16> = cut.triangles[p.from..p.from + p.count].iter().copied().collect();
                let off = |i: usize, at: V3, on: &Stood| follow::off(at, follow::skin(&cut.corners[i], on));
                let (mut before, mut after, mut worse) = (0.0f64, 0.0f64, [0.0f64; 2]);
                for i in of.into_iter().map(usize::from) {
                    let (a, b) = (off(i, place(&cut.corners[i].corner), &was), off(i, place(&to[i]), &now));
                    (before, after) = (before.min(a), after.min(b));
                    let by = &mut worse[usize::from(cut.corners[i].piece > 0)];
                    *by = by.max(a.min(0.002) - b);
                }
                println!("{} {} {}: {}: under the skin {:.1} mm as cut, {:.1} here", looks.name, looks.weight, looks.height, p.name, -before * 1e3, -after * 1e3);
                assert!(worse[0] < 1e-6 && worse[1] < 0.002, "{}: {worse:?} m further in", p.name);
            }
        }
    }
    /// The skin a set hides is left out and no other: with nothing worn the plain shirt, shorts and shoes are there, with a jacket alone the shorts are, and so on for each garment.
    #[test]
    fn what_no_garment_hides_wears_the_plain_layer() {
        let plain = made::made(&HIM).expect("made");
        let hidden: Vec<&str> = GARMENTS.iter().flat_map(|g| g.hides).copied().collect();
        assert!(hidden.iter().all(|h| plain.parts.iter().any(|p| p.name == *h)), "each hides a part there is");
        for set in SETS {
            assert!(set.worn.iter().all(|w| GARMENTS.iter().any(|g| g.name == *w)), "{}: of the list", set.name);
            let of: Vec<&Garment> = GARMENTS.iter().filter(|g| set.worn.contains(&g.name)).collect();
            assert!(of.iter().enumerate().all(|(i, a)| of[..i].iter().all(|b| (a.place, a.layer) != (b.place, b.layer))), "{}: two at one place", set.name);
        }
        let alone: Vec<Set> = GARMENTS.iter().map(|g| Set { name: g.name, worn: std::slice::from_ref(&g.name) }).collect();
        for set in SETS.iter().chain(&alone).chain([&Set { name: "nothing", worn: &[] }]) {
            for looks in [HIM, HER, Looks { weight: 1.0, ..HER }] {
                let m = dressed(&looks, set).expect("dressed");
                for p in &plain.parts {
                    let hides = GARMENTS.iter().any(|g| set.worn.contains(&g.name) && g.hides.contains(&p.name.as_str()));
                    assert_eq!(m.parts.iter().any(|q| q.name == p.name), !hides, "{} in {}: {}", looks.name, set.name, p.name);
                }
            }
        }
    }
    /// The trousers bend at the knee: round it no side is long, and what is over it goes with the thigh, what is under it with the shin.
    #[test]
    fn the_trousers_have_knees() {
        for (who, on) in CUTS.iter().enumerate() {
            let cut = cut(who);
            let knee = cut.joints.iter().find(|n| n.name == "leftLowerLeg").expect("a knee").at;
            let p = cut.parts.iter().find(|p| p.name == "trousers").expect("trousers");
            let near = |i: u16| Some(place(&cut.corners[usize::from(i)].corner)).filter(|p| p[0] > 0.0 && (p[1] - knee[1]).abs() < 0.09);
            // (Of the legs themselves: a pocket on one is held by the thigh alone.)
            let half = cut.joints.iter().position(|n| n.name == "leftHalfKnee").expect("half a knee") as f64;
            let bends = |t: &[u16; 3]| t.iter().any(|i| (15..19).any(|k| cut.corners[usize::from(*i)].corner[k] == half && cut.corners[usize::from(*i)].corner[k + 4] > 0.0));
            let long = cut.triangles[p.from..p.from + p.count].as_chunks::<3>().0.iter().filter(|t| bends(t)).filter_map(|t| Some(length(sub(near(t[0])?, near(t[1])?)))).fold(0.0, f64::max);
            println!("{}: {} triangles of trousers, the longest side by a knee {:.1} mm", on.looks.name, p.count / 3, long * 1e3);
            assert!(long < 0.04, "{long}");
        }
    }
}
