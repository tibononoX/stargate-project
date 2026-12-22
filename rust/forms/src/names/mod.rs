//! A world's living things' names (docs/seeded-trees-plan/03-colours-glow-and-names.md, "Names"): a scientific one, an invented genus and what
//! sets it most apart from its world's others in Latin, and a plain one, the same in English; both true of it, from its genes alone, drawn by the
//! Rust game's own stream. Kin share a genus. One namer for all (`named`), each family telling it of its own (`Told`) in a file of its own, from
//! its own genes: the trees (`trees`, from their `Whole`); grass, cacti, bamboo, mushrooms, bushes, small plants and vines to come, each its own
//! `Family` (the plant maker's, as each slice needs names: its kin, its endings, its nouns, its traits). The genera's stems are the web's tree
//! maker's (web/src/tuner/trees/names.ts), each looked up in the index of the world's real genera (GBIF, 2026-12-16) and read for rude words in
//! some twelve languages. Pure.
use base::stream::Stream;

pub mod trees;

/// The genera's stems, every family's: a genus is a stem and its family's ending.
pub const STEMS: [&str; 88] = [
    "avel", "brem", "hask", "selv", "lorm", "tarn", "zeph", "gorv", "morv", "vorn", "fenn", "kelv", "orsk", "tolv", "dorv", "jorl", "thalv", "quer", "ister", "velk", "narv",
    "saev", "drav", "ekhel", "fyrl", "galv", "hest", "ilv", "jask", "korv", "lysk", "maern", "nolv", "ostr", "pyrl", "quel", "ravv", "sorn", "tesk", "umbr", "valk", "yelv",
    "zarn", "belv", "corm", "dask", "elv", "farn", "grev", "imr", "jarv", "kesk", "mirv", "neld", "oldr", "pelv", "skarv", "torv", "ulv", "verd", "wisk", "yst", "zorl", "cresk",
    "esk", "gresk", "harl", "ingr", "jeld", "kald", "lisk", "norv", "orl", "silv", "tarv", "undr", "vesk", "ysm", "zeld", "askel", "bolv", "thern", "tilv", "oskel", "dralv",
    "vask", "lorv", "stelv",
];

/// A living thing's two names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub latin: String,
    pub plain: String,
}

/// What one would notice of it: its Latin word, its plain word, how far it is from the usual, 0 to some 1.
pub type Trait = (&'static str, &'static str, f64);

/// The trait of one that tells none.
pub const PLAINEST: Trait = ("communis", "Common", 0.0);

/// The families named, each drawing its genera by a stream of its own: one family's never follows another's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Trees,
}
impl Family {
    /// The first of its streams; a genus takes the one so far past it.
    fn streams(self) -> u32 {
        match self {
            Family::Trees => 17,
        }
    }
}

/// What a family tells the namer of one of its own: its genus (kin share one, within the family), its genus' ending, its plain noun, its traits
/// the strongest first (`Trait`; its plainest last; none, `PLAINEST`).
#[derive(Clone, Debug)]
pub struct Told {
    pub genus: u32,
    pub ending: &'static str,
    pub noun: &'static str,
    pub traits: Vec<Trait>,
}

/// The names of a world's own of a family, in their order: the first comer takes a name; the next of its kin, its next trait; its traits all
/// taken, another genus. Each Latin name is one's alone, and so is each plain one, but where every trait of a genus is taken.
pub fn named(family: Family, told: &[Told], world: u32) -> Vec<Name> {
    let mut taken = std::collections::HashSet::new();
    told.iter()
        .map(|t| {
            for again in 0u32.. {
                let mut r = Stream::new(world.wrapping_add(1).wrapping_mul(7919).wrapping_add(again.wrapping_mul(31)), family.streams() + t.genus);
                let stem = STEMS[((r.share() * STEMS.len() as f64) as usize).min(STEMS.len() - 1)];
                let genus = format!("{}{}{}", stem[..1].to_uppercase(), &stem[1..], t.ending);
                let traits = if t.traits.is_empty() { std::slice::from_ref(&PLAINEST) } else { &t.traits[..] };
                for (latin, plain, _) in traits {
                    let name = Name { latin: format!("{genus} {latin}"), plain: format!("{plain} {}", t.noun) };
                    if taken.contains(&name.latin) || (again == 0 && taken.contains(&name.plain)) {
                        continue;
                    }
                    taken.insert(name.latin.clone());
                    taken.insert(name.plain.clone());
                    return name;
                }
            }
            unreachable!("a genus is found: the stems are many")
        })
        .collect()
}
