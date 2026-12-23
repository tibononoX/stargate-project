//! What came in: the commits of the branch all work goes to, the branches that hold work not merged yet, and the docs as they are there.
use std::path::{Path, PathBuf};
use std::process::Command;

use super::mark;

/// The branch the others start from and are merged into.
pub const TRUNK: &str = "rust-conversion";
/// Not of the Rust game: the web's branches, and the web version's (put off).
const LEFT_OUT: [&str; 5] = ["main", "dev", "rebuild", "rust-web", "rust-pages"];
const COMMITS: &str = "-120";
/// No window of the console's for each (CREATE_NO_WINDOW).
const NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Commit {
    pub id: String,
    pub at: i64,
    /// The branch it brought in, if it is a merge.
    pub merged: Option<String>,
    pub text: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Branch {
    pub name: String,
    pub at: i64,
    pub id: String,
    pub text: String,
    /// How many commits it has that are not merged.
    pub ahead: usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trunk {
    pub commits: Vec<Commit>,
    pub branches: Vec<Branch>,
    /// The docs read there, by their path.
    pub bugs: String,
    pub budgets: String,
    pub later: Vec<String>,
}

fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let mut c = Command::new("git");
    c.arg("-C").arg(repo).arg("--no-optional-locks").args(args);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, NO_WINDOW);
    let out = c.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `git log --format=%h%x1f%ct%x1f%p%x1f%s`, a line a commit.
pub fn commits(told: &str) -> Vec<Commit> {
    let one = |l: &str| {
        let p: Vec<&str> = l.splitn(4, '\u{1f}').collect();
        let [id, at, parents, text] = p[..] else { return None };
        let merged = parents.contains(' ').then(|| text.strip_prefix("Merge ").and_then(|t| t.split([' ', ':', ',']).next()).unwrap_or("").to_string());
        Some(Commit { id: id.into(), at: at.parse::<i64>().ok()? * 1000, merged, text: text.into() })
    };
    told.lines().filter_map(one).collect()
}
/// `git for-each-ref --format=%(refname:short)%1f%(committerdate:unix)%1f%(objectname:short)%1f%(contents:subject)`, those of the Rust game.
pub fn branches(told: &str) -> Vec<Branch> {
    let one = |l: &str| {
        let p: Vec<&str> = l.splitn(4, '\u{1f}').collect();
        let [name, at, id, text] = p[..] else { return None };
        let bare = name.strip_prefix("claude/").unwrap_or(name);
        if LEFT_OUT.iter().any(|o| bare == *o || (o.starts_with("rust") && bare.starts_with(o))) {
            return None;
        }
        Some(Branch { name: name.into(), at: at.parse::<i64>().ok()? * 1000, id: id.into(), text: text.into(), ahead: 0 })
    };
    told.lines().filter_map(one).collect()
}

/// What was read of git, read again only once a branch has moved.
#[derive(Default)]
pub struct Reading {
    marks: Vec<Option<(i64, u64)>>,
    trunk: Trunk,
}
impl Reading {
    /// The same as before if no branch has moved: the folders of the branches are written as one is.
    pub fn read(&mut self, repo: &Path) -> &Trunk {
        let heads = repo.join(".git/refs/heads");
        let looked: [PathBuf; 4] = [heads.clone(), heads.join("claude"), heads.join(TRUNK), repo.join(".git/packed-refs")];
        let marks: Vec<_> = looked.iter().map(|p| mark(p)).collect();
        if marks != self.marks {
            self.marks = marks;
            self.trunk = Reading::whole(repo);
        }
        &self.trunk
    }

    fn whole(repo: &Path) -> Trunk {
        let show = |file: &str| git(repo, &["show", &format!("{TRUNK}:{file}")]).unwrap_or_default();
        let log = git(repo, &["log", "--first-parent", COMMITS, "--format=%h%x1f%ct%x1f%p%x1f%s", TRUNK]).unwrap_or_default();
        let refs = "--format=%(refname:short)%1f%(committerdate:unix)%1f%(objectname:short)%1f%(contents:subject)";
        let mut branches = branches(&git(repo, &["for-each-ref", &format!("--no-merged={TRUNK}"), "--sort=-committerdate", refs, "refs/heads"]).unwrap_or_default());
        branches.retain(|b| git(repo, &["cat-file", "-e", &format!("{}:rust/desk/Cargo.toml", b.name)]).is_some());
        for b in &mut branches {
            b.ahead = git(repo, &["rev-list", "--count", &format!("{TRUNK}..{}", b.name)]).and_then(|n| n.trim().parse().ok()).unwrap_or(0);
        }
        let parts = git(repo, &["ls-tree", "--name-only", TRUNK, "docs/backlog/"]).unwrap_or_default();
        Trunk { commits: commits(&log), branches, bugs: show("docs/BUGS.md"), budgets: show("docs/rust-plan/05-fast-and-sound.md"), later: parts.lines().map(show).collect() }
    }
}
