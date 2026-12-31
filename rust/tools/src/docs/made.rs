use std::fmt::Write;
use std::path::Path;

use draw::list::{Deep, FRAME, Into, Res, life};
use draw::pictures;
use make::join::Library;
use make::programs::Programs;

use super::laws;
use crate::tree::Tree;

const NOTE: &str = "Made from the code by `tools docs`, never by hand.\n";

/// Each page made from the code, by its path.
pub fn pages(tree: &Tree) -> Vec<(String, String)> {
    let mut all = vec![("docs/made/crates.md".to_string(), crates(tree))];
    // (What a tree tried in a test has none of.)
    if tree.files.contains_key("draw/src/list.rs") {
        all.push(("docs/made/frame.md".into(), frame()));
        all.push(("docs/made/programs.md".into(), programs(tree)));
    }
    all
}

pub fn write(tree: &Tree, root: &Path) -> Result<String, String> {
    let all = pages(tree);
    for (path, text) in &all {
        let to = root.join(path);
        std::fs::create_dir_all(to.parent().unwrap_or(root)).map_err(|e| e.to_string())?;
        std::fs::write(&to, text).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(format!("{} pages made", all.len()))
}

pub fn check(tree: &Tree, wrong: &mut Vec<String>) {
    for (path, text) in pages(tree) {
        if tree.files.get(&path) != Some(&text) {
            wrong.push(format!("{path}: not what the code gives today: cargo run -p tools -- docs"));
        }
    }
}

fn crates(tree: &Tree) -> String {
    let mut s = format!("# The crates\n\n{NOTE}\n| Crate | Stands on | Built or tried with | Files | Lines |\n|---|---|---|---|---|\n");
    for (name, (on, with)) in laws::uses(tree) {
        let mine: Vec<&str> = tree.sources().filter(|(p, _)| p.starts_with(&format!("{name}/"))).map(|(_, t)| t).collect();
        let list = |l: &[&str]| l.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", ");
        writeln!(s, "| `{name}` | {} | {} | {} | {} |", list(&on), list(&with), mine.len(), mine.iter().map(|t| t.lines().count()).sum::<usize>()).ok();
    }
    s
}

fn named(all: impl IntoIterator<Item = Res>) -> String {
    all.into_iter().map(|r| format!("{r:?}")).collect::<Vec<_>>().join(", ")
}

/// The passes of a frame, and what they make for one another.
fn frame() -> String {
    let mut s = format!("# A frame's passes\n\n{NOTE}\n| | Pass | Programs | Reads | Draws into | Depth and marks | Runs |\n|---|---|---|---|---|---|---|\n");
    for (k, p) in FRAME.iter().enumerate() {
        let (into, depth) = match p.into {
            Into::Lists(l) => (named(l.iter().copied()), String::new()),
            Into::Copied(from, to) => (format!("{to:?}, copied from {from:?}"), String::new()),
            Into::Colours { colours, depth, one } => {
                let each = colours.iter().map(|(r, new)| format!("{r:?}{}", if *new { "" } else { ", as it was left" }));
                let one = one.map(|r| format!("its samples made one in {r:?}"));
                let how = |d| match d {
                    Deep::New => "begun anew",
                    Deep::Marks => "its marks alone written",
                    Deep::Read => "read",
                    Deep::On => "gone on with",
                };
                (each.chain(one).collect::<Vec<_>>().join("; "), depth.map_or(String::new(), |(r, d)| format!("{r:?}, {}", how(d))))
            }
        };
        writeln!(s, "| {} | {} | {} | {} | {into} | {depth} | {:?} |", k + 1, p.name, p.programs.join(", "), named(p.reads.iter().copied()), p.when).ok();
    }
    s += "\n## What they make\n\nTwo in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.\n\n| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |\n|---|---|---|---|---|---|---|---|\n";
    for (r, place) in pictures::places(FRAME, false) {
        if let (Some(m), Some((from, to))) = (pictures::made(r), life(FRAME, r)) {
            writeln!(s, "| {r:?} | {:?} | {} | {} | {} | {} | {} | {place} |", m.format, m.layers, m.samples, m.layers * m.samples * m.each, FRAME[from].name, FRAME[to].name).ok();
        }
    }
    s
}

/// Names in their order, those of one folder together: `foot, made/{air, sky}`.
fn by_folder(names: &[&str]) -> String {
    let of = |n: &str| n.rsplit_once('/').map_or(String::new(), |(f, _)| format!("{f}/"));
    let told = names.chunk_by(|a, b| of(a) == of(b)).map(|all| match (of(all[0]), all.len()) {
        (f, 1) => format!("{f}{}", &all[0][f.len()..]),
        (f, _) if f.is_empty() => all.join(", "),
        (f, _) => format!("{f}{{{}}}", all.iter().map(|n| &n[f.len()..]).collect::<Vec<_>>().join(", ")),
    });
    told.collect::<Vec<_>>().join(", ")
}
/// The programs, whole: which modules each is joined from.
fn programs(tree: &Tree) -> String {
    let under = |start: &str| tree.files.iter().filter_map(move |(p, t)| Some((p.strip_prefix(start)?.strip_suffix(".wgsl")?.to_string(), t.clone()))).collect::<Vec<_>>();
    let files: Vec<_> = under("draw/shaders/").into_iter().chain(under("world/rules/")).collect();
    let table = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../draw/shaders/programs.txt")).unwrap_or_default();
    let mut s = format!(
        "# The programs\n\n{NOTE}\nTold in `draw/shaders/programs.txt`: a name, its world's kind, its tiles' kind. Lines as they are joined; those joined alike in one row. A module named here may give one function alone: only what is reached comes.\n\n| Program | Lines | Joined from |\n|---|---|---|\n"
    );
    match Library::of(files).and_then(|l| Programs::of(&table, l)) {
        Err(e) => s += &e,
        Ok(all) => {
            // (Those of the same modules and as many lines in one row, or the page is too long to be read.)
            let mut rows: Vec<(Vec<&str>, usize, String)> = Vec::new();
            for p in &all.list {
                let mut from: Vec<&str> = p.texts().flat_map(|(_, j)| &j.from).map(|(_, module, _)| module.as_str()).collect();
                from.sort_unstable();
                from.dedup();
                let lines = p.texts().map(|(_, j)| j.text.lines().count()).sum::<usize>();
                match rows.iter_mut().find(|(f, l, _)| *f == from && *l == lines) {
                    Some((.., names)) => *names += &format!(", {}", p.name),
                    None => rows.push((from, lines, p.name.clone())),
                }
            }
            for (from, lines, names) in rows {
                writeln!(s, "| {names} | {lines} | {} |", by_folder(&from)).ok();
            }
        }
    }
    s
}
