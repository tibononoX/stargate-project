//! The Nature Viewer's mushrooms (docs/ascended-editor-plan/04-the-phases.md, A8): the plant maker's seven forms (`forms::flora::fungi`), the
//! world's own four at most where its woods and its moist meadows have them (`numbers::fungi`), any other made on the place it would grow at.
use desk::flown::Flown;
use forms::flora::STRIDE;
use forms::flora::fungi::{FORMS, FULL_MOST, Fungi, Grounds, Home, MID_MOST, Mushroom, mushrooms_in};
use forms::names::Name;
use forms::place::{TreePlace, TreeWorld};
use world::numbers::covers::covers_of;
use world::numbers::fungi::grounds_of;
use world::numbers::trees::place_of;
use world::saved::Saved;
use world::worlds::Mapped;

use crate::families::little::{Little, Show};
use crate::families::small::{Family, Which, listed};

impl Little for Mushroom {
    fn alone(&self) -> f64 {
        self.tall
    }
    fn at(&self, share: f64) -> f64 {
        self.sized[0] + share * self.sized[1]
    }
    fn across(&self, size: f64) -> f64 {
        2.0 * self.ball.radius * size
    }
    fn show(kinds: Vec<Mushroom>, flown: &mut Flown) {
        flown.sow_shown(kinds);
    }
}

/// A world's grounds for them, read once.
pub struct Read {
    pub seed: u32,
    pub world: TreeWorld,
    pub grounds: Grounds,
}
impl Read {
    /// Where a form grows there: its woods or its meadows; where the world has neither, a mild one's.
    pub fn place(&self, home: Home) -> TreePlace {
        match home {
            Home::Woods => self.grounds.woods.unwrap_or_else(|| place_of(10.0, 8.0, 0.9, 0.14, 0.9, 0.25)),
            Home::Meadows => self.grounds.meadows.unwrap_or_else(|| place_of(10.0, 8.0, 0.8, 0.14, 0.8, 0.9)),
        }
    }
}

pub struct Mushrooms;
impl Family for Mushrooms {
    type Kind = Mushroom;
    type Read = Read;
    type Table = Fungi;
    const FAMILY: &'static str = "mushrooms";
    const WHAT: &'static str = "mushrooms";
    const NONE: &'static str = "no mushrooms: neither woods nor moist meadows; each form as it would grow there";
    const FORM: (&'static str, &'static str) = ("Form", "Mushrooms: the form");
    const SHOWN: &'static [(&'static str, Show)] = &[("One group", Show::One), ("Twelve, at the sizes it stands at", Show::Twelve), ("Five of its form, each its seed", Show::Side)];
    /// (Its groups' are 14 mushrooms at the most.)
    const MOST: [usize; 2] = [FULL_MOST * 14, MID_MOST * 14];

    fn read(mapped: &Mapped) -> Read {
        let f = &mapped.facts;
        Read { seed: f.seed, world: TreeWorld::of(&f.env, &f.system, &f.body), grounds: grounds_of(&mapped.map, &covers_of(&mapped.map)) }
    }
    fn table(saved: &Saved) -> &Fungi {
        &saved.fungi
    }
    fn own(r: &Read, table: &Fungi) -> Vec<Mushroom> {
        mushrooms_in(r.seed, &r.grounds, &r.world, table)
    }
    fn which(k: &Mushroom) -> Which {
        (k.form as usize, 0)
    }
    fn made(r: &Read, table: &Fungi, (form, _): Which, seed: u32) -> Mushroom {
        let f = FORMS[form].1;
        Mushroom::of_in(f, seed, &r.place(f.homes()[0]), &r.world, &table[form])
    }
    fn triangles(k: &Mushroom) -> [usize; 2] {
        let p = k.made();
        [&p.full, &p.mid].map(|l| l.len() / (3 * STRIDE))
    }
    fn named(kinds: &[&Mushroom], _: &Read, world: u32) -> Vec<Option<Name>> {
        forms::names::fungi::names_of(kinds, world).into_iter().map(Some).collect()
    }
    fn facts(k: &Mushroom) -> Vec<(&'static str, String)> {
        let cm = |v: f64| format!("{:.1} cm", 100.0 * v);
        vec![
            ("A grown cap", format!("{} across", cm(k.cap))),
            ("Its stem", format!("{} high, {} thick", cm(k.high * k.cap), cm(k.thick * k.cap))),
            ("Together", format!("{}, spread over {}", k.many, cm(k.spread * k.cap))),
            ("Stands", format!("{} to {} high", cm(k.sized[0]), cm(k.sized[0] + k.sized[1]))),
            ("Opens", listed([k.opens, k.leans])),
            ("Under its cap", listed([k.under])),
            ("On it", listed([k.top])),
            ("Grows in", listed([k.home])),
        ]
    }
}
