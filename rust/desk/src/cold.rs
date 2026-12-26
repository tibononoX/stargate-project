//! The cold as the land is drawn in it (nearWaterPaint.ts, glTrial.ts): how warm a place is now, whether its snow lies, whether its water is ice; for what is
//! heard there (`lay`).
use base::sums::smooth;
use world::worlds::Here;

pub use world::sky::seasons::{SNOWS, Year, snowed, warmth};

/// °C: water whose summer is under so much is ice all year.
const NEVER_THAWS: f64 = 0.5;
/// How much sooner shallow water freezes, and how deep it is no sooner, m (nearWaterPaint.ts `waterOver`); how much later the sea's salt water does.
const SOONER: f64 = 1.5;
const DEEP: f64 = 300.0;
const SALT: f64 = 2.2;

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
