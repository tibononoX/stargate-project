//! The editor's state, kept between runs in `rust/ascended.json` (out of git): the tab in front, what each tab keeps, how they are docked,
//! which are out in windows of their own, where its own window stood (the owner, 2026-12-22: "have the editor remember its window size and
//! position").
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
    /// Where its own window stood, none at first.
    pub window: Option<Placed>,
}

/// Where the editor's window stood: its top left corner and its size, pixels, as it was last neither maximised nor minimised; whether it was
/// maximised.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub at: Option<[i32; 2]>,
    pub size: [u32; 2],
    pub whole: bool,
}
impl Placed {
    /// Never smaller: the window's least, in pixels at Windows' own scale.
    const LEAST: [u32; 2] = [640, 400];
    pub fn written(&self) -> serde_json::Value {
        serde_json::json!({ "at": self.at, "size": self.size, "whole": self.whole })
    }
    pub fn read(v: &serde_json::Value) -> Option<Placed> {
        let pair = |key: &str| -> Option<[i64; 2]> { Some([v.get(key)?.get(0)?.as_i64()?, v.get(key)?.get(1)?.as_i64()?]) };
        let size = pair("size").map(|[w, h]| [w.clamp(i64::from(Placed::LEAST[0]), 16000) as u32, h.clamp(i64::from(Placed::LEAST[1]), 16000) as u32])?;
        let at = pair("at").map(|[x, y]| [x.clamp(-32000, 32000) as i32, y.clamp(-32000, 32000) as i32]);
        Some(Placed { at, size, whole: v.get("whole").and_then(serde_json::Value::as_bool).unwrap_or(false) })
    }
    /// As it is to open where the screens are now (`screens`: each one's top left corner and size, pixels): its corner kept only if its title
    /// bar's left end is on one of them, else Windows places it (a screen unplugged since).
    pub fn on(self, screens: &[([i32; 2], [u32; 2])]) -> Placed {
        let seen = |[x, y]: [i32; 2]| {
            let grip = [i64::from(x) + 100, i64::from(y) + 16];
            screens.iter().any(|(c, s)| (0..2).all(|k| grip[k] >= i64::from(c[k]) && grip[k] < i64::from(c[k]) + i64::from(s[k])))
        };
        Placed { at: self.at.filter(|a| seen(*a)), ..self }
    }
}

/// The state file where none is told: `rust/ascended.json`.
pub fn file(root: &Path) -> std::path::PathBuf {
    root.join(FILE)
}

/// As kept; the View in front, nothing kept and the first arrangement at first.
pub fn read(file: &Path) -> State {
    let read = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let front = read.as_ref().and_then(|v| v.get("front")?.as_str()).and_then(Which::named).filter(|w| *w != Which::Helpbook);
    let mut kept = read.as_ref().and_then(|v| v.get("tabs")?.as_object().cloned()).unwrap_or_default();
    crate::families::nature::taken_in(&mut kept);
    let dock = read.as_ref().and_then(|v| v.get("dock").cloned());
    let out = read.as_ref().and_then(|v| v.get("out")?.as_array().cloned()).unwrap_or_default();
    let settings = crate::settings::Settings::read(read.as_ref().and_then(|v| v.get("settings")));
    let window = read.as_ref().and_then(|v| Placed::read(v.get("window")?));
    State { front: front.unwrap_or(Which::View), kept, dock, out: out.iter().filter_map(crate::layout::Out::read).collect(), settings, window }
}

/// Written beside, then renamed over: no run reads half a file.
pub fn write(file: &Path, s: &State) {
    let out: Vec<serde_json::Value> = s.out.iter().map(crate::layout::Out::written).collect();
    let window = s.window.as_ref().map(Placed::written);
    let v = serde_json::json!({ "front": s.front.name(), "tabs": s.kept, "dock": s.dock, "out": out, "settings": s.settings.written(), "window": window });
    let (to, beside) = (file.to_path_buf(), file.with_extension("json.new"));
    if std::fs::write(&beside, format!("{v:#}\n")).is_ok() {
        let _ = std::fs::rename(&beside, &to);
    }
}
