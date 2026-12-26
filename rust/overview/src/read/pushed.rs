//! The game as everybody can play it (the owner, 2026-12-26: "make it clear where the last "pushed" build is, so my friends and I know which features are to come live
//! and which are already in"): the branch `rebuild` is pushed, GitHub makes its image, then names it on `rebuild-image`, which the test site follows (docs/rebuild-plan/02).
use std::path::Path;

use super::git::{Commit, TRUNK, git};
use crate::clock::{HOUR, MINUTE};

const IMAGE: &str = "origin/rebuild-image";
const SENT: &str = "origin/rebuild";
/// Where git keeps both, from its own folder: it moves as they do.
pub const REFS: &str = "refs/remotes/origin";

/// The build that is live.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pushed {
    /// When the game it holds last changed on its branch; its image's own time, where that never did: a push of the site alone moves no game.
    pub at: i64,
    /// How many of the trunk's commits, the newest, it hasn't; when the newest it has came in: 0, further back than they are read.
    pub lacks: usize,
    pub till: i64,
    /// Another pushed since, whose image is not there: when.
    pub next: Option<i64>,
}

/// `git log -1 --format=%ct%x1f%s` of the image's branch: when, and the commit it is made of.
pub fn image(told: &str) -> Option<(i64, &str)> {
    let (at, text) = told.trim().split_once('\u{1f}')?;
    let of = text.rsplit(' ').next().filter(|s| s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit()))?;
    Some((at.parse::<i64>().ok()? * 1000, of))
}
/// None, with nothing pushed yet, or of a commit this repository hasn't.
pub fn read(repo: &Path, trunk: &[Commit]) -> Option<Pushed> {
    let last = |format: &str, of: &str| git(repo, &["log", "-1", &format!("--format={format}"), of, "--"]);
    let told = last("%ct%x1f%s", IMAGE)?;
    let (at, of) = image(&told)?;
    let lacks = git(repo, &["rev-list", "--count", "--first-parent", &format!("{of}..{TRUNK}"), "--"])?.trim().parse().ok()?;
    let game = git(repo, &["log", "-1", "--first-parent", "-m", "--format=%ct", of, "--", "rust", ":(exclude)rust/docs", ":(exclude)rust/overview"]);
    let at = game.and_then(|t| t.trim().parse::<i64>().ok()).map_or(at, |t| t * 1000);
    let sent = last("%ct %H", SENT).unwrap_or_default();
    let next = sent.trim().split_once(' ').filter(|(_, id)| *id != of).and_then(|(at, _)| at.parse::<i64>().ok()).map(|t| t * 1000);
    Some(Pushed { at, lacks, till: trunk.get(lacks).map_or(0, |c| c.at), next })
}
/// Whether GitHub is to be asked for the image's branch again: only while one is awaited, often at first; one whose making failed is awaited till the next.
pub fn due(p: &Pushed, asked: i64, now: i64) -> bool {
    p.next.is_some_and(|sent| now - asked > if now - sent < 3 * HOUR { 2 * MINUTE } else { HOUR })
}
