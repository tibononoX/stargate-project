//! What a system's bodies are called (docs/STAR_NAMES.md; the owner, 2026-12-26: "scientific from Earth, only lore worlds should have Names"): its star as a
//! catalogue made on Earth has it, by the constellation it is seen in and a number, "Sgr 142083"; with a second star, A and B; its planets 1, 2, 3 outwards, a
//! planet's moons 1a, 1b, a moon's own 1a1. A world with a gate keeps its own name, a real body its real one. The same for a seed for ever.
use base::stream::Stream;

use crate::bodies::{Role, SystemBodies};
use crate::canon::canon_of;
use crate::galaxy::{Galaxy, constellation, sector_named};

/// The names' own run of numbers.
const NAMES: u32 = 2612;
/// So many numbers a sector: a star's last four digits; before them its sector's own, from 1.
const NUMBERS: u32 = 10_000;

/// The galaxy's sector a seed's system is in, as the star map tells it. (The galaxy is worked out for it, some tenth of a millisecond: asked once a world,
/// never a frame.)
pub fn sector_of(seed: u32) -> String {
    let g = Galaxy::new();
    sector_named(g.place_of_seed(seed).map_or(0, |at| g.region(at)))
}
/// A system's name: its star's. (Asked once a world, as `sector_of`.)
pub fn star_of(seed: u32) -> String {
    star_in(&Galaxy::new(), seed)
}
fn star_in(g: &Galaxy, seed: u32) -> String {
    let at = g.place_of_seed(seed).unwrap_or_default();
    format!("{} {}{:04}", constellation(at), g.region(at) + 1, Stream::new(seed, NAMES).whole() % NUMBERS)
}
/// The world a seed's gate stands on: the show's name, or its number till the gates' worlds have their own code (docs/PLANET_NAMES.md).
pub fn gate_world(seed: u32) -> String {
    canon_of(seed).map_or_else(|| format!("World {seed}"), |c| c.name.into())
}
/// A body of a system whose star is so named, by where it is: "Sgr 142083 A", "Sgr 142083 4", "Sgr 142083 4b".
pub fn place(b: &SystemBodies, star: &str, i: usize) -> String {
    let x = &b.bodies[i];
    let up = x.parent.as_ref().and_then(|p| b.bodies.iter().position(|y| y.id == *p));
    match (x.role, up) {
        (Role::Star, _) if b.bodies.iter().filter(|y| y.role == Role::Star).count() < 2 => star.into(),
        (Role::Star, _) => format!("{star} {}", letter(x.order).to_uppercase()),
        (Role::Moon, Some(up)) if b.bodies[up].role == Role::Moon => format!("{}{}", place(b, star, up), x.order),
        (Role::Moon, Some(up)) => format!("{}{}", place(b, star, up), letter(x.order)),
        _ => format!("{star} {}", x.order),
    }
}
/// a, b, c, then after z: aa, ab.
fn letter(order: usize) -> String {
    let (k, one) = (order.max(1) - 1, |k: usize| char::from(b'a' + (k % 26) as u8));
    if k < 26 { one(k).into() } else { [one(k / 26 - 1), one(k)].iter().collect() }
}
/// What it is called: a world with a gate by its own name, a real one by its real one, else by where it is.
pub fn body(b: &SystemBodies, star: &str, i: usize, gate_world: &str) -> String {
    let x = &b.bodies[i];
    match x.name {
        _ if x.gate => gate_world.into(),
        Some(real) => real.into(),
        None => place(b, star, i),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn system(seed: u32) -> SystemBodies {
        let env = crate::environment::seeded_planet(seed);
        crate::bodies::system_bodies(&crate::system::star_system(&env, seed), &env, seed)
    }
    /// Every seed's star has a designation, the same each time; few are the same as another's.
    #[test]
    fn stars_have_designations_of_their_own() {
        let g = Galaxy::new();
        let (mut many, mut seen): (HashMap<String, u32>, HashMap<String, u32>) = Default::default();
        for seed in 0..20_000 {
            let n = star_in(&g, seed);
            let (sky, number) = n.split_once(' ').expect("two parts");
            assert!(sky.len() == 3 && (5..=6).contains(&number.len()) && number.parse::<u32>().is_ok(), "{seed}: {n}");
            *seen.entry(sky.into()).or_default() += 1;
            *many.entry(n).or_default() += 1;
        }
        let shared: u32 = many.values().filter(|n| **n > 1).sum();
        let mut seen: Vec<_> = seen.into_iter().collect();
        seen.sort_by_key(|s| core::cmp::Reverse(s.1));
        println!("{shared} of 20,000 share one; {seen:?}\n{:?}", (2995..3010).map(|s| star_in(&g, s)).collect::<Vec<_>>());
        assert!(shared < 1_000 && seen.len() > 20, "{shared}");
        assert_eq!(star_in(&g, 3000), star_of(3000));
    }
    /// The owner's way: A and B where there are two stars, planets 1, 2, 3 from the nearest, their moons 1a, 1b; the gate's world by its own name; none twice.
    #[test]
    fn bodies_are_named_by_where_they_are() {
        let (mut pairs, mut moons, mut deep) = (0, 0, 0);
        for seed in 0..600 {
            let b = system(seed);
            let names: Vec<String> = (0..b.bodies.len()).map(|i| body(&b, "Sgr 142083", i, "World 7")).collect();
            let mut once = names.clone();
            once.sort();
            once.dedup();
            assert_eq!(once.len(), names.len(), "{seed}: {names:?}");
            let stars: Vec<&String> = names.iter().zip(&b.bodies).filter(|(_, x)| x.role == Role::Star).map(|(n, _)| n).collect();
            assert!(if stars.len() == 1 { *stars[0] == "Sgr 142083" } else { *stars[0] == "Sgr 142083 A" && *stars[1] == "Sgr 142083 B" }, "{stars:?}");
            pairs += usize::from(stars.len() > 1);
            for (i, x) in b.bodies.iter().enumerate() {
                let at = place(&b, "Sgr 142083", i);
                let said = at.trim_start_matches("Sgr 142083").trim_start();
                assert_eq!(x.gate, names[i] == "World 7");
                match x.role {
                    Role::Planet => assert_eq!(said, x.order.to_string()),
                    Role::Moon => {
                        moons += 1;
                        deep += usize::from(said.ends_with(|c: char| c.is_ascii_digit()));
                        assert!(said.starts_with(|c: char| c.is_ascii_digit()) && said.contains(|c: char| c.is_ascii_lowercase()), "{at}");
                    }
                    Role::Star => {}
                }
            }
        }
        println!("{pairs} pairs, {moons} moons, {deep} moons of moons");
        assert!(pairs > 20 && moons > 200);
        assert_eq!([1, 2, 26, 27].map(letter), ["a", "b", "z", "aa"]);
        assert_eq!([gate_world(3000), gate_world(1_700_001_231)], ["World 3000", "Abydos"]);
    }
}
