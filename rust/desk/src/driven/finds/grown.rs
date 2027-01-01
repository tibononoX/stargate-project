//! What grows and lies on the land sought (`finds`): a kind by the name its world has for it, where the world's own rules place it; the greatest near the places looked at.
use world::numbers::covers::{Cover, covers_of};
use world::numbers::names::Called;
use world::numbers::trees::LOW_AT;
use world::numbers::{bushes, fungi, stones};
use world::patch::trees::What;
use world::strewn::Strewn;
use world::woods::{AGES, Woods};
use world::worlds::Placed;

use super::cells::{none, places, told};
use super::{Found, Looks, NOTHING, Sought, V3};

/// So far round a place its trees are looked at, and its things, m.
const TREES: f64 = 60.0;
const THINGS: f64 = 24.0;
/// What is left of a wall of rock stands so far from the next that it is looked for so far round, m.
const WALLS: f64 = 700.0;
/// Of a thing smaller than this, m, one stands so near at the least.
const NEAR: f64 = 1.2;

/// A kind of a world: its tree, by the number its rules have for it, and how tall one is grown, m; or a thing, by its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kinds {
    Tree(usize, f64),
    Thing(usize),
}
/// All that a world grows and strews, by their names, its own ones first ("birch", "golden avel"), a word for the things' numbers last ("rock").
pub fn kinds(p: &Placed) -> Vec<(String, Kinds)> {
    let mut all: Vec<(String, Kinds)> = Vec::new();
    let mut named = |name: &str, kind: Kinds| all.push((name.to_lowercase(), kind));
    let names = p.mapped.names();
    if let Some(t) = p.mapped.trees() {
        for (kind, s) in &t.species {
            let k = Kinds::Tree(*kind as usize, s.genes.tall);
            named(&apart(&format!("{kind:?}")), k);
            names.of(Called::Tree(*kind)).into_iter().for_each(|n| named(&n.plain, k));
        }
        for (i, c) in t.low.iter().enumerate() {
            named(c.name(), Kinds::Thing(LOW_AT + i));
        }
    }
    p.mapped.bushes().iter().zip(bushes::KINDS).for_each(|(b, k)| named(b.name(), Kinds::Thing(k)));
    p.mapped.herbs().iter().for_each(|(k, h)| named(h.name(), Kinds::Thing(*k)));
    p.mapped.mushrooms().iter().zip(fungi::KINDS).for_each(|(m, k)| named(m.name(), Kinds::Thing(k)));
    p.mapped.remains().iter().for_each(|(k, r)| named(r.name(), Kinds::Thing(*k)));
    p.mapped.stones().iter().zip(stones::KINDS).for_each(|(s, k)| named(&s.name(), Kinds::Thing(k)));
    // (By its own name too, as the scanning tells it.)
    for (what, n) in &names.all {
        if let Called::Thing(k) = what {
            named(&n.plain, Kinds::Thing(*k));
        }
    }
    all
}
/// "BlackSpruce" as "black spruce".
fn apart(name: &str) -> String {
    name.chars().flat_map(|c| c.is_uppercase().then_some(' ').into_iter().chain(c.to_lowercase())).collect::<String>().trim().to_string()
}
/// The ones a name is of: it whole, or one of its words ("rock": any of them; "trees": all).
fn of(all: &[(String, Kinds)], name: &str) -> Vec<(String, Kinds)> {
    let one = |n: &str| -> Vec<(String, Kinds)> {
        let whole = || all.iter().filter(|(k, _)| k == n);
        let within = || all.iter().filter(|(k, _)| k.split([' ', '-']).any(|w| w == n) || n.contains(' ') && k.contains(n));
        let family = || {
            all.iter().filter(|(_, k)| match (n, k) {
                ("tree", Kinds::Tree(..)) => true,
                ("rock" | "stone" | "boulder", Kinds::Thing(k)) => stones::KINDS.contains(k),
                ("bush" | "shrub", Kinds::Thing(k)) => bushes::KINDS.contains(k),
                ("mushroom", Kinds::Thing(k)) => fungi::KINDS.contains(k),
                ("cactus", Kinds::Thing(k)) => (LOW_AT..LOW_AT + 8).contains(k),
                _ => false,
            })
        };
        [whole().cloned().collect(), within().cloned().collect(), family().cloned().collect::<Vec<_>>()].into_iter().find(|v: &Vec<_>| !v.is_empty()).unwrap_or_default()
    };
    let several = [name.strip_suffix("es"), name.strip_suffix('s'), name.strip_suffix("ies").map(|_| name)];
    core::iter::once(Some(name)).chain(several).flatten().map(one).find(|v| !v.is_empty()).unwrap_or_default()
}

/// One standing or lying near a place: what, its foot's way, how tall it is, m.
struct Near {
    name: String,
    at: V3,
    tall: f64,
}
/// The kinds asked for, near a place.
struct Grows {
    of: Vec<(String, Kinds)>,
    woods: Option<Woods>,
    strewn: Vec<Strewn>,
    /// How far round it its things are looked at, m.
    round: f64,
}
impl Grows {
    fn new(of: Vec<(String, Kinds)>, p: &Placed) -> Grows {
        let wall = |k: &Kinds| matches!(k, Kinds::Thing(k) if p.mapped.stones().iter().zip(stones::KINDS).any(|(s, n)| n == *k && s.way.stands()));
        let walls = of.iter().all(|(_, k)| wall(k));
        let has = |tree: bool| of.iter().any(|(_, k)| matches!(k, Kinds::Tree(..)) == tree);
        let strewn = if walls {
            vec![Strewn::new(What::Big)]
        } else if has(false) {
            vec![Strewn::new(What::Big), Strewn::new(What::Small)]
        } else {
            Vec::new()
        };
        Grows { woods: has(true).then(|| Woods::default()), strewn, round: if walls { WALLS } else { THINGS }, of }
    }
    /// The greatest of them there.
    fn greatest(&mut self, p: &Placed, d: V3) -> Option<Near> {
        let radius = p.globe.radius;
        let mut best: Option<Near> = None;
        let mut puts = |name: &str, at: V3, tall: f64, reach: f64| {
            if world::map::ways::angle(at, d) * radius < reach && best.as_ref().is_none_or(|b| tall > b.tall) {
                best = Some(Near { name: name.into(), at, tall });
            }
        };
        if let Some(w) = &mut self.woods {
            w.hold(p, d, TREES, 9);
            for t in w.standing() {
                // (Of its ages, the living ones: no snag, no fallen one.)
                let (kind, age) = (t.tree / AGES, t.tree % AGES);
                if let Some((name, Kinds::Tree(_, tall))) = self.of.iter().find(|(_, k)| matches!(k, Kinds::Tree(n, _) if *n == kind)).filter(|_| age < 5) {
                    puts(name, t.way(p), t.size * tall * super::AGED[age], TREES);
                }
            }
        }
        for s in &mut self.strewn {
            s.hold(p, d, self.round, 40);
            for t in s.lying() {
                if let Some((name, _)) = self.of.iter().find(|(_, k)| *k == Kinds::Thing(t.kind)) {
                    puts(name, t.way(p), t.size, self.round);
                }
            }
        }
        best
    }
}

/// A plant or a stone by its name.
pub(super) fn grown(l: &mut Looks, name: &str, s: &Sought) -> Result<Found, String> {
    let all = kinds(l.place);
    let of = of(&all, name);
    if of.is_empty() {
        let mut here: Vec<&str> = all.iter().map(|k| k.0.as_str()).collect();
        here.dedup();
        return Err(format!("{NOTHING} \"{name}\": places are {}; what grows or lies here: {}", super::said::names().join(", "), here.join(", ")));
    }
    let map = &l.place.mapped.map;
    let on = covers_of(map);
    let tree = of.iter().find(|(_, k)| matches!(k, Kinds::Tree(..))).cloned();
    // (A tree: where its kind has its climate, as its world's rule places it.)
    let warm = tree.and_then(|(_, k)| {
        let forms = world::numbers::own_forms::forms_of(l.place.mapped.facts.seed);
        let roles = world::numbers::trees::roles_of(map, forms);
        roles.iter().find(|(r, _)| matches!(k, Kinds::Tree(n, _) if n == *r as usize)).map(|(_, r)| r.place.warmth.iter().sum::<f64>() / 4.0)
    });
    let may = |k: usize| {
        let c = on[k].map(Cover::Map)?;
        match warm {
            Some(w) => (c.wooded() > 0.0).then(|| -(f64::from(map.cells[4 * k + 1]) - w).abs()),
            None => Some(0.0),
        }
    };
    let (places, mut grows) = (places(l, s.nearest, may), Grows::new(of, l.place));
    // (Some places more once one is found: the greatest of a few.)
    let mut met: Vec<Near> = Vec::new();
    for d in places {
        if met.len() >= s.nth + 3 || s.nearest && met.len() >= s.nth || !l.goes_on(met.len() >= s.nth) {
            break;
        }
        if l.reads.here(l.place, d).is_none_or(|h| h.water > 0.0) {
            continue;
        }
        met.extend(grows.greatest(l.place, d));
    }
    let many = met.len();
    if !s.nearest {
        met.sort_by(|a, b| b.tall.total_cmp(&a.tall));
    }
    let n = met.into_iter().nth(s.nth - 1).ok_or_else(|| if many == 0 { format!("no \"{name}\" met in the places looked at, though it grows or lies on this world: a cover it stands in first (find \"woods\"), then it with \"the nearest\" before it") } else { none(s, many) })?;
    let high = l.reads.here(l.place, n.at).ok_or("its ground could not be read")?.bed;
    let says = format!("{}, {:.1} m tall, {}", n.name, n.tall, told(l.place, n.at));
    Ok(Found { at: n.at, high, size: n.tall, stand: None, far: (1.3 * n.tall).max(NEAR), up: 0.0, back: (180.0, 0.0), says })
}
