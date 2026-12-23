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

/// The Weather menu stays open as its box is ticked and unticked, and closes on a click outside it (the owner, 2026-12-22: "Weather fog box tick
/// or untick shouldn't close the weather menu").
#[test]
fn the_weather_menu_stays_open_as_its_box_is_ticked() {
    use egui::{Event, PointerButton, Pos2, RawInput};
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut s = ascended::settings::Settings::default();
    // (A pass of a window 800 by 600, with these events; gives the menu's button and its box, as drawn.)
    let mut pass = |events: Vec<Event>| {
        let raw = RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))), events, ..Default::default() };
        let mut drawn = None;
        ctx.run_ui(raw, |ui| drawn = Some(s.weather_menu(ui))).textures_delta.clear();
        let (button, ticked) = drawn.expect("drawn in its pass");
        (button.rect, ticked.map(|t| t.rect), s.haze)
    };
    let click = |at: Pos2| {
        let down = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        [vec![Event::PointerMoved(at), down(true)], vec![down(false)], Vec::new()]
    };
    let (button, open, _) = pass(Vec::new());
    assert!(open.is_none(), "closed at first");
    let mut last = None;
    for events in click(button.center()) {
        last = Some(pass(events));
    }
    let (_, open, haze) = last.expect("a pass run");
    let the_box = open.expect("opened by its button");
    assert!(haze);
    for (k, ticked) in [false, true].into_iter().enumerate() {
        for events in click(the_box.left_center() + egui::vec2(6.0, 0.0)) {
            last = Some(pass(events));
        }
        let (_, open, haze) = last.expect("a pass run");
        assert_eq!(haze, ticked, "click {k} ticks or unticks it");
        assert!(open.is_some(), "still open after click {k}");
    }
    for events in click(Pos2::new(700.0, 500.0)) {
        last = Some(pass(events));
    }
    assert!(last.expect("a pass run").1.is_none(), "closed by a click outside it");
}

/// Every menu of the editor is kept open by a click in it (`settings::menu`, or a right button's menu told `settings::KEPT`): none of egui's own
/// menus, which a tick closes (the owner, 2026-12-22: "should apply to all menus, ticking a box inside of them shouldnt close it").
#[test]
fn every_menu_stays_open_as_it_is_used() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src];
    let mut own = Vec::new();
    while let Some(p) = files.pop() {
        if p.is_dir() {
            files.extend(std::fs::read_dir(&p).expect("its folder").map(|e| e.expect("an entry").path()));
        } else if p.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&p).expect("its text");
            for l in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
                let egui_s = [".menu_button(", ".context_menu(", "MenuBar::new(", "menu::bar("].iter().any(|m| l.contains(m));
                let bare = l.contains("Popup::context_menu(") && !l.contains("close_behavior(crate::settings::KEPT)");
                if egui_s || bare {
                    own.push(format!("{}: {}", p.display(), l.trim()));
                }
            }
        }
    }
    assert!(own.is_empty(), "menus a tick closes:\n{}", own.join("\n"));
}
