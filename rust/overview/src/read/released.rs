//! The game's releases, as git tells them (the owner, 2026-12-30: "We'd have two branches: the live one and the dev one"; docs/RELEASES.md, "The versions"): a tag a release,
//! `game-va0.3.0`; the branch `live` at the one the friends have. (The test site, built at each push, holds no game of its own.)
use super::git::{At, Commit, TRUNK, git};

/// The branch the friends' game is, and where git keeps the releases' tags.
pub const LIVE: &str = "live";
pub const TAGS: &str = "refs/tags";

/// A release that went out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Released {
    /// "a0.2.0".
    pub version: String,
    /// When it went out.
    pub at: i64,
    /// How many of the trunk's commits, the newest, it hasn't; when the newest it has came in: 0, further back than they are read.
    pub lacks: usize,
    pub till: i64,
}

/// A version as it is called since a0.2.2 (scripts/version.mjs `named`): those that went out before have their `a` too.
pub fn named(v: &str) -> String {
    if v.starts_with("0.") { format!("a{v}") } else { v.into() }
}
/// What versions are sorted by: one with an `a`, of before the game is finished, is below all those without.
pub fn place(v: &str) -> (bool, Vec<u32>) {
    (!v.starts_with('a'), v.trim_start_matches('a').split(['.', '-']).map(|n| n.parse().unwrap_or(0)).collect())
}

/// Those the friends have had, the newest first: the first is what they have now. One gone back from is none of them, `live` having it no more. None, with nothing out yet.
pub fn read(repo: At, trunk: &[Commit]) -> Vec<Released> {
    let merged = format!("--merged=refs/heads/{LIVE}");
    let told = git(repo, &["for-each-ref", &merged, "--format=%(refname:lstrip=2) %(*objectname) %(creatordate:unix)", &format!("{TAGS}/game-v*")]).unwrap_or_default();
    let one = |line: &str| {
        let mut words = line.strip_prefix("game-v")?.split(' ');
        let (version, id, at) = (words.next()?, words.next()?, words.next()?.parse::<i64>().ok()?);
        let version = named(version);
        version.trim_start_matches('a').split('.').all(|n| n.parse::<u32>().is_ok()).then_some(())?;
        // (Of the trunk itself most often: git is asked for a fix's alone, made on `live`.)
        let own = trunk.iter().position(|c| id.starts_with(&c.id));
        let lacks = own.or_else(|| git(repo, &["rev-list", "--count", "--first-parent", &format!("{id}..{TRUNK}"), "--"])?.trim().parse().ok())?;
        Some((place(&version), Released { version, at: at * 1000, lacks, till: trunk.get(lacks).map_or(0, |c| c.at) }))
    };
    let mut all: Vec<_> = told.lines().filter_map(one).collect();
    all.sort_by(|a, b| b.0.cmp(&a.0));
    all.into_iter().map(|r| r.1).collect()
}
/// The one a commit of the trunk's came out in, by how many are newer than it; none yet, none.
pub fn of(all: &[Released], newer: usize) -> Option<&Released> {
    all.iter().rev().find(|r| newer >= r.lacks)
}
