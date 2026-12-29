//! Saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, W3): a thing's numbers written whole to `rust/saved/<family>/<thing>.json`, by
//! the editor alone, on that thing's "Saved"; the game builds them in (`desk::saved`) and lays them over the code's. What is saved now is read
//! from the files there, not from what this copy was built with.
use std::path::{Path, PathBuf};

pub use desk::saved::heard_on_disk;
use desk::saved::{WORMHOLE, Way};
use sim::craft::Craft;
use sim::craft::numbers::Numbers;
use sound::craft::Ship;
use sound::own::{Own, SHIPS};
use world::saved::{Saved, file_of, rows_of};

/// `rust/saved/`, `root` being `rust/`.
pub fn folder(root: &Path) -> PathBuf {
    root.join("saved")
}
/// A thing's file: `rust/saved/grass/hay-meadow.json`.
pub fn file(root: &Path, family: &str, thing: &str) -> PathBuf {
    folder(root).join(family).join(format!("{}.json", file_of(thing)))
}

/// A thing's numbers as `saved` has them, written whole: each figure on its row's step within its ends, a range two numbers and the others one,
/// its keys sorted; beside, then renamed over, so no copy reads half a file. Where it went, or why it could not.
pub fn write(root: &Path, family: &str, thing: &str, saved: &Saved) -> Result<PathBuf, String> {
    let numbers = saved.of(family, thing).ok_or(format!("{family}: no {thing}"))?;
    let rows = rows_of(family);
    let mut m = serde_json::Map::new();
    for (key, v) in numbers {
        let row = rows.iter().find(|r| r.key == key).ok_or(format!("{family}: {key} has no row"))?;
        let v: Vec<f64> = v.iter().map(|x| row.snapped(*x)).collect();
        m.insert(key.into(), if row.range { serde_json::json!(v) } else { serde_json::json!(v[0]) });
    }
    written(root, (family, thing), m)
}
/// One of the sound's own families (`sound::own`), a thing's numbers as this has them, written whole the same way.
pub fn write_heard(root: &Path, own: &Own, family: &str, thing: &str) -> Result<PathBuf, String> {
    let numbers = own.numbers_of(family, thing).ok_or(format!("{family}: no {thing}"))?;
    written(root, (family, thing), numbers.into_iter().map(|(n, v)| (n.to_string(), told(&v))).collect())
}
/// A ship's own numbers, what of them differs from its own file's alone; nothing does: its file taken away, if it has one.
pub fn write_numbers(root: &Path, of: Craft, numbers: &Numbers) -> Result<(), String> {
    let (key, changed) = (of.spec().key, numbers.changed(of.numbers()));
    if let Some((name, _)) = changed.iter().find(|c| !c.1.is_finite()) {
        return Err(format!("{name}: a figure without an end is not saved"));
    }
    written_or_gone(root, (desk::saved::SHIPS, key), changed)
}
/// A ship's own sound, what of it differs from the code's alone; nothing does: its file taken away, if it has one.
pub fn write_ship(root: &Path, own: &Own, ship: Ship) -> Result<(), String> {
    written_or_gone(root, (SHIPS, ship.key()), own.ship_changed(ship))
}
fn written_or_gone(root: &Path, (family, thing): (&str, &str), changed: Vec<(&'static str, f64)>) -> Result<(), String> {
    if !changed.is_empty() {
        return written(root, (family, thing), changed.into_iter().map(|(n, v)| (n.to_string(), told(&[v]))).collect()).map(|_| ());
    }
    let there = file(root, family, thing);
    if there.exists() { std::fs::remove_file(&there).map_err(|e| format!("{}: {e}", there.display())) } else { Ok(()) }
}
/// A group of the wormhole's own numbers (`desk::saved::Way`), written whole the same way.
pub fn write_way(root: &Path, way: &Way, thing: &str) -> Result<PathBuf, String> {
    let numbers = way.of(thing).ok_or(format!("{WORMHOLE}: no {thing}"))?;
    written(root, (WORMHOLE, thing), numbers.into_iter().map(|(n, v)| (n.to_string(), told(&v))).collect())
}
/// One number, or a list of them.
fn told(v: &[f64]) -> serde_json::Value {
    if let [one] = v { serde_json::json!(one) } else { serde_json::json!(v) }
}
/// Beside, then renamed over.
fn written(root: &Path, (family, thing): (&str, &str), m: serde_json::Map<String, serde_json::Value>) -> Result<PathBuf, String> {
    let to = file(root, family, thing);
    let beside = to.with_extension("json.new");
    let failed = |e: std::io::Error| format!("{}: {e}", to.display());
    std::fs::create_dir_all(folder(root).join(family)).map_err(failed)?;
    std::fs::write(&beside, format!("{:#}\n", serde_json::Value::Object(m))).map_err(failed)?;
    std::fs::rename(&beside, &to).map_err(failed)?;
    Ok(to)
}

/// What is saved now: the code's numbers, each file under `rust/saved/` laid over as the game will build it in; what could not be, in words.
pub fn on_disk(root: &Path) -> (Saved, Vec<String>) {
    desk::saved::on_disk(root)
}
