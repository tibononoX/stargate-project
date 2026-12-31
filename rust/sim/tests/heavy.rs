//! The Tel'tak flown by the jumper's rules, heavier and slower: it stands by the gate and rises, comes to its speeds later, stands still in flight mode, turns less, stops farther, is held off the land and by what is hard.
#![allow(clippy::unwrap_used)]
use sim::craft::{ALL, Craft};
use sim::ship::{Ask, Body, V3, World, flown, matrix_of};
use sim::struck::{Hard, grounded, struck};

const DT: f64 = 1.0 / 120.0;
fn along(v: V3) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}
/// How much its up leans, degrees.
fn leans(b: &Body) -> f64 {
    matrix_of(b.q)[4].clamp(-1.0, 1.0).acos().to_degrees()
}
/// Beats of it, asked so, over such ground.
fn beats(mut b: Body, ask: Ask, world: &World, n: usize) -> Body {
    for _ in 0..n {
        b = flown(&b, &ask, world, DT, b.flight());
    }
    b
}
/// High up in flight mode, its pods out, still.
fn aloft(craft: Craft, speed: f64) -> Body {
    let b = Body { v: [0.0, 0.0, speed], asleep: false, touching: false, drive: 1.0, ..Body::parked_as(craft, [0.0, 2000.0, 0.0], 0.0) };
    let mut b = b.running(true).flight_mode(true);
    b.pods.at = 1.0;
    b
}
/// Woken on level ground and on a slope, it stands as it stood: it neither tips nor slides, its engine off or on; asked up, it goes up leaning no more; let down, it stands again.
#[test]
fn it_stands_rises_and_lands() {
    for lean in [0.0, 0.03, 0.08] {
        let ground = |_: f64, z: f64| lean * z;
        let world = World::plain(9.81, &ground);
        let by = Body::by_gate(Craft::Teltak, &mut |x, z| ground(x, z));
        // (Its feet are wider apart one way than the other: it leans up to a third more than the slope does.)
        let most = 1.0 + 80.0 * lean;
        // (On a slope, on the highest ground under it: that is up to 0.6 m past its last foot.)
        assert!(by.height_over(&ground).abs() < 0.01 + 0.6 * lean, "its foot by the gate: {}", by.height_over(&ground));
        let b = beats(Body { asleep: false, ..by }, Ask::default(), &world, 1200);
        println!("on {lean}: leaning {:.2} degrees, gone {:.3} m", leans(&b), (b.at[0] - by.at[0]).hypot(b.at[2] - by.at[2]));
        assert!(leans(&b) < most && b.touching && (b.at[0] - by.at[0]).hypot(b.at[2] - by.at[2]) < 0.5);
        let up = beats(b.running(true), Ask { lift: 1.0, ..Ask::default() }, &world, 960);
        println!("  risen {:.1} m, leaning {:.2}", up.height_over(&ground), leans(&up));
        // (It rises as it stood, leaning as its slope does: what levels it is the pilot's hands off, `drive::level_at`.)
        assert!(up.height_over(&ground) > 5.0 && leans(&up) < most);
        let down = beats(up, Ask { lift: -1.0, ..Ask::default() }, &world, 4800);
        let off = beats(down.running(false), Ask::default(), &world, 600);
        assert!(off.touching && along(off.v) < 0.05 && leans(&off) < most, "{lean}: {} up, {} m/s, {} degrees", off.height_over(&ground), along(off.v), leans(&off));
    }
}
/// Landed with its engine on, it rests: ground that comes in finer under its tail does not throw it up (ticket 261); asked up, it goes.
#[test]
fn it_rests_with_its_engine_on() {
    let ground = |_: f64, _: f64| 0.0;
    let finer = |_: f64, z: f64| if z < 0.0 { 0.35 } else { 0.0 };
    for craft in ALL {
        let world = World::plain(9.81, &ground);
        let up = beats(Body::by_gate(craft, &mut |_, _| 0.0).running(true), Ask { lift: 1.0, ..Ask::default() }, &world, 600);
        let down = beats(up, Ask { lift: -1.0, ..Ask::default() }, &world, 4800);
        let b = beats(down, Ask::default(), &world, 240);
        assert!(up.at[1] > b.at[1] + 2.0 && b.on && b.touching && b.asleep, "{craft:?}: {b:?}");
        let there = World::plain(9.81, &finer);
        let [awake, rests] = [Body { asleep: false, ..b }, b].map(|b| beats(b, Ask::default(), &there, 600));
        println!("{craft:?}: awake, thrown {:.2} m up, leaning {:.0} degrees; at rest {:.2}", awake.at[1] - b.at[1], leans(&awake), rests.at[1] - b.at[1]);
        assert!(rests.at == b.at && rests.q == b.q);
        // (The fine ground gone from under it for one beat, the whole map's told in its stead, metres higher on one side: awake, it was put up there, and stayed as it was left.)
        let coarse = |_: f64, z: f64| if z < 0.0 { 2.6 } else { 0.0 };
        let [awake, rests] = [Body { asleep: false, ..b }, b].map(|b| {
            let b = grounded(&beats(b, Ask::default(), &World::plain(9.81, &coarse), 1), &coarse).0;
            beats(b, Ask::default(), &world, 1200)
        });
        println!("  the ground gone for a beat: awake, left {:.2} m up, leaning {:.0} degrees; at rest {:.2}", awake.at[1] - b.at[1], leans(&awake), rests.at[1] - b.at[1]);
        assert!(rests.at == b.at && rests.q == b.q);
        assert!(beats(rests, Ask { lift: 1.0, ..Ask::default() }, &world, 600).at[1] > b.at[1] + 2.0, "{craft:?} asked up");
    }
}
/// Four fifths of the jumper's speed in the end, come to far later; half its turning; its path trails longer; its drift undone later.
#[test]
fn it_is_heavier_than_the_jumper() {
    let ground = |_: f64, _: f64| 0.0;
    let world = World::plain(9.81, &ground);
    let full = Ask { throttle: 1.0, ..Ask::default() };
    let [jumper, teltak] = ALL.map(|c| {
        let b = aloft(c, 0.0);
        let (one, top) = (beats(b, full, &world, 240), beats(b, full, &world, 14_400));
        let turns = beats(aloft(c, 60.0), Ask { yaw: 1.0, throttle: 0.1, ..Ask::default() }, &world, 600);
        let rolls = beats(aloft(c, 60.0), Ask { roll: 1.0, throttle: 0.1, ..Ask::default() }, &world, 30);
        println!(
            "{}: {:.0} m/s after 2 s, {:.0} at last; turns {:.1} degrees/s, rolls {:.1} after a quarter second",
            c.spec().name,
            along(one.v),
            along(top.v),
            along(turns.w).to_degrees(),
            along(rolls.w).to_degrees()
        );
        [along(one.v), along(top.v), along(turns.w), along(rolls.w)]
    });
    assert!(teltak[0] < 0.5 * jumper[0] && (0.75..0.85).contains(&(teltak[1] / jumper[1])), "{jumper:?} {teltak:?}");
    assert!((0.3..0.75).contains(&(teltak[2] / jumper[2])) && teltak[3] < 0.6 * jumper[3], "{jumper:?} {teltak:?}");
}
/// Its flight mode has no least speed: its throttle at nothing, it comes to a stand from its fastest and stays there at its height, its wings out, whichever way its nose points; the
/// jumper's goes on.
#[test]
fn it_stands_still_in_flight_mode() {
    let ground = |_: f64, _: f64| 0.0;
    let world = World::plain(9.81, &ground);
    for pitch in [0.0, 1.0] {
        let b = beats(aloft(Craft::Teltak, 400.0), Ask { pitch, ..Ask::default() }, &world, 240);
        let b = beats(b, Ask::default(), &world, 14_400);
        let on = beats(b, Ask::default(), &world, 1200);
        println!("nose up for {pitch} x 2 s: {:.3} m/s after 2 min, {:.2} m on in 10 s more", along(b.v), along([0, 1, 2].map(|i| on.at[i] - b.at[i])));
        assert!(b.flies && b.pods.at == 1.0 && along(b.v) < 0.05 && along([0, 1, 2].map(|i| on.at[i] - b.at[i])) < 0.5);
    }
    assert!(along(beats(aloft(Craft::Jumper, 400.0), Ask::default(), &world, 14_400).v) > 25.0);
}
/// From hover into flight mode at full throttle, and back: it speeds up from there as gently as it hovered, harder the faster it goes, no jump anywhere, and slows as evenly; it stays
/// at its height, its ground avoidance left as it is at first.
#[test]
fn it_goes_smoothly_from_hover_to_flight_and_back() {
    let ground = |_: f64, _: f64| 0.0;
    let world = World::plain(9.81, &ground);
    let full = Ask { throttle: 1.0, ..Ask::default() };
    let still = Body { at: [0.0, 8.0, 0.0], asleep: false, touching: false, drive: 1.0, ..Body::parked_as(Craft::Teltak, [0.0; 3], 0.0) }.running(true);
    let hover = beats(still, full, &world, 1200);
    let (from, mut b, mut was, mut told) = (hover.v[2], hover.flight_mode(true), 0.0, Vec::new());
    assert!((9.0..11.0).contains(&from), "{from}");
    let (mut hardest, mut jolt) = ([0.0_f64; 2], 0.0_f64);
    for (way, ask) in [(0, full), (1, Ask::default())] {
        if way == 1 {
            b = b.flight_mode(false);
        }
        for k in 1..=4800 {
            let next = flown(&b, &ask, &world, DT, b.flight());
            let a = (next.v[2] - b.v[2]) / DT;
            (hardest[way], jolt, was, b) = (hardest[way].max(a.abs()), jolt.max((a - was).abs()), a, next);
            if k % 600 == 0 {
                told.push(b.v[2].round());
            }
        }
    }
    println!("from {from:.1} m/s, every 5 s: {told:?}; at the hardest {hardest:.1?} m/s2, {jolt:.2} from one beat to the next; {:.1} m up", b.at[1]);
    assert!((30.0..55.0).contains(&told[0]) && (330.0..=410.0).contains(&told[7]) && told[15] < 1.0);
    assert!(hardest.iter().all(|h| *h < 22.0) && jolt < 1.0 && (b.at[1] - hover.at[1]).abs() < 1.0, "{} then {}", hover.at[1], b.at[1]);
}
/// Its drive takes it four fifths as fast as the jumper's anywhere, and takes half as long again to come to it.
#[test]
fn its_drive_is_slower() {
    use sim::drive::{grows_in, space_most};
    let sun = sim::space::Body { key: sim::space::Which::Sun, id: None, at: [0.0; 3], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY };
    let home = sim::space::Body { key: sim::space::Which::Home, id: None, at: [1.5e11, 0.0, 0.0], radius: 6.4e6, mass: 1.0, sphere: 9e8 };
    let met = |b: &sim::space::Body| sim::drive::Meets { top: 1e5, helps: sim::drive::helps_from(0.0, b.radius), ground: 0.0, own: 1000.0, held: 1.0 };
    let bodies = [sun, home];
    for (at, name) in [([1.5e11, 3e7, 0.0], "by its planet"), ([7e10, 0.0, 0.0], "between"), ([0.0, 9e18, 0.0], "far from all")] {
        let [jumper, teltak] = ALL.map(|c| (space_most(&bodies, at, [0.0, 1.0, 0.0], &met, c.flight()).0, grows_in(&bodies, at, c.flight())));
        println!("{name}: {:.3e} m/s and {:.3e}", jumper.0, teltak.0);
        assert!((0.79..0.82).contains(&(teltak.0 / jumper.0)) && (teltak.1 / jumper.1 - 1.55).abs() < 1e-9);
    }
}
/// Flown at a hill, whatever it is asked, none of its hull goes into it.
#[test]
fn it_is_held_off_the_land() {
    let ground = |_: f64, z: f64| 300.0 * (-((z - 4000.0) / 900.0).powi(2)).exp();
    let world = World::plain(9.81, &ground);
    let mut b = Body { at: [0.0, 80.0, 0.0], ..aloft(Craft::Teltak, 150.0) };
    let mut least = f64::INFINITY;
    for _ in 0..4800 {
        b = flown(&b, &Ask { throttle: 0.4, ..Ask::default() }, &world, DT, &sim::ship::Flight { avoids: true, ..*b.flight() });
        least = least.min(b.height_over(&ground));
    }
    println!("at the least {least:.1} m over it, {:.0} m on", b.at[2]);
    assert!(least > 2.0 && b.at[2] > 5000.0);
}
/// A trunk before its nose stops it with its nose at it, not in it; its wings held in by an open hatch, flight mode leaves them in.
#[test]
fn what_is_hard_stops_it_and_its_wings_wait() {
    let ground = |_: f64, _: f64| -100.0;
    let world = World::plain(0.0, &ground);
    let trunk = [Hard::Post { foot: [0.0, -10.0, 30.0], high: 40.0, wide: 0.5 }];
    let mut b = Body { at: [0.0; 3], v: [0.0, 0.0, 12.0], asleep: false, touching: false, ..Body::parked_as(Craft::Teltak, [0.0; 3], 0.0) };
    let mut hit = 0.0_f64;
    for _ in 0..600 {
        let was = b.at;
        b = flown(&b, &Ask::default(), &world, DT, b.flight());
        let (now, hard) = struck(was, &b, &trunk);
        (b, hit) = (now, hit.max(hard));
    }
    println!("struck at {hit:.1} m/s, its middle at {:.1} m, the trunk at 30", b.at[2]);
    assert!(hit > 8.0 && b.at[2] < 30.0 - 7.4 - 2.0, "{hit} {:?}", b.at);
    let high = World::plain(9.81, &ground);
    let still = Body { held: true, ..aloft(Craft::Teltak, 0.0) };
    let still = Body { pods: sim::ship::Way::default(), ..still };
    assert_eq!(beats(still, Ask::default(), &high, 600).pods.at, 0.0);
    assert!(beats(Body { held: false, ..still }, Ask::default(), &high, 900).pods.at > 0.99);
}

/// Its engine stopped on the ground with its wings half in: on again, they go in, and its hatch may open (ticket 250).
#[test]
fn its_wings_go_in_once_its_engine_is_on_again() {
    let ground = |_: f64, _: f64| 0.0;
    let world = World::plain(9.81, &ground);
    let parked = Body::by_gate(Craft::Teltak, &mut |_, _| 0.0);
    let out = Body { on: false, flies: false, asleep: true, touching: true, pods: sim::ship::Way { at: 0.6, speed: 0.0 }, ..parked };
    assert_eq!(beats(out, Ask::default(), &world, 600).pods.at, 0.6, "with no power they stay");
    assert_eq!(beats(out.running(true), Ask::default(), &world, 1800).pods.at, 0.0);
}

/// In orbit mode its wings stay out, where the jumper's pods go in; it still turns there as it does with them in.
#[test]
fn its_wings_stay_out_in_orbit() {
    for craft in [Craft::Jumper, Craft::Teltak] {
        let open = craft.spec().orbits_open;
        assert_eq!(open, craft == Craft::Teltak);
        let goes = |open: bool, ask: Ask| {
            let mut b = Body { flies: false, ..aloft(craft, 0.0) };
            let f = sim::ship::Flight { wings_out: open, ..*b.flight() };
            for _ in 0..900 {
                b = flown(&b, &ask, &World::plain(0.0, &|_, _| -5000.0), DT, &f);
            }
            b
        };
        let (kept, folded) = (goes(open, Ask::default()), goes(false, Ask::default()));
        assert_eq!((kept.pods.at, folded.pods.at), (if open { 1.0 } else { 0.0 }, 0.0));
        let turned = |open: bool| goes(open, Ask { yaw: 1.0, ..Ask::default() }).w[1];
        assert!((turned(open) - turned(false)).abs() < 1e-4 && turned(open).abs() > 0.05, "{} against {}", turned(open), turned(false));
    }
}
