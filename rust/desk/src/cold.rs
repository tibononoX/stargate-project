//! The cold as the land is drawn in it (nearWaterPaint.ts, glTrial.ts): how warm a place is now, whether its snow lies, whether its water is ice; for what is
//! heard there (`lay`).
use base::sums::smooth;
use rules::geology::has_water;
use world::sky::light::north_of;
use world::worlds::{Here, Placed};

/// °C now under which snow lies, as the land is drawn (cover.ts `SNOW`); water, whose summer is under so much, is ice all year.
const SNOWS: f64 = -1.0;
const NEVER_THAWS: f64 = 0.5;
/// How much sooner shallow water freezes, and how deep it is no sooner, m (nearWaterPaint.ts `waterOver`); how much later the sea's salt water does.
const SOONER: f64 = 1.5;
const DEEP: f64 = 300.0;
const SALT: f64 = 2.2;

/// The world's year: its north's season, 1 in the middle of its summer, -1 of its winter (the frame's `u_season`); whether snow falls there at all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    pub season: f64,
    pub snows: bool,
}
impl Year {
    /// A world's, at its north's season. (A Mars's frost is not told as snow.)
    pub fn of(p: &Placed, season: f64) -> Year {
        Year { season, snows: has_water(&p.gate.env) }
    }
}
/// How warm a place is now, °C: its year's mean and its half of the planet's season, as its colours are drawn by.
pub fn warmth(h: &Here, year: Year) -> f64 {
    let (summer, half) = (f64::from(h.summer), f64::from(h.half));
    summer - half + half * (2.0 * north_of(h.north) - 1.0) * year.season
}
/// Whether snow lies there now. (Not told: a flow still hot, a spring's warm ground, on which none is drawn.)
pub fn snowed(h: &Here, year: Year) -> bool {
    year.snows && warmth(h, year) < SNOWS
}
/// How much sooner than snow lies water so deep, m, is ice, °C.
fn sooner(deep: f64, sea: bool) -> f64 {
    SOONER * smooth(-DEEP, 0.0, -deep.max(0.0)) - if sea { SALT } else { 0.0 }
}
/// Whether water so deep is ice there now, m: all year where its summer stays cold.
pub fn iced(h: &Here, deep: f64, year: Year) -> bool {
    let sooner = sooner(deep, h.sea);
    f64::from(h.summer) - sooner < NEVER_THAWS || warmth(h, year) - sooner < SNOWS
}
/// What the cold does to a place that has nothing but a warmth (the Ascended Editor's): whether its snow lies, its shallow fresh water and its sea are ice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frost {
    pub snow: bool,
    pub fresh: bool,
    pub salt: bool,
}
impl Frost {
    pub fn at(celsius: f64) -> Frost {
        Frost { snow: celsius < SNOWS, fresh: celsius - sooner(0.0, false) < SNOWS, salt: celsius - sooner(0.0, true) < SNOWS }
    }
}
