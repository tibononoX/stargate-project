//! A release's list, as the owner's computer signs it (docs/RELEASES.md; made by scripts/release.mjs, kept by server/src/releases.ts).
use serde::{Deserialize, Serialize};

use crate::sums;

/// The key's public half: one file for the site and for this.
pub const KEY: &str = include_str!("../../../releases.pub");
/// No list is longer, bytes: what is longer is not one.
pub const LONGEST: usize = 8 << 20;

/// What is signed, as the very text that was.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Signed {
    pub text: String,
    pub signature: String,
}
/// Which of the two games: the one the friends play, or the one being made. Each its own releases, its own folder, its own saved files.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Branch {
    #[default]
    Live,
    Dev,
}
impl Branch {
    pub const ALL: [Branch; 2] = [Branch::Live, Branch::Dev];
    pub const ALL_NAMES: [&str; 2] = ["Live", "Dev"];
    /// Its name to the player, and its folder's (the game reads its own by it: desk/src/away.rs).
    pub fn name(self) -> &'static str {
        Branch::ALL_NAMES[self as usize]
    }
}
/// What the site answers, and what is kept of it here: a release, and the order that made it the current one.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Told {
    pub release: Signed,
    pub order: Signed,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Packed {
    pub how: String,
    pub size: u64,
    pub sum: String,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct File {
    pub path: String,
    pub size: u64,
    pub sum: String,
    pub packed: Packed,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct New {
    #[serde(default)]
    pub kind: Kind,
    pub name: String,
    pub says: String,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Smoother,
    Fixed,
    /// (And whatever a later list may call one.)
    #[default]
    #[serde(other)]
    New,
}
/// What a version brought, in the changelog.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Version {
    pub version: String,
    pub at: i64,
    pub news: Vec<New>,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Parts {
    pub game: Vec<File>,
    #[serde(default)]
    pub launcher: Vec<File>,
}
/// (What a later one says beside this is not for this launcher: it is passed over.)
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Release {
    pub what: String,
    pub branch: Branch,
    /// Which is newer than which; `version` is its number for people.
    pub number: u64,
    pub version: String,
    pub commit: String,
    pub at: i64,
    pub news: Vec<New>,
    /// Every version up to it, the newest first: none in a release of before 2027.
    #[serde(default)]
    pub log: Vec<Version>,
    pub parts: Parts,
}
#[derive(Clone, Debug, Deserialize)]
struct Order {
    what: String,
    branch: Branch,
    now: u64,
    at: i64,
}

/// A release that holds: signed, whole, and the one the order names; and when that order was given.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub is: Release,
    pub ordered: i64,
}

/// A version as it is called since a0.2.2 (scripts/version.mjs `named`): those that went out before have their `a` too.
fn named(v: &str) -> String {
    if v.starts_with("0.") { format!("a{v}") } else { v.into() }
}

/// What is told of a branch, if the key signed both parts of it and they go together.
pub fn held(told: &Told, branch: Branch, key: &str) -> Result<Held, String> {
    let text = |s: &Signed| if sums::signed(&s.text, &s.signature, key) { Ok(()) } else { Err("it is not signed by the game's author".to_string()) };
    text(&told.release)?;
    text(&told.order)?;
    let mut is: Release = serde_json::from_str(&told.release.text).map_err(|e| format!("its list can't be read: {e}"))?;
    for v in [&mut is.version].into_iter().chain(is.log.iter_mut().map(|v| &mut v.version)) {
        *v = named(v);
    }
    let order: Order = serde_json::from_str(&told.order.text).map_err(|e| format!("its order can't be read: {e}"))?;
    if (is.what.as_str(), order.what.as_str()) != ("release", "order") || order.now != is.number {
        return Err("its list and its order don't go together".into());
    }
    if [is.branch, order.branch] != [branch; 2] {
        return Err(format!("it is not of {}", branch.name()));
    }
    let all = || is.parts.game.iter().chain(&is.parts.launcher);
    if let Some(f) = all().find(|f| !plain(&f.path) || !sum(&f.sum) || !sum(&f.packed.sum) || !["none", "gzip"].contains(&f.packed.how.as_str())) {
        return Err(format!("a file of it is not one of ours: {:?}", f.path.chars().take(80).collect::<String>()));
    }
    for part in [&is.parts.game, &is.parts.launcher] {
        let mut names: Vec<String> = part.iter().map(|f| f.path.to_lowercase()).collect();
        names.sort();
        if names.windows(2).any(|w| w[0] == w[1]) {
            return Err("it names a file twice".into());
        }
    }
    if !is.parts.game.iter().any(|f| f.path == crate::home::GAME) {
        return Err("the game is not in it".into());
    }
    Ok(Held { is, ordered: order.at })
}

fn sum(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
/// A name that stays in its folder, and that Windows takes for a file: the site's own rule (`isPlain`).
pub fn plain(name: &str) -> bool {
    const TAKEN: [&str; 4] = ["con", "prn", "aux", "nul"];
    name.len() <= 200
        && name.split('/').all(|part| {
            let begins = part.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            let stem = part.split('.').next().unwrap_or_default().to_lowercase();
            let port = stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && stem.ends_with(|c: char| c.is_ascii_digit());
            begins && part.chars().all(|c| c.is_ascii_alphanumeric() || " ._-".contains(c)) && !part.ends_with(['.', ' ']) && !TAKEN.contains(&stem.as_str()) && !port
        })
}
