//! Worlds made from their seeds alone, eight at once; each made, kept and let go.
#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::stream::Stream;
use base::table::Id;
use world::map::crew::Crew;
use world::tiles::{LEVELS, Lists, SIDE, TILE, TileKey, TileNumbers, level_size};
use world::worlds::{Eye, Ground, Placed, Stage, Stand, Which, World, Worlds};

const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];

/// Beats, till it is so; a minute at most.
fn until(worlds: &mut Worlds, eyes: &[(Id<World>, Eye)], pool: &Pool, mut so: impl FnMut(&Worlds) -> bool) {
    let from = Instant::now();
    while !so(worlds) {
        if from.elapsed() > Duration::from_secs(60) {
            let each = worlds.ids().map(|id| worlds.get(id).unwrap());
            let stage = |s: &Stage| ["its facts alone", "its map", "its gate", "failed"][match s {
                Stage::Facts(_) => 0,
                Stage::Mapped(_) => 1,
                Stage::Placed(_) => 2,
                Stage::Failed => 3,
            }];
            panic!("it never came: {:?}", each.map(|w| (w.which.seed, stage(&w.stage), w.ready(), w.squares.told())).collect::<Vec<_>>());
        }
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Eight worlds made at once from their seeds: each gate's ground is its world's nought.
#[test]
fn a_gate_stands_at_nought() {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(8, 128, pool.threads());
    let from = Instant::now();
    let ids = SEEDS.map(|s| worlds.ask_at(Which::gate(s), Stand::Drawn, Need::Ahead, &pool).unwrap());
    until(&mut worlds, &[], &pool, |w| ids.iter().all(|id| w.get(*id).unwrap().ready()));
    println!("eight worlds ready in {:.0} ms", from.elapsed().as_secs_f64() * 1000.0);
    let mut ground = Ground::new(96);
    for id in ids {
        let w = worlds.get(id).unwrap();
        assert!(ground.hold(w.placed().unwrap(), [0.0, 1.0, 0.0], |k| w.squares.get(k)));
        let gate = ground.bed(w.placed().unwrap(), [0.0, 1.0, 0.0]);
        assert!(gate.abs() < 1e-6, "seed {}: the gate's ground at {gate}", w.which.seed);
    }
}

#[test]
fn worlds_come_and_go() {
    let pool = Pool::new(4);
    let mut worlds = Worlds::new(2, 64, 2);
    let a = worlds.ask(Which::gate(3000), Need::Ahead, &pool).unwrap();
    let b = worlds.ask(Which::gate(114), Need::Idle, &pool).unwrap();
    assert_eq!(worlds.ask(Which::gate(3000), Need::Ahead, &pool), Some(a), "asked for twice, it is the same");
    assert!(worlds.ask(Which::gate(41), Need::Ahead, &pool).is_none(), "there is room for two");
    assert!(matches!(worlds.get(b).unwrap().stage, Stage::Facts(_)), "its facts are there at once");
    worlds.let_go(b);
    assert!(worlds.get(b).is_none());
    let c = worlds.ask(Which::gate(6), Need::Ahead, &pool).unwrap();
    // A low flight round the first while the other is made: each has its gate's ground, and the first no more than its room.
    let mut t = 0.0f64;
    let from = Instant::now();
    while from.elapsed() < Duration::from_secs(20) && !([a, c].iter().all(|id| worlds.get(*id).unwrap().ready()) && worlds.get(a).unwrap().squares.told().let_go > 0) {
        t += 0.02;
        worlds.beat(&[(a, Eye { at: [t.cos(), 0.0, t.sin()], high: 500.0, reach: 1.0 })], &pool);
        std::thread::sleep(Duration::from_millis(2));
    }
    let (a, c) = (worlds.get(a).unwrap(), worlds.get(c).unwrap());
    assert!(a.ready() && c.ready(), "both are there to be come to");
    let told = a.squares.told();
    println!("{told:?}");
    assert!(told.let_go > 0 && told.ready <= 64);
}

/// How far apart two squares side by side are along their shared edge, m; none of their numbers wrong.
fn meet(p: &Placed, key: TileKey) -> f64 {
    let (mut lists, mut a, mut b, seed) = (Lists::default(), TileNumbers::default(), TileNumbers::default(), p.mapped.facts.seed);
    p.mapped.tile(key, &mut lists, &mut a);
    p.mapped.tile(TileKey { i: key.i + 1, ..key }, &mut lists, &mut b);
    assert!(a.land.iter().chain(&a.water).all(|v| v.is_finite()), "seed {seed} {key:?}");
    // (Its last cell and the one more: its neighbour's one before and its first.)
    let edge = (0..SIDE).flat_map(|r| [(r, 0), (r, 1)]);
    edge.fold(0.0, |apart, (row, side)| {
        let (x, y) = (a.land[4 * (row * SIDE + SIDE - 2 + side)], b.land[4 * (row * SIDE + side)]);
        assert!((-20_000.0..60_000.0).contains(&x), "seed {seed} {key:?}: {x} m high");
        apart.max(f64::from((x - y).abs()))
    })
}

/// Whatever the seed: its world is made whole, its gate on its ground; its squares meet with no hole between them; no number of them is wrong.
#[test]
fn any_seed_s_world_is_whole() {
    let pool = Pool::for_this_computer();
    let mut random = Stream::new(20_261_217, 2);
    let mut worlds = Worlds::new(6, 64, pool.threads());
    let (mut apart, mut gates, mut ground) = (0.0f64, 0, Ground::new(96));
    for _ in 0..10 {
        let ids: [_; 6] = core::array::from_fn(|_| worlds.ask(Which::gate((random.share() * f64::from(i32::MAX)) as u32), Need::Ahead, &pool).unwrap());
        until(&mut worlds, &[], &pool, |w| ids.iter().all(|id| w.get(*id).unwrap().ready()));
        let mut asked: Vec<(Id<World>, TileKey)> = Vec::new();
        for id in ids {
            let w = worlds.get(id).unwrap();
            let p = w.placed().unwrap();
            assert!(ground.hold(p, [0.0, 1.0, 0.0], |k| w.squares.get(k)));
            let here = ground.here(p, [0.0, 1.0, 0.0]);
            assert!(here.bed.abs() < 1e-6 && here.water < 0.0, "seed {}: its gate at {here:?}", w.which.seed);
            gates += usize::from(!p.gate.place.make_do);
            for level in 1..=LEVELS {
                let across = level_size(level) / TILE;
                let key =
                    TileKey { level, face: (random.share() * 6.0) as u32, i: (random.share() * f64::from(across - 1)) as u32, j: (random.share() * f64::from(across)) as u32 };
                asked.push((id, key));
            }
        }
        // (Side by side: a square of the first level is some 0.3 s, and these were three quarters of this test's time by one thread.)
        let each = Crew(Some(&pool)).few(asked.len(), |n| {
            let (w, key) = (worlds.get(asked[n].0).unwrap(), asked[n].1);
            meet(w.placed().unwrap(), key)
        });
        apart = each.into_iter().fold(apart, f64::max);
        ids.into_iter().for_each(|id| worlds.let_go(id));
    }
    println!("60 worlds, {gates} of their gates where a gate can stand; two squares' shared edge {apart} m apart at most");
    assert!(apart < 0.5 && gates > 50);
}
