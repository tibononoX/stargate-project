//! A world's numbers as they were (`given/ours`, made again with `STARGATE_KEEP`): two worlds' blocks, number by number; the plants of many more, name by
//! name. A cell's cover is the land's own rule's, in 32 bits: one on a hair of a border may be its neighbour's, and a world's trees follow its covers. So
//! the trees are held from the covers kept, and the covers counted.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use base::bytemuck;
use rules::environment::{Environment, seeded_planet};
use rules::system::{StarSystem, star_system};
use serde_json::{Value, json};
use today::{Kept, LAST_PLACES, Within};
use world::map::covers::QuickBiome;
use world::map::{FACE, GlobeMap, gate_orbit, globe_plan};
use world::numbers::trees::{roles_by, trees_by};
use world::numbers::{Whose, bulges_of, covers::covers_of, of, own_forms};

struct Made {
    seed: u32,
    env: Environment,
    system: StarSystem,
    map: GlobeMap,
}
impl Made {
    fn new(seed: u32, size: usize) -> Made {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, size, &gate_orbit(&env, seed), None).0;
        Made { seed, env, system, map }
    }
    fn whose(&self) -> Whose<'_> {
        Whose { seed: self.seed, env: &self.env, system: &self.system, body: &self.system.planet, saved: &world::numbers::UNSAVED }
    }
}

fn kept(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given").join(name)
}

/// Not one differs on these eight; a number of 32 bits may by its last, where a sum of 64 that differs in its own last place is rounded.
const LAST_BIT: f32 = 1.3e-7;

/// The whole block of two worlds, as it was (`given/ours/blocks`); what changes one on purpose keeps it again (`STARGATE_KEEP`).
#[test]
fn the_numbers_of_a_world_are_as_they_were() {
    for seed in [3000, 107] {
        let at = kept(&format!("ours/blocks/{seed}.f32"));
        let made = Made::new(seed, FACE);
        let ours = of(&made.whose(), &made.map);
        let told = bytemuck::bytes_of(&ours);
        if today::keeping() {
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(&at, told).unwrap();
            continue;
        }
        let was = std::fs::read(&at).unwrap();
        assert_eq!(was.len(), told.len(), "{seed}: a block of another length: keep it again");
        let number = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
        let other: Vec<String> = was
            .chunks_exact(4)
            .zip(told.chunks_exact(4))
            .enumerate()
            .filter(|(_, (a, b))| a != b && !((number(a) - number(b)).abs() <= LAST_BIT * number(a).abs()))
            .map(|(k, (a, b))| format!("{k}: {} kept, {} here", number(a), number(b)))
            .collect();
        assert!(other.is_empty(), "{seed}: {} numbers of its block: {:?}", other.len(), &other[..other.len().min(20)]);
    }
}

#[test]
fn the_plants_of_a_world_are_as_they_were() {
    let kept = Kept::read(&kept(""), "trees.jsonl");
    let (mut wrong, mut tipped, mut cells, mut pairs) = (Vec::<String>::new(), 0, 0, std::collections::BTreeMap::<String, usize>::new());
    for line in kept.lines() {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let made = Made::new(seed, line["size"].as_u64().unwrap() as usize);
        let mut hold = |name: &str, found: Vec<String>| wrong.extend(found.into_iter().take(2).map(|f| format!("{seed}, {name}{f}")));
        let covers: Vec<Option<QuickBiome>> = serde_json::from_value(line["covers"].clone()).unwrap();
        let ours = covers_of(&made.map);
        assert_eq!(covers.len(), ours.len());
        (tipped, cells) = (tipped + covers.iter().zip(&ours).filter(|(a, b)| a != b).count(), cells + ours.len());
        for (a, b) in covers.iter().zip(&ours).filter(|(a, b)| a != b) {
            *pairs.entry(format!("{a:?} kept, {b:?} here")).or_insert(0) += 1;
        }
        if covers != ours {
            kept.found(&line["covers"], &json!(ours));
        }
        let bits = own_forms::forms_of(seed);
        hold("forms", kept.differs(&line["forms"], &bits, LAST_PLACES));
        hold("tall", kept.differs(&line["tall"], &own_forms::tall_of(made.system.planet.gravity), LAST_PLACES));
        let (bulge, look, shift) = bulges_of(seed);
        hold("bulges", kept.apart(&line["bulges"], &json!({ "bulge_": bulge, "bulgeLook_": look, "bulgeShift_": shift }), LAST_PLACES));
        // (Those kept anew are the covers' own, or a world whose covers moved would want keeping twice.)
        let roles = roles_by(&made.map, bits, if today::keeping() { &ours } else { &covers });
        let Some(t) = trees_by(&roles, (&made.map, bits), seed, &made.env, &made.system, &made.system.planet) else {
            hold("trees", if line["none"] == json!(true) { vec![] } else { vec![": none here".into()] });
            continue;
        };
        hold("world", kept.differs(&line["world"], &t.world, LAST_PLACES));
        hold("roles", kept.differs(&line["roles"], &roles, LAST_PLACES));
        hold("species", kept.differs(&line["species"], &t.species, LAST_PLACES));
        let shares: serde_json::Map<String, Value> = t.shares.iter().map(|(k, v)| (json!(k).as_str().unwrap().into(), json!(v))).collect();
        hold("shares", kept.apart(&line["shares"], &Value::Object(shares), LAST_PLACES));
        for (name, ours) in [("reach", t.reach), ("foot", t.foot), ("ancient", t.ancient), ("dead", t.dead)] {
            hold(name, kept.differs(&line[name], &ours.to_vec(), Within { share: f64::from(LAST_BIT), much: 0.0 }));
        }
    }
    if kept.keep() {
        return;
    }
    assert!(wrong.is_empty(), "{} names:\n{}", wrong.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    println!("{tipped} cells of {cells} have another cover than kept: {pairs:#?}");
    assert!(tipped * 1000 <= cells, "{tipped} cells of {cells} have another cover than kept");
}
