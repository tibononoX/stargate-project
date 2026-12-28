//! How fine a sight each gate has before it, world after world (docs/rust-plan/29-where-gates-stand.md, GP1): `gates <threads> <first seed> <how many> <a file> [as-drawn]`,
//! a line a gate in the file (its seed, its biome, its score, each part of it, the sight it shows, how high its skyline is, how steep its ground), then what they have
//! between them. No game, no card. No threads (0): each gate placed on one, as the game does. `as-drawn`: each facing as its seed drew it, turned to nothing. `rust/world/examples/gates/as_they_were.tsv`: seeds 1 to 200 so.
use std::error::Error;
use std::sync::Arc;
use std::time::Instant;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::tiles::sights::sights;
use world::worlds::view::{AHEAD, Land, PARTS, Panorama, score};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let [threads, first, many, file, how @ ..] = &said[..] else { return Err("how many threads, the first seed, how many, a file: see the top of rust/world/examples/gates/main.rs".into()) };
    let (pool, first, many) = (Pool::new(threads.parse::<usize>()?.max(1)), first.parse::<u32>()?, many.parse::<u32>()?);
    // (None: on this thread alone, as the game makes a world.)
    let crew = Crew((said[0] != "0").then_some(&pool));
    let names: Vec<&str> = PARTS.iter().map(|p| p.0).collect();
    let stand = if how.iter().any(|h| h == "as-drawn") { Stand::Unturned } else { Stand::Drawn };
    let mut out = format!("seed\tbiome\tscore\t{}\tshows\thighest\tsteep\tglade\n", names.join("\t"));
    let mut all: Vec<(f64, [f64; PARTS.len()])> = Vec::new();
    let mut took = [0.0; 3];
    for seed in first..first + many {
        let Some(facts) = Facts::new(Which::gate(seed)) else { continue };
        let mut from = Instant::now();
        let mut lap = |k: usize| {
            took[k] += from.elapsed().as_secs_f64();
            from = Instant::now();
        };
        let mapped = Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool))));
        lap(0);
        let p = Placed::new(mapped, stand, crew);
        lap(1);
        let m = &p.mapped;
        let over = |at| Some(p.high(p.globe.from_map(at))).filter(|h| m.map.kit.no_water > 0.5 || *h >= 0.0);
        let there = sights(&m.plan, &m.map, &m.planes, &over);
        let mut land = Land::new(m.map.size, None, Crew(Some(&pool)));
        let round = Panorama::new(&p, &mut land, &there, AHEAD).ok_or_else(|| format!("seed {seed}: its land cannot be read"))?;
        let v = round.view(0.0, p.gate.glade);
        lap(2);
        let (place, told) = (&p.gate.place, v.parts.map(|v| format!("{v:.2}")).join("\t"));
        let shows = v.sight.map_or("-".into(), |k| format!("{k:?}"));
        out += &format!("{seed}\t{:?}\t{:.3}\t{told}\t{shows}\t{:.1}\t{:.2}\t{:.0}\n", place.biome, score(&v.parts), v.highest, place.flat, p.gate.glade);
        all.push((score(&v.parts), v.parts));
    }
    std::fs::write(file, out)?;
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = all.len().max(1);
    let at = |s: f64| all.get(((n as f64 * s) as usize).min(n - 1)).map_or(0.0, |a| a.0);
    println!("{} gates: a tenth under {:.2}, half under {:.2}, a tenth over {:.2}", all.len(), at(0.1), at(0.5), at(0.9));
    for (k, (name, weight)) in PARTS.iter().enumerate() {
        println!("  {name} ({weight}): {:.2} on the whole", all.iter().map(|a| a.1[k]).sum::<f64>() / n as f64);
    }
    println!("each: its map {:.0} ms, its gate {:.0}, its view {:.0}", 1000.0 * took[0] / n as f64, 1000.0 * took[1] / n as f64, 1000.0 * took[2] / n as f64);
    Ok(())
}
