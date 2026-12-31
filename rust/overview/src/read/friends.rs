//! What the owner's friends see of the page Game, on the web (docs/FRIENDS_PAGE.md; the owner, 2026-12-26: "send it to friends so that can track
//! progress"): what came into the game is written beside the builds, scripts/progress.mjs sends it, and a card the owner hides goes from there too.
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

use super::mark;
use super::released::Released;
use crate::clock::MINUTE;
use crate::view::Tree;

/// The site, by its address and its key; what is to be sent; what was, once it is there; those hidden.
const SITE: &str = "site.json";
const CARDS: &str = "cards.json";
const SENT: &str = "sent.json";
const HIDDEN: &str = "hidden.json";
/// So long the same before it is written: as the window opens git answers first, the pictures after it. And so long between two tries to send it.
const STANDS: i64 = 30_000;
const AGAIN: i64 = 3 * MINUTE;

/// What the page Game says of it: the link to give, none until something was sent; the commits whose cards are hidden.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Web {
    pub link: Option<String>,
    pub hidden: BTreeSet<String>,
}

fn read_json(file: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}
pub fn web(dir: &Path) -> Web {
    let site = read_json(&dir.join(SITE)).filter(|_| dir.join(SENT).is_file());
    let link = site.as_ref().and_then(|s| s.get("url")?.as_str().map(String::from));
    let hidden = read_json(&dir.join(HIDDEN)).and_then(|h| Some(h.as_array()?.iter().filter_map(|i| i.as_str().map(String::from)).collect()));
    Web { link, hidden: hidden.unwrap_or_default() }
}
/// A card hidden from the friends, or shown again.
pub fn hide(dir: &Path, id: &str, on: bool) -> std::io::Result<()> {
    let mut all = web(dir).hidden;
    if on {
        all.insert(id.into());
    } else {
        all.remove(id);
    }
    std::fs::write(dir.join(HIDDEN), json!(all).to_string())
}

/// What is sent: what changes the game, the newest first, each with its part of it, its names, its sentence for them (`Friends:` in its commit) and its pictures.
/// Nothing of the sessions, nor what was said of a picture: those words are the owner's. None, before git has said anything.
pub fn cards(t: &Tree) -> Option<Value> {
    let since = t.knots.last()?.at;
    let one = |k: &crate::view::Knot| {
        let pictures: Vec<Value> = k.pictures.iter().map(|p| json!({ "file": p.file, "size": p.size })).collect();
        json!({ "id": k.id, "at": k.at, "area": k.area.and_then(|a| t.areas.get(a)).map(|a| &a.name), "names": k.features, "named": k.named, "live": k.live, "version": k.version, "says": k.friends, "pictures": pictures })
    };
    let all: Vec<Value> = t.knots.iter().filter(|k| k.front && !t.web.hidden.contains(&k.id)).map(one).collect();
    let areas: Vec<&String> = t.areas.iter().map(|a| &a.name).collect();
    // (Till when what came in is in each: those sent before, too old to be told here, go by it.)
    let one = |r: &Released| json!({ "version": r.version, "at": r.at, "till": r.till });
    let live = t.live.as_ref().and_then(|l| Some(json!({ "at": l.all.first()?.0.at, "next": false, "all": l.all.iter().map(|(r, _)| one(r)).collect::<Vec<_>>() })));
    Some(json!({ "since": since, "live": live, "areas": areas, "hidden": t.web.hidden, "cards": all }))
}

/// Writes them and has them sent.
#[derive(Default)]
pub struct Telling {
    stood: (String, i64),
    tried: i64,
}
impl Telling {
    /// Whether they are to be sent now. Nothing is written with no site to send them to.
    pub fn due(&mut self, dir: &Path, t: &Tree, now: i64) -> bool {
        let Some(text) = cards(t).filter(|_| dir.join(SITE).is_file()).map(|c| c.to_string()) else { return false };
        if text != self.stood.0 {
            self.stood = (text, now);
            return false;
        }
        if now - self.stood.1 < STANDS {
            return false;
        }
        let file = dir.join(CARDS);
        if std::fs::read_to_string(&file).ok().as_ref() != Some(&self.stood.0) {
            let whole = dir.join("cards.part");
            if std::fs::write(&whole, &self.stood.0).and_then(|()| std::fs::rename(&whole, &file)).is_err() {
                return false;
            }
        }
        let sent = mark(&dir.join(SENT)).map_or(0, |m| m.0);
        let due = mark(&file).is_some_and(|m| m.0 > sent) && now - self.tried > AGAIN;
        if due {
            self.tried = now;
        }
        due
    }
}
