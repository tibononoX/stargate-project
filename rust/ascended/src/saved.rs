//! Saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, W3): a thing's numbers written whole to `rust/saved/<family>/<thing>.json`, by
//! the editor alone, on that thing's "Saved"; the game builds them in (`desk::saved`) and lays them over the code's. What is saved now is read
//! from the files there, not from what this copy was built with.
use std::path::{Path, PathBuf};

use world::saved::{FAMILIES, Saved, file_of, rows_of};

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
    let mut files: Vec<(String, String, String)> = Vec::new();
    for (family, _) in FAMILIES {
        for entry in std::fs::read_dir(folder(root).join(family)).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "json")
                && let (Some(name), Ok(text)) = (path.file_stem(), std::fs::read_to_string(&path))
            {
                files.push((family.to_string(), name.to_string_lossy().into_owned(), text));
            }
        }
    }
    files.sort();
    let read: Vec<(&str, &str, &str)> = files.iter().map(|(f, n, t)| (f.as_str(), n.as_str(), t.as_str())).collect();
    desk::saved::read(&read)
}
