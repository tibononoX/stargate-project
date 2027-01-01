//! What is read, each from where it is kept already. Nothing is asked of a session, nothing leaves the computer, nothing is changed but
//! the owner's own tickets (`issues`).
pub mod acts;
pub mod docs;
pub mod far;
pub mod features;
pub mod friends;
pub mod git;
pub mod guess;
pub mod heat;
pub mod issues;
pub mod kept;
pub mod joined;
pub mod laptop;
pub mod logs;
pub mod owners;
pub mod machine;
pub mod paces;
pub mod pictured;
pub mod place;
pub mod mine;
pub mod released;
pub mod players;
pub mod plans;
pub mod prices;
pub mod record;
pub mod runs;
pub mod sessions;
pub mod steps;
pub mod swept;
pub mod told;
pub mod tokens;
pub mod turns;
pub mod written;

use serde_json::Value;

/// A text of a JSON object; none, empty.
pub fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}
pub fn whole(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(|n| n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)))
}
pub fn yes(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
/// A list of texts.
pub fn texts(v: &Value, key: &str) -> Vec<String> {
    v.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default()
}
/// The lines of a file of JSON lines that can be read.
pub fn lines(file: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(file).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}
/// When a file was last written and how long it is: whether to read it again.
pub fn mark(file: &std::path::Path) -> Option<(i64, u64)> {
    mark_of(&std::fs::metadata(file).ok()?)
}
pub fn mark_of(m: &std::fs::Metadata) -> Option<(i64, u64)> {
    let at = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as i64;
    Some((at, m.len()))
}

/// How much of all this has been read since the window opened (the owner, 2026-12-30: "Overviewer takes a lot of time to open up"): what is not says so, rather than none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Come {
    #[default]
    Nothing,
    /// The turns and the computer.
    Turns,
    /// All but what git tells: on a full computer it is the slowest.
    Own,
    All,
}
