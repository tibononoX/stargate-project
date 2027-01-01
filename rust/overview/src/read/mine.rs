//! The release's games played on this very computer (the owner, 2026-12-31, asked whether they count as when they last played: "Yes, count them"): where the launcher is, Windows
//! tells (`launcher/src/marks.rs`); where the player's files are, the launcher (`home.rs`, `saved`); a game leaves a log named by when it began. Looked at, never written.
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;
use winsafe::{HKEY, RegistryValue, co};

use super::released::named;

const APPS: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Stargate Galaxy";
/// The branch whose versions git knows: a build of dev has no number of its own.
const LIVE: &str = "Live";
/// So many of the last ones are asked for their version, and so much of each read: it is among its first lines.
const LAST: usize = 20;
const HEAD: u64 = 16 << 10;

/// The last one played: when it began, which release it was.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Played {
    pub at: i64,
    pub version: String,
}

/// The launcher's folder; none, if it is not installed here.
pub fn home() -> Option<PathBuf> {
    match HKEY::CURRENT_USER.RegGetValue(Some(APPS), Some("InstallLocation"), co::RRF::RT_REG_SZ) {
        Ok(RegistryValue::Sz(at)) => Some(at.into()),
        _ => None,
    }
}
/// None played yet, none.
pub fn last(home: &Path) -> Option<Played> {
    let places: Value = serde_json::from_slice(&std::fs::read(home.join("places.json")).ok()?).ok()?;
    let chosen = places.get("saved").and_then(Value::as_str).map(PathBuf::from).filter(|p| p.is_absolute());
    let saved = chosen.or_else(|| Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Stargate Galaxy/player")))?;
    let began = |p: &Path| p.extension().filter(|e| *e == "jsonl").and_then(|_| p.file_stem()?.to_str()?.parse::<i64>().ok());
    let logs = std::fs::read_dir(saved.join(LIVE).join("logs/runs")).ok()?;
    let mut all: Vec<(i64, PathBuf)> = logs.flatten().filter_map(|e| Some((began(&e.path())?, e.path()))).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.iter().take(LAST).find_map(|(at, path)| Some(Played { at: *at, version: version(path)? }))
}
/// What its log says it was; one stopped before it said so, none.
fn version(log: &Path) -> Option<String> {
    let mut head = Vec::new();
    std::fs::File::open(log).ok()?.take(HEAD).read_to_end(&mut head).ok()?;
    head.split(|b| *b == b'\n').find_map(|l| Some(serde_json::from_slice::<Value>(l).ok()?.get("version")?.as_str().map(named)?))
}
