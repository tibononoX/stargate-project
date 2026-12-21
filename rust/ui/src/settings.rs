//! The player's settings, in the four pages of the menu (docs/rust-plan/09, section 5): what a player would change and see or feel. Kept as JSON
//! between runs (`Settings::read`, `written`); what a file lacks or cannot say is its default. What each means to the game: `desk`'s `screened`.
use serde::{Deserialize, Serialize};

use crate::stored::Stored;

/// The worlds' clock: real life (one second a second), faster, or held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clock {
    #[default]
    Real,
    Ten,
    Sixty,
    Hundreds,
    Held,
}
impl Clock {
    pub const ALL: [Clock; 5] = [Clock::Held, Clock::Real, Clock::Ten, Clock::Sixty, Clock::Hundreds];
    /// How many of its seconds a second of ours.
    pub fn pace(self) -> f64 {
        match self {
            Clock::Held => 0.0,
            Clock::Real => 1.0,
            Clock::Ten => 10.0,
            Clock::Sixty => 60.0,
            Clock::Hundreds => 300.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Clock::Held => "Held",
            Clock::Real => "1x",
            Clock::Ten => "10x",
            Clock::Sixty => "60x",
            Clock::Hundreds => "300x",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Units {
    #[default]
    Metres,
    Feet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub clock: Clock,
    /// How wide the view is, from its left edge to its right, degrees.
    pub wide: f32,
    /// How much the view moves with what one does (the jumper's inertia, one's head with one's steps), 0 to 1; 1 as the game has it, 0 still.
    /// At 0 the screens open and shut at once too.
    pub motion: f32,
    pub units: Units,
}
/// The view's width at first, degrees: the game's own (`desk`'s `WIDE`, half of it).
pub const WIDE: f32 = 91.5;
pub const WIDES: [f32; 2] = [60.0, 110.0];
impl Default for Game {
    fn default() -> Game {
        Game { clock: Clock::Real, wide: WIDE, motion: 1.0, units: Units::Metres }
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
    pub full_screen: bool,
    pub limit: u32,
    pub edges: Edges,
    pub land: Level,
    pub ground: Level,
    pub trees: Level,
    pub grass: Level,
    pub api: Api,
}
impl Default for Graphics {
    fn default() -> Graphics {
        Graphics {
            quality: Some(Level::High),
            full_screen: false,
            limit: 60,
            edges: Edges::Frames,
            land: Level::High,
            ground: Level::High,
            trees: Level::High,
            grass: Level::High,
            api: Api::Direct3D12,
        }
    }
}
impl Graphics {
    /// Every part at the level.
    pub fn at(&mut self, level: Level) {
        self.quality = Some(level);
        (self.land, self.ground, self.trees, self.grass) = (level, level, level, level);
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

/// The kinds of sound, each with its own volume (the sound crate's families, the planet's own being its wind, water and life).
pub const SOUNDS: [&str; 5] = ["The gate", "The planet", "The puddle jumper", "Steps", "The screens"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    pub whole: f32,
    pub kinds: [f32; 5],
    pub headphones: bool,
    pub range: Range,
}
impl Default for Sound {
    fn default() -> Sound {
        Sound { whole: 0.8, kinds: [1.0; 5], headphones: true, range: Range::Normal }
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
}
/// The glass at first (the owner, 2026-12-21).
pub const GLASS: f32 = 0.75;
impl Default for Interface {
    fn default() -> Interface {
        Interface { glass: GLASS, reticle: 1.0 }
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
        let mut s: Settings = serde_json::from_str(words).unwrap_or_default();
        s.game.wide = s.game.wide.clamp(WIDES[0], WIDES[1]);
        s.game.motion = s.game.motion.clamp(0.0, 1.0);
        s.interface.glass = s.interface.glass.clamp(0.0, 1.0);
        s.interface.reticle = s.interface.reticle.clamp(0.0, 1.0);
        s
    }
    pub fn written(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}
