//! The controls read against today's (`bindsRead.jsonl`, `tools/today/answers/binds.ts`): 2400 beats of keys, a mouse as a stick, a standard
//! controller, a lever and a stick of their own, by the same seeded chance; each beat what flight is asked, the throttle's setting, the buttons
//! held, what who walks is asked. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::stream::Stream;
use sim::binds::{AxisBind, Binds, DEAD, Feet, Key, Now, Pad, Press, Source, TUNING, Throttle, Tuning, NOTCH, flight_of, held_of, recentred, stick_moved};
use sim::foot::Pace;

const KEYS: [&str; 15] = ["KeyW", "KeyS", "KeyA", "KeyD", "Space", "KeyC", "KeyQ", "KeyE", "ShiftLeft", "ShiftRight", "KeyU", "KeyX", "KeyT", "KeyK", "KeyY"];

#[test]
fn the_controls_are_read_as_today() {
    let Some(all) = today::lines("bindsRead.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut b = Binds::default();
    // (A standard controller is laid out otherwise in today's: each of its sticks, its triggers and its bumpers by where today's has it; its right stick clicked, nothing in the seat.)
    let ours: Vec<AxisBind> = b.axes.iter_mut().map(|a| a.remove(1)).collect();
    for (way, from) in [4, 5, 0, 3, 2, 1].into_iter().enumerate() {
        b.axes[way].push(ours[from].clone());
    }
    b.buttons[sim::binds::LOOK].truncate(1);
    b.buttons[sim::binds::RAMP].truncate(1);
    b.buttons[sim::binds::ENGINE][1] = Press::Button(None, 3);
    b.buttons[sim::binds::LEAVE][1] = Press::Button(None, 1);
    let own = |name: &str, index: usize, tune: Tuning| AxisBind::Axis(Source::Axis(Some(Arc::from(name)), index), tune);
    b.axes[0].push(own("Lever", 2, Tuning { dead: DEAD[0], full: true, ..TUNING }));
    b.axes[3].push(own("Stick", 0, Tuning { dead: 0.05, curve: 0.4, sat_x: 0.8, sat_y: 0.9, ..TUNING }));
    b.axes[5].push(own("Stick", 1, Tuning { dead: DEAD[0], curve: -0.5, invert: true, ..TUNING }));
    let mut random = Stream::new(21, 4);
    let dt = 1.0 / 120.0;
    let (mut keys, mut mouse, mut axes, mut buttons, mut lever, mut stick) = (Vec::new(), [0.0; 2], [0.0; 4], [(false, 0.0); 16], 0.0, [0.0; 2]);
    let (mut ramps, mut throttle, mut feet) = ([0.0; 6], Throttle::default(), Feet::default());
    let (mut worst, mut wrong) = (0f64, Vec::new());
    for (beat, line) in all.iter().enumerate().take(2400) {
        if beat % 30 == 0 {
            keys = KEYS.iter().filter(|_| random.share() < 0.25).map(|k| Key::of(k)).collect();
        }
        if beat % 20 == 0 {
            axes = [0; 4].map(|_| if random.share() < 0.3 { 0.0 } else { random.share() * 2.0 - 1.0 });
            for (i, button) in buttons.iter_mut().enumerate() {
                let pressed = random.share() < 0.1;
                let value = match (pressed, i == 6 || i == 7) {
                    (true, true) => random.share(),
                    (true, false) => 1.0,
                    _ => 0.0,
                };
                *button = (pressed, value);
            }
            stick = [random.share() * 2.0 - 1.0, random.share() * 2.0 - 1.0];
        }
        if beat % 50 == 0 {
            lever = random.share() * 2.0 - 1.0;
        }
        let by = [random.share() * 40.0 - 20.0, random.share() * 40.0 - 20.0];
        mouse = recentred(stick_moved(mouse, by, b.mouse), dt, if beat < 1600 { b.recenter } else { 0.0 });
        let lever_axes = [0.0, 0.0, lever];
        let mut pads = Vec::new();
        if beat > 300 {
            pads.push(Pad { id: "Pad", standard: true, axes: &axes, seen: &[], buttons: &buttons });
        }
        pads.push(Pad { id: "Lever", standard: false, axes: &lever_axes, seen: &[], buttons: &[] });
        if beat < 2000 {
            pads.push(Pad { id: "Stick", standard: false, axes: &stick, seen: &[], buttons: &[] });
        }
        let now = Now { keys: &keys, mouse, pads: &pads };
        let asks = flight_of(&b, &now, &mut ramps, dt, beat > 1200);
        throttle.on(&b, &now, dt);
        if beat % 240 == 0 {
            feet.walking = true;
        }
        let foot = feet.read(&now, &b.foot, beat % 400 < 300);
        let reals = |k: &str| line[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        let mut off = (line["set"].as_f64().unwrap() - throttle.set).abs();
        for (today, ours) in [(reals("asks"), asks.to_vec()), (reals("foot"), vec![foot.x, foot.z]), (reals("mouse"), mouse.to_vec())] {
            off = today.iter().zip(&ours).map(|(a, b)| (a - b).abs()).fold(off, f64::max);
        }
        let held: Vec<bool> = b.buttons[..sim::binds::DISPLAYS].iter().map(|p| held_of(p, &now)).collect();
        let pace = ["walk", "run", "sprint"][[Pace::Walk, Pace::Run, Pace::Sprint].iter().position(|p| *p == foot.pace).unwrap()];
        let same = line["held"].as_array().unwrap().iter().map(|v| v.as_bool().unwrap()).eq(held.iter().copied()) && line["pace"] == pace && line["jump"] == foot.jump && line["crouch"] == foot.crouch;
        worst = worst.max(off);
        if (off > 0.0 || !same) && wrong.len() < 4 {
            wrong.push(format!("beat {beat}: {off:e} off; asks {asks:?}, set {}, held {held:?}, foot {foot:?}, mouse {mouse:?}\n   today {line}", throttle.set));
        }
    }
    println!("2400 beats read: {worst:e} off at the most");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// His walk key tapped, he walks; tapped again, he runs; held while another key that is not his is pressed, nothing changes; asked to sprint
/// somewhere, he no longer walks.
#[test]
fn a_tap_of_the_walk_key_toggles_walking() {
    let k = Binds::default().foot;
    let mut feet = Feet::default();
    let mut read = |keys: &[&str]| {
        let keys: Vec<Key> = keys.iter().map(|c| Key::of(c)).collect();
        feet.read(&Now { keys: &keys, mouse: [0.0; 2], pads: &[] }, &k, true).pace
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
    let pads = [Pad { id: "Pad", standard: true, axes: &axes, seen: &[], buttons: &[] }, Pad { id: "Stick", standard: false, axes: &[0.0, 0.0, 1.0, 1.0], seen: &[], buttons: &[] }];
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
        t.on(&own, &Now { keys: &[], mouse: [0.0; 2], pads: &[Pad { id: "Lever", standard: false, axes: &axes, seen: &[true], buttons: &[] }] }, 1.0 / 120.0);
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
            let pads = [Pad { id: "Lever", standard: false, axes, seen, buttons: &[] }];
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
