//! Makes Rust of the rules of land that the processor asks for too (`world/rules`), each to a file of its own; the crates beside this one (`land_places`,
//! `land_ground`, `land_rest`) are compiled of them at once, side by side, and none of it again when `world` alone changes.
use std::path::Path;

use make::join::Library;
use make::rules::{Entry, written};

const RULES: &str = "../world/rules";

const ENTRIES: &[Entry] = &[
    Entry { name: "reliefHere", same: &["px", "px2"] },
    Entry { name: "cratersHere", same: &["px", "levels"] },
    Entry { name: "freshHere", same: &["px"] },
    Entry { name: "riseHere", same: &["px", "px2"] },
    Entry { name: "slopesHere", same: &["px", "held"] },
    Entry { name: "northHere", same: &[] },
    Entry { name: "sumsHere", same: &[] },
];

/// The rules by what asks for them: each a file of its own.
const ASKED: &[(&str, &[Entry])] = &[
    ("land", ENTRIES),
    ("tile", &[Entry { name: "tileCell", same: &["b"] }, Entry { name: "landHeld", same: &["b"] }, Entry { name: "uphillAt", same: &["b"] }, Entry { name: "bareAt", same: &[] }]),
    ("places", &[Entry { name: "grownCell", same: &["b"] }]),
    ("roof", &[Entry { name: "roofCell", same: &["b"] }]),
    ("under", &[Entry { name: "underCell", same: &["b"] }]),
    ("ground", &[Entry { name: "groundHere", same: &[] }, Entry { name: "groundCovers", same: &["wide"] }, Entry { name: "heightAt", same: &["px"] }, Entry { name: "bedAt", same: &[] }, Entry { name: "riverRuns", same: &["pull", "which"] }, Entry { name: "icedAt", same: &["season"] }]),
    ("lies", &[Entry { name: "liesCell", same: &["b"] }]),
    ("mapCover", &[Entry { name: "coverMost", same: &[] }, Entry { name: "bogMay_", same: &[] }, Entry { name: "formSettled_", same: &[] }]),
    ("clusters", &[Entry { name: "gathersAt", same: &[] }]),
    ("bushPlaces", &[Entry { name: "thicketAt_", same: &[] }, Entry { name: "thicketKept_", same: &["kept", "gathers"] }]),
    ("fields", &[Entry { name: "fieldAt_", same: &["ground"] }, Entry { name: "fieldBand_", same: &[] }]),
    ("winds", &[Entry { name: "windOver", same: &["lean"] }]),
    ("weather", &[Entry { name: "weatherOf", same: &[] }, Entry { name: "weatherUnder", same: &[] }, Entry { name: "weatherPlace", same: &[] }, Entry { name: "weatherFields", same: &[] }, Entry { name: "weatherAloft", same: &[] }, Entry { name: "weatherWind", same: &[] }]),
    ("stonesUnder", &[Entry { name: "stonesUnder_", same: &[] }]),
    (
        "gateLand",
        &[
            Entry { name: "gateRelief", same: &[] },
            Entry { name: "gateBare", same: &[] },
            Entry { name: "gateFine", same: &[] },
            Entry { name: "gateNoise", same: &["i", "n"] },
            Entry { name: "gateOver", same: &[] },
            Entry { name: "gateCut", same: &[] },
        ],
    ),
];
/// What the card reads from pictures, the processor reads from lists.
const SWAPS: [(&str, &str); 1] = [("bound", "boundLists")];

fn main() {
    println!("cargo::rerun-if-changed={RULES}");
    let out = std::env::var("OUT_DIR").expect("cargo tells where");
    let mut given = std::collections::BTreeMap::new();
    for (root, entries) in ASKED {
        let made = Library::read(&[Path::new(RULES)]).and_then(|l| {
            let names: Vec<&str> = entries.iter().map(|e| e.name).collect();
            let text = l.joined_with(root, &names, false, &SWAPS.map(|(a, b)| (a.to_string(), b.to_string())))?.text;
            written(root, &text, entries)
        });
        match made {
            Ok((blocks, text)) => {
                given.extend(blocks);
                std::fs::write(Path::new(&out).join(format!("{root}.rs")), text).expect("written");
            }
            Err(e) => panic!("{e}"),
        }
    }
    // (Where the crates that stand on this one find theirs: `DEP_LAND_RULES_OUT`, in their build.rs.)
    println!("cargo::metadata=out={out}");
    std::fs::write(Path::new(&out).join("given.rs"), given.into_values().collect::<String>()).expect("written");
}
