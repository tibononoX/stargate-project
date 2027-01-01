//! The player's settings, in the four pages of the menu (docs/rust-plan/09, section 5): what a player would change and see or feel. Kept as JSON
//! between runs (`Settings::read`, `written`); what a file lacks or cannot say is its default. What each means to the game: `desk`'s `screened`.
use serde::{Deserialize, Serialize};

use crate::stored::Stored;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Units {
    #[default]
    Metres,
    Feet,
}

/// Whom one plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Person {
    #[default]
    Man,
    Woman,
}
impl Person {
    /// Their figure, as the rules have it.
    pub fn figure(self) -> sim::person::holds::Figure {
        match self {
            Person::Man => sim::person::holds::Figure::Man,
            Person::Woman => sim::person::holds::Figure::Woman,
        }
    }
}

/// What the jumper's HUD lays on the land itself: all of it; its outline alone, where it may set down; nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnLand {
    #[default]
    All,
    Outline,
    Off,
}

/// Which of the sky's bodies the jumper's HUD names over them: none; those one looks at; all in view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldNames {
    Off,
    #[default]
    Looked,
    All,
}
/// How bright its HUD may be, of 1.
pub const HUD_LIGHTS: [f32; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub person: Person,
    /// Through one's own eyes one's body is not drawn (its shadow is).
    pub bodiless: bool,
    /// How wide the view is, from its left edge to its right, degrees.
    pub wide: f32,
    /// How much the view moves with what one does (the jumper's inertia, one's head with one's steps), 0 to 1; 1 as the game has it, 0 still.
    /// At 0 the screens open and shut at once too.
    pub motion: f32,
    /// How strong the fine rays round a bright sun and a sun's flares are, 0 to 1; 1 as they are, 0 none.
    pub rays: f32,
    /// The jumper's own options, set on its display, among its settings (`desk`'s `hud_options.rs`), not on a page of the menu: it brings itself in to the
    /// place picked, the stick left alone.
    pub brings: bool,
    /// In flight mode it keeps itself off the ground: the jumper; the Tel'tak.
    pub avoids: bool,
    pub avoids_teltak: bool,
    /// Its HUD is shown as one sees it from outside too.
    pub hud_outside: bool,
    /// What of it lies on the land.
    pub on_land: OnLand,
    /// In the dark, the land's edges drawn over it.
    pub night_vision: bool,
    /// With it, the cabin's bright white lights let down.
    pub night_dims: bool,
    /// How bright its HUD is, of 1; which worlds it names.
    pub hud_light: f32,
    pub world_names: WorldNames,
    /// Whether the bodies' own orbits are drawn on it, in space: on at first since 2027-01-01 (the owner: "have orbit lines on by default"), by a new name in what is kept, for the old one
    /// was written off for everyone, chosen or not.
    #[serde(rename = "orbits_drawn")]
    pub orbit_lines: bool,
    /// The Tel'tak's screens stand at its cockpit's sides, not over the middle of its console.
    pub hud_sides: bool,
    /// The types its list of where to go leaves out, a bit each (`desk`'s `displays/go/sift.rs`).
    pub unlisted: u32,
    pub units: Units,
}
/// The view's width at first, degrees: the game's own (`desk`'s `WIDE`, half of it).
pub const WIDE: f32 = 91.5;
pub const WIDES: [f32; 2] = [60.0, 110.0];
impl Default for Game {
    fn default() -> Game {
        Game { person: Person::Man, bodiless: false, wide: WIDE, motion: 1.0, rays: 1.0, brings: true, avoids: true, avoids_teltak: false, hud_outside: true, on_land: OnLand::All, night_vision: true, night_dims: true, hud_light: 1.0, world_names: WorldNames::Looked, orbit_lines: true, hud_sides: false, unlisted: 0, units: Units::Metres }
    }
}

/// A level of one of the graphics' parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}
impl Level {
    pub const ALL: [Level; 4] = [Level::Low, Level::Medium, Level::High, Level::Ultra];
    pub fn name(self) -> &'static str {
        ["Low", "Medium", "High", "Ultra"][self as usize]
    }
    /// Of four numbers, one a level, this level's.
    pub fn of<T: Copy>(self, each: [T; 4]) -> T {
        each[self as usize]
    }
}

/// How many points the world is drawn at, at the most, whatever the window has; the player's own pick, no quality's (the owner, 2027-01-01: "an independant setting"): the edges' smoothing brings it up to that. What is written over it, and the
/// screens, are always at the window's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Drawn {
    P1080,
    P1440,
    #[default]
    Window,
}
impl Drawn {
    pub const ALL: [Drawn; 3] = [Drawn::P1080, Drawn::P1440, Drawn::Window];
    pub fn name(self) -> &'static str {
        ["1080p", "1440p", "Full"][self as usize]
    }
    /// None: all the window has.
    pub fn points(self) -> Option<u32> {
        [Some(1920 * 1080), Some(2560 * 1440), None][self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edges {
    Off,
    Simple,
    #[default]
    Frames,
}
impl Edges {
    pub const ALL: [Edges; 3] = [Edges::Off, Edges::Simple, Edges::Frames];
    pub fn name(self) -> &'static str {
        ["Off", "Simple", "Several frames"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Api {
    #[default]
    Direct3D12,
    Vulkan,
}

/// The frame limits offered, a second; 0, none.
pub const LIMITS: [u32; 8] = [30, 60, 90, 120, 144, 165, 240, 0];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    /// None: the parts as they were set one by one (Custom).
    pub quality: Option<Level>,
    /// The whole screen, at its own size, with no frame round it: how the game starts, till the player says otherwise. (A page is asked for it by hand alone: its browser gives it to nobody else.)
    /// Kept under another name than till 2027-01-01: a window was the game's own start then, written in every file with no one having chosen it.
    #[serde(rename = "whole_screen")]
    pub full_screen: bool,
    pub limit: u32,
    pub drawn: Drawn,
    pub edges: Edges,
    pub land: Level,
    /// How much finer the land gets with height; how far the ground's stones stand out of it. Apart from `land` and `ground` since 2027-01-01.
    pub aloft: Level,
    pub ground: Level,
    pub depth: Level,
    pub trees: Level,
    pub grass: Level,
    /// The water simulated near one, that runs up the beaches (`world::moment::ran`): none at Low, the sea's ruled waves alone.
    pub surf: bool,
    pub api: Api,
}
impl Default for Graphics {
    fn default() -> Graphics {
        Graphics {
            quality: Some(Level::High),
            full_screen: !cfg!(target_arch = "wasm32"),
            limit: 60,
            drawn: Drawn::Window,
            edges: Edges::Frames,
            land: Level::High,
            aloft: Level::High,
            ground: Level::High,
            depth: Level::High,
            trees: Level::High,
            grass: Level::High,
            surf: true,
            api: Api::Direct3D12,
        }
    }
}
impl Graphics {
    /// Every part at the level; how many points, as they were (`drawn`).
    pub fn at(&mut self, level: Level) {
        self.quality = Some(level);
        for part in [&mut self.land, &mut self.aloft, &mut self.ground, &mut self.depth, &mut self.trees, &mut self.grass] {
            *part = level;
        }
        self.surf = level != Level::Low;
    }
}

/// How far the quiet and the huge stand apart (the sound crate's ranges).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Range {
    Night,
    #[default]
    Normal,
    Cinema,
}

/// What the sound is heard through: found by itself, or as chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Through {
    #[default]
    Auto,
    Headphones,
    Stereo,
    Two1,
    Quad,
    Five1,
    Seven1,
}
impl Through {
    pub const ALL: [Through; 7] = [Through::Auto, Through::Headphones, Through::Stereo, Through::Two1, Through::Quad, Through::Five1, Through::Seven1];
    pub fn name(self) -> &'static str {
        match self {
            Through::Auto => "Automatic",
            Through::Headphones => "Headphones",
            Through::Stereo => "Stereo speakers",
            Through::Two1 => "2.1 speakers",
            Through::Quad => "4 speakers",
            Through::Five1 => "5.1 speakers",
            Through::Seven1 => "7.1 speakers",
        }
    }
}

/// The kinds of sound, each with its own volume (the sound crate's families, the planet's own being its wind, water and life).
pub const SOUNDS: [&str; 5] = ["The gate", "The planet", "The puddle jumper", "Steps", "The screens"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    pub whole: f32,
    pub kinds: [f32; 5],
    pub through: Through,
    /// What it is heard through in fact, told by the game each frame, never kept: what was found, or what the device has in place of what was chosen.
    #[serde(skip)]
    pub found: Through,
    /// The same: which of `Through::ALL` the device can play; no other is listed (the owner, 2026-12-25: "Don't list options that aren't available").
    #[serde(skip)]
    pub offered: [bool; Through::ALL.len()],
    /// The same: whether that is headphones.
    #[serde(skip)]
    pub headphones: bool,
    pub range: Range,
}
impl Sound {
    /// What the options say of it: the choice, and what it is heard through where that is not the same.
    pub fn told(&self) -> String {
        match self.found {
            f if f == self.through || f == Through::Auto => self.through.name().to_string(),
            f if self.through == Through::Auto => format!("Automatic: {}", f.name().to_lowercase()),
            f => format!("{} (this device: {})", self.through.name(), f.name().to_lowercase()),
        }
    }
}
impl Default for Sound {
    fn default() -> Sound {
        Sound { whole: 0.8, kinds: [1.0; 5], through: Through::Auto, found: Through::Auto, offered: [true, true, true, false, false, false, false], headphones: true, range: Range::Normal }
    }
}

/// The menus' own look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Interface {
    /// How much the menus' glass hides what is behind it: 0 clear, 1 solid.
    pub glass: f32,
    /// How clear the dot in the view's middle is: 0 not drawn, 1 as it is drawn at first.
    pub reticle: f32,
    /// Whether what the use key would act on is outlined in the view.
    pub outlines: bool,
    /// The developer's panel (F3) and its keys: turned on by the console's `dev on` alone, on no page.
    pub dev: bool,
}
/// The glass at first (the owner, 2026-12-21).
pub const GLASS: f32 = 0.75;
impl Default for Interface {
    fn default() -> Interface {
        Interface { glass: GLASS, reticle: 1.0, outlines: true, dev: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game: Game,
    pub graphics: Graphics,
    pub sound: Sound,
    pub controls: Stored,
    pub interface: Interface,
    /// What the address book shows, and its stars.
    pub book: crate::book::Shown,
}
impl Default for Settings {
    fn default() -> Settings {
        Settings { game: Game::default(), graphics: Graphics::default(), sound: Sound::default(), controls: Stored::from(&crate::controls::Controls::default()), interface: Interface::default(), book: crate::book::Shown::default() }
    }
}
impl Settings {
    /// From a file's words; its default where they say nothing it knows.
    pub fn read(words: &str) -> Settings {
        let mut s: Settings = serde_json::from_str(words).unwrap_or_else(|_| Settings::by_parts(words));
        s.game.wide = s.game.wide.clamp(WIDES[0], WIDES[1]);
        // (A quality is all its parts at it, those a file of before did not have too.)
        if let Some(l) = s.graphics.quality {
            s.graphics.at(l);
        } else if let Ok(file) = serde_json::from_str::<serde_json::Value>(words) {
            // (Set one by one, in a file of before one was cut in two: the new one is as the one it was a part of.)
            let g = &mut s.graphics;
            for (name, new, was) in [("aloft", &mut g.aloft, g.land), ("depth", &mut g.depth, g.ground)] {
                if file["graphics"].get(name).is_none() {
                    *new = was;
                }
            }
        }
        s.game.motion = s.game.motion.clamp(0.0, 1.0);
        s.game.rays = s.game.rays.clamp(0.0, 1.0);
        s.game.hud_light = s.game.hud_light.clamp(HUD_LIGHTS[0], HUD_LIGHTS[HUD_LIGHTS.len() - 1]);
        s.interface.glass = s.interface.glass.clamp(0.0, 1.0);
        s.interface.reticle = s.interface.reticle.clamp(0.0, 1.0);
        s
    }
    /// One of its words unknown (another release's), the rest is as it says: each thing taken by itself.
    fn by_parts(words: &str) -> Settings {
        use serde_json::{Value, from_str, from_value, to_value};
        let (Ok(Value::Object(file)), Ok(mut all)) = (from_str(words), to_value(Settings::default())) else { return Settings::default() };
        for (part, said) in file {
            let mut with = all.clone();
            with[&part] = said.clone();
            if from_value::<Settings>(with.clone()).is_ok() {
                all = with;
                continue;
            }
            let Value::Object(things) = said else { continue };
            for (thing, said) in things {
                let mut with = all.clone();
                if let Some(part) = with.get_mut(&part).and_then(Value::as_object_mut) {
                    part.insert(thing, said);
                }
                if from_value::<Settings>(with.clone()).is_ok() {
                    all = with;
                }
            }
        }
        from_value(all).unwrap_or_default()
    }
    pub fn written(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bodies' orbits are drawn till the player has them off; off in a file of before was nobody's choice.
    #[test]
    fn the_orbits_are_drawn_till_the_player_has_them_off() {
        let drawn = |words: &str| Settings::read(words).game.orbit_lines;
        assert!(drawn("{}") && drawn(r#"{"game":{"orbit_lines":false}}"#));
        assert!(!drawn(r#"{"game":{"orbits_drawn":false}}"#));
    }
}
