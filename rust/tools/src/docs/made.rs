use std::fmt::Write;
use std::path::Path;

use super::laws;
use crate::tree::Tree;

const NOTE: &str = "Made from the code by `tools docs`, never by hand.\n";

/// Each page made from the code, by its path.
pub fn pages(tree: &Tree) -> Vec<(String, String)> {
    vec![("docs/made/crates.md".into(), crates(tree))]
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
