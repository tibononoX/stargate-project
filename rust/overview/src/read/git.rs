//! The branches: the one all work goes to with what each merge brought it, those that hold work not merged yet, those merged whole; and the docs as
//! they are there.
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::told::Plan;
use super::released::{self, Released};
use super::{features, mark, plans};

/// The branch the others start from and are merged into.
pub const TRUNK: &str = "rust-conversion";
/// Not on their way into the Rust game: the web's branches, the web version's (put off), and the one by which it is brought to the test site.
const LEFT_OUT: [&str; 6] = ["main", "dev", "rebuild", "rust-web", "rust-pages", "rust-into-rebuild"];
/// A branch nobody has worked on for this long says nothing of the plans any more.
const LEFT: i64 = 7 * crate::clock::DAY;
/// How far back the trunk is read, commits; and how many of a branch's own.
const COMMITS: &str = "-500";
const OWN: &str = "-40";
/// No window of the console's for each (CREATE_NO_WINDOW), and after everything else that runs (IDLE_PRIORITY_CLASS), or before the builds, as the window itself (ABOVE_NORMAL_PRIORITY_CLASS).
pub(super) const QUIETLY: u32 = 0x0800_0000 | 0x40;
const SOON: u32 = 0x0800_0000 | 0x8000;
/// Where git is asked, and whether somebody waits for it: beside the sessions' builds, one that comes after everything takes a minute for what takes it a fifth of a second.
#[derive(Clone, Copy)]
pub struct At<'a> {
    pub repo: &'a Path,
    pub soon: bool,
}
impl<'a> From<&'a Path> for At<'a> {
    fn from(repo: &'a Path) -> At<'a> {
        At { repo, soon: false }
    }
}
/// A commit's line: its own short name, its date, its parents, its first words, the features it names ("Feature: Clear ice", docs/workflow/3), its sentence for the owner's friends.
const LINE: &str = "--format=%h%x1f%ct%x1f%p%x1f%s%x1f%(trailers:key=Feature,valueonly,unfold,separator=%x2C)%x1f%(trailers:key=Friends,valueonly,unfold,separator=%x20)";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Commit {
    pub id: String,
    pub at: i64,
    /// Those it follows: more than one, a merge.
    pub parents: Vec<String>,
    /// The branch it brought in, if it is a merge.
    pub merged: Option<String>,
    pub text: String,
    /// The commits it brought with it, the newest first; merges left out.
    pub brought: Vec<Commit>,
    /// What it changed.
    pub kind: Kind,
    /// What it says it brings, a few words each; most say nothing.
    pub features: Vec<String>,
    /// The same in a plain sentence, for somebody who only plays.
    pub friends: String,
}
/// What a commit of the trunk's changed, by its files and its words: something of the game, a tool alone, or the docs alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Game,
    Tool,
    #[default]
    Docs,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Branch {
    pub name: String,
    pub at: i64,
    pub id: String,
    pub text: String,
    /// The folder it is checked out in; none, empty.
    pub tree: PathBuf,
    /// Its commits not merged, the newest first; merges left out.
    pub own: Vec<Commit>,
    /// How many of the trunk's it hasn't.
    pub behind: usize,
    /// The trunk's commit, by its place in the list, where the two last met; none, further back.
    pub met: Option<usize>,
    /// It is being merged at this moment.
    pub merging: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trunk {
    /// Its folder.
    pub tree: PathBuf,
    pub commits: Vec<Commit>,
    /// When each branch was merged, two months back: further than the commits above.
    pub merges: Vec<(i64, String)>,
    /// Those that hold work not merged, then those merged whole (none of their `own`), each the newest first.
    pub branches: Vec<Branch>,
    /// The docs read there, by their path.
    pub bugs: String,
    pub budgets: String,
    pub later: Vec<String>,
    /// What is in the game, by its nine areas.
    pub features: Vec<features::Area>,
    /// The Rust game's plans, by their own pages.
    pub plans: Vec<Plan>,
    pub categories: Vec<plans::Category>,
    /// Whose each is.
    pub hands: Vec<plans::Hand>,
    /// The releases the friends have had, the newest first.
    pub released: Vec<Released>,
}

pub fn git<'a>(at: impl Into<At<'a>>, args: &[&str]) -> Option<String> {
    asked(at.into(), args, "")
}
/// git's answer, `words` told it.
fn asked(at: At, args: &[&str], words: &str) -> Option<String> {
    let mut c = Command::new("git");
    c.arg("-C").arg(at.repo).arg("--no-optional-locks").args(args);
    c.stdin(if words.is_empty() { Stdio::null() } else { Stdio::piped() }).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, if at.soon { SOON } else { QUIETLY });
    let mut child = c.spawn().ok()?;
    if let Some(mut to) = child.stdin.take() {
        to.write_all(words.as_bytes()).ok()?;
    }
    let out = child.wait_with_output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Each asked beside the others, told in their order: git is a program of its own each time, mostly waited for.
fn at_once<A: Send, B: Send>(all: impl IntoIterator<Item = A>, ask: impl Fn(A) -> B + Sync) -> Vec<B> {
    std::thread::scope(|s| {
        let ask = &ask;
        let asks: Vec<_> = all.into_iter().map(|a| s.spawn(move || ask(a))).collect();
        asks.into_iter().map(|a| a.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// Files as a branch has them, all in one question; one it hasn't, empty.
fn files(repo: At, branch: &str, all: &[String]) -> Vec<String> {
    let asks: String = all.iter().map(|f| format!("{branch}:{f}\n")).collect();
    let told = asked(repo, &["cat-file", "--batch"], &asks).unwrap_or_default();
    held(&told, all.len())
}
/// `git cat-file --batch`: for each asked a line that ends with its length, itself, a line's end; or a line that says it is missing.
pub fn held(told: &str, asked: usize) -> Vec<String> {
    let mut rest = told;
    let mut one = || {
        let (head, after) = rest.split_once('\n').unwrap_or((rest, ""));
        let long = head.rsplit(' ').next().and_then(|n| n.parse::<usize>().ok()).filter(|n| after.is_char_boundary(*n));
        let (text, next) = long.map_or(("", after), |n| after.split_at(n));
        rest = if long.is_some() { next.strip_prefix('\n').unwrap_or(next) } else { next };
        text.to_string()
    };
    (0..asked).map(|_| one()).collect()
}

/// The plans as a commit has them, and the pages they are read from.
fn stand(repo: At, at: &str) -> plans::Stand {
    let index = files(repo, at, &[plans::INDEX.to_string()]).pop().unwrap_or_default();
    let read = |f: &[String]| files(repo, at, f);
    plans::Stand { categories: plans::categories(&index), plans: plans::plans(&index, read), hands: plans::hands(&index, read) }
}
/// What a branch's commits changed in the plans, since where it left the trunk: as they stood there, as it has them. None, where it changed no page of docs.
fn changed(repo: At, base: &str, own: &str) -> Option<(plans::Stand, plans::Stand)> {
    let told = git(repo, &["diff", "--name-only", base, own, "--", "docs"])?;
    let pages = told.lines().any(|f| f.ends_with(".md"));
    pages.then(|| (stand(repo, base), stand(repo, own))).filter(|(was, is)| was != is)
}

/// The branch a merge's first words name, ours or git's own ("Merge branch 'claude/sea' into …"); empty, where they name none.
fn merge_of(text: &str) -> &str {
    let Some(what) = text.strip_prefix("Merge ") else { return "" };
    let what = what.strip_prefix("remote-tracking ").unwrap_or(what);
    if let Some(quoted) = what.strip_prefix("branch '") {
        return quoted.split('\'').next().unwrap_or("");
    }
    what.split([' ', ':', ',']).next().filter(|w| w.contains(['/', '-'])).unwrap_or("")
}
/// `git log` with `LINE`, a line a commit.
pub fn commits(told: &str) -> Vec<Commit> {
    let one = |l: &str| {
        let p: Vec<&str> = l.splitn(6, '\u{1f}').collect();
        let [id, at, parents, text, ref named @ ..] = p[..] else { return None };
        let features = apart(named.first().unwrap_or(&""));
        let friends = named.get(1).map_or(String::new(), |f| f.trim().to_string());
        let merged = parents.contains(' ').then(|| merge_of(text).to_string());
        Some(Commit { id: id.into(), at: at.parse::<i64>().ok()? * 1000, parents: parents.split(' ').map(String::from).collect(), merged, text: text.into(), features, friends, ..Commit::default() })
    };
    told.lines().filter_map(one).collect()
}
/// The features a commit names, between commas; what goes on in small letters is of the one before: "Scree, gravel, mud and snow up close" is one.
fn apart(named: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for n in named.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        match out.last_mut().filter(|_| n.starts_with(char::is_lowercase)) {
            Some(before) => *before += &format!(", {n}"),
            None => out.push(n.into()),
        }
    }
    out
}
/// `git log -m --name-only --format=@%h`: the files of each commit, by its name; and what each is then.
pub fn kinds(trunk: &mut [Commit], told: &str) {
    const TOOLS: [&str; 5] = ["rust/overview/", "rust/ascended/", "rust/tools/", "rust/logs/", "rust/frames/"];
    const SAID: [&str; 7] = ["tests alone", "in the ascended editor alone", "nothing changes for", "nothing for the player", "none of them in the game", "nothing sounds different", "the game plays what it did"];
    let mut by: BTreeMap<&str, Kind> = BTreeMap::new();
    let mut at = "";
    for l in told.lines().filter(|l| !l.is_empty()) {
        if let Some(id) = l.strip_prefix('@') {
            at = id;
            continue;
        }
        let doc = l.starts_with("docs/") || l.starts_with("rust/docs/") || l.ends_with(".md");
        // (What a tool brings with it: the crates it names, a test.)
        let beside = l.ends_with("Cargo.lock") || l.ends_with("Cargo.toml") || l.contains("/tests/");
        let kind = if doc {
            Kind::Docs
        } else if beside || !l.starts_with("rust/") || TOOLS.iter().any(|t| l.starts_with(t)) {
            Kind::Tool
        } else {
            Kind::Game
        };
        let one = by.entry(at).or_default();
        *one = match (*one, kind) {
            (Kind::Game, _) | (_, Kind::Game) => Kind::Game,
            (Kind::Tool, _) | (_, Kind::Tool) => Kind::Tool,
            _ => Kind::Docs,
        };
    }
    for c in trunk {
        c.kind = by.get(c.id.as_str()).copied().unwrap_or_default();
        let low = c.text.to_lowercase();
        if c.kind == Kind::Game && SAID.iter().any(|s| low.contains(s)) {
            c.kind = Kind::Tool;
        }
    }
}
/// `git for-each-ref --format=%(refname:short)%1f%(committerdate:unix)%1f%(objectname:short)%1f%(contents:subject)`, those of the Rust game.
pub fn branches(told: &str) -> Vec<Branch> {
    let one = |l: &str| {
        let p: Vec<&str> = l.splitn(4, '\u{1f}').collect();
        let [name, at, id, text] = p[..] else { return None };
        let bare = name.strip_prefix("claude/").unwrap_or(name);
        if bare == TRUNK || LEFT_OUT.iter().any(|o| bare == *o || (o.starts_with("rust") && bare.starts_with(o))) {
            return None;
        }
        Some(Branch { name: name.into(), at: at.parse::<i64>().ok()? * 1000, id: id.into(), text: text.into(), ..Branch::default() })
    };
    told.lines().filter_map(one).collect()
}

/// Gives each of the trunk's merges what it brought, from `all`, every commit since the trunk's oldest here. Which of the trunk's each commit came
/// in with, by its place.
pub fn brought(trunk: &mut [Commit], all: &[Commit]) -> BTreeMap<String, usize> {
    let known: BTreeMap<&str, &Commit> = all.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut with: BTreeMap<String, usize> = trunk.iter().enumerate().map(|(k, c)| (c.id.clone(), k)).collect();
    // (From the oldest: what a merge reaches that none before it had is what it brought.)
    for (k, t) in trunk.iter_mut().enumerate().rev() {
        let mut next: Vec<String> = t.parents.iter().skip(1).cloned().collect();
        while let Some(id) = next.pop() {
            let Some(c) = known.get(id.as_str()).filter(|_| !with.contains_key(&id)) else { continue };
            next.extend(c.parents.iter().cloned());
            if c.parents.len() < 2 {
                t.brought.push((*c).clone());
            }
            with.insert(id, k);
        }
        t.brought.sort_by_key(|c| -c.at);
    }
    with
}

/// `git worktree list --porcelain`: the folder of each branch checked out.
pub fn trees(told: &str) -> BTreeMap<String, PathBuf> {
    let one = |part: &str| {
        let of = |k: &str| part.lines().find_map(|l| l.strip_prefix(k));
        Some((of("branch refs/heads/")?.to_string(), PathBuf::from(of("worktree ")?)))
    };
    told.replace("\r\n", "\n").split("\n\n").filter_map(one).collect()
}
/// A folder and all those in it: each is written as a branch of its own moves.
fn folders(dir: PathBuf) -> Vec<PathBuf> {
    let (mut all, mut k) = (vec![dir], 0);
    while k < all.len() {
        let inside = std::fs::read_dir(&all[k]).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()));
        let inside: Vec<PathBuf> = inside.map(|e| e.path()).collect();
        all.extend(inside);
        k += 1;
    }
    all
}
/// Where git writes what is being merged in a folder.
fn merging(tree: &Path) -> Option<PathBuf> {
    let told = std::fs::read_to_string(tree.join(".git")).ok()?;
    Some(Path::new(told.strip_prefix("gitdir:")?.trim()).join("MERGE_HEAD"))
}

/// What each branch changed in the plans: as they stood at its base and as it has them, by both commits.
type Early = BTreeMap<(String, String), Option<(plans::Stand, plans::Stand)>>;

/// What a branch holds beside the trunk, by both commits: its own commits, how many of the trunk's it hasn't, where the two last met.
type Beside = BTreeMap<(String, String), (Vec<Commit>, usize, String)>;

/// What was read of git, read again only once a branch has moved.
#[derive(Default)]
pub struct Reading {
    marks: Vec<Option<(i64, u64)>>,
    merging: Option<PathBuf>,
    trunk: Trunk,
    /// (Those read already are not read again.)
    early: Early,
    beside: Beside,
}
impl Reading {
    /// The same as before if no branch has moved and no merge begun: the folders of the branches are written as one is.
    pub fn read(&mut self, repo: &Path) -> &Trunk {
        let own = repo.join(".git");
        let heads = own.join("refs/heads");
        let mut looked = vec![heads.join(TRUNK), heads.join(released::LIVE), own.join("packed-refs"), own.join("worktrees"), own.join(released::TAGS)];
        looked.extend(folders(heads));
        let marks = |merging: &Option<PathBuf>| looked.iter().chain(merging).map(|p| mark(p)).collect::<Vec<_>>();
        let mut now = marks(&self.merging);
        if now != self.marks {
            // (The first time a window waits for it.)
            let at = At { repo, soon: self.marks.is_empty() };
            self.trunk = Reading::whole(at, &mut self.early, &mut self.beside);
            // (As they were before it was read: a branch that moves meanwhile is read again at the next look.)
            let merging = merging(&self.trunk.tree);
            if merging != self.merging {
                now.truncate(looked.len());
                now.extend(merging.iter().map(|p| mark(p)));
                self.merging = merging;
            }
            self.marks = now;
        }
        &self.trunk
    }
    pub fn trunk(&self) -> &Trunk {
        &self.trunk
    }

    fn whole(repo: At, early: &mut Early, beside: &mut Beside) -> Trunk {
        let log = |args: &[&str]| commits(&git(repo, &[&["log", LINE], args, &["--"]].concat()).unwrap_or_default());
        let refs = "--format=%(refname:short)%1f%(committerdate:unix)%1f%(objectname:short)%1f%(contents:subject)";
        let [merged_in, left] = ["merged", "no-merged"].map(|which| format!("--{which}={TRUNK}"));
        let own: [&[&str]; 7] = [
            &["log", LINE, "--first-parent", COMMITS, TRUNK, "--"],
            &["log", "--first-parent", COMMITS, "-m", "--name-only", "--format=@%h", TRUNK, "--"],
            &["log", LINE, "--first-parent", "--merges", "--since=62.days", TRUNK, "--"],
            &["worktree", "list", "--porcelain"],
            &["for-each-ref", &merged_in, "--sort=-committerdate", refs, "refs/heads"],
            &["for-each-ref", &left, "--sort=-committerdate", refs, "refs/heads"],
            &["log", "--first-parent", "-m", "-p", "--unified=0", "--format=@%ct", TRUNK, "--", features::PAGE],
        ];
        let mut own = at_once(own, |args| git(repo, args).unwrap_or_default()).into_iter();
        let mut next = || own.next().unwrap_or_default();
        let (mut trunk, files_of, merges, folders, ended, left, lines) = (commits(&next()), next(), next(), next(), next(), next(), next());
        let all = trunk.last().map_or(Vec::new(), |c| log(&[&format!("{}..{TRUNK}", c.id)]));
        let with = brought(&mut trunk, &all);
        kinds(&mut trunk, &files_of);
        let merges = commits(&merges).into_iter().filter_map(|c| Some((c.at, c.merged?))).collect();
        let trees = trees(&folders);
        let tree = trees.get(TRUNK).cloned().unwrap_or_default();
        let merged = merging(&tree).and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();

        let ended = branches(&ended);
        let nothing_left: BTreeSet<String> = ended.iter().map(|b| b.name.clone()).collect();
        let mut both = [branches(&left), ended].concat();
        // (Of the Rust game: those that hold it.)
        let asks: String = both.iter().map(|b| format!("{}:rust/desk/Cargo.toml\n", b.name)).collect();
        let held = asked(repo, &["cat-file", "--batch-check"], &asks).unwrap_or_default();
        let mut held = held.lines().map(|l| !l.ends_with(" missing"));
        both.retain(|_| held.next().unwrap_or(false));
        let (mut before, mut known) = (std::mem::take(early), std::mem::take(beside));
        let first = trunk.first().map_or(String::new(), |c| c.id.clone());
        let mut ahead: Vec<(String, String)> = Vec::new();
        // (Asked of the two commits, not of the names: one that moves meanwhile would be kept under another's.)
        let asks = both.iter().filter(|b| !with.contains_key(&b.id) && !nothing_left.contains(&b.name)).map(|b| (first.clone(), b.id.clone()));
        let asks: Vec<_> = asks.map(|ids| (known.remove(&ids), ids)).collect();
        let found = at_once(asks, |(kept, (first, id))| {
            let ask = || {
                let range = format!("{first}..{id}");
                let mut own = log(&["--no-merges", OWN, &range]);
                kinds(&mut own, &git(repo, &["log", "--no-merges", OWN, "--name-only", "--format=@%h", &range, "--"]).unwrap_or_default());
                let behind = git(repo, &["rev-list", "--count", "--no-merges", &format!("{id}..{first}")]).and_then(|n| n.trim().parse().ok()).unwrap_or(0);
                (own, behind, git(repo, &["merge-base", &first, &id]).unwrap_or_default())
            };
            (id.clone(), kept.unwrap_or_else(ask))
        });
        let found: BTreeMap<String, _> = found.into_iter().collect();
        let mut plans_of: Vec<((String, String), Option<_>)> = Vec::new();
        for b in &mut both {
            b.tree = trees.get(&b.name).cloned().unwrap_or_default();
            b.met = with.get(&b.id).copied();
            // (Two branches at one commit are told the same.)
            let Some(found) = found.get(&b.id).filter(|_| b.met.is_none() && !nothing_left.contains(&b.name)) else { continue };
            let base = found.2.clone();
            (b.own, b.behind) = (found.0.clone(), found.1);
            beside.insert((first.clone(), b.id.clone()), found.clone());
            b.met = with.iter().find(|(id, _)| base.starts_with(id.as_str())).map(|(_, k)| *k);
            if !b.own.is_empty() && !base.is_empty() && crate::clock::now() - b.at < LEFT {
                let key = (base.trim().to_string(), b.id.clone());
                plans_of.push((key.clone(), before.remove(&key)));
                ahead.push(key);
            }
            b.merging = merged.lines().any(|m| m.starts_with(&b.id) || b.own.iter().any(|c| m.starts_with(&c.id)));
        }
        early.extend(at_once(plans_of, |(key, kept)| {
            let says = kept.unwrap_or_else(|| changed(repo, &key.0, &key.1));
            (key, says)
        }));
        let parts = git(repo, &["ls-tree", "--name-only", TRUNK, "docs/backlog/"]).unwrap_or_default();
        let asks: Vec<String> = ["docs/BUGS.md", "docs/rust-plan/05-fast-and-sound.md", plans::INDEX, features::PAGE].into_iter().chain(parts.lines()).map(String::from).collect();
        let mut pages = files(repo, TRUNK, &asks).into_iter();
        let mut next = || pages.next().unwrap_or_default();
        let (bugs, budgets, index, game) = (next(), next(), next(), next());
        let features = features::areas(&game, &lines);
        let read = |f: &[String]| files(repo, TRUNK, f);
        let mut stand = plans::Stand { categories: plans::categories(&index), plans: plans::plans(&index, read), hands: plans::hands(&index, read) };
        for (was, is) in ahead.iter().filter_map(|key| early.get(key)?.as_ref()) {
            stand.early(was, is);
        }
        let plans::Stand { categories, plans, hands } = stand;
        let released = released::read(repo, &trunk);
        Trunk { tree, merges, released, commits: trunk, branches: both, bugs, budgets, plans, categories, hands, features, later: pages.collect() }
    }
}
