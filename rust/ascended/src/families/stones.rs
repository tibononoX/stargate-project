//! The Nature Viewer's stones (docs/ascended-editor-plan/04-the-phases.md, A9): the plant maker's nine rocks by the eleven ways a stone comes to lie
//! (`forms::rocks`); the world's own sixteen at most, its bedrock's and what else its crust makes (`numbers::stones`), any other laid as the
//! world's ground of that way would have it.
use desk::flown::Flown;
use forms::rocks::families::{FAMILIES, Family as Rock, Rocks};
use forms::rocks::kinds::{Grounds, Place, Stone, WAYS, stones_in};
use forms::rocks::whole::{FULL_MOST, MIDDLE_MOST, form_of};
use world::numbers::covers::covers_of;
use world::numbers::grounds::grounds_of;
use world::saved::Saved;
use world::worlds::Mapped;

use crate::families::little::{Little, Show};
use crate::families::small::{Family, Which, listed};
use crate::textures::faced::ROCKS;

/// The ways by name, in `WAYS`' order.
const WAY_NAMES: [&str; WAYS.len()] = {
    let mut names = [""; WAYS.len()];
    let mut k = 0;
    while k < WAYS.len() {
        names[k] = WAYS[k].0;
        k += 1;
    }
    names
};

impl Little for Stone {
    /// (Its size is how long it is: a model is 1 m long.)
    fn alone(&self) -> f64 {
        self.size_at(0.5)
    }
    fn at(&self, share: f64) -> f64 {
        self.size_at(share)
    }
    fn across(&self, size: f64) -> f64 {
        size
    }
    fn high(&self, size: f64) -> f64 {
        2.0 * self.ball.centre[1] * size
    }
    fn forms(&self) -> usize {
        self.forms
    }
    fn show(kinds: Vec<Stone>, flown: &mut Flown) {
        flown.strew_shown(kinds);
    }
}

/// A world's grounds as stones came to them, read once.
pub struct Read {
    pub seed: u32,
    pub grounds: Grounds,
}
impl Read {
    /// Where stones of a way lie there; where the world has none of it, a mild place's.
    pub fn place(&self, way: usize) -> Place {
        self.grounds.ways.iter().find(|w| w.0 == WAYS[way].1).map_or(Place { mean: 10.0, half: 8.0, wets: 1.0, share: 0.1 }, |w| w.1)
    }
}

pub struct Stones;
impl Family for Stones {
    type Kind = Stone;
    type Read = Read;
    type Table = Rocks;
    const FAMILY: &'static str = "stones";
    const WHAT: &'static str = "stones";
    const NONE: &'static str = "no stones of its own; each as it would lie there";
    const FORM: (&'static str, &'static str) = ("Rock", "Stones: the rock");
    const SECOND: Option<(&'static str, &'static str, &'static [&'static str])> = Some(("How it came", "Stones: how it came", &WAY_NAMES));
    const SHOWN: &'static [(&'static str, Show)] =
        &[("One stone", Show::One), ("Its shapes", Show::Forms), ("Twelve, at the sizes it lies at", Show::Twelve), ("Five of its kind, each its seed", Show::Side), ("Its paints: the game's, then those proposed", Show::Paints)];
    const MOST: [usize; 2] = [FULL_MOST, MIDDLE_MOST];

    fn read(mapped: &Mapped) -> Read {
        let f = &mapped.facts;
        let world = world::numbers::Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved };
        Read { seed: f.seed, grounds: grounds_of(&mapped.map, &covers_of(&mapped.map), &world).grounds }
    }
    fn table(saved: &Saved) -> &Rocks {
        &saved.rocks
    }
    fn own(r: &Read, table: &Rocks) -> Vec<Stone> {
        stones_in(r.seed, &r.grounds, table)
    }
    fn which(k: &Stone) -> Which {
        (k.family as usize, k.way as usize)
    }
    fn made(r: &Read, table: &Rocks, (rock, way): Which, seed: u32) -> Stone {
        let family = FAMILIES[rock].1;
        Stone::of_in(seed, (family, WAYS[way].1), &r.place(way), (family == Rock::of(r.grounds.rock), r.grounds.oxygen), &table[rock])
    }
    fn faced(k: &Stone) -> Option<(usize, bool)> {
        let folder = match k.family {
            Rock::Plutonic => "granite",
            Rock::Volcanic => "basalt",
            Rock::Clastic => "sandstone",
            Rock::Carbonate => "limestone",
            Rock::Foliated => "slate",
            Rock::Quartzite => "quartz",
            Rock::Pyroclastic => "scoria",
            Rock::Gneiss => "gneiss",
            Rock::Conglomerate => "conglomerate",
        };
        ROCKS.iter().position(|r| r.folder == folder).map(|rock| (rock, k.wear > 0))
    }
    fn triangles(k: &Stone) -> [usize; 2] {
        let f = form_of(k, 0);
        [&f.full, &f.middle].map(|l| l.triangles.len() / 3)
    }
    fn facts(k: &Stone) -> Vec<(&'static str, String)> {
        let many: f64 = k.lots.iter().flatten().map(|l| l.many).sum();
        vec![
            ("Long", format!("{:.1} to {:.1} m; {:.1} m here", k.sized[0], k.sized[1], k.alone())),
            ("Wide, thick", format!("{:.0} % and {:.0} % of its length", 100.0 * k.wide, 100.0 * k.thick)),
            ("In its ground", format!("{:.0} to {:.0} % of its height", 100.0 * k.buried[0], 100.0 * k.buried[1])),
            ("Worn", if k.wear == 0 { "not at all: broken".to_string() } else { format!("{} times over", k.wear) }),
            ("Shapes", format!("{}", k.forms)),
            ("Lies", listed([k.turned])),
            ("Where it lies", format!("{many:.0} a hectare")),
            ("Its colour", if k.paint.of_world { "its world's own bedrock" } else { "a rock from elsewhere's" }.to_string()),
        ]
    }
}
