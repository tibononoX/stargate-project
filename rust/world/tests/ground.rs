//! The ground at 48 places of each kept world against today's (tools/today/answers/samples.ts): its height, its water, its climate, its cover; from the
//! Rust's own map, its finest squares today's.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::time::Instant;

use base::bytemuck::{self, Zeroable};
use base::jobs::Pool;
use base::num::{V2, V4};
use rules::environment::seeded_planet;
use rules::system::star_system;
use today::{Value, lines, list};
use world::given::{Frame, Lattices, World_};
use world::ground::one::State;
use world::map::{gate_orbit, globe_plan};
use world::patch::Globe;
use world::patch::held::Reader;
use world::patch::trees::{Lattice, give, tile_at};
use world::tiles::TileKey;

fn reals(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(0.0)).collect()
}
fn fours(v: &[f32]) -> Vec<V4<f32>> {
    v.chunks_exact(4).map(|c| V4::new(c[0], c[1], c[2], c[3])).collect()
}

#[test]
fn the_ground_is_today_s() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let pool = Pool::for_this_computer();
    let mut apart: BTreeMap<&str, Vec<(f64, u32, usize)>> = BTreeMap::new();
    let (mut took, mut covers, mut many) = (0.0, Vec::new(), 0u32);
    for seed in [3000, 114, 41, 6, 86, 161, 107, 66] {
        let mut told = lines(&format!("places/{seed}.jsonl")).unwrap();
        let head = told.remove(0);
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 96, &gate_orbit(&env, seed), Some(&pool)).0;
        let globe = Globe::new(&map, reals(&head["turn"]).try_into().unwrap(), head["sea"].as_f64().unwrap());
        let block: World_ = bytemuck::pod_read_unaligned(&list::<u8>(&format!("rules/{seed}/world.u8")).unwrap());
        let (cells, climate) = (fours(&map.cells), fours(&map.climate));
        let lattice = Lattice::new(globe.radius);
        let (mut reader, mut keys) = (Reader::new(map.size), Vec::new());
        let kept = |k: TileKey| -> Vec<V4<f32>> {
            let at = format!("places/{seed}/map/{}-{}-{}-{}", k.level, k.face, k.i, k.j);
            [list::<f32>(&format!("{at}.land.f32")).unwrap(), list::<f32>(&format!("{at}.water.f32")).unwrap()].iter().flat_map(|l| fours(l)).collect()
        };
        for (n, p) in told.iter().enumerate() {
            let way: [f64; 3] = reals(&p["way"]).try_into().unwrap();
            let (tile, e) = tile_at(lattice, globe.to_map(way));
            lattice.reads(tile, &mut keys);
            let tiles: Vec<_> = keys.iter().map(|k| (*k, kept(*k))).collect();
            assert!(reader.hold(&keys, |k| tiles.iter().find(|t| t.0 == k).map(|t| &t.1[..])));
            let (mut f, mut l) = (Box::new(Frame::zeroed()), Lattices::zeroed());
            globe.give(&mut f);
            give(&globe, tile, 0, 0.0, &mut f, &mut l);
            let from = Instant::now();
            let mut s = State::new(&f, &block, &l, &reader.map, &cells, &climate, &reader.tiles, &reader.places);
            s.groundHere(V2::new(e[0] as f32, e[1] as f32));
            took += from.elapsed().as_secs_f64();
            many += 1;
            let g = s.ground_;
            let mut put = |name, today: f64, here: f32| apart.entry(name).or_default().push(((today - f64::from(here)).abs(), seed, n));
            // (Today's height is its water's bed, over the gate's ground.)
            put("height", p["ground"][40][0].as_f64().unwrap(), g.bed.x + f.u_high + f.u_land.x);
            let (c, w) = (&p["climate"], &p["waters"]);
            let real = |v: &Value| v.as_f64().unwrap_or(0.0);
            put("depth", real(&w["depth"]).max(-20.0), g.bed.y.max(-20.0));
            put("salt", real(&w["salt"]), g.bed.z);
            put("rain", real(&c["rain"]), g.climate.y);
            put("half", real(&c["half"]), g.climate.z);
            put("term", real(&c["term"]), g.climate.w);
            put("summer", real(&c["summer"]) - real(&c["lapse"]) * p["ground"][40][0].as_f64().unwrap(), g.climate.x);
            let shares = reals(&p["covers"][0]["shares"]);
            let most = (0..32).fold(0, |m, k| if shares[k] > shares[m] { k } else { m });
            // (Under water today tells the grass bare rock: no cover is asked there.)
            if real(&w["depth"]) < -0.03 && most != g.cover.x as usize {
                covers.push((seed, n, most, g.cover.x, real(&w["depth"])));
            }
        }
    }
    println!("{many} places, {:.0} us each", took * 1e6 / f64::from(many));
    for (name, v) in &mut apart {
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("  {name}: {:.1e} on average, the worst {:?}", v.iter().map(|v| v.0).sum::<f64>() / v.len() as f64, &v[..4]);
    }
    println!("  covers: {covers:?}");
    assert!(covers.len() * 100 < many as usize);
    for (name, most) in [("height", 0.02), ("depth", 0.02), ("salt", 0.01), ("rain", 0.01), ("summer", 0.05)] {
        assert!(apart[name][many as usize / 100].0 < most, "{name}");
    }
}
