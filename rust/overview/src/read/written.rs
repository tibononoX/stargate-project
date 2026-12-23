//! The files being written in each branch's folder, not committed yet: asked of git, which looks at every file for it, so one folder at a time, each
//! once in a while, and only while they are shown.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::git::git;
use crate::clock::MINUTE;

/// How long what a folder holds is taken for true.
const HOLDS: i64 = MINUTE;

#[derive(Default)]
pub struct Reading {
    looked: BTreeMap<PathBuf, i64>,
    files: BTreeMap<PathBuf, Vec<String>>,
}
impl Reading {
    /// Looks at so many of `trees` (`most`), those not looked at for the longest, where that is long enough. Whether anything changed.
    pub fn read(&mut self, trees: &[&Path], now: i64, most: usize) -> bool {
        self.looked.retain(|t, _| trees.contains(&t.as_path()));
        let count = self.files.len();
        self.files.retain(|t, _| trees.contains(&t.as_path()));
        let mut changed = count != self.files.len();
        let mut due: Vec<_> = trees.iter().map(|t| (self.looked.get(*t).copied().unwrap_or(0), *t)).filter(|(at, _)| now - at >= HOLDS).collect();
        due.sort();
        for (_, t) in due.into_iter().take(most) {
            self.looked.insert(t.into(), now);
            let files = git(t, &["status", "--porcelain", "--", "rust", "docs", "scripts"]).map(|s| names(&s)).unwrap_or_default();
            changed |= self.files.get(t) != Some(&files);
            self.files.insert(t.into(), files);
        }
        changed
    }
    pub fn files(&self) -> &BTreeMap<PathBuf, Vec<String>> {
        &self.files
    }
}

/// `git status --porcelain`: each file's name, the new one of one moved.
pub fn names(told: &str) -> Vec<String> {
    let one = |l: &str| {
        let name = l.get(3..)?;
        Some(name.rsplit(" -> ").next().unwrap_or(name).trim_matches('"').to_string())
    };
    told.lines().filter_map(one).collect()
}
