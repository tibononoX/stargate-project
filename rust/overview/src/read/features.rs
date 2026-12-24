//! What is in the game, a line a feature, by the nine areas of the plans: docs/IN_THE_GAME.md, as the game's branch has it.
use std::collections::BTreeMap;

pub const PAGE: &str = "docs/IN_THE_GAME.md";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Area {
    pub n: i64,
    pub name: String,
    pub features: Vec<Feature>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feature {
    pub name: String,
    /// What a player sees of it.
    pub words: String,
    /// When its name came into the page, ms; none, since the page is there.
    pub since: Option<i64>,
}

/// "- **Name**: words", its name and its words.
fn line(l: &str) -> Option<(&str, &str)> {
    let (name, words) = l.trim_end().strip_prefix("- **")?.split_once("**: ")?;
    Some((name, words))
}

/// The page, and `git log -p --format=@%ct` of it: when each name came in.
pub fn areas(page: &str, log: &str) -> Vec<Area> {
    // (From the newest: the last kept is the first time a name came. The page's own first commit brought what was there before.)
    let mut since: BTreeMap<&str, i64> = BTreeMap::new();
    let (mut at, mut first) = (0, 0);
    for l in log.lines() {
        if let Some(t) = l.strip_prefix('@').and_then(|t| t.parse::<i64>().ok()) {
            (at, first) = (t * 1000, t * 1000);
        } else if let Some((name, _)) = l.strip_prefix('+').and_then(line) {
            since.insert(name, at);
        }
    }
    let mut out: Vec<Area> = Vec::new();
    for l in page.lines() {
        let head = l.strip_prefix("## ").and_then(|h| h.split_once(". ")).and_then(|(n, name)| Some((n.parse().ok()?, name)));
        if let Some((n, name)) = head {
            out.push(Area { n, name: name.trim().into(), features: Vec::new() });
        } else if let (Some(area), Some((name, words))) = (out.last_mut(), line(l)) {
            area.features.push(Feature { name: name.into(), words: words.into(), since: since.get(name).copied().filter(|t| *t > first) });
        }
    }
    out
}
