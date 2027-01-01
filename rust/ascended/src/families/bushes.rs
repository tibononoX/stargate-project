//! The Nature Viewer's bushes (docs/ascended-editor-plan/04-the-phases.md, A10): the plant maker's forty forms (`forms::flora::shrubs`), each grown
//! from its foot by the trees' grower; the world's own eight at most by its eight sorts of places (`numbers::bushes`), any other grown on the place
//! it would stand at. A kind is four plants: young, grown, as its place marks it, old.
use desk::flown::Flown;
use forms::flora::STRIDE;
use forms::flora::shrubs::{Blade, FORMS, FULL_MOST, Form, GROWN, Grounds, HOMES, Home, MID_MOST, Marked, STANDS, Shrub, Shrubs, shrubs_in};
use forms::names::Name;
use forms::place::{TreePlace, TreeWorld};
use forms::year::Habit;
use world::numbers::bushes::grounds_of;
use world::numbers::covers::covers_of;
use world::numbers::trees::place_of;
use world::saved::Saved;
use world::worlds::Mapped;

use crate::families::little::{Little, Show};
use crate::families::small::{Family, Which, listed};

impl Little for Shrub {
    fn alone(&self) -> f64 {
        self.tall
    }
    fn at(&self, share: f64) -> f64 {
        self.sized[0] + share * self.sized[1]
    }
    /// (Its old plant is wider than its grown one, its leaves out past its wood.)
    fn across(&self, size: f64) -> f64 {
        1.3 * self.wide.max(0.4) * size
    }
    fn forms(&self) -> usize {
        STANDS
    }
    fn itself(&self) -> Option<usize> {
        Some(GROWN)
    }
    fn show(kinds: Vec<Shrub>, flown: &mut Flown) {
        flown.sow_shown(kinds);
    }
}

/// A world's eight sorts of places, read once.
pub struct Read {
    pub seed: u32,
    pub world: TreeWorld,
    pub grounds: Grounds,
}
impl Read {
    /// Where a form grows there: the first sort of place that calls for it and that the world has; where it has none of them, one as the Earth has it.
    pub fn place(&self, form: Form) -> TreePlace {
        let homes = || (0..HOMES.len()).filter(|i| HOMES[*i].forms().iter().any(|f| f.contains(&form)));
        homes().find_map(|i| self.grounds[i].map(|g| g.0)).unwrap_or_else(|| {
            // (Its year's mean and half its swing, °C; its rain, m a year; how open.)
            let (mean, swing, rain, open) = match homes().next().map(|i| HOMES[i]) {
                Some(Home::Cold) => (-2.0, 14.0, 0.5, 0.8),
                Some(Home::Wet) => (10.0, 9.0, 1.0, 0.8),
                Some(Home::Savanna) => (24.0, 4.0, 0.7, 0.9),
                Some(Home::Desert) => (22.0, 9.0, 0.12, 0.95),
                Some(Home::DrySummer) => (16.0, 7.0, 0.5, 0.8),
                Some(Home::Heath) => (9.0, 5.0, 1.1, 0.95),
                Some(Home::Jungle) => (25.0, 2.0, 2.5, 0.2),
                Some(Home::Steppe) => (8.0, 14.0, 0.35, 0.95),
                Some(Home::ColdDesert) => (5.0, 15.0, 0.12, 0.95),
                Some(Home::Ribbon) => (20.0, 9.0, 0.5, 0.8),
                Some(Home::Moor) => (6.0, 2.0, 1.2, 0.95),
                Some(Home::Mild) | None => (10.0, 8.0, 0.8, 0.6),
            };
            place_of(mean, swing, rain, 0.14, rain, open)
        })
    }
}

pub struct Bushes;
impl Family for Bushes {
    type Kind = Shrub;
    type Read = Read;
    type Table = Shrubs;
    const FAMILY: &'static str = "bushes";
    const WHAT: &'static str = "bushes";
    const NONE: &'static str = "no bushes: nothing grows here; each form as it would";
    const FORM: (&'static str, &'static str) = ("Form", "Bushes: the form");
    const SHOWN: &'static [(&'static str, Show)] =
        &[("One, grown", Show::One), ("Its four plants, young to old", Show::Forms), ("Twelve, as they stand", Show::Twelve), ("Five of its form, each its seed", Show::Side)];
    const MOST: [usize; 2] = [FULL_MOST, MID_MOST];

    fn read(mapped: &Mapped) -> Read {
        let f = &mapped.facts;
        Read { seed: f.seed, world: TreeWorld::of(&f.env, &f.system, &f.body), grounds: grounds_of(&mapped.map, &covers_of(&mapped.map)) }
    }
    fn table(saved: &Saved) -> &Shrubs {
        &saved.shrubs
    }
    fn own(r: &Read, table: &Shrubs) -> Vec<Shrub> {
        shrubs_in(r.seed, &r.grounds, &r.world, table)
    }
    fn which(k: &Shrub) -> Which {
        (k.form as usize, 0)
    }
    fn made(r: &Read, table: &Shrubs, (form, _): Which, seed: u32) -> Shrub {
        let f = FORMS[form].1;
        Shrub::of_in(f, seed, &r.place(f), &r.world, &table[form])
    }
    /// Its heaviest plant's.
    fn triangles(k: &Shrub) -> [usize; 2] {
        let plants = k.made().plants;
        let most = |of: fn(&forms::flora::Plant) -> usize| plants.iter().map(of).max().unwrap_or(0) / (3 * STRIDE);
        [most(|p| p.full.len()), most(|p| p.mid.len())]
    }
    fn named(kinds: &[&Shrub], _: &Read, world: u32) -> Vec<Option<Name>> {
        forms::names::bushes::names_of(kinds, world).into_iter().map(Some).collect()
    }
    fn facts(k: &Shrub) -> Vec<(&'static str, String)> {
        let long = |v: f64| match v {
            v if v < 0.01 => format!("{:.0} mm", 1000.0 * v),
            v if v < 1.0 => format!("{:.0} cm", 100.0 * v),
            v => format!("{v:.1} m"),
        };
        let mut all = vec![
            ("Height", format!("{} grown; {} to {} as it stands", long(k.tall), long(k.sized[0]), long(k.sized[0] + k.sized[1]))),
            ("Width", format!("{} across", long(k.wide * k.high))),
            ("Stems", format!("{} from its foot, {:.0} % of them dead", k.stems, 100.0 * k.dead)),
        ];
        let year = if k.habit == Habit::Keeps { "kept all year" } else { "fallen a part of the year" };
        all.push((
            "Leaves",
            match (k.ranges.blade, k.leaf.needles) {
                (Blade::Whips, _) => "none: green shoots".to_string(),
                (_, Some(n)) => format!("needles of {}, {year}", long(n.needle)),
                _ => format!("{}, {year}", long(k.leaf.long)),
            },
        ));
        if k.ranges.thorn > 0.0 {
            all.push(("Thorns", long(k.ranges.thorn)));
        }
        if k.ranges.flowers.many > 0 {
            all.push(("Flowers", format!("{} heads of {}", k.ranges.flowers.many, long(k.ranges.flowers.long))));
        }
        all.push((
            "Its place's mark",
            match k.ranges.marked {
                Marked::No => "none: its third plant is another grown one".to_string(),
                Marked::Blown(_) => "its third plant shorn and leaning, out of the wind".to_string(),
                Marked::Bitten(at) => format!("its third plant bitten level at {:.0} % of its height", 100.0 * at),
            },
        ));
        let homes: Vec<Home> = (0..HOMES.len()).filter(|i| k.homes >> i & 1 == 1).map(|i| HOMES[i]).collect();
        if !homes.is_empty() {
            all.push(("Grows in", listed(homes)));
        }
        all
    }
}
