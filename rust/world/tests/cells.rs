//! Its showers, storms and flashes (docs/rust-weather-plan/04, "Cells"): they cover and rain as their climate asks, are the same from wherever they are asked for,
//! and never flash twice in a neighbourhood within 900 ms.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use world::given::Systems_;
use world::map::ways::{V3, unit};
use world::weather::cells::{Cells, SLOT, Shower, under};
use world::weather::flashes::{Flash, TURN, flashes, rate};
use world::weather::systems::{Lows, Made, Systems, apart, over};
use world::weather::{Ground, Grounds};
use world::worlds::{Placed, Which, Worlds};

const FROM: f64 = 700_000.0;

struct World {
    p: Arc<Placed>,
    made: Made,
    grounds: Grounds,
    cells: Cells,
}
fn world() -> World {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 64, pool.threads());
    let id = worlds.ask(Which::gate(3000), Need::Ahead, &pool).unwrap();
    while !worlds.get(id).unwrap().ready() {
        worlds.beat(&[], &pool);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let made = p.weather();
    let grounds = Grounds::new(&p.mapped.plan.weather, made.tracks.clock.season_at(FROM));
    let cells = Cells::new(3000, p.mapped.map.radius_km);
    World { p, made, grounds, cells }
}
impl World {
    fn radius(&self) -> f64 {
        self.p.mapped.map.radius_km
    }
    /// The systems of a moment, told to the block their rule reads.
    fn told(&self, hours: f64) -> (Systems, Box<Systems_>) {
        let (mut systems, mut told) = (Systems::new(), Box::new(Systems_::zeroed()));
        self.made.at(&self.p.mapped.plan.weather, hours, &mut Lows::new(), &mut systems);
        systems.give(&self.made, &mut told);
        (systems, told)
    }
    /// All alive over the hour from `hours` on within reach of a way.
    fn round(&self, hours: f64, middle: V3, reach: f64) -> Vec<Shower> {
        let mut out = Vec::new();
        for slot in Cells::slots(hours) {
            let (s, t) = self.told(slot as f64 * SLOT);
            self.cells.born(&self.p.numbers, (&s, &t), &self.grounds, slot, (middle, reach), &mut out);
        }
        out
    }
    /// The wettest of its places by its showers, and what grows on it.
    fn stormiest(&self) -> (V3, Ground) {
        let n = 3000;
        let ways = (0..n).map(|k| {
            let y = 1.0 - (2.0 * f64::from(k) + 1.0) / f64::from(n);
            let (r, a) = ((1.0 - y * y).sqrt(), f64::from(k) * 2.399_963_229_728_653);
            [r * a.cos(), y, r * a.sin()]
        });
        ways.map(|d| (d, self.grounds.at(d))).max_by(|a, b| a.1.skies[3].total_cmp(&b.1.skies[3])).unwrap()
    }
}
/// A place's neighbours, so many km off.
fn beside(d: V3, km: [f64; 2], radius: f64) -> V3 {
    let east = unit([d[2], 0.0, -d[0]]);
    let north = world::map::ways::cross(d, east);
    unit(core::array::from_fn(|k| d[k] + (east[k] * km[0] + north[k] * km[1]) / radius))
}

/// Over many moments they cover as much of the sky as the climate's towers there do, and rain as often as its showers.
#[test]
fn they_cover_what_the_climate_asks() {
    let w = world();
    let (middle, _) = w.stormiest();
    let (mut covered, mut asked, mut rains, mut wants, mut fell, mut falls) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut n, mut mean) = (0.0, 0.0);
    // (The same weeks of many years: its grounds are of one season, and one year's may be a wet one.)
    let year = w.made.tracks.clock.hours();
    for k in 0..240 {
        let hours = FROM + year * f64::from(k / 10) + 31.7 * f64::from(k % 10);
        if k % 60 == 0 && k > 0 {
            println!("after {k}: covered {:.4} for {:.4}; raining {:.4} for {:.4} at {:.4} of its towers", covered / n, asked / n, rains / n, wants * asked / mean / n, asked / mean);
        }
        let (_, told) = w.told(hours);
        let near = w.round(hours, middle, 330.0);
        for i in 0..144 {
            let d = beside(middle, [f64::from(i % 12) * 36.0 - 198.0, f64::from(i / 12) * 36.0 - 198.0], w.radius());
            let ground = w.grounds.at(d);
            let [cover, rain] = under(&near, w.radius(), hours, d);
            covered += cover;
            fell += rain;
            rains += f64::from(u8::from(rain > 0.0));
            asked += f64::from(over(&w.p.numbers, &told, d, &ground).tower.min(0.7));
            mean += f64::from(ground.skies[3].min(0.7));
            wants += f64::from(ground.falls[1]);
            falls += f64::from(ground.falls[1] * ground.falls[3]);
            n += 1.0;
        }
    }
    // (So many moments have not quite the climate's towers: they rain by those there were.)
    let had = asked / mean;
    (wants, falls) = (wants * had, falls * had);
    println!("covered {:.4} for {:.4}; raining {:.4} for {:.4}; {:.4} mm/h for {:.4}", covered / n, asked / n, rains / n, wants / n, fell / n, falls / n);
    assert!((covered / asked - 1.0).abs() < 0.15, "their cover");
    assert!((rains / wants - 1.0).abs() < 0.2, "how often they rain");
    assert!((fell / falls - 1.0).abs() < 0.2, "how much");
}

/// Asked from 200 km aside, the same ones stand in between, to the bit; and each goes on without a jump.
#[test]
fn they_are_the_same_from_wherever_they_are_asked() {
    let w = world();
    let (middle, _) = w.stormiest();
    let aside = beside(middle, [200.0, 60.0], w.radius());
    let hours = FROM + 5.0;
    let within = |of: Vec<Shower>| {
        let mut of: Vec<Shower> = of.into_iter().filter(|s| [middle, aside].iter().all(|m| apart(s.from, *m, w.radius()) < 250.0)).collect();
        of.sort_by_key(|s| s.key);
        of
    };
    let (one, other) = (within(w.round(hours, middle, 300.0)), within(w.round(hours, aside, 300.0)));
    assert!(one.len() > 5, "{} to compare", one.len());
    assert_eq!(one, other);
    for s in &one {
        let gone = apart(s.at(hours), s.at(hours + 1.0 / 60.0), w.radius());
        assert!(gone < 3.0, "{gone} km in a minute");
    }
}

/// Two flashes of one neighbourhood are never within 900 ms; and they come as often as the storms' rates ask, while those are few.
#[test]
fn flashes_never_come_together() {
    let w = world();
    let (middle, _) = w.stormiest();
    let mut hours = FROM;
    let near = (0..200)
        .map(|k| {
            hours = FROM + 13.0 * f64::from(k);
            w.round(hours, middle, 200.0)
        })
        .max_by(|a, b| a.iter().map(|s| rate(s, 0.5)).sum::<f64>().total_cmp(&b.iter().map(|s| rate(s, 0.5)).sum()))
        .unwrap();
    let hours = near[near.len() / 2].born + 0.3;
    let from = 1_766_000_000_000_i64;
    let mut all: Vec<Flash> = Vec::new();
    for turn in 0..800 {
        flashes(&near, w.radius(), 3000, (from + turn * TURN, hours), |f| all.push(f));
    }
    let asked: f64 = near.iter().map(|s| rate(s, s.age(hours))).sum::<f64>() * 800.0 * TURN as f64 / 60_000.0;
    println!("{} flashes in 15 min for {asked:.0} asked, of {} showers", all.len(), near.len());
    assert!(all.len() > 10);
    assert!((all.len() as f64) < 1.3 * asked && all.len() as f64 > 0.4 * asked);
    for (k, a) in all.iter().enumerate() {
        for b in all[k + 1..].iter().take_while(|b| b.at - a.at < 900) {
            let km = apart(a.over, b.over, w.radius());
            assert!(km > 19.0, "{km} km and {} ms apart", b.at - a.at);
        }
    }
}
