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

/// The rules by what asks for them: each a file of its own.
const ASKED: &[(&str, &[Entry])] = &[("land", ENTRIES), ("tile", &[Entry { name: "tileCell", same: &["b"] }])];

fn main() {
    println!("cargo::rerun-if-changed=rules");
    let out = std::env::var("OUT_DIR").expect("cargo tells where");
    for (root, entries) in ASKED {
        let made = Library::read(&[Path::new("rules")]).and_then(|l| {
            let names: Vec<&str> = entries.iter().map(|e| e.name).collect();
            let text = l.joined(root, &names, false)?.text;
            written(root, &text, entries)
        });
        match made {
            Ok(text) => std::fs::write(Path::new(&out).join(format!("{root}.rs")), text).expect("written"),
            Err(e) => panic!("{e}"),
        }
    }
}
