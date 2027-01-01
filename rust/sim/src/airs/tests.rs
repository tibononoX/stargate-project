use super::*;
use crate::craft::{ALL, Craft};

/// Two rooms of 15 and 10 m³: a ramp on the second, a door between them.
const TWO: Airs = Airs {
    rooms: &[Room { name: "fore", holds: 10.0 }, Room { name: "aft", holds: 15.0 }],
    holes: &[Hole { of: 1, to: None, wide: 3.0, by: [0.0, 1.0] }, Hole { of: 1, to: Some(0), wide: 1.4, by: [0.0, 1.0] }],
};
const DT: f64 = 1.0 / 60.0;
fn goes(h: &mut Held, open: [f64; 2], outside: Option<&Gas>, makes: bool, s: f64) {
    for _ in 0..(s / DT).round() as usize {
        h.beat(&TWO, &open, outside, makes, DT);
    }
}
fn moles(h: &Held) -> f64 {
    TWO.rooms.iter().zip(h.rooms).map(|(r, g)| r.holds * g.all()).sum()
}

#[test]
fn what_is_kept_is_the_earths_air() {
    assert!((KEPT.hpa() - 1013.25).abs() < 2.0 && (KEPT.density() - 1.204).abs() < 0.01 && (KEPT.sound() - 343.0).abs() < 2.0, "{} {} {}", KEPT.hpa(), KEPT.density(), KEPT.sound());
}
/// Between two rooms nothing is lost or made, whatever they hold, and they come to one pressure.
#[test]
fn nothing_is_lost_and_two_rooms_come_to_one_pressure() {
    let mut h = Held::default();
    h.rooms[0] = VOID;
    h.rooms[1].of[3] = 5.0;
    let (was, co2) = (moles(&h), h.rooms[1].of[3] * 15.0);
    goes(&mut h, [0.0, 1.0], Some(&VOID), false, 3.0);
    assert!((moles(&h) - was).abs() < 1e-9 * was && (h.rooms[0].of[3] * 10.0 + h.rooms[1].of[3] * 15.0 - co2).abs() < 1e-9 * co2);
    assert!((h.rooms[0].hpa() / h.rooms[1].hpa() - 1.0).abs() < 1e-3, "{} {}", h.rooms[0].hpa(), h.rooms[1].hpa());
}
#[test]
fn a_shut_door_holds() {
    let mut h = Held::default();
    goes(&mut h, [1.0, 0.0], Some(&VOID), true, 20.0);
    assert!(h.rooms[1].hpa() < 0.01 && (h.rooms[0].hpa() - KEPT.hpa()).abs() < 1e-6, "{} {}", h.rooms[0].hpa(), h.rooms[1].hpa());
    // (The door opened then: what the cockpit had goes too.)
    goes(&mut h, [1.0, 1.0], Some(&VOID), true, 5.0);
    assert!(h.rooms[0].hpa() < 1.0);
}
/// By the flow through a hole at the speed of sound: a third of it left (1/e) after its volume over 0.65 of the hole at 198 m/s.
#[test]
fn a_room_empties_as_fast_as_the_hole_lets_it() {
    for (wide, dt) in [(1e-4, 0.5), (0.02, DT), (0.2, DT)] {
        let (mut h, mut s) = (Held::default(), 0.0);
        while h.rooms[1].all() > KEPT.all() / std::f64::consts::E {
            h.beat(&TWO, &[wide / 3.0, 0.0], Some(&VOID), false, dt);
            s += dt;
        }
        let due = 15.0 / (0.65 * wide * 198.5);
        assert!((s / due - 1.0).abs() < 0.03, "{wide} m²: {s} s, {due} due");
    }
}
/// However wide the hole and long the beat, never under nothing, never past what is outside.
#[test]
fn it_never_goes_past() {
    let thick = Gas { of: KEPT.of.map(|n| 3.0 * n), kelvin: 400.0 };
    for (outside, dt) in [(VOID, 2.0), (thick, 2.0), (thick, DT), (VOID, 1e-4)] {
        let mut h = Held::default();
        for _ in 0..50 {
            h.beat(&TWO, &[1.0, 1.0], Some(&outside), true, dt);
            for r in &h.rooms[..2] {
                assert!(r.of.iter().all(|n| *n >= 0.0) && r.hpa().is_finite() && r.kelvin.is_finite() && r.hpa() <= thick.hpa() * 1.001, "{r:?}");
            }
        }
    }
}
/// Its ramp down on a world whose air is as thick but another: the room comes to have that; shut again, the ship makes its own, and with its power off keeps what it has.
#[test]
fn a_worlds_air_comes_in_and_the_ship_makes_its_own_again() {
    let other = Gas { of: [0.0, 0.0, 0.0, 41.0, 0.0, 0.0, 0.0], kelvin: 280.0 };
    let mut h = Held::default();
    goes(&mut h, [1.0, 0.0], Some(&other), true, 240.0);
    assert!(h.rooms[1].of[3] > 0.9 * h.rooms[1].all() && h.rooms[0].of[3] < 1e-9, "{:?}", h.rooms);
    let kept = h.rooms[1];
    goes(&mut h, [0.0, 0.0], Some(&other), false, 60.0);
    assert_eq!(h.rooms[1], kept);
    goes(&mut h, [0.0, 0.0], Some(&other), true, 120.0);
    assert!((h.rooms[1].hpa() - KEPT.hpa()).abs() < 2.0 && h.rooms[1].of[3] < 0.1);
}
/// Under water nothing goes in or out by its ramp.
#[test]
fn under_water_it_keeps_its_air() {
    let mut h = Held::default();
    goes(&mut h, [1.0, 0.0], None, true, 10.0);
    assert!((h.rooms[1].hpa() - KEPT.hpa()).abs() < 1e-6 && h.goes == [0.0; HOLES]);
}
/// Before a door is opened it is known which rooms would be left without air: none behind a shut door, all that are open to the void; a room emptied and shut takes half of the next one's, no more; none
/// where there is air outside, nor under water. And it is what then comes.
#[test]
fn it_is_known_which_rooms_a_door_would_empty() {
    let mut h = Held::default();
    let of = |h: &Held, open: [f64; 2], k: usize, out: Option<&Gas>| h.empties(&TWO, &open, k, out)[..2].to_vec();
    assert_eq!(of(&h, [0.0, 0.0], 0, Some(&VOID)), [false, true]);
    assert_eq!(of(&h, [0.0, 1.0], 0, Some(&VOID)), [true, true]);
    assert_eq!((of(&h, [0.0, 1.0], 0, Some(&KEPT)), of(&h, [0.0, 1.0], 0, None)), (vec![false; 2], vec![false; 2]));
    assert_eq!(of(&h, [0.0, 0.0], 1, Some(&VOID)), [false, false]);
    goes(&mut h, [1.0, 0.0], Some(&VOID), false, 20.0);
    assert_eq!(of(&h, [1.0, 0.0], 1, Some(&VOID)), [true, false], "the one with nothing left has nothing to lose");
    let to = h.settles(&TWO, &[0.0, 1.0], Some(&VOID));
    assert!((to[0] - 0.4 * KEPT.hpa()).abs() < 1.0 && to[0] == to[1] && of(&h, [0.0, 0.0], 1, Some(&VOID)) == [false, false], "{to:?}");
    goes(&mut h, [0.0, 1.0], Some(&VOID), false, 5.0);
    assert!((0..2).all(|r| (h.rooms[r].hpa() - to[r]).abs() < 2.0), "{:?} {to:?}", h.rooms);
    assert!(thin(700.0) == 0.0 && thin(300.0) == 1.0 && thin(420.0) == 0.5);
}
#[test]
fn a_way_is_as_open_as_its_least_open_door() {
    assert_eq!(TWO.ways(&[0.4, 0.9], None)[..2], [0.4, 0.4]);
    assert_eq!(TWO.ways(&[1.0, 0.0], None)[..2], [0.0, 1.0]);
    assert_eq!(TWO.ways(&[1.0, 0.3], Some(1))[..2], [0.3, 1.0]);
}
/// Every ship's rooms and openings are told right: a hatch on the outside first, a door between its rooms next; as big as its model has them.
#[test]
fn each_ships_are_as_its_model_has_them() {
    let mut off = Vec::new();
    for c in ALL {
        let (p, name) = (&c.spec().plan, c.spec().name);
        let (rooms, holes) = (p.airs.rooms, p.airs.holes);
        assert!(rooms.len() == 2 && p.air_at.len() == 2 && holes.len() == p.doors.len() && holes[0].to.is_none() && holes[1].to.is_some(), "{name}");
        let (holds, wide) = measured(c);
        for (r, m) in rooms.iter().zip(holds) {
            if (r.holds / m - 1.0).abs() > 0.1 {
                off.push(format!("{name}, its {}: {} m³ told, {m:.1} by its model", r.name, r.holds));
            }
        }
        for (h, m) in holes.iter().zip(wide) {
            if (h.wide / m - 1.0).abs() > 0.1 {
                off.push(format!("{name}, an opening: {} m² told, {m:.2} by its model", h.wide));
            }
        }
        assert!([0, 1].map(|k| p.room_of(p.wall[0] + [0.5, -0.5][k])) == [Some(0), Some(1)] && p.room_of(-9.0) == if c == Craft::Jumper { None } else { Some(1) });
    }
    assert!(off.is_empty(), "{off:#?}");
}
/// What a ship's rooms hold, empty, m³, and how big its hatch's way in and its door's are, m², by its model.
fn measured(c: Craft) -> ([f64; 2], [f64; 2]) {
    let sum = |[a, b]: [f64; 2], f: &dyn Fn(f64) -> f64| (0..400).map(|k| f(a + (b - a) * (f64::from(k) + 0.5) / 400.0)).sum::<f64>() * (b - a) / 400.0;
    // (Half a section's outline from its foot up, both sides of it.)
    let both = |line: &[[f64; 2]]| line.windows(2).map(|w| (w[0][0] + w[1][0]) * (w[1][1] - w[0][1]).abs()).sum::<f64>();
    match c {
        Craft::Jumper => {
            use forms::jumper::{bulkhead::PASSAGE, cabin::bulkhead_at, hull::measures::headlight, ramp, room, shape::SHAPE};
            let line: Vec<_> = room::WALL.into_iter().chain(room::VAULT).collect();
            let wide = |y: f64| line.windows(2).find(|w| y < w[1][1]).map_or(0.0, |w| 2.0 * (w[0][0] + (w[1][0] - w[0][0]) * (y - w[0][1]) / (w[1][1] - w[0][1])));
            // (Its windshield leans back from its lip.)
            let (nose, floor, wall) = (headlight().at[2], forms::jumper::cabin::floor(), bulkhead_at());
            let glass = |y: f64| nose - SHAPE.nose_run * ((y + floor - SHAPE.lip) / (SHAPE.tall - SHAPE.lip)).max(0.0);
            let door = ramp::doorway(ramp::FOOT);
            let area = 0.5 * (0..door.len()).map(|i| (door[i], door[(i + 1) % door.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs();
            ([sum([0.0, 2.04], &|y| wide(y) * (glass(y) - wall)), both(&line) * (wall - ramp::hinge()[1])], [area, 2.0 * PASSAGE.half * PASSAGE.high])
        }
        Craft::Teltak => {
            use forms::teltak::{bulkhead, room, shape::SCALE};
            let [low, high] = room::floors();
            let area = |z: f64| {
                let (mut s, floor) = (room::section(z), if z < high.along[0] { low.high } else { high.high });
                s[0][1] = floor;
                both(&s)
            };
            let hatch = both(&[[0.325, -0.020], [0.772, room::LEDGE], [0.526, room::FLOOR]]);
            (
                [sum([bulkhead::AT, high.along[1]], &area) * SCALE.powi(3), sum([low.along[0], bulkhead::AT], &area) * SCALE.powi(3)],
                [hatch * SCALE * SCALE, 2.0 * bulkhead::DOOR[1] * (bulkhead::DOOR_HIGH - room::FLOOR) * SCALE * SCALE],
            )
        }
    }
}
