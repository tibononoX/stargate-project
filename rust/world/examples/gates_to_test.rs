//! Finds the gates to test on (`world::tried`): one for each biome and each kind of ground a gate of the game does stand on, the one best inside it and mildest
//! of those looked at, and writes their file, `world/src/tried/gates.tsv`. Those the file has are looked at again with the rest, and stay unless another is better. Done
//! again when `each_stands_on_what_it_is_listed_for` says the land has moved. No game, no card, some 7 s of a thread a world, from `rust/`:
//! `cargo run --profile live -p world --example gates_to_test -- <threads> <first seed> <how many seeds> [<biomes>]`: of these biomes' worlds alone ("swamp,beach"), for what is rare.
use std::collections::BTreeMap;
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rules::address::seeded_address;
use rules::canon::CANON;
use rules::collapsed::collapsed;
use rules::environment::seeded_planet;
use world::map::crew::Crew;
use world::tried::{For, gates, stood};
use world::worlds::{Facts, Ground, Mapped, Own, Placed, Stand, Which};

/// So many of the best are kept for each: no world is listed twice, so that one may have to do with its second.
const KEPT: usize = 12;
/// Its ground the same round it, so much at the least.
const INSIDE: f64 = 0.5;

/// A world for one of `For::all`: how well it suits, how far inside, its seed.
#[derive(Clone, Copy)]
struct Fit(f64, f64, u32);
/// Those for each, by its place in `For::all`, the best first; how many stood on it.
type Fits = BTreeMap<usize, (Vec<Fit>, usize)>;

fn puts(into: &mut Fits, k: usize, new: &[Fit], many: usize) {
    let all = into.entry(k).or_default();
    all.0.extend(new);
    all.0.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
    all.0.truncate(KEPT);
    all.1 += many;
}
fn looked(next: &AtomicUsize, seeds: &[u32]) -> Fits {
    let (mut fits, mut own) = (Fits::new(), Own::default());
    loop {
        let Some(&seed) = seeds.get(next.fetch_add(1, Ordering::Relaxed)) else { return fits };
        let Some(facts) = Facts::new(Which::gate(seed)) else { continue };
        let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(None))), Stand::Drawn, Crew(None));
        let mut ground = Ground::new(p.mapped.map.size);
        let Some(s) = stood(&p, &mut ground, &mut own).filter(|_| !p.gate.place.make_do) else { continue };
        for (k, what) in For::all().enumerate() {
            let inside = s.inside(what);
            if let Some(suits) = s.suits(what).filter(|_| inside >= INSIDE) {
                puts(&mut fits, k, &[Fit(suits, inside, seed)], 1);
            }
        }
    }
}
/// Each its own: what has the fewest to choose from first.
fn chosen(fits: &Fits) -> BTreeMap<usize, Fit> {
    let mut order: Vec<(&usize, &(Vec<Fit>, usize))> = fits.iter().collect();
    order.sort_by_key(|f| f.1.0.len());
    let mut out: BTreeMap<usize, Fit> = BTreeMap::new();
    for (k, (all, _)) in order {
        if let Some(fit) = all.iter().find(|f| out.values().all(|o| o.2 != f.2)) {
            out.insert(*k, *fit);
        }
    }
    out
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut said: Vec<String> = std::env::args().skip(1).collect();
    let among = if said.len() == 4 { said.pop() } else { None };
    let said: Vec<u32> = said.iter().map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, first, many] = said[..] else { return Err("how many threads, the first seed, how many worlds: see the top of rust/world/examples/gates_to_test.rs".into()) };
    let of = |seed: &u32| among.as_ref().is_none_or(|a| a.split(',').any(|b| format!("{:?}", seeded_planet(*seed).biome).to_lowercase() == b));
    let new = (first..first + many).filter(|s| !collapsed(*s) && CANON.iter().all(|c| c.seed != *s)).filter(of);
    let mut seeds: Vec<u32> = gates().map(|g| g.1).chain(new).collect();
    seeds.sort_unstable();
    seeds.dedup();
    let (from, next) = (Instant::now(), AtomicUsize::new(0));
    let found: Vec<Fits> = std::thread::scope(|s| {
        let all: Vec<_> = (0..threads.max(1)).map(|_| s.spawn(|| looked(&next, &seeds))).collect();
        all.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    if found.len() < threads.max(1) as usize {
        return Err("a thread of it fell: nothing written".into());
    }
    let mut fits = Fits::new();
    for (k, f) in found.into_iter().flatten() {
        puts(&mut fits, k, &f.0, f.1);
    }
    let chosen = chosen(&fits);
    let mut out = String::from("# Written by world/examples/gates_to_test.rs: what each gate is listed for, its world's seed, how much of its ground round it is the same.\n");
    let mut addresses: Vec<String> = CANON.iter().map(|c| c.address.to_string()).collect();
    for (k, what) in For::all().enumerate() {
        let stood = fits.get(&k).map_or(0, |f| f.1);
        let Some(Fit(_, inside, seed)) = chosen.get(&k) else {
            println!("{:<32} none, of {stood}", what.name());
            continue;
        };
        let address = seeded_address(*seed, |_| false).ok_or("no address")?.0;
        if addresses.contains(&address) {
            return Err(format!("{seed}: another world has its address, {address}").into());
        }
        addresses.push(address);
        out += &format!("{}\t{seed}\t{inside:.2}\n", what.name());
        println!("{:<32} {seed:>8}  {inside:.2} of its ground, of {stood}", what.name());
    }
    println!("{} worlds in {:.0} s", seeds.len(), from.elapsed().as_secs_f64());
    std::fs::write("world/src/tried/gates.tsv", out)?;
    Ok(())
}
