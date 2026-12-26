//! A world's numbers against today's: the block of the eight kept worlds, byte by byte (tools/today/answers/rules.ts); the plants of many more, name by name
//! (trees.ts). A cell's cover is the land's own rule's, in 32 bits: one on a hair of a border may be its neighbour's, and a world's trees follow its covers. So
//! the trees are held to today's from today's covers, the covers counted, and the block but for its trees' rows.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use base::bytemuck;
use forms::age::AGES;
use rules::environment::{Environment, seeded_planet};
use rules::system::{StarSystem, star_system};
use serde_json::{Value, json};
use today::{Kept, LAST_PLACES, Within, differs, folder, lines};
use world::given::World_;
use world::map::covers::QuickBiome;
use world::map::{FACE, GlobeMap, gate_orbit_as_today, globe_plan};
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
        // (Its year as today's climate drew it: the orbits are our own since 2026-12-22.)
        let map = globe_plan(&env, seed, &system.planet, system.star.age, size, &gate_orbit_as_today(&env, seed), None).0;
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

#[test]
fn the_numbers_of_a_world_are_today_s() {
    // (Two in git, for a computer without the answers.)
    let at = folder().map_or_else(|| kept("today/rules"), |f| f.join("rules"));
    let mut seen = 0;
    for seed in [3000, 114, 41, 6, 86, 161, 107, 66] {
        let Ok(bytes) = std::fs::read(at.join(format!("{seed}/world.u8"))) else { continue };
        seen += 1;
        let made = Made::new(seed, FACE);
        let ours = of(&made.whose(), &made.map);
        let told = bytemuck::bytes_of(&ours);
        // (Ours goes on past the end of today's: what this game alone has.)
        assert!(bytes.len() <= told.len(), "{seed}: {} bytes today, {} here", bytes.len(), told.len());
        // (Its trees' rows are its covers': `the_plants_of_a_world_are_today_s`. Its highest land is ours alone, where today's block has a hole: today's
        // worker found it from the map itself.)
        let trees = [
            (core::mem::offset_of!(World_, treeOwn_), size_of_val(&ours.treeOwn_)),
            (core::mem::offset_of!(World_, treeElders_), size_of_val(&ours.treeElders_)),
            (core::mem::offset_of!(World_, top_), size_of_val(&ours.top_)),
        ];
        let words = bytes.chunks_exact(4).zip(told.chunks_exact(4)).enumerate().filter(|(k, _)| !trees.iter().any(|(from, long)| (*from..from + long).contains(&(4 * k))));
        let other: Vec<String> = words
            .filter(|(_, (a, b))| a != b)
            .map(|(k, (a, b))| (k, f32::from_le_bytes(a.try_into().unwrap()), f32::from_le_bytes(b.try_into().unwrap())))
            .map(|(k, a, b)| format!("{k}: {a} today, {b} here{}", if (a - b).abs() <= LAST_BIT * a.abs() { "" } else { " (!)" }))
            .collect();
        println!("{seed}: {} of {} numbers differ {other:?}", other.len(), bytes.len() / 4);
        assert!(!other.iter().any(|o| o.ends_with("(!)")), "{seed}: {other:?}");
    }
    assert!(seen >= 2);
}

#[test]
fn the_plants_of_a_world_are_today_s() {
    // (The Rust's own where a rule left today's game on purpose: `today::Kept`.)
    let kept = Kept::read(&kept(""), "trees.jsonl");
    let (mut wrong, mut tipped, mut cells, mut pairs) = (Vec::<String>::new(), 0, 0, std::collections::BTreeMap::<String, usize>::new());
    // (Each species whole, where today's answers are at hand: they are too many to keep here.)
    let whole = lines("species.jsonl").unwrap_or_default();
    let ages = lines("ages.jsonl").unwrap_or_default();
    let (mut held, mut aged) = (0, 0);
    for line in kept.lines() {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let made = Made::new(seed, line["size"].as_u64().unwrap() as usize);
        let mut hold = |name: &str, found: Vec<String>| wrong.extend(found.into_iter().take(2).map(|f| format!("{seed}, {name}{f}")));
        let covers: Vec<Option<QuickBiome>> = serde_json::from_value(line["covers"].clone()).unwrap();
        let ours = covers_of(&made.map);
        assert_eq!(covers.len(), ours.len());
        (tipped, cells) = (tipped + covers.iter().zip(&ours).filter(|(a, b)| a != b).count(), cells + ours.len());
        for (a, b) in covers.iter().zip(&ours).filter(|(a, b)| a != b) {
            *pairs.entry(format!("{a:?} today, {b:?} here")).or_insert(0) += 1;
        }
        if covers != ours {
            kept.found(&line["covers"], &json!(ours));
        }
        let bits = own_forms::forms_of(seed);
        hold("forms", kept.differs(&line["forms"], &bits, LAST_PLACES));
        hold("tall", kept.differs(&line["tall"], &own_forms::tall_of(made.system.planet.gravity), LAST_PLACES));
        let (bulge, look, shift) = bulges_of(seed);
        hold("bulges", kept.apart(&line["bulges"], &json!({ "bulge_": bulge, "bulgeLook_": look, "bulgeShift_": shift }), LAST_PLACES));
        let roles = roles_by(&made.map, bits, &covers);
        let Some(t) = trees_by(&roles, (&made.map, bits), seed, &made.env, &made.system, &made.system.planet) else {
            hold("trees", if line["none"] == json!(true) { vec![] } else { vec![": none here".into()] });
            continue;
        };
        hold("world", kept.differs(&line["world"], &t.world, LAST_PLACES));
        hold("roles", kept.differs(&line["roles"], &roles, LAST_PLACES));
        hold("species", kept.differs(&line["species"], &t.species, LAST_PLACES));
        for ((kind, _), ours) in t.species.iter().zip(&t.wholes) {
            let name = json!(kind);
            // (What climbs them is ours alone, the plant maker's slice 8.)
            let mut ours = ours.clone();
            ours.matter.climbers = None;
            if let Some(today) = whole.iter().find(|w| w["world"] == json!(seed) && w["kind"] == name) {
                hold(&format!("{name} whole"), differs(&today["species"], &ours, LAST_PLACES));
                held += 1;
            }
            for today in ages.iter().filter(|a| a["world"] == json!(seed) && a["kind"] == name) {
                let age = AGES.iter().find(|a| json!(a) == today["age"]).unwrap();
                let told: Value = ["genes", "build", "matter"].iter().map(|part| ((*part).to_string(), today[part].clone())).collect::<serde_json::Map<_, _>>().into();
                hold(&format!("{name} {age:?}"), differs(&told, &ours.at(*age), LAST_PLACES));
                aged += 1;
            }
        }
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
    println!("{held} species held whole to today's, {aged} of their ages");
    assert!(ages.is_empty() || aged > 7000, "{aged} ages held");
    assert!(whole.is_empty() || held > 1000, "{held} species held whole");
    println!("{tipped} cells of {cells} have another cover than today's: {pairs:#?}");
    assert!(tipped * 1000 <= cells, "{tipped} cells of {cells} have another cover than today's");
}
