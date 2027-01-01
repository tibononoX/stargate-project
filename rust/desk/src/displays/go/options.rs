//! The jumper's options, under the gear over WHERE TO GO (rust/docs/systems/the-jumpers-hud-displays.md; the owner, 2026-12-27: "Have a new gear icon in the tab menu,
//! it'll list jumper options like assistances, HUD brightness, names on top of worlds etc (keep options names concise)"): what each is called, what it may be. What each
//! does, and how it is kept: `hud_options.rs`.

/// How many there are.
pub const MANY: usize = 11;
pub const AVOIDS: usize = 0;
pub const BRINGS: usize = 1;
pub const NIGHT: usize = 2;
/// Under night vision in the list.
pub const DIMS: usize = 3;
pub const LIGHT: usize = 4;
pub const NAMES: usize = 5;
pub const ORBITS: usize = 6;
pub const ON_LAND: usize = 7;
pub const OUTSIDE: usize = 8;
/// Of the HUD that stands in the cockpit alone (`displays/tablet.rs`).
pub const SCREENS: usize = 9;
/// It opens the ship's own screen (`displays/deck.rs`): the first of them.
pub const SHIP: usize = 10;

/// An option: its name; what is said of it as it is in hand, its screen away; what its screen tells, line by line (the owner, the same day: "a short description of each
/// options, providing that screen is open (like for nav and planet info)"); what it may be, from the least to the most.
pub struct Choice {
    pub name: &'static str,
    pub fact: &'static str,
    pub told: &'static [&'static str],
    pub of: &'static [&'static str],
}
const SWITCH: &[&str] = &["Off", "On"];
pub const ALL: [Choice; MANY] = [
    Choice {
        name: "Ground avoidance",
        fact: "Climbs over hills by itself",
        told: &["In flight, climbs over the hills and", "treetops ahead by itself, 7 m over", "them at least. Off, it goes where", "you point it, into the ground too."],
        of: SWITCH,
    },
    Choice {
        name: "Auto-approach",
        fact: "Flies to the place picked",
        told: &["With a place picked and the nose", "near it, leave the stick alone for", "2 seconds: it flies there, slows and", "stops. Touch a control to take over."],
        of: SWITCH,
    },
    Choice {
        name: "Night vision",
        fact: "The land seen in the dark",
        told: &["In the dark, the land in a faint", "colour, the edges of hills and woods", "in lines. None by day or in space."],
        of: SWITCH,
    },
    Choice {
        name: "Dim white lights",
        fact: "While night vision is on",
        told: &["While night vision is on, by night,", "the ship’s bright white lights go", "low, to see out better. The coloured", "ones stay as they are."],
        of: SWITCH,
    },
    Choice {
        name: "HUD brightness",
        fact: "",
        told: &["How bright the HUD is: less for the", "night, more for snow and bright", "skies."],
        of: &["50 %", "75 %", "100 %", "125 %", "150 %"],
    },
    Choice {
        name: "World names",
        fact: "Over planets, moons and stars",
        told: &["In space, the name and the distance", "over planets, moons and stars: those", "you look at, or all in view."],
        of: &["Off", "Looked at", "All"],
    },
    Choice {
        name: "Orbit lines",
        fact: "Where planets and moons go",
        told: &["In space, a thin line for the way", "each planet, moon and star really", "goes round."],
        of: SWITCH,
    },
    Choice {
        name: "Ground marks",
        fact: "Landing outline, names, a sweep",
        told: &["On the land itself: where you may", "set down, the names of rivers and", "ranges, a ring as Reference Body", "is called. Landing: the first alone."],
        of: &["Off", "Landing", "All"],
    },
    Choice { name: "Outside HUD", fact: "Shown in the outside view too", told: &["The HUD on the window as you see", "your ship from outside."], of: SWITCH },
    Choice {
        name: "Screens",
        fact: "Over the console or beside it",
        told: &["Where its screens open: over the", "middle of the console, or at the two", "sides, the way ahead left clear."],
        of: &["Centre", "Sides"],
    },
    Choice { name: "Ship", fact: "Its power, lights and doors", told: &["Its power and its engine, each group", "of its lights, its doors: all of it", "seen from above."], of: &[""] },
];

/// What each is now, by its place among what it may be.
pub type Set = [u8; MANY];

/// What one becomes: the next of what it may be, the first after the last.
pub fn next(k: usize, now: u8) -> u8 {
    ((usize::from(now) + 1) % ALL[k].of.len()) as u8
}
