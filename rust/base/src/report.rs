use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

use web_time::Instant;

use crate::held::held;

/// How long a line of the log may be, in bytes: the rest of it is cut.
const LONG: usize = 120;
const WORDS: usize = LONG / 8;

/// One line: when, ms from the start; how long; its text, eight bytes a word, so that writing one asks for no memory and no lock.
#[derive(Default)]
struct Line {
    at: AtomicU64,
    long: AtomicUsize,
    text: [AtomicU64; WORDS],
}
/// A line being written, on the stack.
struct Short {
    text: [u8; LONG],
    long: usize,
}
impl Write for Short {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let room = LONG - self.long;
        // (Cut where a letter ends.)
        let take = if s.len() <= room { s.len() } else { (0..=room).rev().find(|k| s.is_char_boundary(*k)).unwrap_or(0) };
        self.text[self.long..self.long + take].copy_from_slice(&s.as_bytes()[..take]);
        self.long += take;
        Ok(())
    }
}

/// What a frame was at, told each frame: the eye (the way to it from its world's middle, how high, m, round and down, radians) and its world's time, ms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Was {
    pub eye: [f64; 6],
    pub now: f64,
}

/// What is known of a run when it fails: a few facts said as they change, where the frame was, which pass was drawn, and the last lines of its log. Filled
/// by whoever runs, read by whoever writes the report; nothing of it asks for memory or waits, but a fact said.
pub struct Black {
    began: Instant,
    facts: Mutex<Vec<(&'static str, String)>>,
    passes: Mutex<Vec<String>>,
    was: [AtomicU64; 7],
    pass: AtomicUsize,
    lines: Box<[Line]>,
    next: AtomicUsize,
    told: AtomicBool,
}
/// No pass is being drawn.
const NONE: usize = usize::MAX;

impl Black {
    /// With room for so many lines of log.
    pub fn new(lines: usize) -> Black {
        Black {
            began: Instant::now(),
            facts: Mutex::new(Vec::new()),
            passes: Mutex::new(Vec::new()),
            was: Default::default(),
            pass: AtomicUsize::new(NONE),
            lines: (0..lines.max(1)).map(|_| Line::default()).collect(),
            next: AtomicUsize::new(0),
            told: AtomicBool::new(false),
        }
    }
    /// A fact of the run (its world, its card, a setting): said again, it is the new one. Not in a frame: it asks for memory.
    pub fn fact(&self, name: &'static str, is: impl Into<String>) {
        let Ok(mut facts) = held(&self.facts) else { return };
        let is = is.into();
        match facts.iter_mut().find(|f| f.0 == name) {
            Some(f) => f.1 = is,
            None => facts.push((name, is)),
        }
    }
    /// The facts said so far, and how long it has run.
    pub fn facts(&self) -> Vec<(&'static str, String)> {
        held(&self.facts).map(|f| f.clone()).unwrap_or_default()
    }
    pub fn ran(&self) -> core::time::Duration {
        self.began.elapsed()
    }
    /// The frame's passes, in the order they are drawn: `pass` then tells one by its number.
    pub fn passes(&self, names: impl IntoIterator<Item = impl Into<String>>) {
        if let Ok(mut passes) = held(&self.passes) {
            *passes = names.into_iter().map(Into::into).collect();
        }
    }
    /// In a frame: where it is.
    pub fn was(&self, w: &Was) {
        for (to, v) in self.was.iter().zip(w.eye.iter().chain([&w.now])) {
            to.store(v.to_bits(), Relaxed);
        }
    }
    /// In a frame: the pass being drawn; none once it is sent.
    pub fn pass(&self, k: Option<usize>) {
        self.pass.store(k.unwrap_or(NONE), Relaxed);
    }
    /// A line of the log, from any thread, in a frame too: `black.say(format_args!("…"))`. The oldest goes.
    pub fn say(&self, line: core::fmt::Arguments<'_>) {
        let mut short = Short { text: [0; LONG], long: 0 };
        let _ = short.write_fmt(line);
        let to = &self.lines[self.next.fetch_add(1, Relaxed) % self.lines.len()];
        to.long.store(0, Relaxed);
        for (word, bytes) in to.text.iter().zip(short.text.chunks_exact(8)) {
            word.store(u64::from_le_bytes(core::array::from_fn(|k| bytes[k])), Relaxed);
        }
        to.at.store(self.began.elapsed().as_millis() as u64, Relaxed);
        to.long.store(short.long, Relaxed);
    }
    /// Whether a report was asked of it already; and from now on it was.
    pub fn told_once(&self) -> bool {
        self.told.swap(true, Relaxed)
    }
    /// Whether one was.
    pub fn told_twice(&self) -> bool {
        self.told.load(Relaxed)
    }

    /// All of it as a report's text: the fault first, each fact on a line, `name: what`, then the log, the oldest line first. `hide`: what is nobody's
    /// business (a name, a folder): gone from every line.
    pub fn report(&self, fault: &str, hide: &[String]) -> String {
        let mut out = format!("Stargate Galaxy, a fault\nfault: {}\nafter: {:.1} s\n", fault.replace('\n', " | "), self.began.elapsed().as_secs_f64());
        // (A fact being said as its thread failed is left out, not waited for.)
        if let Ok(facts) = self.facts.try_lock() {
            for (name, is) in facts.iter() {
                let _ = writeln!(out, "{name}: {}", is.replace('\n', " | "));
            }
        }
        let was: [f64; 7] = core::array::from_fn(|k| f64::from_bits(self.was[k].load(Relaxed)));
        let _ = writeln!(out, "eye: {}", was[..6].iter().map(f64::to_string).collect::<Vec<_>>().join(","));
        let _ = writeln!(out, "now: {}", was[6]);
        let pass = self.pass.load(Relaxed);
        let name = self.passes.try_lock().ok().and_then(|p| p.get(pass).cloned());
        let _ = writeln!(out, "pass: {}", name.unwrap_or_else(|| if pass == NONE { "none".into() } else { pass.to_string() }));
        out.push_str("log:\n");
        let (next, many) = (self.next.load(Relaxed), self.lines.len());
        for k in next.saturating_sub(many)..next {
            let line = &self.lines[k % many];
            let bytes: Vec<u8> = line.text.iter().flat_map(|w| w.load(Relaxed).to_le_bytes()).take(line.long.load(Relaxed).min(LONG)).collect();
            let _ = writeln!(out, "  {:>9.3} s  {}", line.at.load(Relaxed) as f64 / 1000.0, String::from_utf8_lossy(&bytes).replace('\n', " | "));
        }
        hidden(&out, hide)
    }
}

/// A text without what is to be hidden, whatever its letters' case; nothing under three letters is looked for.
pub fn hidden(text: &str, hide: &[String]) -> String {
    let mut out = text.to_string();
    for name in hide.iter().filter(|h| !h.is_empty()) {
        // (A name of a letter or two is in many words of ours: gone where it is one by itself, and a number so short left as it is.)
        let short = name.chars().count() < 3;
        if !short || !name.chars().all(|c| c.is_ascii_digit()) {
            out = without(&out, name, short);
        }
    }
    out
}
/// `name` taken out of `text`, whatever its letters' case; `apart`, only where it is a word by itself.
fn without(text: &str, name: &str, apart: bool) -> String {
    let (mut out, mut rest, mut before) = (String::with_capacity(text.len()), text, ' ');
    while let Some(first) = rest.chars().next() {
        match begun_by(rest, name).filter(|n| !apart || !(before.is_alphanumeric() || rest[*n..].starts_with(char::is_alphanumeric))) {
            Some(n) => {
                out.push('~');
                (before, rest) = ('~', &rest[n..]);
            }
            None => {
                out.push(first);
                (before, rest) = (first, &rest[first.len_utf8()..]);
            }
        }
    }
    out
}
/// How much of `text` is `name`, from its start, bytes; none: it does not begin so.
fn begun_by(text: &str, name: &str) -> Option<usize> {
    let mut left = name.chars().flat_map(char::to_lowercase).peekable();
    for (at, c) in text.char_indices() {
        if left.peek().is_none() {
            return Some(at);
        }
        if !c.to_lowercase().all(|l| left.next() == Some(l)) {
            return None;
        }
    }
    left.peek().is_none().then_some(text.len())
}

/// What a report says of a name: the text after `name: ` on its line; the first, which is the run's own (the log comes after).
pub fn said<'a>(report: &'a str, name: &str) -> Option<&'a str> {
    report.lines().take_while(|l| *l != "log:").find_map(|l| l.strip_prefix(name)?.strip_prefix(": "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_tells_what_was_said() {
        let b = Black::new(4);
        b.fact("world", "3000");
        b.fact("card", "one");
        b.fact("card", "another");
        b.passes(["air", "colour"]);
        b.was(&Was { eye: [0.25, 0.5, -0.125, 1200.0, 0.5, -0.25], now: 1_765_000_000_000.0 });
        b.pass(Some(1));
        for k in 0..6 {
            b.say(format_args!("line {k}"));
        }
        let text = b.report("it broke\nhere", &[]);
        assert_eq!(said(&text, "fault"), Some("it broke | here"));
        assert_eq!(said(&text, "world"), Some("3000"));
        assert_eq!(said(&text, "card"), Some("another"));
        assert_eq!(said(&text, "eye"), Some("0.25,0.5,-0.125,1200,0.5,-0.25"));
        assert_eq!(said(&text, "now"), Some("1765000000000"));
        assert_eq!(said(&text, "pass"), Some("colour"));
        // (The last four lines, the oldest first.)
        let log: Vec<&str> = text.lines().skip_while(|l| *l != "log:").skip(1).map(|l| l.rsplit("  ").next().unwrap_or("")).collect();
        assert_eq!(log, ["line 2", "line 3", "line 4", "line 5"]);
        assert!(!b.told_once() && b.told_once());
    }

    #[test]
    fn a_long_line_is_cut_where_a_letter_ends() {
        let b = Black::new(2);
        b.say(format_args!("{}", "é".repeat(100)));
        let text = b.report("", &[]);
        assert!(text.lines().last().is_some_and(|l| l.ends_with(&"é".repeat(60)) && !l.contains('\u{fffd}')));
    }

    #[test]
    fn what_is_to_be_hidden_is_gone() {
        let hide = ["C:\\Users\\Somebody".to_string(), "somebody".to_string(), "HER-PC".to_string(), "ab".to_string(), "7".to_string(), "\u{e9}t\u{e9}".to_string()];
        let text = hidden("at c:\\users\\somebody\\game\\x.rs, by Somebody on her-pc, Ab", &hide);
        assert_eq!(text, "at ~\\game\\x.rs, by ~ on ~, ~");
        // A short one is a word by itself; a number so short is nobody's; letters longer once made small put nothing out of its place.
        assert_eq!(hidden("a cab, 7.5, \u{130}\u{130}\u{130} somebody, \u{c9}T\u{c9}", &hide), "a cab, 7.5, \u{130}\u{130}\u{130} ~, ~");
    }
}
