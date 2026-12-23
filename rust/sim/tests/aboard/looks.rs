//! Its parts looked at and used, its plan, what is carried along (`aboardLooks.ts` `looks`).
use crate::{Held, frames, part_of, ship};
use base::sums::length;
use forms::jumper::V3;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::ramp::hinge;
use forms::jumper::solid::solid_now;
use forms::jumper::told::{Parked, out_of_ship, turn_of};
use forms::jumper::trig::{cos, sin};
use sim::aboard::{ShipPart, aboard_at, carried_aboard, does_to, down, floor_at, in_its_way, looked_at, through, turned_aboard, used_by};
use sim::seated::places;
use sim::ship::STANDS;

fn on_chart(p: &Parked, q: V3) -> V3 {
    let [x, y, z] = out_of_ship(p, q);
    [x, y + STANDS, z]
}
fn unit(d: V3) -> V3 {
    let l = length(d);
    [d[0] / l, d[1] / l, d[2] / l]
}

#[test]
fn its_parts_are_looked_at_as_today() {
    let Some(theirs) = today::list::<f64>("aboard/looks.f64") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (solid, (parked, turned)) = (ship(), frames());
    let parts: Vec<_> = used_by(&solid).collect();
    let (fl, h, b) = (floor(), hinge()[1], bulkhead_at());
    let mut eyes: Vec<V3> = places().iter().map(|p| [p.up[0], p.up[1] + 1.6, p.up[2]]).collect();
    eyes.extend([[0.0, fl + 1.6, h - 1.5], [0.0, fl + 1.6, b - 1.2], [0.0, fl + 1.6, b + 0.8], [0.5, fl + 1.6, h - 3.0]]);
    let mut ours = Vec::new();
    for p in [parked, turned] {
        for (turn, door) in [(down(), 1.0), (0.0, 0.0), (0.6, 0.4)] {
            let now = solid_now(&solid, turn, door);
            for eye in &eyes {
                for (_, spot) in &parts {
                    let mid = [(spot.lo[0] + spot.hi[0]) / 2.0, (spot.lo[1] + spot.hi[1]) / 2.0, (spot.lo[2] + spot.hi[2]) / 2.0];
                    let (e, t) = (on_chart(&p, *eye), on_chart(&p, mid));
                    ours.push(part_of(looked_at(&solid, &now, &p, e, unit([t[0] - e[0], t[1] - e[1], t[2] - e[2]]), e)));
                }
            }
        }
    }
    let looked = ours.len();
    for eye in &eyes {
        for (_, spot) in &parts {
            let d = [(spot.lo[0] + spot.hi[0]) / 2.0 - eye[0], (spot.lo[1] + spot.hi[1]) / 2.0 - eye[1], (spot.lo[2] + spot.hi[2]) / 2.0 - eye[2]];
            ours.extend(through(*eye, unit(d), spot).unwrap_or([f64::NAN; 2]));
        }
    }
    assert_eq!(theirs[..looked], ours[..looked], "what is looked at");
    let mut held = Held::default();
    held.all(&theirs, &ours);
    let seen = |k: f64| ours[..looked].iter().filter(|v| **v == k).count();
    held.told(&format!("its parts looked at ({looked}: the ramp {}, the door {}, a place {}, nothing {}), and through their boxes", seen(-2.0), seen(-3.0), ours[..looked].iter().filter(|v| **v >= 0.0).count(), seen(-1.0)));
    assert_eq!(held.off, 0);
}

#[test]
fn its_plan_is_todays() {
    let (Some(grid), Some(carried), Some(said)) = (today::list::<f64>("aboard/grid.f64"), today::list::<f64>("aboard/carried.f64"), today::lines("aboardSaid.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (solid, (parked, turned)) = (ship(), frames());
    let floors = solid_now(&solid, down(), 1.0).floors;
    let mut ours = Vec::new();
    for p in [parked, turned] {
        for i in 0..=30 {
            for j in 0..=55 {
                let [x, _, z] = out_of_ship(&p, [-1.5 + f64::from(i) * 0.1, 0.0, -7.0 + f64::from(j) * 0.2]);
                let way = |w: ShipPart| f64::from(u8::from(in_its_way(w, &solid, &p, [x, z])));
                ours.extend([way(ShipPart::Ramp), way(ShipPart::Door), floor_at(&floors, &p, x, z)]);
                for up in [-0.7, 0.0, 1.1, 1.3] {
                    ours.push(f64::from(u8::from(aboard_at(&floors, &p, [x, p.at[1] + STANDS + floor() + up, z]))));
                }
            }
        }
    }
    let mut held = Held::default();
    // (Not whether one stands aboard, 1.1 m and more over its floor, beside its pods' bays, past its rooms: they were redone, d5c79452.)
    for (k, (theirs, ours)) in grid.iter().zip(&ours).enumerate() {
        let cell = k / 7 % (31 * 56);
        let (u, w) = (-1.5 + (cell / 56) as f64 * 0.1, -7.0 + (cell % 56) as f64 * 0.2);
        if k % 7 < 5 || u.abs() < 1.05 || !(0.5..1.3).contains(&w) {
            held.add(*theirs, *ours);
        }
    }
    assert_eq!(grid.len(), ours.len(), "so many numbers");
    let to = Parked { at: [parked.at[0] + 1.3, parked.at[1] + 0.2, parked.at[2] - 0.7], turn: turn_of(std::f64::consts::PI + 0.3) };
    let mut moved = Vec::new();
    for k in 0..40 {
        let q = [parked.at[0] - 2.0 + f64::from(k) * 0.1, parked.at[1] + 0.3 * f64::from(k % 5), parked.at[2] - 4.0 + f64::from(k) * 0.2];
        moved.extend(carried_aboard(q, &parked, &to));
        moved.extend(turned_aboard([sin(f64::from(k) * 0.3), 0.1 * f64::from(k % 3), cos(f64::from(k) * 0.3)], &parked, &to));
    }
    held.all(&carried, &moved);
    let parts = [ShipPart::Ramp, ShipPart::Door].into_iter().chain((0..places().len()).map(ShipPart::Place));
    for (part, line) in parts.zip(&said) {
        let ours: Vec<&str> = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.0]].iter().map(|&to| does_to(part, to)).collect();
        let theirs: Vec<&str> = line.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(theirs, ours, "what the key does to {part:?}");
    }
    held.told("in its ramp's and door's way, its floors, aboard, over its plan level and turned; places and ways carried along");
    assert_eq!(held.off, 0);
}
