//! What the Ascended Editor saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, phase A5): `rust/saved/<family>/<thing>.json`,
//! built in by `build.rs`, read into `world::saved::Saved` and laid over the code's numbers of every world made (`Worlds::saved`). A file is the
//! thing's numbers by name, `{"tall": [0.3, 0.7], "stiff": 1.4}`, a range two numbers, the others one; its name is the thing's
//! (`world::saved::file_of`). What is not the game's is said and left out, never laid. The sound's own families (`sound::own`) lie there too, for the
//! game's hearing: no world is made of them. Nor of the wormhole's (`way`), nor of the ships' (`ships/<key>.json`: `sim::craft::numbers`).
use std::sync::Arc;

use serde_json::Value;
use sim::craft::numbers::{self, Numbers};
use sim::craft::ALL;
use sound::own::{FAMILIES as HEARD, Own, things};
use world::saved::{FAMILIES, Saved, file_of};

include!(concat!(env!("OUT_DIR"), "/saved.rs"));

mod way;
pub use way::{CODE as WAY, FAMILY as WORMHOLE, THINGS as OF_THE_WAY, Way, way, way_in, way_on_disk};

/// The ships' family: a file a ship, named by its key.
pub const SHIPS: &str = "ships";

/// Whether a family is a world's: neither the sound's, the wormhole's nor the ships'.
fn of_a_world(family: &str) -> bool {
    ![WORMHOLE, SHIPS].contains(&family) && !HEARD.contains(&family)
}

/// A file's numbers by name, as `Saved::lay` takes them; or why it cannot be read.
pub fn numbers_of(text: &str) -> Result<Vec<(String, Vec<f64>)>, String> {
    numbers_in(&serde_json::from_str(text).map_err(|e| e.to_string())?)
}
/// The same of a value read already.
pub fn numbers_in(v: &Value) -> Result<Vec<(String, Vec<f64>)>, String> {
    let Value::Object(m) = v else { return Err("not an object of numbers by name".into()) };
    m.iter()
        .map(|(name, v)| {
            let numbers = match v {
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
    for (family, file, text) in files.iter().filter(|f| of_a_world(f.0)) {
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

/// The sound's among them, over every voice the code has (`Own::game`): what a hearing is heard by over the table's (`Hearing::heard_by`). What could not be laid, in words.
pub fn heard_in(files: &[(&str, &str, &str)]) -> (Own, Vec<String>) {
    let (mut own, mut refused) = (Own::game(), Vec::new());
    for (family, file, text) in files.iter().filter(|f| HEARD.contains(&f.0)) {
        let said = |r| format!("{family}/{file}.json: {r}");
        let Some(thing) = things(family).into_iter().find(|t| file_of(t) == *file) else {
            refused.push(said("not a thing the game has".into()));
            continue;
        };
        match numbers_of(text) {
            Ok(numbers) => refused.extend(own.lay(family, thing, &numbers).into_iter().map(said)),
            Err(e) => refused.push(said(e)),
        }
    }
    (own, refused)
}
/// What was saved of the sound when the game was built.
pub fn heard_built() -> Own {
    let (own, refused) = heard_in(FILES);
    for r in refused {
        eprintln!("saved, left out: {r}");
    }
    own
}
/// What is saved of it now under `root`.
pub fn heard_on_disk(root: &std::path::Path) -> (Own, Vec<String>) {
    let files = files_under(root, HEARD.into_iter());
    heard_in(&files.iter().map(|(f, n, t)| (f.as_str(), n.as_str(), t.as_str())).collect::<Vec<_>>())
}

/// What is saved now under `root` (`rust/`): the code's, each file of `rust/saved/<family>/` laid over as the game builds it in; what could not
/// be, in words. A running copy's (`Watch`) and the Ascended Editor's.
pub fn on_disk(root: &std::path::Path) -> (Saved, Vec<String>) {
    let files = files_under(root, FAMILIES.into_iter().map(|f| f.0));
    let each: Vec<(&str, &str, &str)> = files.iter().map(|(f, n, t)| (f.as_str(), n.as_str(), t.as_str())).collect();
    read(&each)
}
/// Each file of these families there, in order: its family, its name, its text.
fn files_under(root: &std::path::Path, families: impl Iterator<Item = &'static str>) -> Vec<(String, String, String)> {
    let mut files: Vec<(String, String, String)> = Vec::new();
    for family in families {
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
    files
}

/// The ships' among them, by ship, each figure by its name; what could not be read, in words.
pub fn ships_in<'a>(files: &[(&str, &'a str, &str)]) -> (Vec<(&'a str, Vec<(String, Vec<f64>)>)>, Vec<String>) {
    let (mut ships, mut refused) = (Vec::new(), Vec::new());
    for (family, file, text) in files.iter().filter(|f| f.0 == SHIPS) {
        match numbers_of(text) {
            Ok(numbers) => ships.push((*file, numbers)),
            Err(e) => refused.push(format!("{family}/{file}.json: {e}")),
        }
    }
    (ships, refused)
}
/// What is saved of them now under `root`, over each one's own; what could not be, in words.
pub fn ships_on_disk(root: &std::path::Path) -> ([&'static Numbers; ALL.len()], Vec<String>) {
    let files = files_under(root, [SHIPS].into_iter());
    let each: Vec<(&str, &str, &str)> = files.iter().map(|(f, n, t)| (f.as_str(), n.as_str(), t.as_str())).collect();
    let (ships, mut refused) = ships_in(&each);
    let all = numbers::saved(&ships, &mut refused);
    (all, refused)
}
/// Each ship's numbers as they were saved when the game was built, over its own (`Craft::number`'s order).
pub fn ships_built() -> [&'static Numbers; ALL.len()] {
    let (ships, mut refused) = ships_in(FILES);
    let all = numbers::saved(&ships, &mut refused);
    for r in refused {
        eprintln!("saved, left out: {r}");
    }
    all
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
        let (refused, heard) = (read(FILES).1, heard_in(FILES).1);
        assert!(refused.is_empty() && heard.is_empty(), "{refused:?} {heard:?}");
        let (ships, mut said) = ships_in(FILES);
        numbers::saved(&ships, &mut said);
        assert_eq!(said, Vec::<String>::new());
    }

    /// Every number saved is within its row's ends and on its step (`world::saved::Row`), as the Ascended Editor writes it: a file written by
    /// hand past a bar's end is caught here.
    #[test]
    fn every_saved_number_is_within_its_row() {
        for (family, file, text) in FILES.iter().filter(|f| of_a_world(f.0)) {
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

    /// A ship's are read for that ship alone: no world's saved sees them.
    #[test]
    fn a_ship_saved_is_that_ships_and_no_worlds() {
        let files = [("ships", "teltak", r#"{"flying ahead": 300}"#), ("ships", "jumper", "[1]"), ("grass", "hay-meadow", r#"{"stiff": 1.4}"#)];
        let (ships, unread) = ships_in(&files);
        let mut said = Vec::new();
        let all = numbers::saved(&ships, &mut said);
        assert_eq!((read(&files).1.len(), unread.len(), said.len(), ships.len()), (0, 1, 0, 1));
        assert_eq!(ALL.map(|c| all[c.number()].flight.open.forward), [500.0, 300.0]);
    }

    /// The sound's are read for its hearing alone, by the same files: a world's saved never sees them, nor it a world's.
    #[test]
    fn a_sound_saved_is_the_hearings_and_no_worlds() {
        let files = [("sounds", "step", r#"{"level": 60}"#), ("wind-voices", "a-gully", r#"{"from m/s": 3.5}"#), ("sounds", "thunder", "{}"), ("grass", "hay-meadow", r#"{"stiff": 1.4}"#)];
        let (own, refused) = heard_in(&files);
        assert_eq!(refused, ["sounds/thunder.json: not a thing the game has"]);
        assert_eq!((own.named("step").spl, own.voices.iter().flatten().count()), (60.0, 11));
        assert!(own.voice(sound::blown::Through::Gully).is_some_and(|n| n.from == 3.5));
        assert_eq!(read(&files).1, Vec::<String>::new());
        assert_eq!(heard_in(&[]).0, Own::game());
    }
}
