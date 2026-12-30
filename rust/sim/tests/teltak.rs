//! The Tel'tak by the gate as one on foot meets it: solid all round, walked in by its hatch once that is open, through to its cockpit and its hold.
#![allow(clippy::unwrap_used)]
use std::sync::OnceLock;

use forms::teltak::make_teltak;
use forms::teltak::panel;
use forms::teltak::room::STEP;
use forms::teltak::shape::{SCALE, placed};
use forms::teltak::solid::{HullSolid, solid_of};
use sim::aboard::ShipPart;
use sim::craft::Craft;
use sim::foot::{Ground, Input, Mover, Pace, STILL, Solid, moved};
use sim::aboard::in_view::Gaze;
use sim::rooms::{Doors, Stands, floors_in, in_hatch, in_reach, near_in, room, room_seen, within};
use sim::ship::Body;

const SPOT: [f64; 2] = [-18.0, 2.0];
/// It parked by the gate on such ground.
fn stands_on(ground: &mut dyn FnMut(f64, f64) -> f64) -> Stands {
    Stands::of(&Body::by_gate(Craft::Teltak, ground))
}

fn solid() -> &'static HullSolid {
    static MADE: OnceLock<HullSolid> = OnceLock::new();
    MADE.get_or_init(|| {
        let from = std::time::Instant::now();
        let j = make_teltak(1);
        let made = from.elapsed();
        let s = solid_of(&j);
        println!("it reaches from {:?} to {:?}; posts to {:?}", j.lo, j.hi, s.posts.iter().map(|p| p.1).fold(0.0, f64::max));
        println!(
            "made in {made:?}, solid in {:?}: {} boxes, {} tops, {} posts, leaves {:?} and {:?}, slides {:?}",
            from.elapsed() - made,
            s.fixed.all().len(),
            s.tops.all().len(),
            s.posts.len(),
            s.hatch.iter().map(Vec::len).collect::<Vec<_>>(),
            s.door.iter().map(Vec::len).collect::<Vec<_>>(),
            s.slides.iter().map(|b| b.all().len()).collect::<Vec<_>>()
        );
        s
    })
}
struct Walk {
    m: Mover,
    doors: Doors,
    stands: Stands,
    most: [usize; 2],
    low: bool,
}
impl Walk {
    fn at([x, z]: [f64; 2]) -> Walk {
        Walk { m: Mover::standing([x, 0.0, z], 0.0), doors: Doors::default(), stands: stands_on(&mut |_, _| 0.0), most: [0; 2], low: false }
    }
    /// A beat of a hundred and twentieth of a second, asked so.
    fn beat(&mut self, input: &Input) {
        let (mut solids, mut blocks): (Vec<Solid>, Vec<Solid>) = (Vec::new(), Vec::new());
        let met = in_hatch(&self.doors, &self.stands, [self.m.x, self.m.y, self.m.z]);
        self.doors.beat(Craft::Teltak.rooms().unwrap(), 1.0 / 120.0, (met, false), Some(true));
        let mut floors = Vec::new();
        floors_in(&mut floors, Craft::Teltak, solid(), &self.doors);
        near_in((&mut solids, &mut blocks), solid(), &floors, &self.doors, &self.stands, [self.m.x, self.m.y, self.m.z], 1.0);
        self.most = [self.most[0].max(solids.len()), self.most[1].max(blocks.len())];
        self.m = moved(&self.m, input, &Ground { earth: &|_, _| 0.0, solids: &solids, blocks: &blocks }, 1.0 / 120.0, 1.0);
        self.low |= self.m.crouched;
    }
    /// Towards a place of its own frame (across, along) for so long at the most: whether he got there.
    fn to(&mut self, own: [f64; 2], seconds: f64) -> bool {
        let [x, _, z] = self.stands.out([own[0], 0.0, own[1]]);
        for _ in 0..(seconds * 120.0) as usize {
            let (dx, dz) = (x - self.m.x, z - self.m.z);
            let far = dx.hypot(dz);
            if far < 0.1 {
                return true;
            }
            self.beat(&Input { x: dx / far, z: dz / far, pace: Pace::Walk, ..STILL });
        }
        false
    }
    fn own(&self) -> [f64; 3] {
        self.stands.own([self.m.x, self.m.y, self.m.z])
    }
    fn waits(&mut self, seconds: f64) {
        (0..(seconds * 120.0) as usize).for_each(|_| self.beat(&STILL));
    }
    /// Uses what he looks at, from his eyes, towards a place of its own frame.
    fn uses(&mut self, own: [f64; 3]) -> Option<ShipPart> {
        let (eye, to) = ([self.m.x, self.m.y + 1.7, self.m.z], self.stands.out(own));
        let d = [0, 1, 2].map(|k| to[k] - eye[k]);
        let n = d[0].hypot(d[1]).hypot(d[2]);
        let part = in_reach(solid(), &self.doors, &self.stands, (eye, d.map(|v| v / n)))?;
        match part {
            ShipPart::Ramp => self.doors.hatch(false, 0.0),
            ShipPart::Door => self.doors.door(),
            ShipPart::Hood => self.doors.hood(),
            ShipPart::Place(_) | ShipPart::Starter => {}
        }
        Some(part)
    }
}
/// The middle of its way in, along it; before it; within.
const IN: f64 = 2.23 * SCALE;
const FLOOR: f64 = 1.5 * SCALE;
/// How much higher its cockpit's floor is.
const DECK: f64 = 0.168 * SCALE;

/// From before its hatch: shut, it stops him; opened by hand, he walks in, never stooping, up to the cockpit, back and through the hold's door once that is open.
#[test]
fn one_walks_in_by_its_hatch() {
    let mut w = Walk::at([SPOT[0] + 7.1, SPOT[1] - IN]);
    assert!(!w.to([0.0, IN], 5.0), "shut, it lets him in: {:?}", w.own());
    println!("stopped at {:?}, met at the most {:?}", w.own(), w.most);
    // (Close before it, he opens it: its housing comes out and puts him gently out of its way.)
    let before = w.own()[0];
    assert_eq!(w.uses([-2.8, FLOOR + 1.0, IN]), Some(ShipPart::Ramp));
    // (It stands on its landing gear, its bays open: the hatch comes out at once.)
    w.waits(1.5);
    assert!(w.doors.way_in()[0] == 1.0 && (0.2..0.8).contains(&w.doors.open()[0]), "{} out, its hatch {} open", w.doors.way_in()[0], w.doors.open()[0]);
    w.waits(4.5);
    println!("put from {before:.2} to {:.2}", w.own()[0]);
    assert!(w.own()[0] < -3.45 && w.m.y < 0.05 && !within(&w.doors, &w.stands, [w.m.x, w.m.y, w.m.z]), "out of its housing's way: {:?}", w.own());
    w.low = false;
    assert!(w.to([-0.6, IN], 8.0), "open, he is stopped at {:?}", w.own());
    println!("in, at {:?}", w.own());
    assert!((w.own()[1] - FLOOR).abs() < 0.03, "on its floor: {:?}", w.own());
    let up = w.to([0.0, IN], 3.0) && w.to([1.0, 6.2], 8.0) && (w.own()[1] - FLOOR).abs() < 0.03 && w.to([0.98, 7.6], 5.0);
    if !up {
        for k in 0..30 {
            let z = w.own()[2] - 0.2 + 0.04 * f64::from(k);
            println!("at {z:.2}: {:.2?}", solid().cells.runs_at(w.own()[0], z));
        }
    }
    assert!(up, "to its cockpit, stopped at {:?}", w.own());
    w.waits(0.2);
    println!("in its cockpit at {:?}", w.own());
    assert!((w.own()[1] - FLOOR - DECK).abs() < 0.03, "a step up: {:?}", w.own());
    let seen = room_seen(&w.doors, &w.stands, &[1.0; 6], &Gaze { at: [w.m.x, w.m.y + 1.7, w.m.z], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], half: [1.0, 0.56] });
    assert!(seen.is_some_and(|r| r.share > 0.99), "its lamps' light in its cockpit: {seen:?}");
    // (The console behind the seats stops him; over it, and from either end of it, he may take the pilot's, on the right, and the other's. Each stood up from, he is by that end, free to go.)
    assert!(w.to([1.0, 6.4], 3.0) && w.to([0.0, 6.4], 3.0) && !w.to([0.0, 8.2], 3.0) && w.own()[2] < 7.2, "at the console, stopped at {:?}", w.own());
    let seats = Craft::Teltak.seats();
    let back = |k: usize| [seats[k].hips[0], seats[k].hips[1] + 0.3, seats[k].hips[2] - 0.4];
    assert_eq!((w.uses(back(0)), w.uses(back(1))), (Some(ShipPart::Place(0)), Some(ShipPart::Place(1))));
    for k in [0, 1] {
        let [x, y, z] = w.stands.out(seats[k].up);
        w.m = Mover::standing([x, y, z], 0.0);
        w.waits(0.5);
        assert!((w.own()[0] - seats[k].up[0]).hypot(w.own()[2] - seats[k].up[2]) < 0.05, "stood up from seat {k}, pushed to {:?}", w.own());
        assert_eq!(w.uses(back(k)), Some(ShipPart::Place(k)));
        assert!(w.to([seats[k].hips[0].signum(), 6.4], 3.0) && w.to([0.0, 6.4], 3.0), "from seat {k}, stopped at {:?}", w.own());
    }
    assert!(seats[0].name.contains("the pilot") && seats[0].hips[0] < 0.0, "its pilot to starboard");
    assert!(w.to([1.0, 6.3], 3.0) && w.to([0.9, 3.4], 4.0), "down it again: {:?}", w.own());
    assert!((w.own()[1] - FLOOR).abs() < 0.03, "on the pod room's floor: {:?}", w.own());
    assert!(w.to([0.0, IN], 3.0));
    let door = [0.0, 1.6];
    assert!(w.to(door, 8.0), "back, stopped at {:?}", w.own());
    assert!(!w.to([0.0, -1.0], 3.0), "its hold's door shut, it lets him by");
    assert!(w.to([0.0, 1.3], 3.0));
    // (By the panel on its way's side, as by the door itself.)
    let [lo, hi] = panel::spots()[1];
    assert_eq!(w.uses([hi[0], 0.5 * (lo[1] + hi[1]), 0.5 * (lo[2] + hi[2])]), Some(ShipPart::Door));
    w.waits(1.5);
    assert_eq!(w.uses([0.0, FLOOR + 1.0, 0.2]), Some(ShipPart::Door), "shut again");
    w.waits(1.5);
    assert_eq!(w.uses([0.0, FLOOR + 1.0, 0.2]), Some(ShipPart::Door));
    w.waits(1.5);
    assert!(w.to([0.0, -1.0], 5.0), "through the hold's door, stopped at {:?}", w.own());
    assert!(w.to([0.0, -3.0], 5.0), "across the hold, stopped at {:?}", w.own());
    assert!(!w.low, "he stooped");
    println!("met at the most {:?}", w.most);
    // (Out again the way he came.)
    for to in [[0.0, -1.0], [0.0, 1.5], [0.0, IN], [-2.9, IN]] {
        assert!(w.to(to, 8.0), "on his way out to {to:?}, stopped at {:?}", w.own());
    }
    // (Sent to shut with him in its way in, it waits till he is out of it.)
    w.doors.hatch(false, 0.0);
    w.waits(2.0);
    assert!(w.doors.goes(ShipPart::Ramp)[0] > 0.99 && (w.own()[1] - FLOOR).abs() < 0.03, "it shuts on him: {:?} at {:?}", w.doors.goes(ShipPart::Ramp), w.own());
    assert!(w.to([-6.6, IN], 5.0), "out, stopped at {:?}", w.own());
    while w.doors.open()[0] > 0.0 {
        assert_eq!(w.doors.way_in()[0], 1.0, "it stands on its landing gear");
        w.waits(0.05);
    }
    w.waits(2.0);
    assert_eq!((w.doors.goes(ShipPart::Ramp), w.doors.way_in()[0]), ([0.0; 2], 1.0), "shut behind him");
    assert!(!w.to([0.0, IN], 5.0), "shut again, it lets him in: {:?}", w.own());
    assert!(w.m.y.abs() < 1e-6, "on the ground again");
}
/// Its console's hood opens by hand on the green ball it is started by (the owner, 2026-12-28: "power up will be possible by opening it and clicking it"), from behind the console, on the lower floor
/// that goes on to its foot; shut, the ball is not to be touched.
#[test]
fn its_hood_opens_on_what_starts_it() {
    let mut w = Walk::at(SPOT);
    let [x, y, z] = w.stands.out([0.0, FLOOR, 6.2]);
    w.m = Mover::standing([x, y, z], 0.0);
    assert!(!w.to([0.0, 7.8], 2.0) && w.own()[2] > 6.8 && (w.own()[1] - FLOOR).abs() < 0.03, "at the console's foot, no step before it: {:?}", w.own());
    let says = |w: &Walk, part: ShipPart, runs: bool| w.doors.says(Craft::Teltak, part, runs);
    let (ball, hood) = ([0.0, FLOOR + 1.10, 7.62], [0.0, FLOOR + 1.24, 7.86]);
    assert_eq!((says(&w, ShipPart::Hood, false), w.uses(ball)), ("Open the hood", Some(ShipPart::Hood)));
    w.waits(1.0);
    assert_eq!((w.doors.goes(ShipPart::Hood), w.uses(ball)), ([1.0; 2], Some(ShipPart::Starter)));
    assert_eq!([false, true].map(|runs| says(&w, ShipPart::Starter, runs)), ["Power up", "Power down"]);
    assert_eq!((says(&w, ShipPart::Hood, true), w.uses(hood)), ("Shut the hood", Some(ShipPart::Hood)));
    w.waits(1.0);
    assert_eq!(w.uses(ball), Some(ShipPart::Hood), "shut over it again");
}
/// Both its seats are reached (the owner, 2026-12-28: "an issue to reach the pilot seats"): from before the step by either end of the console behind them to right behind each, upright, and back.
#[test]
fn one_walks_by_the_console_to_either_seat() {
    // (How much room he has across, all along it.)
    let mut by = Walk::at(SPOT);
    [by.m.x, by.m.y, by.m.z] = by.stands.out([1.0, FLOOR, 6.4]);
    let (mut solids, mut blocks, mut floors): (Vec<Solid>, Vec<Solid>, Vec<_>) = (Vec::new(), Vec::new(), Vec::new());
    floors_in(&mut floors, Craft::Teltak, solid(), &by.doors);
    near_in((&mut solids, &mut blocks), solid(), &floors, &by.doors, &by.stands, [by.m.x, by.m.y, by.m.z], 4.0);
    let ground = Ground { earth: &|_, _| 0.0, solids: &solids, blocks: &blocks };
    let step = placed([0.0, 0.0, STEP])[2];
    for k in 0..12 {
        let z = 6.2 + 0.17 * f64::from(k);
        let room = (0..100)
            .filter(|n| {
                let [x, y, z] = by.stands.out([0.02 * f64::from(*n), if z > step { FLOOR + DECK } else { FLOOR }, z]);
                ground.fits(x, z, y, sim::foot::RADIUS)
            })
            .count();
        println!("at {z:.2}: {:.2} m to spare", 0.02 * room as f64);
        assert!(room >= 9, "at {z:.2} he has {room} times 2 cm");
    }
    for side in [1.0, -1.0] {
        let mut w = Walk::at(SPOT);
        [w.m.x, w.m.y, w.m.z] = w.stands.out([0.0, FLOOR, 6.4]);
        // (By the console's end; before it; behind his seat.)
        let way = [[side * 1.0, 6.4], [side * 1.0, 7.9], [side * 0.66, 8.15]];
        for to in way.into_iter().chain(way.into_iter().rev().skip(1)).chain([[0.0, 6.4]]) {
            assert!(w.to(to, 5.0), "to {to:.2?}, stopped at {:.2?}", w.own());
            let high = if to[1] > step { FLOOR + DECK } else { FLOOR };
            assert!(!w.low && (w.own()[1] - high).abs() < 0.03, "{:?}", w.own());
        }
    }
}
/// On ground that leans any way as much as it does by a gate, 20 cm along it, its sill is a step from the ground before it, and its floor over all the ground under its rooms.
#[test]
fn it_stands_on_ground_that_leans() {
    for k in 0..16 {
        let (a, lean) = (f64::from(k) / 16.0 * std::f64::consts::TAU, 0.008);
        let mut ground = |x: f64, z: f64| lean * (x * a.sin() + z * a.cos());
        let s = stands_on(&mut ground);
        let (sill, before) = (s.out([-3.4, FLOOR, IN]), s.out([-3.9, 0.0, IN]));
        let step = sill[1] - ground(before[0], before[2]);
        let least = [[-2.6, -4.1], [2.6, -4.1], [-1.4, 9.0], [1.4, 9.0]]
            .map(|[x, z]| {
                let at = s.out([x, FLOOR, z]);
                at[1] - ground(at[0], at[2])
            })
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        println!("leaning {:>3.0} degrees round: a step of {step:.3} m, its floor {least:.3} m over the ground at the least", a.to_degrees());
        assert!(step < sim::foot::STEP && least > 0.02, "{step} {least}");
    }
}
/// Walked at from all round, its hull lets nobody into it but by its hatch.
#[test]
fn nobody_walks_through_its_hull() {
    for k in 0..24 {
        let a = f64::from(k) / 24.0 * std::f64::consts::TAU;
        let mut w = Walk::at([SPOT[0] + 18.5 * a.sin(), SPOT[1] + 18.5 * a.cos()]);
        w.to([0.0, 1.0], 20.0);
        let own = w.own();
        println!("from {:>3.0} degrees: {own:.2?}{}", a.to_degrees(), if w.m.crouched { ", stooping" } else { "" });
        assert!(!within(&w.doors, &w.stands, [w.m.x, w.m.y, w.m.z]), "in its rooms from {a}: {own:?}");
    }
}
/// A camera behind one in its pod room stays within; one far from it goes back as far as it likes.
#[test]
fn a_camera_keeps_within_it() {
    let (d, s) = (Doors::default(), stands_on(&mut |_, _| 0.0));
    let far = room(solid(), &d, &s, s.out([0.0, FLOOR + 1.6, IN]), [-1.0, 0.0, 0.0], 5.0);
    assert!((0.5..2.9).contains(&far), "{far}");
    assert_eq!(room(solid(), &d, &s, [30.0, 1.6, 0.0], [1.0, 0.0, 0.0], 5.0), 5.0);
}
/// From outside nothing of its rooms is used through its hull, nor its windshield, as high as one's eyes: neither seat, nor its hold's door, wherever round it one stands and whichever way one looks at them.
#[test]
fn nothing_inside_is_used_from_outside() {
    let (doors, stands) = (Doors::default(), stands_on(&mut |_, _| 0.0));
    let of = Craft::Teltak.seats().iter().map(|p| p.spot).chain((Craft::Teltak.rooms().unwrap().used)([0.0; 2]).into_iter().skip(1).map(|[lo, hi]| sim::aboard::Spot { lo, hi }));
    let mut through = 0;
    for s in of {
        for k in 0..360 {
            let (a, far) = (f64::from(k % 72) / 72.0 * std::f64::consts::TAU, 1.0 + 0.5 * f64::from(k / 72));
            let mid = [0, 1, 2].map(|k| 0.5 * (s.lo[k] + s.hi[k]));
            let at = [mid[0] + far * a.sin(), mid[2] + far * a.cos()];
            if solid().floors.iter().any(|f| at[0] > f.x0 - 0.3 && at[0] < f.x1 + 0.3 && at[1] > f.z0 - 0.3 && at[1] < f.z1 + 0.3) {
                continue;
            }
            let eye = stands.out([at[0], 0.0, at[1]]);
            let eye = [eye[0], 1.7, eye[2]];
            for high in [s.lo[1] + 0.1, mid[1], s.hi[1] - 0.1] {
                let to = stands.out([mid[0], high, mid[2]]);
                let d = [0, 1, 2].map(|k| to[k] - eye[k]);
                let n = d[0].hypot(d[1]).hypot(d[2]);
                through += usize::from(in_reach(solid(), &doors, &stands, (eye, d.map(|v| v / n))).is_some_and(|p| p != ShipPart::Ramp));
            }
        }
    }
    assert_eq!(through, 0, "ways");
}
