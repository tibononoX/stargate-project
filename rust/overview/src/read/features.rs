//! What is in the game, a line a feature, by the nine areas of the plans: docs/IN_THE_GAME.md, as the game's branch has it.
use std::collections::BTreeMap;

/// More names than this in one commit: the page written again, nothing new in the game.
const AGAIN: usize = 8;
pub const PAGE: &str = "docs/IN_THE_GAME.md";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Area {
    pub n: i64,
    pub name: String,
    pub features: Vec<Feature>,
    /// What is missing, and the plan that brings it; none, empty.
    pub to_come: Vec<(String, String)>,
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

/// "- To come: words (Plan); words", each with its plan.
fn to_come(l: &str) -> Option<Vec<(String, String)>> {
    let one = |t: &str| {
        let t = t.trim();
        let (words, plan) = t.strip_suffix(')').and_then(|t| t.rsplit_once(" (")).unwrap_or((t, ""));
        (words.to_string(), plan.to_string())
    };
    Some(l.trim_end().strip_prefix("- To come: ")?.split(';').map(one).collect())
}

/// The page, and `git log -p --format=@%ct` of it: when each name came in.
pub fn areas(page: &str, log: &str) -> Vec<Area> {
    // (From the newest: the last kept is the first time a name came. The page's own first commit brought what was there before.)
    let mut since: BTreeMap<&str, i64> = BTreeMap::new();
    let (mut at, mut first) = (0, 0);
    let mut names: BTreeMap<i64, usize> = BTreeMap::new();
    for l in log.lines() {
        if let Some(t) = l.strip_prefix('@').and_then(|t| t.parse::<i64>().ok()) {
            (at, first) = (t * 1000, t * 1000);
        } else if let Some((name, _)) = l.strip_prefix('+').and_then(line) {
            since.insert(name, at);
            *names.entry(at).or_default() += 1;
        }
    }
    let mut out: Vec<Area> = Vec::new();
    for l in page.lines() {
        let head = l.strip_prefix("## ").and_then(|h| h.split_once(". ")).and_then(|(n, name)| Some((n.parse().ok()?, name)));
        if let Some((n, name)) = head {
            out.push(Area { n, name: name.trim().into(), ..Area::default() });
        } else if let (Some(area), Some((name, words))) = (out.last_mut(), line(l)) {
            area.features.push(Feature { name: name.into(), words: words.into(), since: since.get(name).copied().filter(|t| *t > first && names.get(t).is_some_and(|n| *n <= AGAIN)) });
        } else if let (Some(area), Some(all)) = (out.last_mut(), to_come(l)) {
            area.to_come = all;
        }
    }
    out
}
