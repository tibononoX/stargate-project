//! Walked about in the puddle jumper in flight, its nose any way round: he never crouches unless asked, and no place in it holds him (the owner,
//! 2026-12-25: "Prevent the character from automatically crouching in the jumper ... it shouldn't impair moving inside or let you get stuck").
use base::sums::length;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::hull::make_jumper;
use forms::jumper::ramp::hinge;
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::{ShipSolid, solid_now, solid_of};
use forms::jumper::told::{Parked, into_ship, out_of_ship, turn_of};
use sim::aboard::lamps::{LAMPS_ALL, LAMPS_OUT, lamps_asked};
use sim::aboard::{blocks_near, down, floor_at, floors_near};
use sim::foot::{Ground, Input, Mover, Pace, RADIUS, Solid, moved};
use sim::ship::STANDS;

const NONE: f64 = -30.0;
/// The jumper with its ramp up and its door so far open, turned so.
struct Ship {
    solid: ShipSolid,
    now: forms::jumper::solid::plate::Now,
    p: Parked,
}
impl Ship {
    fn round(&self, [x, z]: [f64; 2]) -> (Vec<Solid>, Vec<Solid>) {
        (floors_near(&self.now.floors, &self.p, [0.0; 2], [x, z], 1.0), blocks_near(&self.now.boxes, &self.p, [0.0; 2], [x, z], 1.0))
    }
    fn earth(&self, x: f64, z: f64) -> f64 {
        floor_at(&self.now.floors[..self.now.floors.len() - self.solid.tops.len()], &self.p, x, z).max(NONE)
    }
    /// What hangs lower than he is tall over where he crouched, in the jumper's own frame, and how high he stood over its floor.
    fn says(&self, m: &Mover, blocks: &[Solid]) {
        let floor = 40.0 + STANDS + floor();
        for s in blocks {
            let near = m.x > s.x0 - RADIUS && m.x < s.x1 + RADIUS && m.z > s.z0 - RADIUS && m.z < s.z1 + RADIUS;
            if let Some(low) = s.low.filter(|low| near && *low > m.y + 0.9 && *low < m.y + sim::foot::TALL) {
                let [a, b] = [[s.x0, s.z0], [s.x1, s.z1]].map(|[x, z]| into_ship(&self.p, [x, 40.0, z], false));
                let him = into_ship(&self.p, [m.x, 40.0, m.z], false);
                println!(
                    "LOW at {:.2},{:.2}, {:.2} over the floor: {:.2}..{:.2} across, {:.2}..{:.2} along, from {:.2} to {:.2} over it, outline {}",
                    him[0],
                    him[2],
                    m.y - floor,
                    a[0],
                    b[0],
                    a[2],
                    b[2],
                    low - floor,
                    s.top0 - floor,
                    s.poly.is_some()
                );
            }
        }
    }
    /// Him `beats` later, asked to go `way` (across it, along it) all the while; whether he crouched meanwhile.
    fn goes(&self, mut m: Mover, way: [f64; 2], beats: usize) -> (Mover, bool) {
        let [x, _, z] = out_of_ship(&Parked { at: [0.0; 3], ..self.p }, [way[0], 0.0, way[1]]);
        let (input, mut crouched) = (Input { x, z, pace: Pace::Run, jump: false, crouch: false, faces: None }, false);
        // (What is round him looked for again once he has gone 0.4 m: it reaches a metre.)
        let (mut at, mut near) = ([m.x, m.z], self.round([m.x, m.z]));
        for _ in 0..beats {
            if length([m.x - at[0], m.z - at[1]]) > 0.4 {
                (at, near) = ([m.x, m.z], self.round([m.x, m.z]));
            }
            let (solids, blocks) = &near;
            m = moved(&m, &input, &Ground { earth: &|x, z| self.earth(x, z), solids, blocks }, 1.0 / 60.0, 1.0);
            if m.crouched && !crouched {
                self.says(&m, blocks);
            }
            crouched |= m.crouched;
        }
        (m, crouched)
    }
}

#[test]
fn he_walks_all_over_the_cabin_upright_and_free() {
    let solid = solid_of(&make_jumper(&SHAPE, 0), STANDS, down());
    let mut wrong = Vec::new();
    for (turned, door) in [(0.0, 1.0), (0.4, 1.0), (0.785, 1.0), (0.785, 0.0), (1.3, 1.0), (2.5, 1.0)] {
        let ship = Ship { now: solid_now(&solid, 0.0, door), solid: solid.clone(), p: Parked { at: [3.0, 40.0, -7.0], turn: turn_of(turned) } };
        let (feet, mut stood, mut ducked, mut stuck, mut unlit) = (40.0 + STANDS + floor(), 0, 0, 0, 0);
        println!("turned {turned}, its door {door}:");
        for k in 0..((bulkhead_at() + 3.6 - hinge()[1]) / 0.1) as usize {
            let mut line = String::new();
            for i in -11..=11 {
                let own = [f64::from(i) * 0.1, 0.0, hinge()[1] + 0.05 + k as f64 * 0.1];
                let [x, _, z] = out_of_ship(&ship.p, own);
                let (solids, blocks) = ship.round([x, z]);
                let g = Ground { earth: &|x, z| ship.earth(x, z), solids: &solids, blocks: &blocks };
                if (g.surface_at(x, z, feet + 0.3) - feet).abs() > 0.25 || !g.fits(x, z, feet, RADIUS - 0.05) {
                    line.push('#');
                    continue;
                }
                stood += 1;
                unlit += usize::from(own[2] > hinge()[1] && lamps_asked(LAMPS_OUT, &ship.p, [x, feet, z], false) == LAMPS_OUT);
                let from = Mover::standing([x, g.surface_at(x, z, feet + 0.3), z], 0.0);
                let (mut low, mut far) = (false, 0.0_f64);
                for way in [[1.0, 0.0], [0.7, 0.7], [0.0, 1.0], [-0.7, 0.7], [-1.0, 0.0], [-0.7, -0.7], [0.0, -1.0], [0.7, -0.7]] {
                    let (m, down) = ship.goes(from, way, 15);
                    low |= down;
                    far = far.max(length([m.x - x, m.z - z]));
                }
                ducked += usize::from(low);
                stuck += usize::from(far < 0.2);
                line.push(if far < 0.2 {
                    'S'
                } else if low {
                    'c'
                } else {
                    '.'
                });
            }
            println!("{line}");
        }
        // (From where one stands up from the cockpit's seats to the ramp's hinge and back, its door open.)
        let [x, y, z] = out_of_ship(&ship.p, [0.0, STANDS + floor(), bulkhead_at() + 1.25]);
        let (aft, a) = ship.goes(Mover::standing([x, y, z], 0.0), [0.0, -1.0], 150);
        let (fore, b) = ship.goes(aft, [0.0, 1.0], 150);
        let along = |m: &Mover| into_ship(&ship.p, [m.x, m.y - STANDS, m.z], false)[2];
        println!(
            "{stood} places, {ducked} where he crouches, {stuck} that hold him, {unlit} where it stays dark; aft to {:.2} (hinge {:.2}, wall {:.2}), back to {:.2}",
            along(&aft),
            hinge()[1],
            bulkhead_at(),
            along(&fore)
        );
        if stood < 100 || ducked + stuck + unlit > 0 || a || b || (door > 0.5 && (along(&aft) > hinge()[1] + 1.0 || along(&fore) < bulkhead_at() + 1.0)) {
            wrong.push((turned, door));
        }
    }
    assert!(wrong.is_empty(), "turned so, its door so: {wrong:?}");
}

/// On the ground all round it, even against its nose or its ramp shut, none of its lamps are asked for, lit already or not (the owner, 2026-12-25:
/// "walking in front of the jumper, outside, seems to power it up, it shouldn't").
#[test]
fn it_stays_dark_for_who_walks_round_it() {
    let (wide, long) = (0.5 * sim::ship::WIDE, 0.5 * sim::ship::LONG);
    for turned in [0.0, 0.785, 2.5] {
        let p = Parked { at: [3.0, 40.0, -7.0], turn: turn_of(turned) };
        for (i, k) in (-30..=30).flat_map(|i| (-80..=80).map(move |k| (i, k))) {
            let (x, z) = (f64::from(i) * 0.1, f64::from(k) * 0.1);
            // (Round its hull, and behind it as near as its shut ramp's foot.)
            if x.abs() < wide && z < long && z > hinge()[1] - RADIUS {
                continue;
            }
            for up in [-0.15, 0.0, 0.15] {
                let feet = out_of_ship(&p, [x, up, z]);
                for was in [LAMPS_OUT, LAMPS_ALL] {
                    assert_eq!(lamps_asked(was, &p, feet, false), LAMPS_OUT, "turned {turned}, {x:.1} across, {z:.1} along, {up} up");
                }
            }
        }
    }
}
