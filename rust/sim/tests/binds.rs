//! The controls read against today's (`bindsRead.jsonl`, `tools/today/answers/binds.ts`): 2400 beats of keys, a mouse as a stick, a standard
//! controller, a lever and a stick of their own, by the same seeded chance; each beat what flight is asked, the throttle's setting, the buttons
//! held, what who walks is asked. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::stream::Stream;
use sim::binds::{AxisBind, Binds, DEAD, Feet, Key, Now, Pad, Source, TUNING, Throttle, Tuning, flight_of, held_of, recentred, stick_moved};
use sim::foot::Pace;

const KEYS: [&str; 15] = ["KeyW", "KeyS", "KeyA", "KeyD", "Space", "KeyC", "KeyQ", "KeyE", "ShiftLeft", "ShiftRight", "KeyU", "KeyX", "KeyT", "KeyK", "KeyY"];

#[test]
fn the_controls_are_read_as_today() {
    let Some(all) = today::lines("bindsRead.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut b = Binds::default();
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
            pads.push(Pad { id: "Pad", standard: true, axes: &axes, buttons: &buttons });
        }
        pads.push(Pad { id: "Lever", standard: false, axes: &lever_axes, buttons: &[] });
        if beat < 2000 {
            pads.push(Pad { id: "Stick", standard: false, axes: &stick, buttons: &[] });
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
        let held: Vec<bool> = b.buttons.iter().map(|p| held_of(p, &now)).collect();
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
