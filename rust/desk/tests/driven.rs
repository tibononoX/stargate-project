//! A world driven by orders (`desk::driven`), with no window: what stands round one told in words, what is asked by its goal done, by the gate of world
//! 3000 and its jumper.
#![cfg(feature = "watch")]
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;
use std::task::Poll;

use base::jobs::Pool;
use desk::driven::round::{states, use_key};
use desk::driven::{Driver, Drives, Facing, Input, Order, State, over};
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::{Asked, USE};
use world::worlds::Which;

/// What the use key would do, told from too far behind the jumper, from near its ramp, turned away from it, then with it down; and what it changed.
#[test]
fn what_the_use_key_would_do_is_told_as_it_is() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let mut on = |f: &mut Flown, foot: f64, (yaw, pitch): (f64, f64), does: u8| {
        f.step(&Asked { walks: true, foot: [0.0, -foot], yaw, pitch, does, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    };
    let does = |f: &Flown| use_key(f).map_or("on foot, no use key".into(), |k| k.1);
    // (Where one's feet are is known a beat after one is on foot.)
    (0..4).for_each(|_| on(&mut f, 0.0, (0.0, 0.1), 0));
    assert!(does(&f).starts_with("nothing: the ramp is too far, 2 m at the most"), "from 12 m: {}", does(&f));
    for _ in 0..900 {
        // (His eyes are a little ahead of his feet: from within what the ramp sweeps, nothing of it is used.)
        if f.over.under.chart.flat(f.at.up, f.over.radius())[1] < 7.6 {
            break;
        }
        on(&mut f, 1.0, (0.0, 0.5), 0);
    }
    (0..30).for_each(|_| on(&mut f, 0.0, (0.0, 0.5), 0));
    assert_eq!(does(&f), "lower the ramp", "near it, up; the view {:?}, on the chart {:?}\n{}", f.at, f.over.under.chart.flat(f.at.up, f.over.radius()), desk::driven::round::told(&f, true));
    on(&mut f, 0.0, (3.0, 0.1), 0);
    assert_eq!(does(&f), "nothing in reach", "turned from it");
    let was = states(&f);
    on(&mut f, 0.0, (0.0, 0.5), 0);
    on(&mut f, 0.0, (0.0, 0.5), USE);
    (0..10).for_each(|_| on(&mut f, 0.0, (0.0, 0.5), 0));
    let changed = desk::driven::round::changed(&was, &states(&f));
    // (Its rooms' air too, let out.)
    assert!(changed.starts_with("F: raise the ramp; the ramp: going down"), "{changed}");
    for _ in 0..600 {
        on(&mut f, 0.0, (0.0, 0.5), 0);
    }
    assert!(states(&f).contains(&("the ramp".into(), "down".into())), "{:?}", states(&f));
    assert!(desk::driven::round::told(&f, true).contains("behind it"), "{}", desk::driven::round::told(&f, true));
}

/// The game with no window, given orders: what the hand does reaches the beats through the player's binds, as the window's events do.
struct Played<'a> {
    f: Flown,
    of: (&'a desk::card::Card, &'a Pool, draw::scene::Scene),
    held: desk::controls::Held,
    screen: ui::told::Screen,
    over: desk::driven::Over,
    /// The program's clock, on from one list to the next, s.
    now: f64,
}
impl Drives for Played<'_> {
    fn hears(&mut self, i: Input) {
        match i {
            // (The window's own: on foot, or flying again.)
            Input::Key { code: winit::keyboard::KeyCode::F6, down: true, .. } => self.f.walk(),
            Input::Key { code, down, .. } => {
                let key = sim::binds::Key::of(&format!("{code:?}"));
                self.held.keys.retain(|k| *k != key);
                if down {
                    self.held.keys.push(key);
                }
            }
            Input::Mouse(by) => self.held.mouse = [0, 1].map(|k| self.held.mouse[k] + by[k]),
            _ => {}
        }
    }
    fn screen(&self) -> &ui::told::Screen {
        &self.screen
    }
    fn size(&self) -> [u32; 2] {
        [320, 180]
    }
    fn facing(&self) -> Result<Facing, String> {
        Ok(over::facing(&self.f, 320))
    }
    fn catches(&self) -> Result<Option<[f64; 2]>, String> {
        Ok(None)
    }
    fn states(&self) -> Vec<State> {
        states(&self.f)
    }
    fn world(&mut self) -> Result<&mut Flown, String> {
        Ok(&mut self.f)
    }
    fn waits(&self) -> Option<String> {
        None
    }
    fn here(&mut self, _: bool) -> String {
        desk::driven::round::told(&self.f, true)
    }
    fn does(&mut self, order: &Order, first: bool) -> Poll<Result<String, String>> {
        self.over.does(&mut self.f, self.of.1, order, first).unwrap_or_else(|| Poll::Ready(Err("no window".into())))
    }
}
/// World 3000 at two in the afternoon, its clock held, he on foot before the jumper's nose; the driver, and its folder of that name.
fn opened<'a>(card: &'a desk::card::Card, pool: &'a Pool, name: &str) -> (Played<'a>, Driver, PathBuf) {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, -10.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(card, pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(card, pool, &mut scene).expect("settled");
    if !f.walks {
        f.walk();
    }
    let held = desk::controls::Held { looking: true, wide: (320, f64::from(f.wide())), ..Default::default() };
    let folder = std::env::temp_dir().join(format!("stargate-goals-{name}-{}", std::process::id()));
    let mut d = Driver::new(&folder, Some("a test")).expect("driven");
    let mut p = Played { f, of: (card, pool, scene), held, screen: Default::default(), over: Default::default(), now: 0.0 };
    // (The jumper is parked in the first beats.)
    p.done(&mut d, "wait 0.5");
    (p, d, folder)
}
impl Played<'_> {
    /// So many orders done to their end, a sixtieth of a second a frame, the world drawn now and then: what was answered, after how long.
    fn done(&mut self, d: &mut Driver, text: &str) -> (String, f64) {
        self.till(d, text, |_| false)
    }
    /// The same, or till something is so: answered nothing then.
    fn till(&mut self, d: &mut Driver, text: &str, so: impl Fn(&Flown) -> bool) -> (String, f64) {
        let answer = d.folder().join("a.answer");
        let _ = std::fs::remove_file(&answer);
        std::fs::write(d.folder().join("a.orders"), text).expect("written");
        const EACH: f64 = 1.0 / 60.0;
        let (mut since, from) = (0.0, self.now);
        for k in 0..60 * 120 {
            self.now += EACH;
            let now = self.now - from;
            d.beat(self, self.now);
            if answer.exists() {
                return (std::fs::read_to_string(d.folder().join("answer.txt")).expect("all of it beside"), now);
            }
            if so(&self.f) {
                return (String::new(), now);
            }
            self.f.held(&mut self.held, &desk::flown::Hands::default(), 1.0, EACH);
            // (Each one while a key is held: a tap at the DHD is read as the world is drawn.)
            since += EACH;
            if k % 8 == 0 || !self.held.keys.is_empty() && !self.f.walking.goes().is_some_and(|v| v > 0.1) {
                self.f.frame(self.of.0, self.of.1, &mut self.of.2, since).expect("a frame");
                since = 0.0;
            }
        }
        panic!("no answer to {text}: {}", self.here(false));
    }
}

/// From before the jumper's nose, its ramp up: one order has him sat in its pilot's seat, one its power on; up, its ramp raised from inside; shut in
/// so, what is outside has no way to it, said at once.
#[test]
fn the_jumper_is_boarded_from_its_nose_by_one_order() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let (mut p, mut d, folder) = opened(&card, &pool, "boards");
    let (said, took) = p.done(&mut d, "sit \"the pilot's seat\"\nengine on");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("done 2 of 2") && p.f.pilots() && p.f.ship.as_ref().unwrap().flying.ship.on, "{said}\n{}", p.here(false));
    assert!(said.contains("you: sat in the pilot's seat") && said.contains("the ramp: down") && said.contains("the engine: on"), "{said}");
    // (Up again, back to raise the ramp from within it; then the DHD, which is outside.)
    let (said, took) = p.done(&mut d, "engine off\nleave\nuse \"the ramp\"\nwalk \"the DHD\"");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("3 of 4 done") && said.contains("the ramp: up") && said.contains("no way to its DHD") && said.contains("the jumper between"), "{said}");
    // (Out of it again, to the DHD.)
    let (said, took) = p.done(&mut d, "use \"the ramp\"\nwalk \"the DHD\"");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("done 2 of 2"), "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

/// The DHD used, its book open; a world dialled by one order, symbol after symbol; the pilot's seat and the ground before the gate, put there at once;
/// moments kept and put back; then into the gate.
#[test]
fn a_world_is_dialled_and_the_gate_gone_into_by_one_order_each() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let (mut p, mut d, folder) = opened(&card, &pool, "dials");
    // (From flying freely by it.)
    let (said, took) = p.done(&mut d, "walk \"the DHD\"\nkey F6\nuse \"the DHD\"\nuse \"the gate\"");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("3 of 4 done") && said.contains("the address book: open") && said.contains("the gate is not used"), "{said}");
    // (Its clock held, the gate takes nothing: told so.)
    let (said, _) = p.done(&mut d, "dial \"Chulak\"");
    assert!(said.starts_with("0 of 1 done") && said.contains("the clock is held"), "{said}");
    p.f.paced(sim::clock::Pace::Times(1.0));
    let (said, took) = p.done(&mut d, "dial \"Chulak\"\ndial \"Chulak\"\nkeep \"open\"\nbe \"the pilot's seat\"");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("done 4 of 4") && said.contains("to Chulak (world 1700000203), ready to go through") && said.contains("it leads there already"), "{said}");
    assert!(p.f.pilots() && p.f.ship.as_ref().unwrap().flying.ship.drive == 1.0 && p.f.hud_keys().is_some(), "seated, powered, its HUD up: {said}\n{}", p.here(false));
    // (Standing, his head is turned; in the air the jumper is, by its stick: both to where it was asked.)
    let turned = |was: f64, p: &Played<'_>| (over::way(&p.f)[0] - was).rem_euclid(360.0);
    let was = over::way(&p.f)[0];
    let (said, took) = p.done(&mut d, "turn 60 -10");
    println!("{took:.1} s\n{said}");
    assert!((turned(was, &p) - 60.0).abs() < 1.0, "his head: {said}");
    let (said, _) = p.done(&mut d, "key Alt\nkey Space 2\nwait 2");
    let was = over::way(&p.f)[0];
    let (more, took) = p.done(&mut d, "turn 90");
    println!("{took:.1} s\n{said}{more}");
    assert!((turned(was, &p) - 90.0).abs() < 1.5 && !more.contains("as far as it goes"), "the jumper: {said}{more}");
    // (Flown by one order each: up, lower, down, off again, to a place near by.)
    let (said, took) = p.done(&mut d, "fly up 25\nhover 6\nland\nexpect \"it stands\" \"on the ground\"\nfly to \"the gate\"");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("done 5 of 5") && !said.contains("struck"), "{said}");
    // (Kept moments put back: up in it, turned as it was; then on foot by the DHD, the gate open.)
    let was = over::way(&p.f)[0];
    let (said, _) = p.done(&mut d, "keep \"up\"\nturn 40\nkey KeyC 2\nback \"up\"\nexpect \"it stands\" \"in the air\"\nexpect \"you\" \"sat in the pilot's seat\"");
    assert!(said.starts_with("done 6 of 6") && (turned(was, &p) + 1.0).rem_euclid(360.0) < 2.0, "{said}\n{}", p.here(false));
    let (said, _) = p.done(&mut d, "back \"open\"\nexpect \"the gate\" open\nexpect \"you\" \"on foot\"\nexpect \"it stands\" \"in the air\"\nback \"shut\"");
    assert!(said.starts_with("3 of 5 done") && said.contains("no \"it stands\" here") && said.contains("no moment \"shut\" kept in this run: \"open\", \"up\""), "{said}");
    let (said, took) = p.done(&mut d, "be \"the gate\"");
    println!("{took:.1} s\n{said}");
    assert!(said.starts_with("done 1 of 1") && p.f.walks && !p.f.seated, "{said}\n{}", p.here(false));
    let (said, took) = p.till(&mut d, "through", |f| f.trip.going());
    assert!(said.is_empty() && p.f.trip.going() && took < 10.0, "into the gate: {took:.1} s {said}\n{}", p.here(false));
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}
