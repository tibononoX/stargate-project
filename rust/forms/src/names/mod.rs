//! A world's living things' names (docs/seeded-trees-plan/03-colours-glow-and-names.md, "Names"): a scientific one, an invented genus and what
//! sets it most apart from its world's others in Latin, and a plain one, the same in English; both true of it, from its genes alone, drawn by the
//! Rust game's own stream. Kin share a genus. One namer for all (`named`), each family telling it of its own (`Told`) in a file of its own, from
//! its own genes; a rock's is a place's and its rock's (`stones`). No name hangs on a place in a list, nor on another family: one read stays as
//! it was when a kind is put before it, or a family is added (docs/rust-plan/35-the-first-loop/09-names.md). The genera's stems are the web's tree
//! maker's (web/src/tuner/trees/names.ts), read for rude words in some twelve languages; each with each ending of every family looked up in the
//! index of the world's real genera (GBIF, 2027-01-01): those that are one are left out (`REAL`). Pure.
use base::stream::Stream;

pub mod bushes;
pub mod cacti;
pub mod climbers;
pub mod fungi;
pub mod grass;
pub mod herbs;
pub mod hues;
pub mod stones;
pub mod trees;

/// The genera's stems, every family's: a genus is a stem and its family's ending.
pub const STEMS: [&str; 88] = [
    "avel", "brem", "hask", "selv", "lorm", "tarn", "zeph", "gorv", "morv", "vorn", "fenn", "kelv", "orsk", "tolv", "dorv", "jorl", "thalv", "quer", "ister", "velk", "narv",
    "saev", "drav", "ekhel", "fyrl", "galv", "hest", "ilv", "jask", "korv", "lysk", "maern", "nolv", "ostr", "pyrl", "quel", "ravv", "sorn", "tesk", "umbr", "valk", "yelv",
    "zarn", "belv", "corm", "dask", "elv", "farn", "grev", "imr", "jarv", "kesk", "mirv", "neld", "oldr", "pelv", "skarv", "torv", "ulv", "verd", "wisk", "yst", "zorl", "cresk",
    "esk", "gresk", "harl", "ingr", "jeld", "kald", "lisk", "norv", "orl", "silv", "tarv", "undr", "vesk", "ysm", "zeld", "askel", "bolv", "thern", "tilv", "oskel", "dralv",
    "vask", "lorv", "stelv",
];

/// Those of them that are a real genus', or a plain word, with an ending of ours: never drawn.
pub const REAL: [&str; 5] = ["Umbrella", "Ulvella", "Cormacantha", "Ulvopteris", "Silvorchis"];

/// A thing's two names: a living one's Latin, a rock's as geologists name a body of it; its plain one.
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
    Grass,
    Cacti,
    Fungi,
    Bushes,
    Herbs,
    Climbers,
    Stones,
}
impl Family {
    /// The first of its streams; a genus takes the one so far past it.
    fn streams(self) -> u32 {
        match self {
            Family::Trees => 17,
            Family::Grass => 200,
            Family::Cacti => 300,
            Family::Fungi => 400,
            Family::Bushes => 500,
            Family::Herbs => 600,
            Family::Climbers => 700,
            Family::Stones => 800,
        }
    }
}

/// What a family tells the namer of one of its own: its own seed; its genus (kin share one, within the family), its genus' ending, its plain noun,
/// its traits the strongest first (`Trait`; its plainest last; none, `PLAINEST`).
#[derive(Clone, Debug)]
pub struct Told {
    pub own: u32,
    pub genus: u32,
    pub ending: &'static str,
    pub noun: &'static str,
    pub traits: Vec<Trait>,
}

/// Those it has, the strongest first.
fn sorted(all: impl IntoIterator<Item = Trait>) -> Vec<Trait> {
    let mut kept: Vec<_> = all.into_iter().filter(|t| t.2 > 0.0).collect();
    kept.sort_by(|a, b| b.2.total_cmp(&a.2));
    kept
}
/// A trait, if so.
fn when(is: bool, latin: &'static str, plain: &'static str, how: f64) -> Trait {
    (latin, plain, if is { how } else { 0.0 })
}
/// How tall one is among its like, as a trait: a giant, a tall one, a low one, a dwarf; `at`, from the least of them (0) to the most (1).
fn stature(at: f64) -> [Trait; 4] {
    [when(at > 0.93, "gigantea", "Giant", 0.82), when(at > 0.72, "procera", "Tall", 0.5 * at), when(at < 0.07, "nana", "Dwarf", 0.8), when(at < 0.28, "humilis", "Low", 0.5 * (1.0 - at))]
}
/// Where a number is within its range, 0 to 1.
fn within([least, most]: [f64; 2], v: f64) -> f64 {
    if most > least { ((v - least) / (most - least)).clamp(0.0, 1.0) } else { 0.5 }
}
/// What is left to tell of the plainest, so that two of them differ.
const LEFT: [Trait; 5] = [("communis", "Common", 0.05), ("vulgaris", "Plain", 0.04), ("neglecta", "Overlooked", 0.03), ("propinqua", "Kindred", 0.02), ("dubia", "Doubtful", 0.01)];

/// The names of a world's own of a family, each in its own's place: the first by its own seed takes a name, whatever its place among them; the next
/// of its kin, its next trait; its traits all taken, another genus. Each Latin name is one's alone, and so is each plain one, but where every trait of
/// a genus is taken.
pub fn named(family: Family, told: &[Told], world: u32) -> Vec<Name> {
    let mut taken = std::collections::HashSet::new();
    let mut turns: Vec<usize> = (0..told.len()).collect();
    turns.sort_by_key(|i| (told[*i].own, told[*i].genus));
    let mut names: Vec<(usize, Name)> = turns.into_iter().map(|i| (i, one(family, &told[i], world, &mut taken))).collect();
    names.sort_by_key(|n| n.0);
    names.into_iter().map(|n| n.1).collect()
}
/// One's, none of those `taken`, where it goes too.
fn one(family: Family, t: &Told, world: u32, taken: &mut std::collections::HashSet<String>) -> Name {
    for again in 0u32.. {
        let genus = format!("{}{}", stem(family, t.genus, world, again), t.ending);
        if REAL.contains(&genus.as_str()) {
            continue;
        }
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
}
/// A kin's stem on a world, its first letter a capital; `again`: another, the last one's names all taken.
fn stem(family: Family, kin: u32, world: u32, again: u32) -> String {
    let mut r = Stream::new(world.wrapping_add(1).wrapping_mul(7919).wrapping_add(again.wrapping_mul(31)), family.streams() + kin);
    let stem = STEMS[((r.share() * STEMS.len() as f64) as usize).min(STEMS.len() - 1)];
    format!("{}{}", stem[..1].to_uppercase(), &stem[1..])
}
