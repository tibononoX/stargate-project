//! Answers kept beside a test, and the Rust's own where a rule left today's game on purpose (docs/recipes/leaving-todays-game.md): a test reads
//! its file as `Kept`, the Rust's own copy (`given/ours/<file>`) where there is one, today's else. With `STARGATE_KEEP` set, what differs is laid
//! over them and written there as the Rust's own (`Kept::keep`), and nothing is held; one test at a time (`--test-threads=1`), as several may
//! write one file.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde_json::Value;

use crate::{Within, apart};

/// Whether the tests write what differs as the Rust's own (`STARGATE_KEEP` set).
pub fn keeping() -> bool {
    std::env::var_os("STARGATE_KEEP").is_some()
}

/// A file of answers as a test reads it: where the Rust's own goes and where today's is, its lines, and while keeping where each of their parts
/// is and what differs of them.
pub struct Kept {
    ours: PathBuf,
    today: PathBuf,
    lines: Vec<Value>,
    parts: HashSet<usize>,
    found: Mutex<HashMap<usize, Value>>,
}

fn place(v: &Value) -> usize {
    core::ptr::from_ref(v) as usize
}
fn every(v: &Value, out: &mut HashSet<usize>) {
    out.insert(place(v));
    match v {
        Value::Object(m) => m.values().for_each(|v| every(v, out)),
        Value::Array(a) => a.iter().for_each(|v| every(v, out)),
        _ => {}
    }
}
/// A file's lines, or a `.json` file whole as one.
fn lines_of(path: &Path) -> Option<Vec<Value>> {
    let text = std::fs::read_to_string(path).ok()?;
    if path.extension().is_some_and(|e| e == "json") {
        return serde_json::from_str(&text).ok().map(|v| vec![v]);
    }
    text.lines().map(|l| serde_json::from_str(l).ok()).collect()
}
/// Lays what was found of the lines `from` onto `into`, a copy of them or of what they were made from.
fn lay(from: &Value, into: &mut Value, found: &HashMap<usize, Value>) {
    if let Some(v) = found.get(&place(from)) {
        return *into = v.clone();
    }
    match (from, into) {
        (Value::Object(a), Value::Object(b)) => a.iter().for_each(|(k, v)| b.get_mut(k).into_iter().for_each(|i| lay(v, i, found))),
        (Value::Array(a), Value::Array(b)) => a.iter().zip(b).for_each(|(v, i)| lay(v, i, found)),
        _ => {}
    }
}

impl Kept {
    /// The Rust's own kept in `given/ours`, else today's: all of them where they are written out, the few kept in `given` else.
    pub fn read(given: &Path, name: &str) -> Kept {
        let (ours, today) = (given.join("ours").join(name), given.join(name));
        let lines = lines_of(&ours).or_else(|| crate::lines(name)).or_else(|| lines_of(&today)).unwrap_or_else(|| panic!("no answers kept for {name}"));
        let mut parts = HashSet::new();
        if keeping() {
            lines.iter().for_each(|l| every(l, &mut parts));
        }
        Kept { ours, today, lines, parts, found: Mutex::new(HashMap::new()) }
    }
    pub fn lines(&self) -> &[Value] {
        &self.lines
    }
    /// While keeping: `ours` is what the Rust says where one of these lines says `today`.
    pub fn found(&self, today: &Value, ours: &Value) {
        if self.parts.contains(&place(today)) {
            self.found.lock().unwrap_or_else(PoisonError::into_inner).insert(place(today), ours.clone());
        }
    }
    /// `today::apart`, what differs found.
    pub fn apart(&self, today: &Value, ours: &Value, w: Within) -> Vec<String> {
        let out = apart(today, ours, w);
        if !out.is_empty() {
            self.found(today, ours);
        }
        out
    }
    /// `today::differs`, what differs found.
    pub fn differs(&self, today: &Value, ours: &impl Serialize, w: Within) -> Vec<String> {
        match serde_json::to_value(ours) {
            Ok(v) => self.apart(today, &v, w),
            Err(e) => vec![e.to_string()],
        }
    }
    /// While keeping, lays what was found over the file as it is now (other tests may have written it) and writes it as the Rust's own (none
    /// where it is today's again); true while keeping, when a test holds nothing.
    pub fn keep(&self) -> bool {
        if !keeping() {
            return false;
        }
        let found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let mut lines = lines_of(&self.ours).unwrap_or_else(|| self.lines.clone());
        self.lines.iter().zip(&mut lines).for_each(|(from, into)| lay(from, into, &found));
        if lines_of(&self.today).is_some_and(|today| today == lines) {
            let _ = std::fs::remove_file(&self.ours);
            return true;
        }
        let out: String = lines.iter().map(|l| format!("{l}\n")).collect();
        let _ = std::fs::create_dir_all(self.ours.parent().unwrap_or(Path::new(".")));
        std::fs::write(&self.ours, out).unwrap_or_else(|e| panic!("{}: {e}", self.ours.display()));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_differs_is_laid_where_it_was_found() {
        let from = json!({"a": [1, {"b": 2}], "c": 3});
        let mut into = from.clone();
        let found = HashMap::from([(place(&from["a"][1]["b"]), json!(5)), (place(&from["c"]), json!([4]))]);
        lay(&from, &mut into, &found);
        assert_eq!(into, json!({"a": [1, {"b": 5}], "c": [4]}));
    }
}
