//! Gates to test on (docs/rust-plan/31-the-maps/09-the-steps.md, MPT): one for each biome and each kind of ground that a gate of the game does stand on, by name. They are found by a command
//! (`world/examples/gates_to_test.rs`) that writes their file, `gates.tsv`, and made again after a change of the land: `each_stands_on_what_it_is_listed_for` says when.
use rules::environment::{ALIEN_BIOMES, Biome};

use crate::map::covers::game_biome;
use crate::map::kit::{GroundKind, ground_kind};
use crate::map::ways::V3;
use crate::numbers::covers::{COVERS, Cover};
use crate::worlds::{Ground, Own, Placed};

/// What a gate is listed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    /// The biome it stands in, by the climate of its place; or, of those that are a whole world's, that of its world.
    Biome(Biome),
    /// What covers its ground.
    Ground(Cover),
    /// The bare ground of a world with next to no air, or with one too cold for water.
    Bare(GroundKind),
}
/// Biomes that are a whole world's, whatever its gate's climate: its plants and their glow, or its bare rock.
/// (Left out: the geothermal, the undersea, the cavern and the ice cave, whose worlds the game draws as any other: no land of theirs is made yet.)
const WHOLE: [Biome; 8] = [Biome::Swamp, Biome::Fungal, Biome::Frond, Biome::Lantern, Biome::Floaters, Biome::Spires, Biome::Crystal, Biome::Volcanic];
/// Where life is strange, what grows shows it, by its colours and by its glow at night: among trees, so many of a wood's at the least. (The game has no plants of these biomes' own yet.)
const WOODED: f64 = 0.25;
fn shows(b: Biome, c: Cover) -> bool {
    !ALIEN_BIOMES.contains(&b) || c.wooded() >= WOODED
}
/// What a swamp's gate stands on.
const WET: [Cover; 4] = [Cover::Marsh, Cover::SwampForest, Cover::Bog, Cover::Mangrove];
/// Those a place has by its climate (`game_biome`).
const PLACES: [Biome; 13] = [
    Biome::Forest,
    Biome::Jungle,
    Biome::Taiga,
    Biome::Mediterranean,
    Biome::Savanna,
    Biome::Plains,
    Biome::Heath,
    Biome::Tundra,
    Biome::Ice,
    Biome::Desert,
    Biome::Saltflat,
    Biome::Beach,
    Biome::Rocky,
];
const BARE: [GroundKind; 3] = [GroundKind::Airless, GroundKind::Mars, GroundKind::Titan];

impl For {
    /// All that a gate could be listed for, in the book's order.
    pub fn all() -> impl Iterator<Item = For> {
        PLACES.into_iter().chain(WHOLE).map(For::Biome).chain(COVERS.into_iter().map(For::Ground)).chain(BARE.into_iter().map(For::Bare))
    }
    /// Its name in the book: its group, then what a player would call it.
    pub fn name(self) -> String {
        match self {
            For::Biome(b) => format!("Biome: {}", biome(b)),
            For::Ground(c) => format!("Ground: {}", ground(c)),
            For::Bare(k) => format!("Ground: {}", bare(k)),
        }
    }
    pub fn is_biome(self) -> bool {
        matches!(self, For::Biome(_))
    }
}
fn biome(b: Biome) -> String {
    match b {
        Biome::Saltflat => "salt flat".into(),
        Biome::Spires => "spires".into(),
        b => format!("{b:?}").to_lowercase(),
    }
}
/// A cover by its name in plain words ("green river bank").
pub fn ground(c: Cover) -> String {
    match c {
        Cover::Map(q) => {
            // (Its words run together in its name: "HeathAndMoor".)
            let mut out = String::new();
            for l in format!("{q:?}").chars() {
                if l.is_uppercase() && !out.is_empty() {
                    out.push(' ');
                }
                out.extend(l.to_lowercase());
            }
            out.replace("frost broken", "frost-broken")
        }
        Cover::Marsh => "marsh".into(),
        Cover::SwampForest => "swamp forest".into(),
        Cover::Bog => "bog".into(),
        Cover::Mangrove => "mangrove".into(),
        Cover::SaltMarsh => "salt marsh".into(),
        Cover::GreenRibbon => "green river bank".into(),
        Cover::FreshLava => "fresh lava".into(),
        Cover::OldLava => "old lava".into(),
    }
}
fn bare(k: GroundKind) -> &'static str {
    match k {
        GroundKind::Airless => "airless",
        GroundKind::Mars => "like Mars",
        GroundKind::Titan => "like Titan",
    }
}

/// How far round a gate its ground is read, m, eight ways each; how much each round counts.
const ROUND: [(f64, f64); 4] = [(15.0, 3.0), (40.0, 3.0), (120.0, 2.0), (300.0, 1.0)];
/// What a gate stands on.
pub struct Stood {
    /// Its place's biome, its world's.
    pub biome: Biome,
    pub world: Biome,
    pub bare: Option<GroundKind>,
    pub cover: Cover,
    /// Those round it, `ROUND`'s eight ways, one round after the other; none under water.
    round: Vec<Option<Cover>>,
    /// How mild it is there, 0 to 1.
    mild: f64,
}
/// Read there, its squares made for it (`own`).
pub fn stood(p: &Placed, ground: &mut Ground, own: &mut Own) -> Option<Stood> {
    let up: V3 = [0.0, 1.0, 0.0];
    let mut at = |d: V3| ground.hold_own(p, d, own).then(|| ground.here(p, d));
    let here = at(up)?;
    let mut round = Vec::with_capacity(8 * ROUND.len());
    for (far, _) in ROUND {
        for k in 0..8 {
            let (z, x) = base::sums::sin_cos(f64::from(k) * std::f64::consts::FRAC_PI_4);
            let d = [x * far / p.globe.radius, 1.0, z * far / p.globe.radius];
            let l = base::sums::length(d);
            round.push(at(d.map(|v| v / l)).filter(|h| h.water <= 0.0).map(|h| h.cover));
        }
    }
    let (place, env) = (&p.gate.place, &p.mapped.facts.env);
    let warm = 1.0 - ((place.warmth - 17.0).abs() / 25.0).min(1.0);
    let mild = 0.5 * warm + if place.livable { 0.3 } else { 0.0 } + if place.locked.is_none() { 0.2 } else { 0.0 };
    Some(Stood { biome: place.biome, world: env.biome, bare: ground_kind(env), cover: here.cover, round, mild })
}
impl Stood {
    pub fn is(&self, what: For) -> bool {
        match what {
            For::Biome(Biome::Swamp) => self.world == Biome::Swamp && WET.contains(&self.cover),
            For::Biome(b) if WHOLE.contains(&b) => self.world == b && self.bare.is_none() && shows(b, self.cover),
            For::Biome(b) => self.biome == b && self.bare.is_none(),
            For::Ground(c) => self.cover == c && self.bare.is_none(),
            For::Bare(k) => self.bare == Some(k),
        }
    }
    /// How well it stands for it: well inside it (0 to 1) before all else, then how mild it is; none, it is not on it.
    pub fn suits(&self, what: For) -> Option<f64> {
        self.is(what).then(|| 4.0 * self.inside(what) + self.mild)
    }
    /// How much of the ground round it is the same, 0 to 1, the nearest counting most.
    pub fn inside(&self, what: For) -> f64 {
        let same = |c: &Option<Cover>| match (what, c) {
            (For::Bare(_), _) => true,
            (For::Biome(Biome::Swamp), c) => c.is_some_and(|c| WET.contains(&c)),
            (For::Biome(b), c) if WHOLE.contains(&b) => c.is_none_or(|c| shows(b, c)),
            (For::Biome(b), Some(Cover::Map(q))) => game_biome(*q, b == Biome::Saltflat, b == Biome::Mediterranean) == b,
            (For::Ground(g), Some(c)) => g == *c,
            _ => false,
        };
        let all = ROUND.iter().map(|r| 8.0 * r.1).sum::<f64>();
        ROUND.iter().zip(self.round.chunks(8)).map(|(r, cs)| r.1 * cs.iter().filter(|c| same(c)).count() as f64).sum::<f64>() / all
    }
}

/// Those found, as their file has them: what each is for, its world's seed.
pub fn gates() -> impl Iterator<Item = (For, u32)> {
    let of = |l: &str| {
        let (name, seed) = l.split_once('\t')?;
        Some((For::all().find(|f| f.name() == name)?, seed.split('\t').next()?.parse().ok()?))
    };
    include_str!("gates.tsv").lines().filter_map(of)
}
