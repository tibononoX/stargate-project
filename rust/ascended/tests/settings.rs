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
