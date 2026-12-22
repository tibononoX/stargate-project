//! The editor's state, kept between runs in `rust/ascended.json` (out of git): the tab in front, what each tab keeps, how they are docked.
use std::path::Path;

use crate::tabs::Which;

const FILE: &str = "ascended.json";

/// What the state file holds: the tab in front, what the tabs kept, their arrangement (`dock::Kept`, written).
pub struct State {
    pub front: Which,
    pub kept: serde_json::Map<String, serde_json::Value>,
    pub dock: Option<serde_json::Value>,
}

/// As kept; the View in front, nothing kept and the first arrangement at first.
pub fn read(root: &Path) -> State {
    let read = std::fs::read_to_string(root.join(FILE)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let front = read.as_ref().and_then(|v| v.get("front")?.as_str()).and_then(Which::named).filter(|w| *w != Which::Helpbook);
    let kept = read.as_ref().and_then(|v| v.get("tabs")?.as_object().cloned()).unwrap_or_default();
    let dock = read.as_ref().and_then(|v| v.get("dock").cloned());
    State { front: front.unwrap_or(Which::View), kept, dock }
}

/// Written beside, then renamed over: no run reads half a file.
pub fn write(root: &Path, s: &State) {
    let v = serde_json::json!({ "front": s.front.name(), "tabs": s.kept, "dock": s.dock });
    let (to, beside) = (root.join(FILE), root.join(format!("{FILE}.new")));
    if std::fs::write(&beside, format!("{v:#}\n")).is_ok() {
        let _ = std::fs::rename(&beside, &to);
    }
}
