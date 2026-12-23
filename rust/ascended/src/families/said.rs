//! What a world's numbers do to its trees, for the Nature Viewer's "The world" (the web's tree maker's world.ts `saidOf`): each of them that is not
//! the Earth's, and what it does where a species grows, its trees with it against the same world with the Earth's (`forms::place::Mark`).
use forms::place::{Mark, TreePlace, TreeWorld};

/// The Earth's numbers, as the web's tree maker has them (world.ts `EARTH`).
pub const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };

/// One of a world's numbers, and what it did.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub what: String,
    pub did: String,
}

/// A share as a change in words: "4 % stouter"; nothing where it is under half a per cent.
fn percent(k: f64, up: &str, down: &str) -> Option<String> {
    let n = (100.0 * (k - 1.0)).round() as i64;
    (n != 0).then(|| format!("{} % {}", n.abs(), if n > 0 { up } else { down }))
}
fn join(parts: Vec<Option<String>>) -> String {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if parts.is_empty() { "nothing one would see".to_string() } else { parts.join("; ") }
}

/// Each of the world's numbers that is not the Earth's, and what it does to the trees of a place.
pub fn said_of(w: &TreeWorld, p: &TreePlace) -> Vec<Said> {
    let all = Mark::of(w, p);
    let without = |earth: &dyn Fn(&mut TreeWorld)| {
        let mut k = *w;
        earth(&mut k);
        Mark::of(&k, p)
    };
    let high = |k: &Mark| percent(all.height / k.height, "higher", "lower");
    let mut out = Vec::new();
    if (w.gravity - 1.0).abs() > 0.03 {
        let k = without(&|k| k.gravity = EARTH.gravity);
        let did = join(vec![
            high(&k),
            percent(all.stout / k.stout, "stouter", "slimmer"),
            percent(all.reach / k.reach, "longer", "shorter").map(|s| format!("boughs {s}")),
            Some(format!("none could pass {:.0} m", all.ceiling)),
        ]);
        out.push(Said { what: format!("Gravity {:.2} g", w.gravity), did });
    }
    if (w.oxygen - EARTH.oxygen).abs() > 0.005 {
        let k = without(&|k| k.oxygen = EARTH.oxygen);
        let burns = (all.burnt > 0.2).then(|| format!("it burns often: bark {:.1} cm, bare higher up, trees further apart", all.bark));
        let mossy = (all.mossy > 0.1).then(|| "nothing burns: old, mossy trees".to_string());
        out.push(Said { what: format!("Oxygen {:.0} %", 100.0 * w.oxygen), did: join(vec![high(&k), burns, mossy]) });
    }
    if (w.co2 / EARTH.co2).log2().abs() > 0.3 {
        let k = without(&|k| k.co2 = EARTH.co2);
        out.push(Said { what: format!("Carbon dioxide {:.1} times ours", w.co2 / EARTH.co2), did: join(vec![high(&k)]) });
    }
    if (w.pressure - 1.0).abs() > 0.05 {
        let k = without(&|k| k.pressure = EARTH.pressure);
        out.push(Said {
            what: format!("Air at {:.2} bar", w.pressure),
            did: join(vec![high(&k), percent(all.stout / k.stout, "stouter, for the wind", "slimmer, the wind light on them")]),
        });
    }
    if (w.star - 5778.0).abs() > 250.0 || (w.sun - 1.0).abs() > 0.05 {
        let k = without(&|k| (k.star, k.sun) = (EARTH.star, EARTH.sun));
        let light = w.light();
        let did = join(vec![
            high(&k),
            (light < 0.55).then(|| "open crowns of thin, level leaves".to_string()),
            (light > 1.25).then(|| "deep crowns, small steep leaves".to_string()),
            Some("leaves of its colour".to_string()),
        ]);
        out.push(Said { what: format!("A star of {:.0} K, {light:.2} of our light for leaves", (w.star / 50.0).round() * 50.0), did });
    }
    if w.harsh > 0.15 {
        out.push(Said { what: "Its star flares, little stops them".to_string(), did: "more species waxy, hairy or red-leaved".to_string() });
    }
    out
}
