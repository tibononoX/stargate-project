//! The Nature Viewer's small plants (docs/ascended-editor-plan/04-the-phases.md, A11): the plant maker's forty-four forms (`forms::flora::herbs`),
//! ferns, flowers, creepers, moss, cushions, big leaves, what is like grass, what stands in water; the world's own twenty-two at most by its nine
//! sorts of places (`numbers::herbs`), any other made on the place it would grow at.
use desk::flown::Flown;
use forms::flora::STRIDE;
use forms::flora::herbs::{FORMS, FULL_MOST, Form, Ground, Grounds, HOMES, Head, Herb, Herbs, Home, MID_MOST, herbs_in};
use forms::names::Name;
use forms::place::TreeWorld;
use world::numbers::covers::covers_of;
use world::numbers::family_rows::moot;
use world::numbers::herbs::grounds_of;
use world::numbers::trees::place_of;
use world::saved::Saved;
use world::worlds::Mapped;

use crate::families::little::{Little, Show};
use crate::families::small::{Family, Which, listed};

impl Little for Herb {
    fn alone(&self) -> f64 {
        self.tall
    }
    fn at(&self, share: f64) -> f64 {
        self.sized[0] + share * self.sized[1]
    }
    fn across(&self, size: f64) -> f64 {
        2.0 * self.ball.radius * size
    }
    /// (Twelve of a kind that flowers in several sorts show them all, as many of each as in the world: draw/shaders/blooms.wgsl `sortOf_`.)
    fn light(&self, nth: usize) -> f64 {
        0.82 + 0.34 * (5.0 + (nth % 12) as f64 / 12.0 + 0.04) / 11.13
    }
    fn show(kinds: Vec<Herb>, flown: &mut Flown) {
        flown.sow_shown(kinds);
    }
}

/// A world's nine sorts of places, read once.
pub struct Read {
    pub seed: u32,
    pub world: TreeWorld,
    pub grounds: Grounds,
}
impl Read {
    /// Where a form grows there: the first sort of place it may take that the world has; where it has none of them, one as the Earth has it.
    pub fn ground(&self, form: Form) -> Ground {
        let homes = || (0..HOMES.len()).filter(|i| HOMES[*i].needs().iter().any(|n| n.1.contains(&form)));
        homes().find_map(|i| self.grounds[i]).unwrap_or_else(|| {
            // (Its year's mean and half its swing, °C; its rain, m a year; how open.)
            let (mean, swing, rain, open) = match homes().next().map(|i| HOMES[i]) {
                Some(Home::Woods) => (10.0, 8.0, 0.9, 0.25),
                Some(Home::Dry) => (18.0, 8.0, 0.4, 0.9),
                Some(Home::Cold) => (-4.0, 12.0, 0.3, 0.95),
                Some(Home::Desert) => (24.0, 8.0, 0.08, 0.95),
                Some(Home::Jungle) => (25.0, 2.0, 2.5, 0.2),
                Some(Home::Wet) => (14.0, 8.0, 1.0, 0.8),
                Some(Home::Salt) => (16.0, 8.0, 0.5, 0.95),
                Some(Home::Mangrove) => (26.0, 2.0, 2.0, 0.4),
                Some(Home::Meadow) | None => (10.0, 8.0, 0.8, 0.9),
            };
            Ground { place: place_of(mean, swing, rain, 0.14, rain, open), area: 0.0, turf: None }
        })
    }
}

pub struct SmallPlants;
impl Family for SmallPlants {
    type Kind = Herb;
    type Read = Read;
    type Table = Herbs;
    const FAMILY: &'static str = "small-plants";
    const WHAT: &'static str = "small plants";
    const NONE: &'static str = "no small plants: nothing grows here; each form as it would";
    const FORM: (&'static str, &'static str) = ("Form", "Small plants: the form");
    const SHOWN: &'static [(&'static str, Show)] =
        &[("One plant", Show::One), ("Twelve, at the sizes it stands at", Show::Twelve), ("Five of its form, each its seed", Show::Side)];
    const MOST: [usize; 2] = [FULL_MOST, MID_MOST];

    fn read(mapped: &Mapped) -> Read {
        let f = &mapped.facts;
        Read { seed: f.seed, world: TreeWorld::of(&f.env, &f.system, &f.body), grounds: grounds_of(&mapped.map, &covers_of(&mapped.map), mapped.grass().as_ref()) }
    }
    fn table(saved: &Saved) -> &Herbs {
        &saved.herbs
    }
    fn own(r: &Read, table: &Herbs) -> Vec<Herb> {
        herbs_in(r.seed, &r.grounds, &r.world, table)
    }
    fn which(k: &Herb) -> Which {
        (k.form as usize, 0)
    }
    fn made(r: &Read, table: &Herbs, (form, _): Which, seed: u32) -> Herb {
        let f = FORMS[form].1;
        Herb::of_in(f, seed, &r.ground(f), &r.world, &table[form])
    }
    fn now(k: &Herb, phase: f64) -> Option<&'static str> {
        (k.look(phase).leaves < 0.1).then_some("died back at this time of its year: next to nothing of it stands")
    }
    fn triangles(k: &Herb) -> [usize; 2] {
        let p = k.made();
        [&p.full, &p.mid].map(|l| l.len() / (3 * STRIDE))
    }
    fn named(kinds: &[&Herb], _: &Read, world: u32) -> Vec<Option<Name>> {
        forms::names::herbs::names_of(kinds, world)
    }
    fn facts(k: &Herb) -> Vec<(&'static str, String)> {
        let long = |v: f64| if v < 1.0 { format!("{:.0} cm", 100.0 * v) } else { format!("{v:.1} m") };
        let mut all = vec![
            ("Height", format!("{} alone; {} to {} as it stands", long(k.tall), long(k.sized[0]), long(k.sized[0] + k.sized[1]))),
            ("Its patch", format!("{} across", long(k.wide * k.high))),
        ];
        // (Its fronds, its stalks, its domes; the leaves of each, where its form counts them.)
        let counts = |key| !moot(Self::FAMILY, k.form as usize, key);
        match (counts("many"), counts("leaves") && k.leaves > 0) {
            (true, true) => all.push(("Grown of", format!("{} together, {} leaves on each", k.many, k.leaves))),
            (true, false) => all.push(("Grown of", format!("{} together", k.many))),
            (false, true) => all.push(("Leaves", k.leaves.to_string())),
            (false, false) => {}
        }
        if k.ranges.flowers.head != Head::None {
            all.push(("Flowers", format!("{}, {} across", listed([k.ranges.flowers.head]), long(k.head[0]))));
        }
        if !k.takes.is_empty() {
            all.push(("Grows in", listed(k.takes.iter().map(|t| HOMES[t.0]))));
        }
        all
    }
}
