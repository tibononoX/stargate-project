//! The editor's state, kept between runs in `rust/ascended.json` (out of git): the tab in front, what each tab keeps, how they are docked,
//! which are out in windows of their own.
use std::path::Path;

use crate::tabs::Which;

const FILE: &str = "ascended.json";

/// What the state file holds: the tab in front, what the tabs kept, their arrangement (`dock::Kept`, written).
pub struct State {
    pub front: Which,
    pub kept: serde_json::Map<String, serde_json::Value>,
    pub dock: Option<serde_json::Value>,
    /// The tabs taken out, each in a window of its own.
    pub out: Vec<crate::layout::Out>,
    /// The editor's settings (its Settings menu).
    pub settings: crate::settings::Settings,
}

/// The state file where none is told: `rust/ascended.json`.
pub fn file(root: &Path) -> std::path::PathBuf {
    root.join(FILE)
}

/// As kept; the View in front, nothing kept and the first arrangement at first.
pub fn read(file: &Path) -> State {
    let read = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let front = read.as_ref().and_then(|v| v.get("front")?.as_str()).and_then(Which::named).filter(|w| *w != Which::Helpbook);
    let kept = read.as_ref().and_then(|v| v.get("tabs")?.as_object().cloned()).unwrap_or_default();
    let dock = read.as_ref().and_then(|v| v.get("dock").cloned());
    let out = read.as_ref().and_then(|v| v.get("out")?.as_array().cloned()).unwrap_or_default();
    let settings = crate::settings::Settings::read(read.as_ref().and_then(|v| v.get("settings")));
    State { front: front.unwrap_or(Which::View), kept, dock, out: out.iter().filter_map(crate::layout::Out::read).collect(), settings }
}

/// Written beside, then renamed over: no run reads half a file.
pub fn write(file: &Path, s: &State) {
    let out: Vec<serde_json::Value> = s.out.iter().map(crate::layout::Out::written).collect();
    let v = serde_json::json!({ "front": s.front.name(), "tabs": s.kept, "dock": s.dock, "out": out, "settings": s.settings.written() });
    let (to, beside) = (file.to_path_buf(), file.with_extension("json.new"));
    if std::fs::write(&beside, format!("{v:#}\n")).is_ok() {
        let _ = std::fs::rename(&beside, &to);
    }
}
