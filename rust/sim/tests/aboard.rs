//! The jumper's own lamps, dimmed by the dark outside.
#![allow(clippy::unwrap_used)]

use forms::jumper::hull::make_jumper;
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::{ShipSolid, solid_of};
use sim::aboard::down;
use sim::ship::STANDS;

pub fn ship() -> ShipSolid {
    solid_of(&make_jumper(&SHAPE, 0), STANDS, down())
}

/// Its lamps as they are drawn, dimmed by the light outside as today's glTrial.ts `dimmed` has them: full by day, a few hundredths at night,
/// its cockpit's out at night once flown, its panels as low as `LAMPS_DIM.panels`; the light outside in lux from the land's light as an eye
/// open so is told it (the owner, 2026-12-22: "jumper light is overly bright").
#[test]
fn its_lamps_are_dimmed_by_the_dark_outside() {
    use sim::aboard::lamps::{LAMPS_DIM, lamps_dimmed, outside_lux, space_lit};
    // (A sun straight overhead giving 1 on a face turned to it and a sky of 0.1, for an eye where a cd/m² is a hundredth: 1.1 / 0.01 x pi lux.)
    let lux = outside_lux([1.0; 3], [0.1; 3], 1.0, 0.01);
    assert!((lux - 110.0 * core::f64::consts::PI).abs() < 1e-9, "{lux}");
    assert!((outside_lux([1.0; 3], [0.1; 3], -0.5, 0.01) - 10.0 * core::f64::consts::PI).abs() < 1e-9, "the sun down: the sky's alone");
    assert_eq!(outside_lux([1.0; 3], [0.1; 3], 1.0, 0.0), f64::INFINITY, "an eye not open yet: none known");
    // (Out of the air, the sun under the land's horizon but in sight: its light whole, so its cabin by day; behind the planet, night. Ticket 97.)
    let pi = core::f64::consts::PI;
    let (seen, hid) = (space_lit([1.0; 3], [1.0, 1.0], 100.0, [0.2; 3], [6e6, 6e6]), space_lit([1.0; 3], [1.0, 0.0], 100.0, [0.2; 3], [6e6, 6e6]));
    assert!((seen.direct[1] - 100.0 / pi).abs() < 1e-9 && (seen.ground[1] - 0.05).abs() < 1e-12, "{seen:?}");
    assert!(outside_lux(seen.direct, [0.0; 3], 1.0, 0.01) > LAMPS_DIM.full && outside_lux(hid.direct, [0.0; 3], 1.0, 0.01) == 0.0);
    let full = ([1.0, 1.0], Some([1.0, 1.0]));
    assert_eq!(lamps_dimmed(full.0, full.1, None, 50_000.0, 0.0), ([1.0, 1.0], [1.0, 1.0]), "by day, full");
    assert_eq!(lamps_dimmed(full.0, full.1, None, f64::INFINITY, 0.0), ([1.0, 1.0], [1.0, 1.0]), "the light outside not known: full");
    let (night, panels) = lamps_dimmed(full.0, full.1, None, 0.01, 0.0);
    assert!((night[0] - LAMPS_DIM.least).abs() < 1e-12 && (night[1] - LAMPS_DIM.least).abs() < 1e-12 && (panels[0] - LAMPS_DIM.least).abs() < 1e-12, "at night, its least: {night:?} {panels:?}");
    let (flown, panels) = lamps_dimmed(full.0, full.1, None, 0.01, 1.0);
    assert!(flown[0] < 1e-4 && (flown[1] - LAMPS_DIM.least).abs() < 1e-12 && (panels[0] - LAMPS_DIM.panels).abs() < 1e-9, "flown at night, its cockpit dark: {flown:?} {panels:?}");
    let (dialled, panels) = lamps_dimmed(full.0, None, Some([0.5, 0.0, 1.0]), 50_000.0, 0.0);
    assert!((dialled[0] - 0.25).abs() < 1e-12 && (panels[0] - 0.05).abs() < 1e-12, "its dimmers: the square of where they are, its panels never under 0.05: {dialled:?} {panels:?}");
}

/// By its windshield the eye opens for the dark of its cabin by the same little whatever its lamps, its panels and its mode are (the owner, 2026-12-28: "Jumper's
/// windshield or eye exposure seems to change depending on the HUD"); aft, by all of it; it closes for its lamps as much as it sees of them.
#[test]
fn the_eye_is_used_to_the_day_outside_at_its_windshield() {
    use forms::jumper::cabin::{bulkhead_at, floor};
    use forms::jumper::told::Parked;
    use sim::aboard::lamps::{CABIN, cabin_for};
    let p = Parked { at: [0.0; 3], turn: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    let seat = [-0.5, floor() + 1.2, bulkhead_at() + 0.8];
    for (power, panels, flown) in [(0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (1.0, 1.0, 0.0), (1.0, 1.0, 0.5), (1.0, 1.0, 1.0)] {
        let c = cabin_for(&p, [power; 2], seat, Some(panels), flown);
        assert!((c.opens - CABIN.flown).abs() < 1e-12 && c.day == CABIN.day[1], "{power} {panels} {flown}: {c:?}");
    }
    assert!((cabin_for(&p, [1.0; 2], seat, None, 0.0).share - 1.0).abs() < 1e-12, "parked, its lamps are all it closes for");
    assert!((cabin_for(&p, [1.0; 2], [0.0, floor() + 1.5, bulkhead_at() - 0.8], None, 1.0).opens - 1.0).abs() < 1e-12, "aft, its dark whole");
}
