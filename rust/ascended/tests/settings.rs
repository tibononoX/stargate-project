//! The editor's settings and its day bar (the owner, 2026-12-22: "Add a settings menu to AE with an interface size slider"; "a draggable day
//! length timebar to shift the time live").
use ascended::editor::day::told;
use ascended::settings::{SIZES, Settings};

/// The interface's size is read again as it was written, brought within its bounds if it is not; one dragged to is taken only once the
/// mouse is let go.
#[test]
fn the_interface_s_size_is_kept_within_its_bounds() {
    let read = |v: serde_json::Value| Settings::read(Some(&v)).interface;
    assert_eq!(Settings::read(None).interface, 1.0, "Windows' own size at first");
    assert_eq!(read(serde_json::json!({ "interface": 1.25 })), 1.25);
    assert_eq!(read(serde_json::json!({ "interface": 9.0 })), SIZES[1]);
    assert_eq!(read(serde_json::json!({ "interface": 0.1 })), SIZES[0]);
    let mut s = Settings::read(Some(&serde_json::json!({ "interface": 1.5 })));
    assert_eq!(Settings::read(Some(&s.written())), s, "written, read again");
    assert!(!s.taken(false) && s.interface == 1.5, "nothing dragged, nothing taken");
}

/// The day bar tells an hour as the game's clock does.
#[test]
fn the_day_bar_tells_the_hour_as_the_clock_does() {
    assert_eq!(told(0.0), "00:00");
    assert_eq!(told(15.0), "15:00");
    assert_eq!(told(9.999), "09:59");
    assert_eq!(told(23.5), "23:30");
}

/// What a world's numbers that are not the Earth's do to its trees, each told once: the Earth's, nothing; heavier, stouter, and how high none
/// could grow; more carbon dioxide, so many times ours.
#[test]
fn a_world_s_numbers_say_what_they_did() {
    use ascended::families::said::{EARTH, said_of};
    let place = forms::place::TreePlace { warmth: [20.0, 12.0, 2.0, 12.0], rain: [0.8; 4], drying: 0.8, wind: 3.0, open: 0.3 };
    assert!(said_of(&EARTH, &place).is_empty(), "the Earth's numbers say nothing");
    let heavy = said_of(&forms::place::TreeWorld { gravity: 1.5, co2: 1680.0, ..EARTH }, &place);
    assert_eq!(heavy.len(), 2, "{heavy:?}");
    assert!(heavy[0].what == "Gravity 1.50 g" && heavy[0].did.contains("stouter") && heavy[0].did.contains("none could pass"), "{heavy:?}");
    assert_eq!(heavy[1].what, "Carbon dioxide 4.0 times ours");
}

/// Every year has its season's word, as the web's tree maker says it: where it is cold, the four seasons; warm and wet all year, none to speak
/// of; warm with a dry season, the rains and the dry season.
#[test]
fn every_year_has_its_season_s_word() {
    use forms::year::through;
    let year = |warmth: [f64; 4], rain: [f64; 4]| ascended::families::year::Year { warmth: through(&warmth), rain: through(&rain).map(|r| r.max(0.0)), leaves: Vec::new() };
    let mild = year([20.0, 12.0, 2.0, 12.0], [0.8; 4]);
    assert_eq!([0.0, 0.25, 0.5, 0.75].map(|p| mild.word(p)), ["Spring", "Summer", "Autumn", "Winter"]);
    assert_eq!(year([27.0, 27.0, 26.0, 27.0], [2.0; 4]).word(0.3), "No seasons to speak of");
    let monsoon = year([28.0, 27.0, 24.0, 27.0], [2.5, 1.0, 0.05, 1.0]);
    assert_eq!((monsoon.word(0.25), monsoon.word(0.75)), ("The rains", "The dry season"));
    assert!(mild.told(0.25).starts_with("Summer: 20 °C, rain 0.8 m a year"), "{}", mild.told(0.25));
}

/// The Weather menu's haze and fog: shown at first, kept as written (the owner, 2026-12-22: "a single "show haze/fog" option").
#[test]
fn the_haze_s_box_is_kept() {
    use ascended::settings::Settings;
    assert!(Settings::default().haze && Settings::read(None).haze, "shown at first");
    let mut s = Settings::default();
    s.haze = false;
    assert!(!Settings::read(Some(&s.written())).haze, "unticked, kept so");
}
