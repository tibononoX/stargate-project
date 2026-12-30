//! What the owner has set for all the turns by the overview's switches (`pages/turns.rs`): files beside the turns that the overview alone writes, and that
//! scripts/turn.mjs, its helper and the game read.
use std::path::Path;

use serde_json::Value;

use super::{turns::Ticket, whole};

/// How much of the computer the sessions may take, as the owner picks it (2026-12-24: "there'll be 3 modes "Slow, normal, full" to cap how much the sessions
/// can use from the computer"; the same day, their names: "Rename those in Slower, Slow, Normal"): scripts/turnLoad.mjs, `MODES`, whose figures these are.
/// Windows holds them under it (scripts/turnCap.ps1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Slower,
    #[default]
    Slow,
    Normal,
}
/// No limit for a third turn: the memory alone counts.
pub const FREE: i64 = i64::MAX;
impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Slower, Mode::Slow, Mode::Normal];
    pub fn name(self) -> &'static str {
        ["Slower", "Slow", "Normal"][self as usize]
    }
    /// Its word in the turns' script and in `mode.json`: those it had first, for a file or a script of before to be read right.
    pub fn word(self) -> &'static str {
        ["slow", "normal", "full"][self as usize]
    }
    /// The share of the processor's threads they are held to, percent; all of them, 0.
    pub fn cap(self) -> u32 {
        [50, 75, 0][self as usize]
    }
    /// Turns that run the game at once.
    pub fn games(self) -> usize {
        [1, 2, 2][self as usize]
    }
    /// In the first, no timing starts, and those that wait hold nobody back.
    pub fn timings(self) -> bool {
        self != Mode::Slower
    }
    /// A third turn may start while the processor stays under this, percent; never, 0; whatever it does, `FREE`.
    pub fn third(self) -> i64 {
        [0, 120, FREE][self as usize]
    }
}
/// The mode with the switch of the timings: what of those that wait counts in line (`counted` of scripts/turnTimed.mjs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    pub mode: Mode,
    /// The timings are off: those asked for after that moment wait, the ones before it the owner has let go, together; 0, none.
    pub off: Option<i64>,
}
impl From<Mode> for Ways {
    fn from(mode: Mode) -> Ways {
        Ways { mode, off: None }
    }
}
impl Ways {
    /// Whether `t` may start by these, and holds others back: all but a timing the owner keeps waiting.
    pub fn count(self, t: &Ticket) -> bool {
        t.started.is_some() || !t.timing || t.play || (self.mode.timings() && self.off.is_none_or(|run| t.asked <= run))
    }
}

/// The mode the owner picked, as scripts/turn.mjs and its helper read it; as usual, no file.
pub const MODE: &str = "mode.json";
pub fn pick(dir: &Path, mode: Mode, now: i64) -> std::io::Result<()> {
    let file = dir.join(MODE);
    match mode {
        Mode::Slow => std::fs::remove_file(file),
        _ => std::fs::create_dir_all(dir).and_then(|()| std::fs::write(file, serde_json::json!({ "mode": mode.word(), "at": now }).to_string())),
    }
}

/// The owner's pause, as scripts/turn.mjs reads it: there, nothing new starts.
pub const PAUSED: &str = "paused.json";
/// The turns paused, or started again.
pub fn pause(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, PAUSED, on, now)
}
/// The game's hidden runs seen in a window (2026-12-25: "a switch somewhere to have all sessions show what they do"), as the game itself reads it
/// (`desk/src/shown.rs`, told where by scripts/turn.mjs): there, they are.
pub const SHOWN: &str = "show.json";
pub fn show(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, SHOWN, on, now)
}
/// A session's open copy heard while its window has the focus (the same day: "only the one I focus manually tho, and muted if not focused"), as the copy
/// reads it (`desk/src/ear.rs`).
pub const HEARD: &str = "sound.json";
pub fn hear(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, HEARD, on, now)
}
pub(super) fn put_there(dir: &Path, name: &str, on: bool, now: i64) -> std::io::Result<()> {
    let file = dir.join(name);
    match on {
        true => std::fs::create_dir_all(dir).and_then(|()| std::fs::write(file, serde_json::json!({ "at": now }).to_string())),
        false => std::fs::remove_file(file),
    }
}

/// The timings turned off (the owner, 2026-12-30: "Make a button to turn on/off the timings / If they're paused we'll let them accumulate until I turn it back
/// on"), or on again: off, the file is there.
pub const UNTIMED: &str = "untimed.json";
pub fn untime(dir: &Path, off: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, UNTIMED, off, now)
}
/// Those that wait by now are let go, one after another; what is asked for later waits again (the same day: "a button "start timing runs" to pause normal
/// jobs and just focus on passing each timings").
pub fn run_timings(dir: &Path, now: i64) -> std::io::Result<()> {
    std::fs::write(dir.join(UNTIMED), serde_json::json!({ "at": now, "run": now }).to_string())
}
/// None, they are on.
pub(super) fn untimed(dir: &Path) -> Option<i64> {
    let text = std::fs::read_to_string(dir.join(UNTIMED)).ok()?;
    Some(serde_json::from_str::<Value>(&text).ok().and_then(|v| whole(&v, "run")).unwrap_or(0))
}
