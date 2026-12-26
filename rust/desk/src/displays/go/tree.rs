//! WHERE TO GO's bodies in their order (rust/docs/systems/the-jumpers-hud-displays.md): each star, its planets under it, their moons under them, whatever is
//! near or far (the owner, 2026-12-26: "Star nesting its planets nesting their moons etc").
use rules::bodies::{Role, SystemBodies};

/// Each body by its place in the system's list, and how many it is under. What goes round no one star (a close pair's planets) is under the first.
pub fn order(b: &SystemBodies) -> Vec<(u32, usize)> {
    let mut out = Vec::with_capacity(b.bodies.len());
    let stars = || b.bodies.iter().enumerate().filter(|(_, x)| x.role == Role::Star);
    for (n, (i, star)) in stars().enumerate() {
        out.push((i as u32, 0));
        under(b, Some(&star.id), 1, &mut out);
        if n == 0 {
            under(b, None, 1, &mut out);
        }
    }
    out
}
fn under(b: &SystemBodies, of: Option<&str>, deep: usize, out: &mut Vec<(u32, usize)>) {
    // (Four deep at the most: no list that goes round on itself.)
    if deep > 4 {
        return;
    }
    let mut its: Vec<usize> = (0..b.bodies.len()).filter(|i| b.bodies[*i].role != Role::Star && b.bodies[*i].parent.as_deref() == of).collect();
    its.sort_by_key(|i| b.bodies[*i].order);
    for i in its {
        out.push((i as u32, deep));
        under(b, Some(&b.bodies[i].id), deep + 1, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every body of a system is there, once, each right under what it goes round or after another that goes round the same: a gate world's, one round a giant,
    /// the Sun's, a pair's.
    #[test]
    fn every_body_is_under_what_it_goes_round() {
        let (mut deepest, mut pairs) = (0, 0);
        for seed in [3000, 1, 7, 42, 114, 2024, 555, 90210] {
            let env = rules::environment::seeded_planet(seed);
            let b = &rules::bodies::system_bodies(&rules::system::star_system(&env, seed), &env, seed);
            let list = order(b);
            let mut all: Vec<u32> = list.iter().map(|r| r.0).collect();
            all.sort_unstable();
            assert_eq!(all, (0..b.bodies.len() as u32).collect::<Vec<_>>(), "world {seed}: each once");
            for (k, (i, deep)) in list.iter().enumerate() {
                let up = list[..k].iter().rev().find(|r| r.1 < *deep).map(|r| &b.bodies[r.0 as usize]);
                let x = &b.bodies[*i as usize];
                assert_eq!(*deep == 0, x.role == Role::Star, "world {seed}: {}", x.id);
                if let Some(of) = &x.parent {
                    assert_eq!(up.map(|u| &u.id), Some(of), "world {seed}: {}", x.id);
                }
                deepest = deepest.max(*deep);
            }
            pairs += usize::from(b.bodies.iter().filter(|x| x.role == Role::Star).count() > 1);
        }
        println!("{deepest} deep, {pairs} of the systems with several stars");
        assert!(deepest >= 2);
    }
}
