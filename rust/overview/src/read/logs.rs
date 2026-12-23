//! The games' logs (docs/systems/crash-reports.md): what a run left in its worktree's `rust/logs` when it failed, and that of the run going on;
//! what each run in a window told of its frames (docs/systems/profiler.md).
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::mark;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log {
    pub path: PathBuf,
    /// The folder of the checkout it was run in: the session's.
    pub tree: String,
    pub at: i64,
    pub words: String,
}
/// How many are offered, the newest.
const MOST: usize = 24;

/// What a log says of itself: its `fault:`, else that it goes on.
pub fn words(name: &str, head: &str) -> String {
    if name.ends_with(".jsonl") {
        return "a run, what its frames took".into();
    }
    let fault = head.lines().find_map(|l| l.strip_prefix("fault: ")).unwrap_or("").trim();
    match (name, fault) {
        ("running.txt", _) => "the last run".into(),
        (_, "") => "a fault".into(),
        (_, f) => crate::read::docs::short(f),
    }
}

#[derive(Default)]
pub struct Reading(BTreeMap<PathBuf, ((i64, u64), String)>);
impl Reading {
    pub fn read(&mut self, repo: &Path) -> Vec<Log> {
        let trees = std::fs::read_dir(repo.join(".claude/worktrees")).into_iter().flatten().flatten().map(|e| e.path());
        let mut all: Vec<(PathBuf, String, (i64, u64))> = Vec::new();
        for tree in trees.chain([repo.to_path_buf()]) {
            let logs = tree.join("rust/logs");
            // (The editor's own lie in a folder of theirs.)
            for (dir, end) in [(logs.join("ascended"), "txt"), (logs.join("runs"), "jsonl"), (logs, "txt")] {
                for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                    let path = e.path();
                    if let (true, Some(m)) = (path.extension().is_some_and(|e| e == end), mark(&path)) {
                        all.push((path, tree.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()), m));
                    }
                }
            }
        }
        all.sort_by_key(|(_, _, m)| -m.0);
        all.truncate(MOST);
        let mut old = std::mem::take(&mut self.0);
        let mut out = Vec::new();
        for (path, tree, m) in all {
            let words = match old.remove(&path) {
                Some((was, w)) if was == m => w,
                _ => words(&path.file_name().unwrap_or_default().to_string_lossy(), &head(&path)),
            };
            self.0.insert(path.clone(), (m, words.clone()));
            out.push(Log { path, tree, at: m.0, words });
        }
        out
    }
}
/// A file's first lines.
fn head(path: &Path) -> String {
    let mut out = Vec::new();
    if let Ok(f) = std::fs::File::open(path) {
        f.take(600).read_to_end(&mut out).ok();
    }
    String::from_utf8_lossy(&out).into_owned()
}
