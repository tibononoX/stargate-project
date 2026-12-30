//! How the search for a place by what it is does (`desk::driven::finds`), with no game and no card: `finds <threads> covers`: each of the 32 covers on a world that has it,
//! by the test gates, or on the first of these seeds; `finds <threads> <seed> "a lake" ["a birch"...]`. Each: how long it took, what is told of it.
use std::error::Error;
use std::sync::Arc;
use std::time::Instant;

use base::jobs::{Need, Pool};
use desk::displays::heights::Reads;
use desk::driven::finds::{Sought, sought};
use world::numbers::covers::COVERS;
use world::tried::{For, gates, ground};
use world::worlds::{Placed, Which, Worlds};

/// Worlds tried for a cover no test gate stands on.
const OTHERS: [u32; 11] = [107_373, 3000, 20, 86, 1021, 7, 42, 100, 512, 777, 1234];

fn placed(seed: u32, pool: &Pool) -> Result<Arc<Placed>, Box<dyn Error>> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, pool).ok_or("no such world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], pool);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    Ok(worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.clone())
}
/// One sought: whether it is there.
fn one(p: &Arc<Placed>, name: &str) -> Result<bool, Box<dyn Error>> {
    let from = Instant::now();
    let told = sought(p, &Sought::read(name)?, (p.gate.place.up, 0.0), &mut Reads::default(), &|| true);
    println!("  {:<24} {:>5.2} s  {}", name, from.elapsed().as_secs_f64(), told.as_ref().map_or_else(|e| format!("NONE: {e}"), |f| f.says.clone()));
    Ok(told.is_ok())
}

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let [threads, which, names @ ..] = &said[..] else { return Err("how many threads, then covers, or a world and names: see the top of rust/desk/examples/finds.rs".into()) };
    let pool = Pool::new(threads.parse()?);
    if which != "covers" {
        let p = placed(which.parse()?, &pool)?;
        return names.iter().try_for_each(|n| one(&p, n).map(|_| ()));
    }
    // (Those whose names are given after it, or all.)
    for c in COVERS.into_iter().filter(|c| names.is_empty() || names.contains(&ground(*c))) {
        let own = gates().find(|(f, _)| *f == For::Ground(c)).map(|g| g.1);
        for seed in own.into_iter().chain(OTHERS) {
            println!("world {seed}");
            if one(&*Box::new(placed(seed, &pool)?), &ground(c))? {
                break;
            }
        }
    }
    Ok(())
}
