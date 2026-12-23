//! Worlds made from their seeds alone, eight at once: the ground at 48 places of each against today's (tools/today/answers/samples.ts), its height, its water,
//! its climate, its cover; each made, kept and let go.
#![allow(clippy::unwrap_used)]

#[path = "common/stand.rs"]
mod stand;

use stand::{Apart, cells_of, compared};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::stream::Stream;
use base::table::Id;
use today::{Value, lines};
use world::map::crew::Crew;
use world::numbers::covers::COVERS;
use world::patch::stand::Maker;
use world::patch::trees::{Tile, What};
use world::tiles::{LEVELS, Lists, SIDE, TILE, TileKey, TileNumbers, level_size};
use world::worlds::{Eye, Facts, Ground, Mapped, Placed, Stage, Stand, Which, World, Worlds};

const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];

fn real(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn way(v: &Value) -> [f64; 3] {
    core::array::from_fn(|k| real(&v[k]))
}
/// Beats, till it is so; a minute at most.
fn until(worlds: &mut Worlds, eyes: &[(Id<World>, Eye)], pool: &Pool, mut so: impl FnMut(&Worlds) -> bool) {
    let from = Instant::now();
    while !so(worlds) {
        if from.elapsed() > Duration::from_secs(60) {
            panic!("it never came: {:?}", worlds.ids().map(|id| worlds.get(id).unwrap().squares.told()).collect::<Vec<_>>());
        }
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_world_s_ground_is_today_s() {
    let pool = Pool::for_this_computer();
    // (Today's land, without its mountains' ranges, 9b, i: what is held to today's game.)
    let mut worlds = Worlds::new(8, 128, pool.threads()).as_today(true);
    let from = Instant::now();
    let ids = SEEDS.map(|s| worlds.ask_at(Which::gate(s), Stand::said(today::gate(s)), Need::Ahead, &pool).unwrap());
    until(&mut worlds, &[], &pool, |w| ids.iter().all(|id| w.get(*id).unwrap().ready()));
    println!("eight worlds ready in {:.0} ms", from.elapsed().as_secs_f64() * 1000.0);
    let mut ground = Ground::new(96);
    for id in ids {
        let w = worlds.get(id).unwrap();
        assert!(ground.hold(w.placed().unwrap(), [0.0, 1.0, 0.0], |k| w.squares.get(k)));
        let gate = ground.bed(w.placed().unwrap(), [0.0, 1.0, 0.0]);
        assert!(gate.abs() < 1e-6, "seed {}: the gate's ground at {gate}", w.which.seed);
    }
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let mut apart: BTreeMap<&str, Vec<(f64, u32, usize)>> = BTreeMap::new();
    let (mut covers, mut many, mut took) = (Vec::new(), 0u32, 0.0);
    for (seed, id) in SEEDS.into_iter().zip(ids) {
        let mut told = lines(&format!("places/{seed}.jsonl")).unwrap();
        let sea = real(&told.remove(0)["sea"]);
        for (n, p) in told.iter().enumerate() {
            let d = way(&p["way"]);
            let at = worlds.get(id).unwrap().placed().unwrap().globe.to_map(d);
            until(&mut worlds, &[(id, Eye { at, high: 0.0, reach: 0.4 })], &pool, |w| ground.hold(w.get(id).unwrap().placed().unwrap(), d, |k| w.get(id).unwrap().squares.get(k)));
            let w = worlds.get(id).unwrap().placed().unwrap();
            let from = Instant::now();
            let g = ground.here(w, d);
            took += from.elapsed().as_secs_f64();
            many += 1;
            let mut put = |name, today: f64, here: f64| apart.entry(name).or_default().push(((today - here).abs(), seed, n));
            let (c, water, high) = (&p["climate"], &p["waters"], real(&p["ground"][40][0]));
            // (Over its sea: today's answers have their gate's ground read off the whole map alone.)
            // (A world without water is drawn no lower than its old sea's level, and walked on there: today's `groundAt`, where this is its `heightAt`.)
            let dry = w.numbers.kit_.x > 0.5;
            let over = if dry { (high - sea).max(0.0) } else { high - sea };
            put("height", over, g.bed - w.globe.land[0]);
            put("depth", if dry { -20.0 } else { real(&water["depth"]).max(-20.0) }, g.water.max(-20.0));
            put("salt", real(&water["salt"]), f64::from(g.salt));
            put("rain", real(&c["rain"]), f64::from(g.rain));
            put("half", real(&c["half"]), f64::from(g.half));
            put("summer", real(&c["summer"]) - real(&c["lapse"]) * (over + sea), f64::from(g.summer));
            // (Its covers as the grass on it reads them, their borders soft over half a metre and over ten: where today's place is not under water,
            // which today tells bare rock.)
            if dry || real(&water["depth"]) < -0.5 {
                for (k, wide) in [(0, 0.5), (1, 10.0)] {
                    let (today, ours) = (&p["covers"][k], ground.covers(w, d, wide));
                    let off = (0..32).map(|c| (real(&today["shares"][c]) - f64::from(ours.shares[c])).abs()).fold(0.0, f64::max);
                    put(if k == 0 { "covers over 0.5 m" } else { "covers over 10 m" }, 0.0, off);
                    put("north", real(&today["north"]), f64::from(ours.north));
                    put("thin", real(&today["thin"]), f64::from(ours.thin));
                }
            }
            let shares = p["covers"][0]["shares"].as_array().unwrap();
            let most = (0..32).fold(0, |m, k| if real(&shares[k]) > real(&shares[m]) { k } else { m });
            // (Under water today tells the grass bare rock: no cover is asked there.)
            if (dry || real(&water["depth"]) < -0.03) && COVERS[most] != g.cover {
                covers.push((seed, n, COVERS[most], g.cover));
            }
        }
    }
    println!("{many} places, {:.0} us each", took * 1e6 / f64::from(many));
    for (name, v) in &mut apart {
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("  {name}: {:.1e} on average, the worst {:?}", v.iter().map(|v| v.0).sum::<f64>() / v.len() as f64, &v[..4]);
    }
    println!("  other covers: {covers:?}");
    assert!(covers.len() * 100 < many as usize);
    // (The covers the grass reads: but for the few places whose cover is another, as above, today's; how far north and how thinned, today's.)
    for (name, most) in [("covers over 0.5 m", 0.05), ("covers over 10 m", 0.1)] {
        assert!(apart[name][apart[name].len() / 100 + 1].0 < most, "{name}");
    }
    assert!(apart["north"][0].0 < 1e-5 && apart["thin"][0].0 < 1e-3, "north, thin");
    for (name, most) in [("height", 0.08), ("depth", 0.08), ("salt", 0.01), ("rain", 0.01), ("half", 0.01), ("summer", 0.05)] {
        assert!(apart[name][0].0 < 2.0 * most, "{name}");
        assert!(apart[name][many as usize / 100].0 < most, "{name}");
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

/// Whatever the seed: its world is made whole, its gate on its ground; its squares meet with no hole between them; no number of them is wrong.
#[test]
fn any_seed_s_world_is_whole() {
    let pool = Pool::for_this_computer();
    let mut random = Stream::new(20_261_217, 2);
    let mut worlds = Worlds::new(6, 64, pool.threads());
    let (mut lists, mut a, mut b) = (Lists::default(), TileNumbers::default(), TileNumbers::default());
    let (mut apart, mut gates, mut ground) = (0.0f64, 0, Ground::new(96));
    for _ in 0..10 {
        let ids: [_; 6] = core::array::from_fn(|_| worlds.ask(Which::gate((random.share() * f64::from(i32::MAX)) as u32), Need::Ahead, &pool).unwrap());
        until(&mut worlds, &[], &pool, |w| ids.iter().all(|id| w.get(*id).unwrap().ready()));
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
                p.mapped.tile(key, &mut lists, &mut a);
                p.mapped.tile(TileKey { i: key.i + 1, ..key }, &mut lists, &mut b);
                assert!(a.land.iter().chain(&a.water).all(|v| v.is_finite()), "seed {} {key:?}", w.which.seed);
                // (Its last cell and the one more: its neighbour's one before and its first.)
                for (row, side) in (0..SIDE).flat_map(|r| [(r, 0), (r, 1)]) {
                    let (x, y) = (a.land[4 * (row * SIDE + SIDE - 2 + side)], b.land[4 * (row * SIDE + side)]);
                    assert!((-20_000.0..60_000.0).contains(&x), "seed {} {key:?}: {x} m high", w.which.seed);
                    apart = apart.max(f64::from((x - y).abs()));
                }
            }
            worlds.let_go(id);
        }
    }
    println!("60 worlds, {gates} of their gates where a gate can stand; two squares' shared edge {apart} m apart at most");
    assert!(apart < 0.5 && gates > 50);
}

/// Trees and stones from a world's seed alone: its map, its squares, what each tile is given and its rules, all made here.
#[test]
fn what_stands_by_a_seed_alone_is_today_s() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let pool = Pool::for_this_computer();
    let (mut all, mut maker, mut made, mut ground) = (BTreeMap::<&str, Apart>::new(), Maker::default(), Vec::new(), Ground::new(96));
    let (mut lists, mut took, mut many) = (Lists::default(), 0.0, 0u32);
    for seed in SEEDS {
        // (Today's land, without its mountains' ranges, 9b, i.)
        let facts = Facts { ranges: false, ..Facts::new(Which::gate(seed)).unwrap() };
        let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::said(today::gate(seed)), Crew(Some(&pool)));
        for k in 1..12 {
            for (what, name) in [(What::Trees, "trees"), (What::Big, "big"), (What::Small, "small")] {
                let v = today::value(&format!("places/{seed}/{k}.{name}.numbers.json")).unwrap();
                let tile = Tile { face: real(&v["told"]["u_face"][0]) as usize, i: real(&v["ti"]) as i32, j: real(&v["tj"]) as i32, what };
                let mut keys = Vec::new();
                p.lattice.reads(tile, &mut keys);
                let squares: Vec<_> = keys
                    .iter()
                    .map(|key| {
                        let mut t = TileNumbers::default();
                        p.mapped.tile(*key, &mut lists, &mut t);
                        (*key, t)
                    })
                    .collect();
                assert!(ground.hold_for(&p, tile, |k| squares.iter().find(|t| t.0 == k).map(|t| &t.1)));
                let from = Instant::now();
                maker.make(&p.globe, tile, real(&v["told"]["u_high"][0]), ground.read(&p), &mut made);
                took += from.elapsed().as_secs_f64();
                many += 1;
                let first = [tile.i as usize * 64, tile.j as usize * 64];
                compared(name, &cells_of(&format!("places/{seed}/{k}.{name}.u32")), &made, first, all.entry(name).or_default());
            }
        }
    }
    println!("{many} tiles, {:.1} ms each", took * 1000.0 / f64::from(many));
    for (what, t) in &all {
        println!("  {what}: {t:?}");
        assert!((t.missing + t.added + t.other) * 100 < t.today, "{what}: {t:?}");
    }
}
