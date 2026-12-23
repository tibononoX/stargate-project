//! Walking aboard the puddle jumper against today's (`tools/today/answers/aboard.ts`, `aboardLooks.ts`): parked as Play in 3D parks it on a made-up
//! slope, its ramp lowered while he stands behind it, up it into the cabin to the cockpit and back down, its ramp rising a little under him; the
//! same with it turned a little; its parts looked at from places in it, its ramp's and door's ways, its floors over its plan, its lamps' rules over
//! grids of cases. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
mod aboard {
    pub mod lamps;
    pub mod looks;
}

use base::sums::length;
use forms::jumper::hull::make_jumper;
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::{ShipSolid, solid_of, solid_now};
use forms::jumper::told::{Parked, out_of_ship, turn_of};
use forms::jumper::trig::{cos, sin};
use forms::jumper::{cabin::bulkhead_at, ramp::hinge};
use sim::aboard::lamps::{LAMPS_DARK, LAMPS_OUT, Lamps, LampsKept, cabin_for, lamps_asked, lamps_kept, lamps_look, lamps_on, lamps_shown};
use sim::aboard::{SPOT, SPOT_YAW, ShipPart, aboard_at, blocks_near, carried_aboard, down, floor_at, floors_near, in_its_way, is_square, looked_at, low_of, parked_on, ship_room, start_by};
use sim::foot::{Ground, Input, Mover, Pace, Solid, moved};
use sim::ship::{LONG, STANDS};
use std::f64::consts::PI;

pub const SHIFT: [f64; 2] = [0.0, 1000.0];
const OVER: f64 = 0.008;
pub fn earth_of(x: f64, z: f64) -> f64 {
    0.02 * (x - 11.0) + 0.015 * (z - 2.0)
}
pub fn num(v: &today::Value) -> f64 {
    v.as_f64().unwrap_or_else(|| if v.as_str() == Some("-0") { -0.0 } else { panic!("not a number: {v}") })
}
/// How near ours are to today's: how many numbers, how many not to the bit, the farthest apart.
#[derive(Default)]
pub struct Held {
    pub count: usize,
    pub off: usize,
    pub far: f64,
}
impl Held {
    pub fn add(&mut self, theirs: f64, ours: f64) {
        self.count += 1;
        let same = theirs.to_bits() == ours.to_bits() || (theirs.is_nan() && ours.is_nan());
        if !same {
            self.off += 1;
            self.far = self.far.max((theirs - ours).abs());
        }
    }
    pub fn all(&mut self, theirs: &[f64], ours: &[f64]) {
        assert_eq!(theirs.len(), ours.len(), "so many numbers");
        for (a, b) in theirs.iter().zip(ours) {
            self.add(*a, *b);
        }
    }
    pub fn told(&self, what: &str) {
        println!("{what}: {} numbers, {} not to the bit, the farthest {:e}", self.count, self.off, self.far);
    }
}
pub fn part_of(p: Option<ShipPart>) -> f64 {
    match p {
        None => -1.0,
        Some(ShipPart::Ramp) => -2.0,
        Some(ShipPart::Door) => -3.0,
        Some(ShipPart::Place(k)) => k as f64,
    }
}
pub fn ship() -> ShipSolid {
    solid_of(&make_jumper(&SHAPE, 0), STANDS, down())
}
pub fn frames() -> (Parked, Parked) {
    let parked = parked_on(SPOT, SPOT_YAW, &earth_of);
    (parked, Parked { at: parked.at, turn: turn_of(PI + 0.12) })
}
fn sum(all: &[Solid]) -> f64 {
    all.iter().fold(0.0, |s, b| {
        let poly = b.poly.as_ref().map_or(0.0, |p| p.iter().fold(0.0, |a, v| a + v));
        s + b.x0 + 2.0 * b.x1 + 3.0 * b.z0 + 4.0 * b.z1 + 5.0 * b.top0 + 6.0 * b.top1 + 7.0 * b.low.unwrap_or(0.0) + poly
    })
}
fn bits_of(l: Lamps) -> f64 {
    f64::from(u8::from(l.aft) + 2 * u8::from(l.cockpit) + 4 * u8::from(l.sides) + 8 * u8::from(l.dash))
}
fn legs() -> [(f64, f64, Pace); 7] {
    let (b, h) = (bulkhead_at(), hinge()[1]);
    [(0.0, -LONG / 2.0 - 1.2, Pace::Walk), (0.0, h + 0.6, Pace::Run), (0.0, b + 0.7, Pace::Walk), (0.0, b + 1.3, Pace::Walk), (0.0, b - 0.8, Pace::Run), (0.0, h - 0.6, Pace::Walk), (0.0, -LONG / 2.0 - 3.5, Pace::Sprint)]
}

#[test]
fn it_is_parked_as_today() {
    let Some(all) = today::lines("aboard.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let t = &all[0];
    let (parked, turned) = frames();
    let mut held = Held::default();
    for k in 0..3 {
        held.add(num(&t["parked"][k]), parked.at[k]);
    }
    let start = start_by(&parked);
    held.all(&[num(&t["start"][0]), num(&t["start"][1]), num(&t["down"])], &[start[0], start[1], down()]);
    // (The lows of what moves of it, the last of its boxes: its hull's are no longer today's, its pods' bays redone, d5c79452; what is in its rooms is
    // held column by column in forms/tests/jumper_told.)
    let now = solid_now(&ship(), down(), 1.0);
    let lows: Vec<f64> = now.moving.iter().map(low_of).collect();
    let theirs: Vec<f64> = t["lows"].as_array().unwrap().iter().map(num).collect();
    held.all(&theirs[theirs.len() - lows.len()..], &lows);
    assert_eq!([t["square"][0].as_bool(), t["square"][1].as_bool()], [Some(is_square(&parked)), Some(is_square(&turned))]);
    held.told("where it is parked, where one starts, the lows of its boxes");
    assert_eq!(held.off, 0);
}

#[test]
fn he_walks_aboard_as_today() {
    let Some(theirs) = today::list::<f64>("aboard/walk.f64") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let solid = ship();
    let (parked, turned) = frames();
    let start = start_by(&parked);
    let mut m = Mover::standing([start[0] + SHIFT[0], earth_of(start[0], start[1]) + OVER, start[1] + SHIFT[1]], PI);
    let (mut aboard, mut kept, mut way) = (false, LampsKept { lamps: LAMPS_OUT, away: 0.0 }, LAMPS_DARK);
    let (dt, mut rows) = (1.0 / 60.0, Vec::new());
    for (phase, p) in [parked, turned].iter().enumerate() {
        let legs = legs();
        let (mut leg, mut since, mut beat, mut b5) = (0usize, 0usize, 0usize, None::<usize>);
        while leg < legs.len() {
            let first = phase == 0 && beat < 240;
            let turn = if first {
                down() * (beat as f64 / 180.0).min(1.0)
            } else if let Some(b5) = b5.filter(|_| phase == 0) {
                down() - 0.15 * ((beat - b5) as f64 / 120.0).min(1.0)
            } else {
                down()
            };
            let now = solid_now(&solid, turn, 1.0);
            let him = [m.x - SHIFT[0], m.z - SHIFT[1]];
            let walked = &now.floors[..now.floors.len() - solid.tops.len()];
            let here = [him[0], m.y, him[1]];
            if aboard && !aboard_at(walked, p, here) {
                aboard = false;
            } else if !aboard && aboard_at(walked, p, here) {
                let [x, y, z] = carried_aboard(here, p, p);
                (m, aboard) = (Mover { x: x + SHIFT[0], y, z: z + SHIFT[1], ..m }, true);
            }
            let low = aboard.then_some(p.at[1] - 30.0);
            let round = |x: f64, z: f64| floor_at(walked, p, x, z);
            let solids = floors_near(&now.floors, p, SHIFT, him, 2.0);
            let blocks = blocks_near(&now.boxes, p, SHIFT, him, 2.0);
            let earth = |x: f64, z: f64| {
                let (x, z) = (x - SHIFT[0], z - SHIFT[1]);
                match low {
                    Some(low) => low.max(round(x, z)) + OVER,
                    None => (earth_of(x, z) + OVER).max(round(x, z) + OVER),
                }
            };
            let ground = Ground { earth: &earth, solids: &solids, blocks: &blocks };
            let mut input = Input { x: 0.0, z: 0.0, pace: Pace::Walk, jump: false, crouch: false };
            if !first {
                let (u, w, pace) = legs[leg];
                let [tx, _, tz] = out_of_ship(p, [u, 0.0, w]);
                let (dx, dz) = (tx - him[0], tz - him[1]);
                let far = length([dx, dz]);
                if far < 0.35 || since > 900 {
                    (leg, since) = (leg + 1, 0);
                    if leg == 5 && b5.is_none() {
                        b5 = Some(beat);
                    }
                } else {
                    let much = if far > 1.0 { 1.0 } else { 0.6 };
                    input = Input { x: (dx / far) * much, z: (dz / far) * much, pace, jump: false, crouch: false };
                    since += 1;
                }
            }
            m = moved(&m, &input, &ground, dt, 1.0);
            let at = [m.x - SHIFT[0], m.y + 1.6, m.z - SHIFT[1]];
            let (yaw, pitch) = (m.facing + ((beat % 11) as f64 - 5.0) * 0.12, ((beat % 7) as f64 - 3.0) * 0.08);
            let look = [sin(yaw) * cos(pitch), -sin(pitch), cos(yaw) * cos(pitch)];
            let seen = looked_at(&solid, &now, p, at, look, at);
            let room = ship_room(&solid, &now.moving, p, at, [-look[0], -look[1], -look[2]], 4.0);
            kept = lamps_kept(kept, lamps_asked(kept.lamps, p, [at[0], m.y, at[2]], leg == 3), dt);
            way = lamps_on(way, kept.lamps, dt);
            let cabin = cabin_for(p, lamps_look(lamps_shown(way)).0, at, (leg == 3).then_some(0.8), phase as f64 * 0.5);
            let flags = f64::from(u8::from(m.grounded) + 2 * u8::from(m.crouched) + 4 * u8::from(aboard));
            let ways = [ShipPart::Ramp, ShipPart::Door].map(|w| f64::from(u8::from(in_its_way(w, &solid, p, [at[0], at[2]]))));
            rows.extend([m.x - SHIFT[0], m.y, m.z - SHIFT[1], m.vx, m.vy, m.vz, m.facing, m.landed, m.wind, m.go[0], flags, solids.len() as f64, blocks.len() as f64, sum(&solids), sum(&blocks)]);
            rows.extend([part_of(seen), room, bits_of(kept.lamps), kept.away, way.aft, way.cockpit, way.sides, way.dash, cabin.share, cabin.lux, cabin.day, ways[0], ways[1], turn, phase as f64, beat as f64, leg as f64]);
            beat += 1;
        }
    }
    walked_as(&theirs, &rows);
}

/// Each moment's 32 numbers, today's and ours: the same, but for what stands round him.
fn walked_as(theirs: &[f64], rows: &[f64]) {
    let (mut held, mut first_wrong) = (Held::default(), None);
    let (mut apart, mut cameras) = ([0usize; 32], 0);
    assert_eq!(theirs.len(), rows.len(), "so many moments");
    for (k, (a, b)) in theirs.chunks_exact(32).zip(rows.chunks_exact(32)).enumerate() {
        // (Not how many floors and boxes are round him nor their sums: its hull's sides are no longer today's, d5c79452. He walks as today's all the same.
        // How far a camera goes back meets those sides at a moment or two.)
        let near = |i: &usize| ![11, 12, 13, 14, 16].contains(i);
        if (a[16] - b[16]).abs() > 1e-9 {
            println!("moment {k}: a camera {:.2} m back, today's {:.2}", b[16], a[16]);
            cameras += 1;
        }
        let exact = [10, 15, 17, 26, 27, 29, 30, 31];
        let mut wrong = false;
        for i in (0..32).filter(near) {
            held.add(a[i], b[i]);
            if (a[i] - b[i]).abs() > if exact.contains(&i) { 0.0 } else { 1e-9 * a[i].abs().max(1.0) } {
                (apart[i], wrong) = (apart[i] + 1, true);
            }
        }
        if wrong && first_wrong.is_none() {
            first_wrong = Some((k, a.to_vec(), b.to_vec()));
        }
    }
    held.told(&format!("{} moments walked aboard", rows.len() / 32));
    assert!(cameras <= 3, "{cameras} moments a camera goes back otherwise");
    assert!(first_wrong.is_none(), "how often each number is not today's: {apart:?}; the first moment: {first_wrong:?}");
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
