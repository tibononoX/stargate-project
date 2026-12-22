//! The editor's state, kept between runs in `rust/ascended.json` (out of git): the tab in front, and what each tab keeps.
use std::path::Path;

use crate::tabs::Which;

const FILE: &str = "ascended.json";

/// The tab in front and what the tabs kept; the Light and layers tab and nothing at first.
pub fn read(root: &Path) -> (Which, serde_json::Map<String, serde_json::Value>) {
    let read = std::fs::read_to_string(root.join(FILE)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let front = read.as_ref().and_then(|v| v.get("front")?.as_str()).and_then(Which::named).filter(|w| !matches!(w, Which::View | Which::Helpbook));
    let kept = read.as_ref().and_then(|v| v.get("tabs")?.as_object().cloned()).unwrap_or_default();
    (front.unwrap_or(Which::Light), kept)
}

/// Written beside, then renamed over: no run reads half a file.
pub fn write(root: &Path, front: Which, kept: serde_json::Map<String, serde_json::Value>) {
    let v = serde_json::json!({ "front": front.name(), "tabs": kept });
    let (to, beside) = (root.join(FILE), root.join(format!("{FILE}.new")));
    if std::fs::write(&beside, format!("{v:#}\n")).is_ok() {
        let _ = std::fs::rename(&beside, &to);
    }
}
