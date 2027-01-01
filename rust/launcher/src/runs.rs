//! A player's runs, sent to who makes the game if the player said yes (docs/rust-plan/17-in-the-browser/07-players-runs.md): the answer, who they are to the
//! site, and the sending of each run, once its game is over. The game writes them (desk/src/telemetry.rs, `logs/sent`) and sends nothing. What is sent is that very file.
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::brings::Fault;
use crate::home::{Home, write_whole};
use crate::list::Branch;
use crate::{sums, work};

/// What the question says is sent, by its number: more to send is another question, asked again.
pub const WORDS: u32 = 1;
/// How many openings of the launcher it is asked at, while nobody answers.
const ASKED: u32 = 2;
/// The longest nickname, letters.
pub const LETTERS: usize = 24;
/// The most of a run in one sending, as it is on the disk and as it is packed.
const PIECE: usize = 1 << 20;
const PACKED: usize = 256 << 10;
const ANSWER: &str = "runs.json";
const GONE: &str = "sent.json";
/// The two files of it in the launcher's folder: the player's answer, which the window alone writes; what went, which the sending alone does.
pub const FILES: [&str; 2] = [ANSWER, GONE];

/// Whoever takes the runs: the site, or a test's own.
pub trait Takes: Sync {
    /// The number answered, and what was said with it. `secret`: whose runs they are.
    fn asks(&self, verb: &str, path: &str, secret: &str, body: &[u8]) -> Result<(u32, Vec<u8>), Fault>;
}

/// What the player answered.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Answer {
    yes: Option<bool>,
    /// The question answered (`WORDS`).
    words: u32,
    /// From when on their runs may go, ms: none begun before.
    since: i64,
    /// How many openings it was shown at.
    shown: u32,
    /// Made by chance at the first yes, of nothing of this computer: who they are to the site, which keeps its sum alone.
    secret: String,
    pub nickname: String,
}
/// What went: the runs by their names, the nickname the site has and of which yes.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
struct Gone {
    /// The site may have something of theirs: said before the first piece goes.
    any: bool,
    runs: BTreeSet<String>,
    named: Option<(i64, String)>,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
fn read<T: Default + for<'a> Deserialize<'a>>(home: &Home, name: &str) -> T {
    fs::read(home.0.join(name)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn kept<T: Serialize>(home: &Home, name: &str, what: &T) -> io::Result<()> {
    write_whole(&home.0.join(name), &serde_json::to_vec(what).map_err(io::Error::other)?)
}
/// A nickname as it is kept: one line, no longer than it may be.
fn plain(name: &str) -> String {
    name.trim().chars().filter(|c| !c.is_control()).take(LETTERS).collect()
}

impl Answer {
    pub fn of(home: &Home) -> Answer {
        read(home, ANSWER)
    }
    pub fn keep(&self, home: &Home) -> io::Result<()> {
        kept(home, ANSWER, self)
    }
    /// Whether their runs go.
    pub fn yes(&self) -> bool {
        self.yes == Some(true) && self.words == WORDS && self.secret.len() == 64
    }
    /// Whether it is to be asked at this opening.
    pub fn open(&self) -> bool {
        (self.yes.is_none() || self.words < WORDS) && self.shown < ASKED
    }
    /// It was shown.
    pub fn seen(&mut self) {
        self.shown += 1;
    }
    /// A yes counts from now on; so does the next one after a no. None, if no secret could be made: it is then a no.
    pub fn says(&mut self, yes: bool, now: i64) -> Option<()> {
        if yes && self.secret.is_empty() {
            self.secret = sums::chance()?;
        }
        (self.yes, self.words, self.since, self.shown) = (Some(yes), WORDS, now, 0);
        Some(())
    }
    /// The same yes as before.
    fn same(&self, o: &Answer) -> bool {
        o.yes() && (self.since, &self.secret) == (o.since, &o.secret)
    }
    pub fn named(&mut self, name: &str) {
        self.nickname = plain(name);
    }
    /// The short code they are known by, here and to who reads the runs: of the secret's sum, all that the site keeps.
    pub fn code(&self) -> Option<String> {
        const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
        let sum = (!self.secret.is_empty()).then(|| sums::of(self.secret.as_bytes()))?;
        let one = |k: usize| u8::from_str_radix(&sum[2 * k..2 * k + 2], 16).map_or('0', |b| SIGNS[usize::from(b % 32)] as char);
        let all: String = (0..6).map(one).collect();
        Some(format!("{}-{}", &all[..3], &all[3..]))
    }
}

/// Where the game of a branch writes what may be sent.
pub fn folder(home: &Home, branch: Branch) -> PathBuf {
    home.saved().join(branch.name()).join("logs").join("sent")
}
/// When the run of that file began, ms: its name.
fn began(file: &Path) -> Option<i64> {
    file.file_name()?.to_str()?.strip_suffix(".jsonl")?.parse().ok()
}
fn files(home: &Home, branch: Branch) -> Vec<(i64, PathBuf)> {
    let all = fs::read_dir(folder(home, branch)).into_iter().flatten().flatten().map(|d| d.path());
    let mut all: Vec<_> = all.filter_map(|p| Some((began(&p)?, p))).collect();
    all.sort();
    all
}
fn named(branch: Branch, began: i64) -> String {
    format!("{}-{began}", branch.name().to_lowercase())
}
/// The runs that may go and did not, the oldest first.
fn waiting(home: &Home, a: &Answer, gone: &Gone) -> Vec<(String, PathBuf)> {
    if !a.yes() {
        return Vec::new();
    }
    let of = |b: Branch| files(home, b).into_iter().filter(|f| f.0 >= a.since).map(move |f| (named(b, f.0), f.1));
    Branch::ALL.into_iter().flat_map(of).filter(|r| !gone.runs.contains(&r.0)).collect()
}
/// Whether there is anything to send, or a nickname to change.
pub fn due(home: &Home) -> bool {
    let (a, gone) = (Answer::of(home), read::<Gone>(home, GONE));
    !waiting(home, &a, &gone).is_empty() || renamed(&a, &gone)
}
/// (Of a player whose runs the site has: a name alone is of no use to anyone.)
fn renamed(a: &Answer, gone: &Gone) -> bool {
    a.yes() && gone.any && gone.named.as_ref().map_or(!a.nickname.is_empty(), |n| n.1 != a.nickname)
}

/// How the game ended as Windows tells it, which it can't say itself where it was cut short: a line more in what it wrote since then.
pub fn ended(home: &Home, branch: Branch, since: i64, code: Option<i32>) {
    let Some((_, file)) = files(home, branch).pop().filter(|f| f.0 >= since) else { return };
    let line = serde_json::json!({ "closed": code.map(|c| c as u32) });
    // (Cut in the middle of a line: this one begins its own.)
    let first = if fs::read(&file).is_ok_and(|b| b.last().is_none_or(|b| *b == b'\n')) { "" } else { "\n" };
    if let Ok(mut f) = fs::OpenOptions::new().append(true).open(file) {
        writeln!(f, "{first}{line}").ok();
    }
}

/// A run that is over, whole; none while its game still writes it.
fn whole(file: &Path) -> Option<Vec<u8>> {
    let mut f = fs::OpenOptions::new().read(true).share_mode(0).open(file).ok()?;
    let mut all = Vec::new();
    io::Read::read_to_end(&mut f, &mut all).ok()?;
    Some(all)
}
fn packed(what: &[u8]) -> io::Result<Vec<u8>> {
    let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(what)?;
    z.finish()
}
/// What goes next of what is left, at a line's end where there is one: how long it is, and packed.
fn piece(left: &[u8]) -> io::Result<(usize, Vec<u8>)> {
    let mut most = left.len().min(PIECE);
    loop {
        let end = if most == left.len() { most } else { left[..most].iter().rposition(|b| *b == b'\n').map_or(most, |k| k + 1) };
        let z = packed(&left[..end])?;
        if z.len() <= PACKED || end < 2 {
            return Ok((end, z));
        }
        most = end / 2;
    }
}

/// What the site did with a run.
enum Went {
    Whole,
    /// It will never take this one.
    Refused,
    /// The player said something else meanwhile.
    Stopped,
}
fn went(to: &dyn Takes, home: &Home, a: &Answer, (name, all): (&str, &[u8])) -> Result<Went, Fault> {
    let mut from = 0;
    // (So many askings at the most: a site that says now one thing, now another, is left for the next time.)
    for _ in 0..8 + 4 * all.len() / PIECE {
        if from >= all.len() {
            return Ok(Went::Whole);
        }
        if !a.same(&Answer::of(home)) {
            return Ok(Went::Stopped);
        }
        let (long, z) = piece(&all[from..])?;
        let (number, said) = to.asks("PUT", &format!("/galaxy/runs/{name}?from={from}&of={}", all.len()), &a.secret, &z)?;
        // (How much of it is there: a piece it had already is not added twice, one that never came is asked for again.)
        let has = serde_json::from_slice::<serde_json::Value>(&said).ok().and_then(|v| v["has"].as_u64()).map(|h| h as usize);
        from = match (number, has) {
            (200, Some(h)) if h == from + long || (h > from && h == all.len()) => h,
            (409, Some(h)) if h != from && h <= all.len() => h,
            (400 | 409 | 410 | 413, _) => return Ok(Went::Refused),
            // (Too much for a day, or not well: another time.)
            _ => return Err(Fault::Nobody),
        };
    }
    if from >= all.len() { Ok(Went::Whole) } else { Err(Fault::Nobody) }
}
/// All that may go, sent; how many runs went. A fault leaves the rest for the next time.
pub fn send(home: &Home, to: &dyn Takes) -> Result<usize, Fault> {
    let (a, mut gone) = (Answer::of(home), read::<Gone>(home, GONE));
    let mut n = 0;
    // (The game lets go of its older runs: so does this.)
    let there: BTreeSet<String> = Branch::ALL.into_iter().flat_map(|b| files(home, b).into_iter().map(move |f| named(b, f.0))).collect();
    gone.runs.retain(|r| there.contains(r));
    for (name, file) in waiting(home, &a, &gone) {
        let Some(all) = whole(&file) else { continue };
        if !gone.any {
            gone.any = true;
            kept(home, GONE, &gone)?;
        }
        match went(to, home, &a, (&name, &all))? {
            Went::Whole => n += 1,
            Went::Refused => {}
            Went::Stopped => return Ok(n),
        }
        gone.runs.insert(name);
        kept(home, GONE, &gone)?;
    }
    // (Told again with each sending: the site forgets who has none of their runs left there.)
    if a.same(&Answer::of(home)) && (renamed(&a, &gone) || n > 0 && !a.nickname.is_empty()) {
        let body = serde_json::json!({ "name": a.nickname }).to_string();
        if to.asks("PUT", "/galaxy/runs/name", &a.secret, body.as_bytes())?.0 == 200 {
            gone.named = Some((a.since, a.nickname));
            kept(home, GONE, &gone)?;
        }
    }
    Ok(n)
}
/// Everything the site has of this player let go of. What waited stays here: only a run begun after this is sent, if they still say yes.
pub fn forget(home: &Home, to: &dyn Takes) -> Result<(), Fault> {
    let mut a = Answer::of(home);
    a.since = now();
    a.keep(home)?;
    // (A sending in hand sees it at its next piece, and ends.)
    let _held = alone(home, true);
    match to.asks("DELETE", "/galaxy/runs", &a.secret, &[])?.0 {
        200 | 204 | 404 => {
            kept(home, GONE, &Gone::default())?;
            Ok(())
        }
        _ => Err(Fault::Nobody),
    }
}
/// Whether the site may have something of theirs.
pub fn any(home: &Home) -> bool {
    read::<Gone>(home, GONE).any
}
/// One sending at a time.
pub fn alone(home: &Home, wait: bool) -> Option<fs::File> {
    work::held(home, "sending", wait)
}
