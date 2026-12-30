//! The build everybody can play, as git tells it (the owner, 2026-12-26: "make it clear where the last "pushed" build is, so my friends and I know which features are to come live
//! and which are already in"): the test site is built from the branch `rebuild` at each push, in some two minutes (docs/rebuild-plan/02).
use super::git::{At, Commit, TRUNK, git};

const SENT: &str = "origin/rebuild";
/// Where git keeps it, from its own folder: it moves as a push goes, and every push goes from here.
pub const REFS: &str = "refs/remotes/origin";

/// The build that is live.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pushed {
    /// When the game it holds last changed on its branch; the last commit's own time, where that never did: a push of the site alone moves no game.
    pub at: i64,
    /// How many of the trunk's commits, the newest, it hasn't; when the newest it has came in: 0, further back than they are read.
    pub lacks: usize,
    pub till: i64,
}

/// None, with nothing pushed yet.
pub fn read(repo: At, trunk: &[Commit]) -> Option<Pushed> {
    let time = |of: &[&str]| git(repo, &[&["log", "-1", "--format=%ct"], of].concat())?.trim().parse::<i64>().ok().map(|t| t * 1000);
    let last = time(&[SENT, "--"])?;
    let lacks = git(repo, &["rev-list", "--count", "--first-parent", &format!("{SENT}..{TRUNK}"), "--"])?.trim().parse().ok()?;
    let game = time(&["--first-parent", "-m", SENT, "--", "rust", ":(exclude)rust/docs", ":(exclude)rust/overview"]);
    Some(Pushed { at: game.unwrap_or(last), lacks, till: trunk.get(lacks).map_or(0, |c| c.at) })
}
