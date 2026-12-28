//! The controls as they are read: a key, a stick, a lever, each by what it is bound to.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use sim::binds::{AxisBind, Binds, DEAD, Feet, Key, Now, Pad, Source, TUNING, Throttle, Tuning, NOTCH, flight_of, held_of};
use sim::foot::Pace;

/// His walk key tapped, he walks; tapped again, he runs; held while another key that is not his is pressed, nothing changes; asked to sprint
/// somewhere, he no longer walks.
#[test]
fn a_tap_of_the_walk_key_toggles_walking() {
    let k = Binds::default().foot;
    let mut feet = Feet::default();
    let mut read = |keys: &[&str]| {
        let keys: Vec<Key> = keys.iter().map(|c| Key::of(c)).collect();
        feet.read(&Now { keys: &keys, mouse: [0.0; 2], pads: &[] }, &k, true, 0.18).pace
    };
    assert_eq!(read(&["KeyW"]), Pace::Run);
    read(&["KeyW", "AltLeft"]);
    assert_eq!(read(&["KeyW"]), Pace::Walk, "tapped: he walks");
    read(&["AltLeft"]);
    assert_eq!(read(&["KeyW"]), Pace::Run, "tapped again: he runs");
    read(&["AltLeft"]);
    read(&["AltLeft", "Tab"]);
    assert_eq!(read(&["KeyW"]), Pace::Run, "held with another key: a shortcut, not a tap");
    read(&["AltLeft"]);
    assert_eq!(read(&["KeyW"]), Pace::Walk);
    assert_eq!(read(&["KeyW", "ShiftLeft"]), Pace::Sprint, "asked to sprint: no longer walking");
    assert_eq!(read(&["KeyW"]), Pace::Run);
}

/// A controller's left stick on foot does nothing within the dead zone it is given, goes from none at its edge, and gives all pushed right over.
#[test]
fn the_left_stick_has_the_dead_zone_it_is_given() {
    let goes = |tilt: f64, dead: f64| {
        let pads = [Pad { id: "Pad", standard: true, axes: &[0.0, tilt, 0.0, 0.0], seen: &[], pushed: &[], buttons: &[] }];
        Feet::default().read(&Now { keys: &[], mouse: [0.0; 2], pads: &pads }, &Binds::default().foot, true, dead).z
    };
    for dead in [0.0, 0.05, 0.18, 0.4] {
        assert!(goes(dead, dead) == 0.0 && (0.0..0.02).contains(&goes(dead + 0.01, dead)) && goes(1.0, dead) == 1.0, "{dead}");
    }
    assert!(goes(0.1, 0.05) > 0.0 && goes(0.1, 0.18) == 0.0);
    assert_eq!(sim::binds::Looks::default().dead_walk, 0.18);
}

/// Looking round as today's `hand.ts` asks it: a standard controller's right stick through its dead zone and its curve (left and up +), the arrows
/// before it; another controller's stick not; the left stick's tilt along its curve, the keys' way as it is.
#[test]
fn looking_round_is_asked_as_today() {
    use sim::binds::{Looks, look_of, stick_ask, walk_curved};
    let l = Looks::default();
    assert_eq!((l.turn, l.turn_up, l.soft, l.curve_x, l.curve_y, l.curve_walk, l.dead, l.invert), (95.0, 57.0, 0.1, 2.0, 1.8, 1.4, 0.2, false));
    // (padAsks(-0.6 across, curve 2, dead 0.2): ((0.6 - 0.2) / 0.75)^2, to the left.)
    assert!((stick_ask(-0.6, 2.0, 0.2) - (0.4f64 / 0.75).powi(2)).abs() < 1e-12);
    assert_eq!(stick_ask(0.15, 2.0, 0.2), 0.0);
    assert_eq!(stick_ask(1.0, 1.8, 0.2), -1.0);
    let axes = [0.0, 0.0, -0.6, 0.98];
    let pads = [Pad { id: "Pad", standard: true, axes: &axes, seen: &[], pushed: &[], buttons: &[] }, Pad { id: "Stick", standard: false, axes: &[0.0, 0.0, 1.0, 1.0], seen: &[], pushed: &[], buttons: &[] }];
    let now = Now { keys: &[], mouse: [0.0; 2], pads: &pads };
    let [turn, way] = look_of(&now, &l);
    assert!((turn - (0.4f64 / 0.75).powi(2)).abs() < 1e-12 && way == -1.0, "{turn} {way}");
    let keys = [Key::of("ArrowRight"), Key::of("ArrowUp")];
    assert_eq!(look_of(&Now { keys: &keys, ..now }, &l), [-1.0, 1.0]);
    let half = walk_curved([0.0, -0.5], 1.4);
    assert!((half[1] + 0.5f64.powf(1.4)).abs() < 1e-12 && half[0] == 0.0);
    assert_eq!(walk_curved([0.6, -0.8], 1.4), [0.6, -0.8]);
}

/// Its keys stop at the notch until pressed again, whichever way they push; past it they go on; a device's lever goes through it.
#[test]
fn its_keys_stop_at_the_notch_until_pressed_again() {
    let b = Binds::default();
    let mut t = Throttle::notched();
    let push = |t: &mut Throttle, key: &str, s: f64| {
        let keys = [Key::of(key)];
        for _ in 0..(s * 120.0) as usize {
            t.on(&b, &Now { keys: if key.is_empty() { &[] } else { &keys }, mouse: [0.0; 2], pads: &[] }, 1.0 / 120.0);
        }
        t.set
    };
    assert_eq!(push(&mut t, "KeyW", 5.0), NOTCH, "held on, it stays there");
    push(&mut t, "", 0.1);
    assert_eq!(push(&mut t, "KeyW", 5.0), 1.0, "pressed again, all of it");
    assert_eq!(push(&mut t, "KeyS", 5.0), NOTCH, "down, the same");
    assert!(push(&mut t, "KeyW", 0.2) > NOTCH, "turned back from there at once");
    push(&mut t, "", 0.1);
    push(&mut t, "KeyS", 0.5);
    push(&mut t, "", 0.1);
    assert_eq!(push(&mut t, "KeyS", 5.0), 0.0);
    let mut own = Binds::default();
    own.axes[0].push(AxisBind::Axis(Source::Axis(Some(Arc::from("Lever")), 0), Tuning { dead: DEAD[0], full: true, ..TUNING }));
    for (lever, least, most) in [(0.3, 0.55, 0.74), (0.95, 0.9, 1.0)] {
        let axes = [lever];
        t.on(&own, &Now { keys: &[], mouse: [0.0; 2], pads: &[Pad { id: "Lever", standard: false, axes: &axes, seen: &[true], pushed: &[], buttons: &[] }] }, 1.0 / 120.0);
        assert!((least..=most).contains(&t.set), "{lever}: {}", t.set);
    }
}

/// (The owner, 2026-12-24: "if I don't touch my virpil and get into the jumper, it'll have its throttle set at 50% until I move it a little (then it jumps to
/// real value), we need to prevent that".) A lever not heard from yet asks nothing, in flight or in hover; heard, it is where it stands, at once.
#[test]
fn a_lever_not_heard_from_asks_nothing() {
    let mut b = Binds::default();
    let lever = |full: bool| AxisBind::Axis(Source::Axis(Some(Arc::from("Lever")), 2), Tuning { dead: DEAD[0], full, ..TUNING });
    for full in [true, false] {
        b.axes[0] = vec![lever(full)];
        let mut throttle = Throttle::default();
        let mut beat = |axes: &[f64], seen: &[bool]| {
            let pads = [Pad { id: "Lever", standard: false, axes, seen, pushed: &[], buttons: &[] }];
            let now = Now { keys: &[], mouse: [0.0; 2], pads: &pads };
            throttle.on(&b, &now, 1.0 / 60.0);
            (throttle.set, flight_of(&b, &now, &mut [0.0; 6], 1.0 / 60.0, false)[0])
        };
        for _ in 0..120 {
            assert_eq!(beat(&[0.0; 3], &[true, true, false]), (0.0, 0.0), "not heard from: the throttle stays as it was");
        }
        // (Unplugged, or its axes not known at all: the same.)
        assert_eq!(beat(&[], &[]), (0.0, 0.0));
        let (set, asked) = beat(&[0.0, 0.0, 0.5], &[true, true, true]);
        assert!((set - 0.75).abs() < 0.02, "heard: where it stands, {set}");
        assert!((asked - if full { 0.75 } else { 0.5 }).abs() < 0.02, "{asked}");
        assert_eq!(beat(&[0.0; 3], &[true, true, false]).0, set, "let go of, it stays where it was left");
    }
}

/// The keys and the standard controller as they are until the player changes them: each flies the jumper its own way and no other; each action's key and button
/// answer it.
#[test]
fn the_controls_one_begins_with_fly_it() {
    use sim::binds::{DISPLAYS, ENGINE, LEAVE, LIGHTS, MODE, RAMP};
    let b = Binds::default();
    // (Held long enough to ask for all of it.)
    let asks = |now: &Now| (0..60).fold(([0.0; 6], [0.0; 6]), |(mut ramps, _), _| {
        let asks = flight_of(&b, now, &mut ramps, 1.0 / 60.0, false);
        (ramps, asks)
    }).1;
    let alone = |what: &str, way: usize, sign: f64, asks: [f64; 6]| {
        let others = asks.iter().enumerate().all(|(k, v)| k == way || *v == 0.0);
        assert!(asks[way] * sign > 0.9 && others, "{what}: {asks:?}");
    };
    // (Forward, right, up, turn right, nose up, roll right: their places among what flight is asked.)
    for (code, way, sign) in [("KeyW", 0, 1.0), ("KeyS", 0, -1.0), ("KeyD", 1, 1.0), ("KeyA", 1, -1.0), ("Space", 2, 1.0), ("KeyC", 2, -1.0), ("KeyE", 5, 1.0), ("KeyQ", 5, -1.0)] {
        alone(code, way, sign, asks(&Now { keys: &[Key::of(code)], mouse: [0.0; 2], pads: &[] }));
    }
    let pad = |axes: [f64; 4], pressed: Option<usize>| {
        let buttons: [(bool, f64); 16] = std::array::from_fn(|k| if pressed == Some(k) { (true, 1.0) } else { (false, 0.0) });
        asks(&Now { keys: &[], mouse: [0.0; 2], pads: &[Pad { id: "Pad", standard: true, axes: &axes, seen: &[], pushed: &[], buttons: &buttons }] })
    };
    for (button, way, sign) in [(7, 0, 1.0), (6, 0, -1.0), (5, 1, 1.0), (4, 1, -1.0)] {
        alone(&format!("button {button}"), way, sign, pad([0.0; 4], Some(button)));
    }
    // (Each pushed right or pulled back: back, its nose goes up, as a plane's.)
    for (stick, way, sign) in [(0, 5, 1.0), (1, 4, 1.0), (2, 3, 1.0), (3, 2, -1.0)] {
        alone(&format!("stick {stick}"), way, sign, pad(std::array::from_fn(|k| f64::from(u8::from(k == stick))), None));
    }
    for (code, action) in [("KeyU", ENGINE), ("KeyX", MODE), ("KeyT", LIGHTS), ("KeyK", RAMP), ("KeyY", LEAVE), ("KeyH", DISPLAYS)] {
        for (key, held) in [(code, true), ("KeyW", false)] {
            assert_eq!(held_of(&b.buttons[action], &Now { keys: &[Key::of(key)], mouse: [0.0; 2], pads: &[] }), held, "{key} for {code}'s");
        }
    }
}
/// An axis bound as a button is pressed from half its way on, all or nothing, and let go only from four tenths back: held about half way it does not flicker;
/// a lever's way is counted from the end it rests at, and one not heard from is not pressed.
#[test]
fn an_axis_is_pressed_from_half_its_way() {
    use sim::binds::{Press, Pushed, Way};
    let binds = |way| [Press::Axis(Some("Stick".into()), 0, way)];
    let mut kept = Pushed::default();
    let mut on = |v: f64, seen: bool, way: Way| {
        kept.step(&[v], &[seen], |_, _| ());
        let pads = [Pad { id: "Stick", standard: false, axes: &[v], seen: &[seen], pushed: &kept.0, buttons: &[] }];
        held_of(&binds(way), &Now { keys: &[], mouse: [0.0; 2], pads: &pads })
    };
    let went = [0.0, 0.45, 0.51, 0.46, 0.51, 0.41, 0.39, 0.45].map(|v| on(v, true, Way::Up));
    assert_eq!(went, [false, false, true, true, true, true, false, false]);
    assert!(!on(-0.9, true, Way::Up) && on(-0.9, true, Way::Down) && !on(0.0, true, Way::Down));
    assert!(!on(-1.0, true, Way::FromLow) && !on(-0.1, true, Way::FromLow) && on(0.05, true, Way::FromLow) && on(-0.1, true, Way::FromLow));
    assert!(!on(1.0, true, Way::FromHigh) && on(-0.2, true, Way::FromHigh));
    assert!(!on(0.0, false, Way::FromLow), "not heard from");
}
/// The axes bound to turn the view (the owner, 2026-12-28), a stick's and a pair of keys: the strongest wins, tuned as any. What flies the ship too turns it only
/// in free view, and flies no more then; what a display has now is that one's; what looks round by itself is not counted twice; none is bound at first.
#[test]
fn the_view_has_axes_of_its_own() {
    use sim::binds::{Press, VIEW, flight_past, view_of};
    let mut b = Binds::default();
    assert!(b.axes[VIEW..].iter().all(Vec::is_empty));
    let own = |i: usize| Source::Axis(Some("Stick".into()), i);
    let exact = Tuning { dead: 0.0, ..TUNING };
    let key = |c: &str| Some(Press::Key(Key::of(c)));
    b.axes[VIEW] = vec![AxisBind::Axis(own(3), exact), AxisBind::Keys(key("KeyN"), key("KeyM")), AxisBind::Axis(Source::Axis(None, 2), exact), AxisBind::Keys(key("ArrowLeft"), key("ArrowRight"))];
    b.axes[VIEW + 1] = vec![AxisBind::Axis(own(1), exact), AxisBind::Axis(Source::MouseY, exact)];
    b.axes[4].push(AxisBind::Axis(own(1), exact));
    let (stick, pad) = ([0.0, 0.5, 0.0, 0.001], [0.0, 0.0, 0.9, 0.0]);
    let pads = [Pad { id: "Stick", standard: false, axes: &stick, seen: &[], pushed: &[], buttons: &[] }, Pad { id: "Pad", standard: true, axes: &pad, seen: &[], pushed: &[], buttons: &[] }];
    let now = |keys| Now { keys, mouse: [0.0, 1.0], pads: &pads[..1] };
    assert_eq!(view_of(&b, &[], &now(&[]), true), [0.001, 0.0], "the least push of it, with no dead zone; what flies it flies it");
    assert_eq!(view_of(&b, &[], &now(&[]), false), [0.001, 0.5], "in free view, the view's too");
    let flown = |looking| flight_past(&b, (&[], looking), &Now { mouse: [0.0; 2], ..now(&[]) }, &mut [0.0; 6], 0.01, false)[4];
    assert_eq!([flown(false), flown(true)], [0.5, 0.0]);
    let keys = [Key::of("KeyN"), Key::of("ArrowRight")];
    assert_eq!(view_of(&b, &[], &now(&keys[..1]), true)[0], -1.0);
    assert_eq!(view_of(&b, &[&[vec![Press::Key(keys[0])]]], &now(&keys[..1]), true)[0], 0.001, "a display's key");
    assert_eq!([true, false].map(|flying| view_of(&b, &[], &now(&keys[1..]), flying)[0]), [1.0, 0.001], "the arrows look round by themselves");
    b.axes[3].clear();
    let both = Now { pads: &pads, ..now(&[]) };
    assert_eq!([true, false].map(|flying| view_of(&b, &[], &both, flying)[0]), [0.9, 0.001], "the right stick, once it flies nothing; looking round, it does by itself");
}
