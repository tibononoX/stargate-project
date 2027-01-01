//! What is sought (`finds`), as one says it: "a lake", "badlands steep", "a river 5 m wide", "the nearest birch", "a volcano 2".
use sound::foley::Ground as Foot;
use world::numbers::covers::{COVERS, Cover};
use world::tiles::sights::Kind;

/// How the ground lies there, if that was asked: over so much, or under it, rise over run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lies {
    Steep,
    Flat,
}
pub(super) const LIES: [f32; 2] = [0.5, 0.05];

/// A water's side, or its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Water {
    /// Far out over the sea; on its shore; on a lake's.
    Sea,
    Shore,
    LakeShore,
    River,
}
/// What is sought.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Sight(&'static [Kind]),
    Cover(Cover),
    Water(Water),
    /// The ground as boots meet it.
    Foot(&'static [Foot]),
    /// A plant or a stone, by the name its world has for it.
    Grown(String),
}
/// What is asked for: what, by the name it was given; which of them; how wide, m; how its ground lies; the nearest first, not the best.
#[derive(Clone, Debug, PartialEq)]
pub struct Sought {
    pub what: What,
    pub name: String,
    pub nth: usize,
    pub wide: Option<f64>,
    pub lies: Option<Lies>,
    pub nearest: bool,
}

const SIGHTS: [(&str, &[Kind]); 18] = [
    ("volcano", &[Kind::Volcano, Kind::Burning]),
    ("erupting volcano", &[Kind::Burning]),
    ("caldera", &[Kind::Caldera]),
    ("crater", &[Kind::Crater]),
    ("basin", &[Kind::Basin]),
    ("canyon", &[Kind::Canyon]),
    ("peak", &[Kind::Peak]),
    ("mountain", &[Kind::Peak]),
    ("glacier", &[Kind::Glacier]),
    ("delta", &[Kind::Delta]),
    ("fjord", &[Kind::Fjord]),
    // (Fresh water first.)
    ("lake", &[Kind::Lake, Kind::FrozenLake, Kind::SaltLake]),
    ("salt lake", &[Kind::SaltLake]),
    ("frozen lake", &[Kind::FrozenLake]),
    ("salt flat", &[Kind::SaltFlat]),
    ("hot spring", &[Kind::Springs]),
    ("hot springs", &[Kind::Springs]),
    ("cave", &[Kind::Cave]),
];
const WATERS: [(&str, Water); 9] = [
    ("sea", Water::Sea),
    ("ocean", Water::Sea),
    ("shore", Water::Shore),
    ("coast", Water::Shore),
    ("sea shore", Water::Shore),
    ("lake shore", Water::LakeShore),
    ("lakeside", Water::LakeShore),
    ("river", Water::River),
    ("river bank", Water::River),
];
const FEET: [(&str, &[Foot]); 6] = [
    ("snow", &[Foot::Snow, Foot::HardSnow, Foot::Slush]),
    ("sand", &[Foot::Sand, Foot::DampSand]),
    ("mud", &[Foot::Mud]),
    ("gravel", &[Foot::Gravel]),
    ("moss", &[Foot::Moss]),
    ("ash", &[Foot::Ash]),
];
/// How it is begun to be said that a name is none of a world's.
pub const NOTHING: &str = "nothing is called";
/// Other words for a cover than its own.
const CALLED: [(&str, &str); 5] = [("dunes", "sand sea"), ("forest", "woods"), ("heath", "heath and moor"), ("moor", "heath and moor"), ("green ribbon", "green river bank")];
const RANKS: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];

/// What a name says by itself, whatever the world: a sight, a cover, a water, a ground; one of several ("lakes") as one.
fn known(name: &str) -> Option<What> {
    let one = |n: &str| {
        let cover = |n: &str| COVERS.into_iter().find(|c| world::tried::ground(*c) == n).map(What::Cover);
        None.or_else(|| SIGHTS.iter().find(|s| s.0 == n).map(|s| What::Sight(s.1)))
            .or_else(|| WATERS.iter().find(|s| s.0 == n).map(|s| What::Water(s.1)))
            .or_else(|| cover(n))
            .or_else(|| CALLED.iter().find(|s| s.0 == n).and_then(|s| cover(s.1)))
            .or_else(|| FEET.iter().find(|s| s.0 == n).map(|s| What::Foot(s.1)))
    };
    one(name).or_else(|| one(name.strip_suffix("es")?)).or_else(|| one(name.strip_suffix('s')?))
}
/// All that may be sought by a name of its own on any world.
pub fn names() -> Vec<String> {
    let covers = COVERS.into_iter().map(world::tried::ground);
    SIGHTS.iter().map(|s| s.0).chain(WATERS.iter().map(|w| w.0)).chain(FEET.iter().map(|f| f.0)).map(String::from).chain(covers).collect()
}

impl Sought {
    /// As one says it: "the nearest birch", "badlands steep", "a river 5 m wide", "a lake 2", "the second lake".
    pub fn read(text: &str) -> Result<Sought, String> {
        let low = text.to_lowercase();
        let mut words: Vec<&str> = low.split_whitespace().collect();
        let mut s = Sought { what: What::Grown(String::new()), name: String::new(), nth: 1, wide: None, lies: None, nearest: false };
        if words.len() > 1 && ["a", "an", "the", "some"].contains(&words[0]) {
            words.remove(0);
        }
        // ("A 5 m river": as wide as that.)
        if let [n, "m" | "km", _, ..] = words[..]
            && n.parse::<f64>().is_ok()
            && !words.contains(&"wide")
        {
            words.insert(2, "wide");
        }
        // ("5 m wide", "2 km wide".)
        if let Some(k) = words.iter().position(|w| *w == "wide") {
            let (number, unit) = match words[..k] {
                [.., v, u @ ("m" | "km")] => (v, u),
                [.., v] => v.strip_suffix("km").map_or((v.trim_end_matches('m'), "m"), |v| (v, "km")),
                [] => return Err("how wide? (\"a river 5 m wide\")".into()),
            };
            let v: f64 = number.parse().map_err(|_| format!("{number} m wide? (\"a river 5 m wide\")"))?;
            s.wide = Some(if unit == "km" { 1000.0 * v } else { v });
            let from = k - if matches!(words[k - 1], "m" | "km") { 2 } else { 1 };
            words.drain(from..=k);
        }
        // (A whole name first: a salt flat is no flat salt.)
        while words.len() > 1 && known(&words.join(" ")).is_none() {
            let (first, last) = (words[0], words[words.len() - 1]);
            let lies = |w: &str| if w == "steep" { Some(Lies::Steep) } else { (w == "flat").then_some(Lies::Flat) };
            if first == "nearest" {
                s.nearest = true;
                words.remove(0);
            } else if let Some(k) = RANKS.iter().position(|r| *r == first) {
                s.nth = k + 1;
                words.remove(0);
            } else if let Some(l) = lies(first) {
                s.lies = Some(l);
                words.remove(0);
            } else if let Some(l) = lies(last) {
                s.lies = Some(l);
                words.pop();
            } else if let Some(n) = last.parse::<usize>().ok().filter(|n| (1..=20).contains(n)) {
                s.nth = n;
                words.pop();
            } else {
                break;
            }
        }
        if words.is_empty() {
            return Err("what? (find \"a lake\", \"badlands steep\", \"a river 5 m wide\", \"the nearest birch\")".into());
        }
        s.name = words.join(" ");
        s.what = known(&s.name).unwrap_or_else(|| What::Grown(s.name.clone()));
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sought_is_read_as_it_is_said() {
        let of = |t: &str| Sought::read(t).unwrap();
        assert_eq!(of("a salt lake").what, What::Sight(&[Kind::SaltLake]));
        assert_eq!((of("the second lake").nth, of("a lake 2").nth, of("lakes").nth), (2, 2, 1));
        // (Its own name, no flat salt; and the ground's own flatness after it.)
        assert_eq!((of("a salt flat").what, of("a salt flat").lies), (What::Sight(&[Kind::SaltFlat]), None));
        let s = of("badlands steep");
        assert_eq!((s.lies, world::tried::ground(COVERS[10])), (Some(Lies::Steep), "badlands".into()));
        assert_eq!((of("steep snow").lies, of("snow").what), (Some(Lies::Steep), What::Foot(FEET[0].1)));
        for t in ["a river 5 m wide", "a river 5m wide", "river 0.005 km wide", "a 5 m river"] {
            assert_eq!((of(t).what, of(t).wide), (What::Water(Water::River), Some(5.0)), "{t}");
        }
        let s = of("the nearest birch");
        assert_eq!((s.what, s.nearest), (What::Grown("birch".into()), true));
        assert!(Sought::read("").is_err() && Sought::read("a river what wide").is_err());
    }

    /// Each of the 32 covers has a name of its own, and that name is a cover's or a sight's.
    #[test]
    fn every_cover_is_known_by_its_name() {
        for c in COVERS {
            let name = world::tried::ground(c);
            assert!(known(&name) == Some(What::Cover(c)), "{name}");
        }
        assert!(names().iter().all(|n| known(n).is_some()));
    }
}
