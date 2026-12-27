//! Places to look at plants and to time them, by what really stands there: a world's land gone over evenly, of each family the places where most of it stands
//! within 40 m (bushes, small plants, cacti, mushrooms, dead wood and mounds), of each of their kinds the biggest found, looked at from a pace or two, and of each kind of tree its stoutest trunk found, stood before it; the land its game's own, as `desk --at --hour` takes them, eleven in the morning there. No game, no
//! card: `plants <threads> <seed> [places] [how many told a family]`.
use std::collections::BTreeMap;
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use forms::flora::remains::FORMS;
use world::map::ways::V3;
use world::numbers::{bushes, cacti, fungi, herbs, remains};
use world::other_world::lat_lon_on_planet;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::woods::{AGES, Woods, trunk_of};
use world::worlds::{Eye, Ground, Placed, Which, Worlds};

const FAMILIES: [&str; 5] = ["bushes", "small plants", "cacti", "mushrooms", "remains"];
/// Where one of each is looked at from: how far south of it, m, how high the eye, m, how far down it looks, degrees.
const LOOKED: [[f64; 3]; 5] = [[2.8, 1.3, 14.0], [1.3, 0.8, 24.0], [2.0, 1.0, 16.0], [0.8, 0.35, 14.0], [4.5, 1.5, 12.0]];
/// How far round a place its plants are counted, m.
const ROUND: f64 = 40.0;
/// How far round it its flowers are, m.
const NEAR: f64 = 9.0;

/// The ground at a way, its squares waited for.
fn held(worlds: &mut Worlds, ground: &mut Ground, seed: u32, d: V3, pool: &Pool) -> Result<(), String> {
    let id = worlds.ask(Which::gate(seed), Need::Ahead, pool).ok_or("no world")?;
    let from = Instant::now();
    loop {
        let w = worlds.get(id).ok_or("no world")?;
        let p = w.placed().ok_or("not laid")?;
        if ground.hold(p, d, |k| w.squares.get(k)) {
            return Ok(());
        }
        if from.elapsed() > Duration::from_secs(60) {
            return Err("its squares never came".into());
        }
        let eye = Eye { at: p.globe.to_map(d), high: 0.0, reach: 0.4 };
        worlds.beat(&[(id, eye)], pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<f64> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world: see the top of rust/world/examples/plants.rs".into()) };
    let or = |k: usize, d: f64| rest.get(k).copied().unwrap_or(d);
    let (many, told, seed) = (or(0, 500.0) as usize, or(1, 5.0) as usize, *seed as u32);
    let pool = Pool::new(*threads as usize);
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut ground = Ground::new(96);
    let mut best: [Vec<(usize, String)>; 5] = Default::default();
    let mut one: BTreeMap<(usize, usize), (f64, String)> = BTreeMap::new();
    let mut stout: BTreeMap<String, (f64, String)> = BTreeMap::new();
    // (The flowers open on a day of the north's early summer, the first after the pictures' own: how many kinds and plants of them within a few paces, by its cover;
    // and of each kind the biggest open.)
    let env = rules::environment::seeded_planet(seed);
    let of_year = |now: f64| (rules::calendar::year_phase(&env, seed, now) - rules::calendar::LAG).rem_euclid(1.0);
    let day = (0..4000).map(|d| 1_765_000_000_000.0 + 43_200_000.0 * f64::from(d)).find(|now| (0.22..0.27).contains(&of_year(*now))).unwrap_or(1_765_000_000_000.0);
    let phase = of_year(day);
    println!("flowers on --now={day}, {phase:.2} of the year");
    let mut open: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    let mut opened: BTreeMap<&str, (f64, String)> = BTreeMap::new();
    for k in 0..many {
        // (Evenly over the globe, a turn of the golden angle a place, from pole to pole.)
        let (y, a) = (1.0 - 2.0 * (k as f64 + 0.5) / many as f64, 2.399_963_229_728_653 * k as f64);
        let r = (1.0 - y * y).sqrt();
        let map: V3 = [r * a.cos(), y, r * a.sin()];
        let d = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.globe.from_map(map);
        held(&mut worlds, &mut ground, seed, d, &pool)?;
        let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
        let g = ground.here(p, d);
        if g.sea || g.water > 0.0 {
            continue;
        }
        let mut stand = [0usize; 5];
        let mut flowers: BTreeMap<&str, usize> = BTreeMap::new();
        let south = lat_lon_on_planet(seed, map)[0] < 0.0;
        let gate = lat_lon_on_planet(seed, p.gate.place.up)[1].to_degrees();
        for what in [What::Big, What::Small] {
            let mut strewn = Strewn::new(p.mapped.map.size, what);
            strewn.hold(p, d, ROUND, 99);
            for t in strewn.lying() {
                let w = t.way(p);
                let off = (0..3).map(|j| (w[j] - d[j]).powi(2)).sum::<f64>().sqrt() * f64::from(p.numbers.R_);
                let of = [bushes::sized(&p.numbers, t.kind).is_some(), herbs::which(&p.numbers, t.kind), cacti::low(&p.numbers, t.kind).is_some(), fungi::sized(&p.numbers, t.kind).is_some(), FORMS.iter().any(|(_, f)| remains::kind_of(*f) == t.kind)];
                if off < NEAR && let Some((_, h)) = p.mapped.herbs().iter().find(|h| h.0 == t.kind).filter(|h| h.1.look((phase + if south { 0.5 } else { 0.0 }).fract()).bloom[3] > 0.4) {
                    *flowers.entry(h.name()).or_default() += 1;
                    if opened.get(h.name()).is_none_or(|b| b.0 < t.size) {
                        let [lat, lon] = lat_lon_on_planet(seed, p.globe.to_map(w)).map(f64::to_degrees);
                        let back = 1.1 + 0.8 * t.size;
                        opened.insert(h.name(), (t.size, format!("{:.6},{lon:.6} {:.1} {:.2},0,16 on=foot  {:?}", lat - (back / f64::from(p.numbers.R_)).to_degrees(), (11.0 - (lon - gate) / 15.0).rem_euclid(24.0), 0.45 + 0.7 * t.size, g.cover)));
                    }
                }
                if let Some(f) = of.iter().position(|f| *f).filter(|_| off < ROUND) {
                    stand[f] += 1;
                    if one.get(&(f, t.kind)).is_none_or(|b| b.0 < t.size) {
                        let [lat, lon] = lat_lon_on_planet(seed, p.globe.to_map(w)).map(f64::to_degrees);
                        let [back, high, down] = LOOKED[f];
                        let hour = (11.0 - (lon - gate) / 15.0).rem_euclid(24.0);
                        one.insert((f, t.kind), (t.size, format!("{:.6},{lon:.6} {hour:.1} {high},0,{down}", lat - (back / f64::from(p.numbers.R_)).to_degrees())));
                    }
                }
            }
        }
        let [lat, lon] = lat_lon_on_planet(seed, map).map(f64::to_degrees);
        let hour = (11.0 - (lon - gate) / 15.0).rem_euclid(24.0);
        let told_ = format!("{lat:.4},{lon:.4} {hour:.1}  {:?}, {stand:?}; {:.0} m high, {:.0} degC in summer, {:.1} m of rain", g.cover, g.bed, g.summer, g.rain);
        open.entry(format!("{:?}", g.cover)).or_default().push((flowers.values().map(|n| 10 * n.min(&12) + n).sum(), format!("{lat:.6},{lon:.6} {hour:.1} 1.5,0,14 on=foot  {:?} {flowers:?}", g.cover)));
        trunks(p, d, (seed, hour), &mut stout);
        for (f, n) in stand.into_iter().enumerate().filter(|(_, n)| *n > 0) {
            best[f].push((n, told_.clone()));
        }
    }
    for (name, all) in FAMILIES.iter().zip(&mut best) {
        all.sort_by_key(|a| std::cmp::Reverse(a.0));
        for (n, t) in all.iter().take(told) {
            println!("{name:<13} {n:>4}  {t}");
        }
    }
    for all in open.values_mut() {
        all.sort_by_key(|a| std::cmp::Reverse(a.0));
        for (_, t) in all.iter().filter(|a| a.0 > 0).take(2) {
            println!("flowers  {t}");
        }
    }
    for (name, (size, t)) in &opened {
        println!("open {}  {t}, {size:.2} m", name.replace(' ', "-"));
    }
    for ((f, kind), (size, t)) in &one {
        println!("one of {:<13} {kind:>2} {size:.2} its size  {t}", FAMILIES[*f]);
    }
    for (kind, (thick, t)) in &stout {
        println!("{kind:<24} {thick:.2} m thick  {t}");
    }
    Ok(())
}

/// The stoutest trunk of each kind of tree within 60 m, if stouter than those told before: how thick, then where to stand to look at it (3 m south of its foot, or
/// three times as thick as it is), and its bark.
fn trunks(p: &Placed, d: V3, (seed, hour): (u32, f64), stout: &mut BTreeMap<String, (f64, String)>) {
    let Some(trees) = p.mapped.trees() else { return };
    let mut woods = Woods::new(p.mapped.map.size);
    woods.hold(p, d, 60.0, 9);
    for t in woods.standing() {
        let (kind, age) = (t.tree / AGES, t.tree % AGES);
        let Some(k) = trees.species.iter().position(|(own, _)| *own as usize == kind).filter(|_| age >= 2) else { continue };
        let (thick, bark) = (trunk_of(&trees.foot, t.tree) * t.size, trees.wholes[k].matter.bark);
        let name = format!("{:?}", trees.species[k].0);
        if stout.get(&name).is_some_and(|b| b.0 >= thick) {
            continue;
        }
        let [lat, lon] = lat_lon_on_planet(seed, p.globe.to_map(t.way(p))).map(f64::to_degrees);
        let off = (3.0f64.max(3.0 * thick) / f64::from(p.numbers.R_)).to_degrees();
        stout.insert(name, (thick, format!("{:.6},{lon:.6} {hour:.1} 1.7,0,2 on=foot  {:?} {:.2} deep, {:.3} m apart, {:.1} long, {:.2} shed", lat - off, bark.kind, bark.furrow, bark.wide, bark.long, bark.peel)));
    }
}
