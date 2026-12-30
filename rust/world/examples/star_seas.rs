//! Which gates' worlds have a star of each kind, and air and water with it: for looking at a sky, a sea and a land by that star. No game, no card, from `rust/`:
//! `cargo run --profile live -p world --example star_seas -- <how many seeds>`.
use std::collections::BTreeMap;

use rules::geology::has_water;
use world::worlds::{Facts, Which};

fn main() {
    let many = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(4000);
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for seed in 1..many {
        let Some(f) = Facts::new(Which::gate(seed)) else { continue };
        let [star] = &f.system.stars[..] else { continue };
        let hot = if format!("{:?}", star.kind) == "Main" { (star.temperature / 2000.0).round() * 2000.0 } else { 0.0 };
        let all = found.entry(format!("{:?} {hot:05.0}", star.kind)).or_default();
        if has_water(&f.env) && f.env.atmosphere.pressure > 0.2 {
            all.push(format!("{seed} ({:?}, {:.0} K)", f.env.biome, star.temperature));
        }
    }
    for (kind, all) in &found {
        println!("{kind}: {} with air and water: {}", all.len(), all.iter().take(7).cloned().collect::<Vec<_>>().join(", "));
    }
}
