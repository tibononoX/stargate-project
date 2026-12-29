//! The DHD's use key, and what pressing a part of it asks of the gate.
#![allow(clippy::unwrap_used)]
use forms::dhd::layout::{dhd_glyphs, dhd_keys};
use rules::gate::GateEvent;
use sim::dhd_use::{HOLD, Key, Near, Spot, UNUSED, Using, follows, pressed, used};

/// Its key held past a while, the hand is out over it, and the view turns a little after the mouse; let go, it is over, and nothing was tapped. Tapped, through his
/// eyes, it is one tap.
#[test]
fn its_key_held_is_not_its_key_tapped() {
    let (down, up) = (Key { pressed: false, down: true }, Key { pressed: false, down: false });
    let (near, eyes) = (Some(Near::Reach), true);
    let began = used(UNUSED, 1000.0, Key { pressed: true, down: true }, near, eyes);
    assert!(began.using == Using::No && !began.taps, "{began:?}");
    let still = used(began, 1000.0 + 0.5 * HOLD, down, near, eyes);
    assert!(still.using == Using::No && !follows(still, false), "{still:?}");
    let tapped = used(still, 1000.0 + 0.6 * HOLD, up, near, eyes);
    assert!(tapped.taps && tapped.using == Using::No, "{tapped:?}");
    let held = used(still, 1000.0 + HOLD, down, near, eyes);
    assert!(held.using == Using::Held && follows(held, false) && !follows(held, true), "{held:?}");
    let over = used(held, 1000.0 + 3.0 * HOLD, up, near, eyes);
    assert!(over.using == Using::No && !over.taps, "{over:?}");
}

/// A key asks for its own glyph, the dome to dial or to shut: a wormhole come from elsewhere only by who came through it; a key that is none, nothing.
#[test]
fn a_part_pressed_asks_its_own_thing_of_the_gate() {
    let keys = dhd_keys(&dhd_glyphs(41, None));
    assert_eq!(pressed(Spot::Key(4), &keys, 7, false), Some(GateEvent::PressGlyph { planet_id: 7, glyph: keys[4].glyph.id }));
    for came in [false, true] {
        assert_eq!(pressed(Spot::Dome, &keys, 7, came), Some(GateEvent::PressActivate { planet_id: 7, can_close_inbound: came }));
    }
    assert_eq!(pressed(Spot::Key(99), &keys, 7, false), None);
}
/// Where each part of it is pressed is that part, looked down on from over it: his finger goes to the key he looks at.
#[test]
fn a_key_is_pressed_where_it_is_looked_at() {
    use forms::dhd::told::{Spot, place_at};
    let (place, keys) = (place_at(0.3), forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(1, None)));
    for part in (0..keys.len()).map(Spot::Key).chain([Spot::Dome]) {
        let [x, y, z] = sim::dhd_use::pressed_at(part, &place, &keys).expect("a place of it");
        let eye = [x, y + 0.7, z + 0.2];
        let way = [0.0, -0.7, -0.2].map(|v: f64| v / (0.7f64 * 0.7 + 0.2 * 0.2).sqrt());
        assert_eq!(sim::dhd_use::part_on(eye, way, &place, &keys), Some(part));
    }
    assert_eq!(sim::dhd_use::pressed_at(Spot::Key(99), &place, &keys), None);
}
