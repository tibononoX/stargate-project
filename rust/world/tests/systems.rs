//! The weather's systems (docs/rust-weather-plan/19, weather 2a): how many there are and how often they come by, none unwound, none too near, the same for all.
#![allow(clippy::unwrap_used)]
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use world::given::Systems_;
use world::map::ways::{RAD, V3, cross, dot};
use world::weather::{Ground, Grounds};
use world::weather::systems::{Low, Lows, MOST, Made, Systems, apart, over, way};
use world::worlds::{Placed, Which, Worlds};

const EARTHS: u32 = 3000;
/// A day long past the epoch, h, and ten years of the Earth's.
const FROM: f64 = 480_000.0;
const YEARS: f64 = 10.0 * 8766.0;

fn world(seed: u32) -> (Arc<Placed>, Made) {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 64, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).unwrap();
    while !worlds.get(id).unwrap().ready() {
        worlds.beat(&[], &pool);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let made = p.weather();
    (p, made)
}
/// A world, its day, its size and its air made the Earth's: what the Earth's figures are held on.
fn earth() -> &'static (Arc<Placed>, Made) {
    static E: OnceLock<(Arc<Placed>, Made)> = OnceLock::new();
    E.get_or_init(|| {
        let (p, _) = world(EARTHS);
        let made = p.weather_of(6371.0, 24.0, 1.0);
        (p, made)
    })
}
fn each(made: &Made, p: &Placed, step: f64, hours: f64, mut see: impl FnMut(f64, &Systems)) {
    let (mut room, mut all) = (Lows::new(), Systems::new());
    for k in 0..(hours / step) as usize {
        let t = FROM + step * k as f64;
        made.at(&p.mapped.plan.weather, t, &mut room, &mut all);
        see(t, &all);
    }
}

/// Under a storm track a low passes every 3 to 4 days, counted over ten years at a dozen places of each half; six slots a ring, some 7 to 10 alive.
#[test]
fn a_low_passes_every_three_to_four_days() {
    let (p, made) = earth();
    let t = &made.tracks;
    assert_eq!(t.rings.iter().map(|r| r.slots).collect::<Vec<_>>(), [6, 6]);
    let mut passed = vec![std::collections::HashSet::new(); 24];
    let (mut alive, mut looks) = (0, 0);
    each(made, p, 3.0, YEARS, |t, all| {
        (alive, looks) = (alive + all.lows.len(), looks + 1);
        for (k, was) in passed.iter_mut().enumerate() {
            let r = &made.tracks.rings[k / 12];
            let here = way(r.steep(&made.tracks, t) + r.half * 3.0 * RAD, (k % 12) as f64 * 30.0 * RAD);
            was.extend(all.lows.iter().filter(|l| l.id.0 == k / 12 && l.deep > 5.0 && apart(l.at, here, 6371.0) < 1000.0).map(|l| l.id));
        }
    });
    let every: Vec<f64> = passed.iter().map(|s| YEARS / 24.0 / s.len() as f64).collect();
    for half in every.chunks(12) {
        let mean = 12.0 / half.iter().map(|e| 1.0 / e).sum::<f64>();
        println!("a low within 1000 km every {mean:.2} days in the mean, {:.1} to {:.1} by place", half.iter().fold(9e9f64, |a, b| a.min(*b)), half.iter().fold(0f64, |a, b| a.max(*b)));
        assert!((3.0..4.0).contains(&mean));
    }
    println!("{:.1} alive a ring in the mean", f64::from(alive as u32) / f64::from(looks) / 2.0);
}

/// Under 64 at once on an Earth; on any world, none left out of what the card is told.
#[test]
fn the_systems_are_few() {
    let mut worlds = vec![(earth(), 64)];
    let others: Vec<_> = [114, 41, 107].into_iter().map(world).collect();
    worlds.extend(others.iter().map(|w| (w, MOST)));
    for ((p, made), most) in worlds {
        let mut n = 0;
        each(made, p, 24.0, YEARS / 4.0, |_, all| n = n.max(all.len()));
        println!("{} rings of {:?}, {:.0} h a turn: {n} at once at most", made.tracks.rings.len(), made.tracks.rings.first().map(|r| r.slots), made.tracks.day);
        assert!(n <= most);
    }
}

/// Over its whole life each low winds one way and never back, no further than one comma; dying, it only pales; no two middles within 0.3 of a radius.
#[test]
fn none_unwinds_nor_lies_in_another() {
    let (p, made) = earth();
    let mut before: Vec<Low> = Vec::new();
    let mut dying = 0;
    each(made, p, 3.0, YEARS / 5.0, |_, all| {
        for (k, l) in all.lows.iter().enumerate() {
            assert!((0.0..=250.1 * RAD).contains(&l.wound));
            if let Some(b) = before.iter().find(|b| b.id == l.id) {
                assert!(l.wound >= b.wound - 1e-12 && l.off >= b.off - 1e-12, "{:?} unwound", l.id);
                assert!(l.age < 0.8 || (l.wound == b.wound || b.age < 0.8) && l.shown <= b.shown);
                assert!(apart(l.at, b.at, 6371.0) < 300.0, "{:?} leapt {:.0} km in 3 h", l.id, apart(l.at, b.at, 6371.0));
                dying += usize::from(l.shown < 1.0);
            }
            for o in &all.lows[..k] {
                let d = apart(l.at, o.at, 6371.0);
                assert!(d > 0.3 * l.radius.max(o.radius) || l.shown.min(o.shown) < 0.05, "{:?} and {:?} {d:.0} km apart", l.id, o.id);
            }
        }
        before.clone_from(&all.lows);
    });
    assert!(dying > 100);
}

/// Anything asked of any moment, by whoever, from whatever room and in whatever order, is the same; and none costs more than another.
#[test]
fn any_moment_is_the_same_for_all_at_one_cost() {
    let (p, made) = earth();
    let table = &p.mapped.plan.weather;
    let told = |room: &mut Lows, t: f64| {
        let (mut all, mut w) = (Systems::new(), Box::new(Systems_::zeroed()));
        made.at(table, t, room, &mut all);
        all.give(made, &mut w);
        base::bytemuck::bytes_of(&*w).to_vec()
    };
    let moments = [0.0, FROM, FROM + 0.5, 3.0 * FROM, 40.0 * FROM];
    let mut used = Lows::new();
    let first: Vec<_> = moments.iter().map(|t| told(&mut Lows::new(), *t)).collect();
    for (t, was) in moments.iter().zip(&first).rev() {
        assert!(told(&mut used, *t) == *was, "{t}");
    }
    let took = moments.map(|t| {
        let from = Instant::now();
        (0..40).for_each(|k| drop(told(&mut used, t + 7.0 * f64::from(k))));
        from.elapsed().as_secs_f64() * 25.0
    });
    println!("a moment's systems, ms, from the epoch to 40 times now: {took:.2?}");
    let (least, most) = (took.iter().fold(9e9f64, |a, b| a.min(*b)), took.iter().fold(0f64, |a, b| a.max(*b)));
    assert!(most < 4.0 * least + 1.0);
}

/// What they bring to a place never steps: from one minute to the next, and from one metre to the next.
#[test]
fn nothing_jumps() {
    let (p, made) = earth();
    // (A mild sea's skies, all over it.)
    let on = Ground { skies: [0.5, 0.25, 0.25, 0.05], falls: [0.08, 0.02, 0.7, 2.0], ..Ground::default() };
    let (mut room, mut all, mut w) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
    let mut worst = [0f32; 2];
    for k in 0..400 {
        let t = FROM + 97.0 * f64::from(k);
        let d = way((f64::from(k % 40) * 4.4 - 86.0) * RAD, f64::from(k) * 2.399);
        let mut at = |t: f64, d| {
            made.at(&p.mapped.plan.weather, t, &mut room, &mut all);
            all.give(made, &mut w);
            over(&p.numbers, &w, d, &on)
        };
        let (a, b) = (at(t, d), at(t + 1.0 / 60.0, d));
        let gone = |a: world::weather::systems::Over, b: world::weather::systems::Over| [a.low - b.low, a.middle - b.middle, a.high - b.high, a.tower - b.tower].iter().fold(0f32, |m, v| m.max(v.abs()));
        worst = [worst[0].max(gone(a, b)), worst[1].max((a.press - b.press).abs())];
        assert!(a.rain >= 0.0 && [a.low, a.middle, a.high, a.tower].iter().all(|v| (0.0..=1.0).contains(v)), "{a:?}");
    }
    println!("in a minute: {:.3} of a cover, {:.2} hPa at most", worst[0], worst[1]);
    assert!(worst[0] < 0.15 && worst[1] < 0.6);
    // (And from one place to the next, 500 m on, all round and through every low there is.)
    made.at(&p.mapped.plan.weather, FROM, &mut room, &mut all);
    all.give(made, &mut w);
    let step = 0.5 / 6371.0;
    let mut most = 0f32;
    for l in &all.lows {
        for k in 0..6000 {
            let (r, a) = (3.5 * l.radius / 6371.0 * (f64::from(k) / 6000.0).sqrt(), f64::from(k) * 2.399_963);
            let (lat, lon) = (world::weather::systems::latitude_of(l.at) + r * a.sin(), world::weather::systems::longitude_of(l.at) + r * a.cos());
            let [here, on] = [0.0, step].map(|s| over(&p.numbers, &w, way(lat + 0.6 * s, lon + 0.8 * s), &on));
            most = most.max([here.low - on.low, here.middle - on.middle, here.high - on.high, here.tower - on.tower].iter().fold(0f32, |m, v| m.max(v.abs())));
        }
    }
    println!("in 500 m: {most:.3} of a cover at most");
    // (A line of towers ends within some km; its map's points are 18 km apart.)
    assert!(most < 0.12);
}
/// Storms raise the wind at the ground: a cyclone's blows hard at its eye's wall, hardly in its eye, and is spent at its edge; a low's blows harder than its belt; both turn round
/// their middle the way their half of the world has it, and in to it.
#[test]
fn storms_blow_at_the_ground() {
    let (p, made) = earth();
    let table = &p.mapped.plan.weather;
    let grounds = Grounds::new(table, 0.0);
    let (mut seen, mut hard) = ([0; 2], 0);
    let alone = |all: &Systems, c: V3| all.lows.iter().all(|l| apart(l.at, c, 6371.0) > 1.5 * l.radius);
    each(made, p, 203.0, YEARS / 4.0, |_, all| {
        let mut told = Box::new(<Systems_ as Zeroable>::zeroed());
        all.give(made, &mut told);
        // (So many of its radii out of a middle, downstream: how hard it blows, how much of that round it as a low turns, how much in to it.)
        let blows = |at: V3, down: V3, hand: f64, radius: f64, u: f64| {
            let a = u * radius / 6371.0;
            let [d, out]: [V3; 2] = [[a.cos(), a.sin()], [-a.sin(), a.cos()]].map(|[c, s]| core::array::from_fn(|k| at[k] * c + down[k] * s));
            let v = over(&p.numbers, &told, d, &grounds.at(d)).wind.map(f64::from);
            let round = cross(d, out).map(|c| c * hand);
            (base::sums::length(v), dot(v, round), -dot(v, out))
        };
        for c in all.cyclones.iter().filter(|c| c.shown > 0.95 && c.deep > 40.0 && alone(all, c.at)) {
            // (Its own: the mean of its two sides, what always blows there going with one and against the other.)
            let own = |u: f64| {
                let [a, b] = [1.0, -1.0].map(|s| blows(c.at, c.down.map(|v| v * s), c.hand, c.radius, u));
                [(a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0]
            };
            let (eye, wall, edge) = (blows(c.at, c.down, c.hand, c.radius, 0.0).0, own(0.08), own(0.9));
            assert!(wall[0] > 20.0 && wall[0] < 70.0 && wall[1] > 0.2 * wall[0] && wall[1] < 0.7 * wall[0], "{c:?}: {wall:?}");
            assert!(eye < 16.0 && edge[0] < 0.4 * wall[0], "{c:?}: {eye:?}, {edge:?}");
            seen[0] += 1;
        }
        for l in all.lows.iter().filter(|l| l.deep > 40.0) {
            let sides = [1.0, -1.0].map(|s| blows(l.at, l.down.map(|c| c * s), l.hand, l.radius, 0.9));
            // (Its belt's own wind goes with one side and against the other: both together, its own.)
            seen[1] += 1;
            hard += usize::from(sides[0].1 + sides[1].1 > 8.0 && sides[0].2 + sides[1].2 > 0.0);
        }
    });
    // (Not every one: another low close by may blow against it.)
    println!("{seen:?} looked at, {hard} lows of them turn as they should");
    assert!(seen[0] > 20 && seen[1] > 80 && hard as f64 > 0.8 * f64::from(seen[1]), "{seen:?}, {hard}");
}
