//! What the Ascended Editor saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, phase A5): `rust/saved/<family>/<thing>.json`,
//! built in by `build.rs`, read into `world::saved::Saved` and laid over the code's numbers of every world made (`Worlds::saved`). A file is the
//! thing's numbers by name, `{"tall": [0.3, 0.7], "stiff": 1.4}`, a range two numbers, the others one; its name is the thing's
//! (`world::saved::file_of`). What is not the game's is said and left out, never laid.
use std::sync::Arc;

use serde_json::Value;
use world::saved::{FAMILIES, Saved, file_of};

include!(concat!(env!("OUT_DIR"), "/saved.rs"));

/// A file's numbers by name, as `Saved::lay` takes them; or why it cannot be read.
pub fn numbers_of(text: &str) -> Result<Vec<(String, Vec<f64>)>, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let Value::Object(m) = v else { return Err("not an object of numbers by name".into()) };
    m.into_iter()
        .map(|(name, v)| {
            let numbers = match &v {
                Value::Number(n) => n.as_f64().map(|n| vec![n]),
                Value::Array(a) => a.iter().map(Value::as_f64).collect(),
                _ => None,
            };
            numbers.map(|n| (name.clone(), n)).ok_or(format!("{name}: not a number nor a list of them"))
        })
        .collect()
}

/// Files read: each its family, its name and its text. What could not be laid, in words.
pub fn read(files: &[(&str, &str, &str)]) -> (Saved, Vec<String>) {
    let mut saved = Saved::default();
    let mut refused = Vec::new();
    for (family, file, text) in files {
        let thing = FAMILIES.iter().find(|f| f.0 == *family).and_then(|f| f.1.iter().find(|t| file_of(t) == *file));
        let Some(thing) = thing else {
            refused.push(format!("{family}/{file}.json: not a thing the game has"));
            continue;
        };
        match numbers_of(text) {
            Ok(numbers) => refused.extend(saved.lay(family, thing, &numbers).into_iter().map(|r| format!("{family}/{file}.json: {r}"))),
            Err(e) => refused.push(format!("{family}/{file}.json: {e}")),
        }
    }
    (saved, refused)
}

/// What is saved now under `root` (`rust/`): the code's, each file of `rust/saved/<family>/` laid over as the game builds it in; what could not
/// be, in words. A running copy's (`Watch`) and the Ascended Editor's.
pub fn on_disk(root: &std::path::Path) -> (Saved, Vec<String>) {
    let mut files: Vec<(String, String, String)> = Vec::new();
    for (family, _) in FAMILIES {
        for entry in std::fs::read_dir(root.join("saved").join(family)).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "json")
                && let (Some(name), Ok(text)) = (path.file_stem(), std::fs::read_to_string(&path))
            {
                files.push((family.to_string(), name.to_string_lossy().into_owned(), text));
            }
        }
    }
    files.sort();
    let each: Vec<(&str, &str, &str)> = files.iter().map(|(f, n, t)| (f.as_str(), n.as_str(), t.as_str())).collect();
    read(&each)
}

/// What was saved when the game was built, read for a world to be made (a few small files); what could not be laid said on the console.
pub fn built() -> Arc<Saved> {
    let (saved, refused) = read(FILES);
    for r in refused {
        eprintln!("saved, left out: {r}");
    }
    Arc::new(saved)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file saved is a thing the game has, each of its numbers one of the thing's, as many as it has: a field renamed fails here, never
    /// drops a number unseen.
    #[test]
    fn every_saved_file_is_a_thing_the_game_has() {
        let (_, refused) = read(FILES);
        assert!(refused.is_empty(), "{refused:?}");
    }

    /// Every number saved is within its row's ends and on its step (`world::saved::Row`), as the Ascended Editor writes it: a file written by
    /// hand past a bar's end is caught here.
    #[test]
    fn every_saved_number_is_within_its_row() {
        for (family, file, text) in FILES {
            let rows = world::saved::rows_of(family);
            for (name, v) in numbers_of(text).expect("numbers") {
                let row = rows.iter().find(|r| r.key == name).unwrap_or_else(|| panic!("{family}/{file}.json: {name} has no row"));
                assert!(row.holds(&v), "{family}/{file}.json: {name} {v:?} not within {:?} on {}", row.ends, row.step);
            }
        }
    }

    /// A file is read by its family and its name, its numbers laid over the code's; one not the game's, or not numbers, is said and left out.
    #[test]
    fn a_thing_saved_is_read_again_the_same() {
        let text = r#"{"tall": [0.3, 0.7], "stiff": 1.4}"#;
        let (saved, refused) = read(&[("grass", "hay-meadow", text), ("grass", "lawn", text), ("grass", "the-shades", "[1, 2]"), ("ferns", "hay-meadow", text)]);
        assert_eq!(refused.len(), 3, "{refused:?}");
        let of = saved.of("grass", "hay meadow").expect("a form");
        assert!(of.contains(&("tall", vec![0.3, 0.7])) && of.contains(&("stiff", vec![1.4])), "{of:?}");
        assert_eq!(saved.of("grass", "the shade's"), Saved::default().of("grass", "the shade's"), "the code's where it could not be read");
        assert_eq!(file_of("the shade's"), "the-shades");
    }
}
