//! The overview renewed while it is open (the owner, 2026-12-23): once a new version stands in the place of its own file, a new one is opened just where
//! this one is, at the same page; this one closes once that one is seen. Never while something is being written.
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use crate::pages::came::Go;
use crate::pages::game::{Game, WHICH};
use crate::pages::issues::Picked;
use crate::pages::{PAGES, Page, Shown};
use crate::read::issues::Draft;
use crate::read::mark;
use crate::view::past::OVER;
use crate::view::runs::SPANS;

/// How often its own file is looked at: its date and its size alone.
const EVERY: Duration = Duration::from_secs(2);
/// How long the new one has to be seen: one that isn't is closed, and another opened. Longer than it waits for anything itself.
const MOST: Duration = Duration::from_secs(45);
/// What the new one says to the one that opened it, once it is seen.
pub const SEEN: &str = "seen";

pub type Mark = (i64, u64);
/// The program's own file: as it was when it was opened, as it was at the last look.
pub struct Own {
    file: PathBuf,
    first: Option<Mark>,
    last: Option<Mark>,
}
impl Own {
    pub fn of(file: PathBuf) -> Own {
        let first = mark(&file);
        Own { file, first, last: first }
    }
    /// The new version there, once it is the same at two looks: it is whole.
    pub fn renewed(&mut self) -> Option<Mark> {
        let now = mark(&self.file);
        let still = std::mem::replace(&mut self.last, now) == now;
        now.filter(|_| still && now != self.first)
    }
}
/// Says each time it looks that there is a new one: whether it may be opened then is the window's to tell.
pub fn watch(file: PathBuf, mut say: impl FnMut(Mark)) {
    let mut own = Own::of(file);
    loop {
        std::thread::sleep(EVERY);
        if let Some(m) = own.renewed() {
            say(m);
        }
    }
}

/// Whether a new one says it is seen: not, if it fell; none, if it said nothing within `most`: it is ended, and another may be tried.
pub fn seen(mut new: Child, most: Duration) -> Option<bool> {
    let out = new.stdout.take()?;
    let (send, said) = channel();
    std::thread::spawn(move || send.send(BufReader::new(out).lines().map_while(Result::ok).any(|l| l == SEEN)));
    let seen = said.recv_timeout(most).ok();
    if seen.is_none() {
        new.kill().and_then(|()| new.wait()).ok();
    }
    seen
}
pub fn opened(mut new: Command) -> Option<bool> {
    new.stdout(Stdio::piped()).spawn().map_or(Some(false), |c| seen(c, MOST))
}

/// Nothing is being written that a new one would lose, and no picture is being looked at.
pub fn rests(s: &Shown) -> bool {
    s.draft.is_none() && s.reply == Draft::default() && s.replies.is_empty() && !s.busy && !s.typing && s.large.is_none()
}

/// Where a window stands, pixels; over the whole screen; whether it has the keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stands {
    pub at: [i32; 2],
    pub size: [u32; 2],
    pub full: bool,
    pub keys: bool,
}

/// What is shown and where, as the program is told it.
pub fn args(s: &Shown, at: Stands) -> Vec<String> {
    let page = PAGES.iter().find(|p| p.0 == s.page).map_or("overview", |p| p.1).to_lowercase();
    let mut out = vec![format!("--page={page}"), format!("--menu={}", s.which), format!("--renews={},{},{},{},{},{}", at.at[0], at.at[1], at.size[0], at.size[1], u8::from(at.full), u8::from(at.keys))];
    let mut more = |name: &str, what: Option<String>| out.extend(what.map(|w| format!("--{name}={w}")));
    more("plan", s.plan.clone());
    more("phase", s.phase.map(|p| p.to_string()));
    more("branch", s.branch.clone());
    more("came", WHICH.iter().position(|w| w.0 == s.game.which).filter(|k| *k > 0).map(|k| k.to_string()));
    more("area", s.game.area.map(|a| a.to_string()));
    more("along", s.game.at.filter(|_| s.page == Page::Game).map(|x| format!("{x:.0}")));
    more("session", s.session.clone());
    more("opened", s.run.clone());
    more("span", SPANS.iter().position(|(of, _)| *of == s.span).map(|k| k.to_string()));
    more("over", (s.over > 0).then(|| s.over.to_string()));
    more("used", (s.used > 0).then(|| s.used.to_string()));
    more("place", s.place.clone());
    more("down", (s.at >= 1.0).then(|| format!("{:.1}", s.at)));
    more("ticket", if let Some(Picked::Ticket(n)) = &s.issue { Some(n.to_string()) } else { None });
    out.extend([(s.all, "--all"), (s.trends, "--trends"), (s.game.way, "--way"), (s.threads, "--threads"), (s.ordered, "--ordered")].into_iter().filter(|w| w.0).map(|w| w.1.to_string()));
    out
}
fn told(args: &[String], k: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(&format!("--{k}=")).map(String::from))
}
/// What to show, from what the program was told.
pub fn shown(args: &[String]) -> Shown {
    let told = |k: &str| told(args, k);
    let page = told("page").and_then(|p| PAGES.iter().find(|q| q.1.to_lowercase() == p)).map_or(Page::Home, |p| p.0);
    Shown {
        page,
        all: args.iter().any(|a| a == "--all"),
        plan: told("plan").map(|p| p.replace('_', " ")),
        phase: told("phase").and_then(|p| p.parse().ok()),
        which: told("menu").and_then(|m| m.parse().ok()).unwrap_or(0),
        issue: told("ticket").and_then(|n| n.parse().ok()).map(Picked::Ticket),
        reveal: told("ticket").is_some(),
        branch: told("branch"),
        game: Game {
            which: told("came").and_then(|k| WHICH.get(k.parse::<usize>().ok()?)).map(|w| w.0).unwrap_or_default(),
            area: told("area").and_then(|a| a.parse().ok()),
            way: args.iter().any(|a| a == "--way"),
            go: told("along").and_then(|x| x.parse().ok()).map_or_else(|| [("--played", Go::Played), ("--live", Go::Live)].into_iter().find(|(name, _)| args.iter().any(|a| a == name)).map_or(Go::Now, |x| x.1), Go::At),
            at: None,
            line: None,
        },
        session: told("session"),
        run: told("opened"),
        span: told("span").and_then(|k| SPANS.get(k.parse::<usize>().ok()?)).map(|s| s.0).unwrap_or_default(),
        over: told("over").and_then(|k| k.parse().ok()).filter(|k| *k < OVER.len()).unwrap_or(0),
        used: told("used").and_then(|k| k.parse().ok()).filter(|k| *k < OVER.len()).unwrap_or(0),
        trends: args.iter().any(|a| a == "--trends"),
        threads: args.iter().any(|a| a == "--threads"),
        ordered: args.iter().any(|a| a == "--ordered"),
        place: told("place"),
        down: told("down").and_then(|d| d.parse().ok()),
        ..Shown::default()
    }
}
/// Where the one it takes the place of stands, if it was opened by one.
pub fn stands(args: &[String]) -> Option<Stands> {
    let all: Vec<i32> = told(args, "renews")?.split(',').map(str::parse).collect::<Result<_, _>>().ok()?;
    let [x, y, w, h, full, keys] = all[..] else { return None };
    Some(Stands { at: [x, y], size: [u32::try_from(w).ok()?, u32::try_from(h).ok()?], full: full == 1, keys: keys == 1 })
}
