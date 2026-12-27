pub mod afar;
pub mod aloud;
pub mod skyward;
pub mod arriving;
pub mod bringing;
pub mod beats;
pub mod bench;
pub mod between;
pub mod evenly;
pub mod stops;
pub mod canopy;
pub mod blossom;
pub mod boarding;
pub mod card;
pub mod booked;
pub mod caught;
pub mod chased;
pub mod clocked;
pub mod clouded;
pub mod clouded_balls;
pub mod cold;
pub mod controls;
pub mod crossing;
pub mod crowns;
pub mod files;
pub mod ending;
pub mod flown;
pub mod fly;
pub mod aboarding;
pub mod afield;
pub mod spread;
pub mod creepers;
pub mod crests;
pub mod ahead;
pub mod beside;
pub mod far_land;
pub mod footfalls;
pub mod forest;
pub mod groups;
pub mod heard;
pub mod taped;
pub mod hinted;
pub(crate) mod in_step;
pub mod kept;
pub mod lips;
pub mod live;
pub mod bent;
pub mod lain;
pub mod lay;
pub mod berths;
pub mod laying;
pub mod lying;
pub mod dhded;
pub mod dhd_hand;
pub mod dialled;
pub mod dialling;
pub mod displays;
#[cfg(feature = "driven")]
pub mod driven;
#[cfg(feature = "driven")]
pub mod ear;
pub(crate) mod gate_ahead;
pub mod gated;
pub mod glowing;
pub mod horizoned;
pub mod hud;
pub mod hud_edge;
pub mod hud_flight;
pub mod hud_lens;
pub mod hud_modes;
pub mod hud_outside;
pub mod hud_painter;
pub mod hud_holo;
pub mod hud_in_orbit;
pub mod hud_ladder;
pub mod hud_land;
pub mod hud_dock;
pub mod hud_names;
pub mod hud_options;
pub mod hud_orbit;
pub mod hud_orbits;
pub mod hud_where;
pub mod hud_pictured;
pub mod hud_places;
pub mod hud_round;
pub mod hud_space;
pub mod hud_relief;
pub mod hud_sights;
pub mod hud_signs;
pub mod hud_solids;
pub mod hud_stands;
pub mod hud_words;
pub mod jumpered;
pub mod kawooshed;
pub mod meadowed;
pub mod memory;
pub mod loading;
pub mod made;
pub mod maps_ahead;
pub mod onland;
pub mod open;
pub mod opening;
mod opens;
pub mod packed;
pub mod pads;
pub mod played;
pub mod piloting;
pub mod personed;
pub mod pool;
pub mod pops;
pub mod posed;
pub mod reference;
pub mod remade;
pub mod dress;
pub mod quarry;
pub mod specked;
pub mod sped;
mod lava_light;
mod small_lamps;
pub mod stands;
pub mod stirring;
pub mod stones;
pub mod stood;
pub(crate) mod coming;
pub mod kept_clear;
pub mod sown;
pub mod switching;
pub mod telemetry;
pub mod reports;
pub mod resume;
pub mod saved;
pub mod round;
pub mod scales;
pub mod screened;
pub mod shaped;
pub mod shipped;
pub mod shot;
#[cfg(all(windows, feature = "watch"))]
pub mod shown;
/// A player's game, and a page, have no hidden run to show.
#[cfg(not(all(windows, feature = "watch")))]
pub mod shown {
    #[derive(Clone, Default)]
    pub struct Shown;
    pub fn begins(_: &crate::card::Card) {}
    pub fn anew(_: &crate::card::Card, _: &str) {}
    pub fn loads(_: &crate::card::Card, _: impl FnOnce() -> ui::loading::Opening) {}
    pub fn frame(_: &crate::card::Card, _: &draw::scene::Scene) {}
    pub fn stands(_: &crate::card::Card, _: &draw::scene::Scene) {}
    pub fn ends(_: &crate::card::Card) {}
}
pub mod sight;
pub mod start;
pub mod told;
pub mod torch;
mod tracked;
pub mod tripping;
pub mod tunnelled;
pub mod turfed;
pub mod underfoot;
pub mod views;
pub mod wading;
mod wading_water;
mod walked;
pub mod walking;
pub mod whereabouts;
pub mod watched;
pub mod spot;
pub mod built;
pub mod tour;
#[cfg(feature = "watch")]
pub mod tries;
#[cfg(feature = "watch")]
pub mod watch;
mod weathered;
pub mod weigh;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod window;
