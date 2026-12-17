use std::path::Path;

use make::join::Library;
use make::rules::{Entry, written};

const ENTRIES: &[Entry] = &[
    Entry { name: "reliefHere", same: &["px", "px2"] },
    Entry { name: "cratersHere", same: &["px", "levels"] },
    Entry { name: "freshHere", same: &["px"] },
    Entry { name: "slopesHere", same: &["px", "held"] },
    Entry { name: "sumsHere", same: &[] },
];

fn main() {
    println!("cargo::rerun-if-changed=rules");
    let out = std::env::var("OUT_DIR").expect("cargo tells where");
    let made = Library::read(&[Path::new("rules")]).and_then(|l| {
        let names: Vec<&str> = ENTRIES.iter().map(|e| e.name).collect();
        let text = l.joined("land", &names, false)?.text;
        written("land", &text, ENTRIES)
    });
    match made {
        Ok(text) => std::fs::write(Path::new(&out).join("land.rs"), text).expect("written"),
        Err(e) => panic!("{e}"),
    }
}
