//! Which worlds have plants that glow by night (`world::numbers::glows`), of so many from a seed on: what of theirs does, how brightly and in which hue. No game,
//! no card, their maps made coarse: `glows <threads> <first seed> <how many>`, and what its gate stands in.
use std::collections::BTreeMap;
use std::error::Error;
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::numbers::glows::{Glow, Sort};
use world::numbers::{bushes, fungi};
use world::worlds::{Facts, Mapped, Which};

/// So many cells along a side of a map's face: enough to tell its woods from its steppes.
const COARSE: usize = 64;

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<u32> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, first, many] = said[..] else { return Err("how many threads, the first seed, how many: see the top of rust/world/examples/glows.rs".into()) };
    let pool = Pool::new(threads as usize);
    // (Of each biome, how many worlds, how many where something glows.)
    let mut by: BTreeMap<String, [u32; 2]> = BTreeMap::new();
    for seed in first..first + many {
        let Some(facts) = Facts::new(Which::gate(seed)).map(Arc::new) else { continue };
        let biome = format!("{:?}", facts.env.biome);
        let m = Mapped::sized(facts.clone(), COARSE, Crew(Some(&pool)));
        let count = by.entry(biome.clone()).or_default();
        count[0] += 1;
        let Some(g) = m.glows() else { continue };
        count[1] += 1;
        let said = |name: String, g: Option<Glow>| g.map(|g| format!("{name}({:b} {:.2})", g.parts, g.cd));
        let mut all: Vec<String> = Vec::new();
        let trees = m.trees();
        let most = trees.iter().flat_map(|t| &t.shares).reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|s| s.0);
        all.extend(trees.iter().flat_map(|t| t.species.iter().zip(&t.wholes)).filter_map(|(s, w)| said(format!("{:?}", s.0), g.tree(s.0, w, most == Some(s.0)))));
        all.extend(said("creeping".into(), g.creeping().filter(|_| m.creepers().is_some())));
        all.extend((0..m.bushes().len().min(bushes::KINDS.len())).filter_map(|n| said(format!("bush {n}"), g.bush(n))));
        all.extend((0..m.mushrooms().len().min(fungi::KINDS.len())).filter_map(|n| said(format!("mushroom {n}"), g.mushroom(n))));
        all.extend(m.herbs().iter().filter_map(|(k, h)| said(format!("{:?}", h.form), g.small(*k, h.form))));
        all.extend(m.remains().iter().filter_map(|(_, r)| said(format!("{:?}", r.form), g.left(r.form))));
        let hue = g.creeping().or_else(|| g.bush(0)).or_else(|| g.mushroom(0)).map_or([0.0; 3], |g| g.hue);
        // (Its gate by its own map, whole: a coarse one's stands elsewhere.)
        let whole = Arc::new(Mapped::new(facts, Crew(Some(&pool))));
        let gate = whole.gate(&whole.places(Crew(Some(&pool)))).0.env.biome;
        println!("{seed} {biome}, its gate in {gate:?}; {} kinds, {:?} hue {:.1} [{:.2} {:.2} {:.2}] how {:.2}: {}", all.len(), g.first, g.at, hue[0], hue[1], hue[2], g.how, all.join(", "));
        if g.first == Sort::Trees && trees.is_none() {
            println!("  (its first are trees, and it has none)");
        }
    }
    println!("{}", by.iter().map(|(b, [all, lit])| format!("{b} {lit}/{all}")).collect::<Vec<_>>().join(", "));
    Ok(())
}
