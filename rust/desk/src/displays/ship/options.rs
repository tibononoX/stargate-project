//! A ship's settings, on its display's own page (`settings.rs`; rust/docs/systems/the-jumpers-hud-displays.md; the owner, 2026-12-27: "it'll list jumper options like
//! assistances, HUD brightness, names on top of worlds etc (keep options names concise)", and, 2027-01-01, "move the current settings tab over there"): what each is called, what
//! it may be. What each does, and how it is kept: `hud_options.rs`.

/// How many there are.
pub const MANY: usize = 10;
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
/// Of the HUD that stands in the cockpit alone (`displays/tablet.rs`): the last.
pub const SCREENS: usize = 9;

/// An option: its name; what is said of it under its row as it is in hand, in two short lines; what it may be, from the least to the most.
pub struct Choice {
    pub name: &'static str,
    pub told: [&'static str; 2],
    pub of: &'static [&'static str],
}
const fn of(name: &'static str, told: [&'static str; 2], of: &'static [&'static str]) -> Choice {
    Choice { name, told, of }
}
const SWITCH: &[&str] = &["Off", "On"];
pub const ALL: [Choice; MANY] = [
    of("Ground avoidance", ["In flight, climbs over hills and", "treetops ahead by itself."], SWITCH),
    of("Auto-approach", ["Flies to the place picked as you", "leave the stick alone."], SWITCH),
    of("Night vision", ["The land seen in the dark, its", "edges in lines."], SWITCH),
    of("Dim white lights", ["While night vision is on, to see", "out better."], SWITCH),
    of("HUD brightness", ["Less for the night, more for", "snow and bright skies."], &["50 %", "75 %", "100 %", "125 %", "150 %"]),
    of("World names", ["Over planets, moons and stars,", "in space."], &["Off", "Looked at", "All"]),
    of("Orbit lines", ["The way each planet and moon", "goes round, in space."], SWITCH),
    of("Ground marks", ["Where you may land, the names", "of rivers and ranges."], &["Off", "Landing", "All"]),
    of("Outside HUD", ["The HUD on the window, as you", "see your ship from outside."], SWITCH),
    of("Screens", ["Over the middle of the console,", "or at its two sides."], &["Centre", "Sides"]),
];

/// What each is now, by its place among what it may be.
pub type Set = [u8; MANY];

/// What one becomes: the next of what it may be, the first after the last.
pub fn next(k: usize, now: u8) -> u8 {
    ((usize::from(now) + 1) % ALL[k].of.len()) as u8
}
