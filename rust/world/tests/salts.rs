//! The plant maker's salts (docs/plant-maker-plan/01-the-maker-now.md, "The plant maker's block"): 6000 to 6199 are its own, twenty a family,
//! written only in that family's files and each once. Read in the sources as text: a salt is a number written in a `Stream::new(` or in a
//! `const` of a `u32` or of `u32`s (`const FORM: u32 = 6001;`, `const SALTS: [u32; 3] = ...`).
#![allow(clippy::unwrap_used)]
use std::path::{Path, PathBuf};

/// Each family's first salt and its files (a folder ends in `/`), from `rust/`.
const FAMILIES: [(&str, u32, &[&str]); 10] = [
    ("grass", 6000, &["forms/src/grass/", "world/src/numbers/grass/"]),
    ("cacti", 6020, &["forms/src/flora/ribbed/", "forms/src/flora/cacti/"]),
    ("bamboo", 6040, &["forms/src/flora/culms/", "world/rules/bamboo.wgsl"]),
    ("mushrooms", 6060, &["forms/src/flora/fungi/"]),
    ("stones", 6080, &["forms/src/rocks/", "forms/src/pigment.rs"]),
    ("bushes", 6100, &["forms/src/flora/shrubs/"]),
    ("small plants", 6120, &["forms/src/flora/herbs/", "world/src/numbers/fields.rs"]),
    ("climbers", 6140, &["forms/src/climbers/"]),
    ("what is left", 6160, &["forms/src/flora/remains/"]),
    ("what glows", 6180, &["world/src/numbers/glows.rs"]),
];
const BLOCK: std::ops::Range<u32> = 6000..6200;
const EACH: u32 = 20;

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Whole numbers written in a line's code (not its comment, not a part of a decimal or of a name).
fn numbers(line: &str) -> Vec<u32> {
    let code = line.split("//").next().unwrap_or("");
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut k = 0;
    while k < b.len() {
        if b[k].is_ascii_digit() && (k == 0 || !(b[k - 1].is_ascii_alphanumeric() || b[k - 1] == b'_' || b[k - 1] == b'.')) {
            let from = k;
            while k < b.len() && (b[k].is_ascii_digit() || b[k] == b'_') {
                k += 1;
            }
            let decimal = k < b.len() && (b[k] == b'.' || b[k] == b'e' || b[k] == b'E');
            if !decimal && let Ok(n) = code[from..k].replace('_', "").parse() {
                out.push(n);
            }
        } else {
            k += 1;
        }
    }
    out
}

#[test]
fn the_plant_maker_s_salts_are_its_families_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for crate_ in std::fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("Cargo.toml").exists() && p.join("src").exists()) {
        sources(&crate_.join("src"), &mut files);
    }
    let mut seen: Vec<(u32, String)> = Vec::new();
    let mut wrong = Vec::new();
    for f in &files {
        let name = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(f).unwrap();
        // (Not what is only a file's tests.)
        let text = text.split("#[cfg(test)]").next().unwrap_or("");
        for (l, line) in text.lines().enumerate() {
            let salt = line.contains("Stream::new(")
                || line.trim_start().split_once(':').is_some_and(|(head, ty)| head.split_whitespace().any(|w| w == "const") && (ty.trim_start().starts_with("u32") || ty.trim_start().starts_with("[u32")));
            if !salt {
                continue;
            }
            // (A family's files draw none of the salts outside the block: a whole number of a thousand or more there is one, as today's 5153.)
            let family = FAMILIES.iter().find(|(_, _, own)| own.iter().any(|o| if o.ends_with('/') { name.starts_with(o) } else { name == *o }));
            if let Some((f, ..)) = family {
                for n in numbers(line).into_iter().filter(|n| *n >= 1000 && !BLOCK.contains(n)) {
                    wrong.push(format!("{name}:{}: {n}, outside the block, in the {f}'s files", l + 1));
                }
            }
            for n in numbers(line).into_iter().filter(|n| BLOCK.contains(n)) {
                let whose = FAMILIES.iter().find(|(_, first, _)| (*first..first + EACH).contains(&n));
                let at = format!("{name}:{}", l + 1);
                match whose {
                    Some((_, _, own)) if own.iter().any(|o| if o.ends_with('/') { name.starts_with(o) } else { name == *o }) => {}
                    Some((family, ..)) => wrong.push(format!("{at}: {n}, the {family}'s, outside its files")),
                    None => wrong.push(format!("{at}: {n}, of no family yet")),
                }
                if let Some((_, was)) = seen.iter().find(|(m, _)| *m == n) {
                    wrong.push(format!("{at}: {n} written again (first at {was})"));
                }
                seen.push((n, at));
            }
        }
    }
    println!("{} files read; the block's salts written: {seen:?}", files.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}
