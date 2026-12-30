//! How long a turn should take, and what is left of one that runs: by what its session says of it ("two or three minutes"), put right by how its last
//! ones turned out, else by those before it. Tried on the 737 turns that ended well of 2026-12-23 and 24, each by those before it alone, by
//! `how_far_off_the_guesses_were`: two in three within twice, where by the last three alike it was fewer than one in two, and none for one in four.
//! Tried again on the 1571 of 2026-12-23 to 25, with no lean either way and seven in ten within twice: other weights, the words alike, the kind, the same command
//! before, what ran beside, a merge just before: none did better by more than a hundredth. The line's own times (`how_far_off_the_line_was`) are off by two
//! minutes, the middle one; by one with every length known, the rest being those that come later and pass before. So: what a session tells is what counts.
//! Tried on the 1423 of 2026-12-25 to 27 whose steps are kept, fitted on the first half, told on the other: 73 in 100 within twice as it is; with the steps its
//! scripts are to go through, 73 too; with the very crates and tests it then went through, which nobody knows before, 77. Not worth guessing by.
//! One that runs the Rust game's tests by their script says it by those very tests since 2026-12-29 (scripts/turnTests.mjs): 93 in 100 within twice, by its words 69.
use super::turns::{Done, OPENS, Ticket, plain, plays};

/// The time told in some words, ms, the last one told: "half a minute", "some two minutes", "a minute and a half", "two or three minutes".
pub fn said(words: &str) -> Option<i64> {
    let words = words.to_lowercase();
    let of: Vec<&str> = words.split(|c: char| !c.is_alphanumeric() && c != '.').map(|w| w.trim_matches('.')).filter(|w| !w.is_empty()).collect();
    let word = |k: Option<usize>| k.and_then(|k| of.get(k)).copied().unwrap_or("");
    let mut out = None;
    for (k, unit) in of.iter().enumerate() {
        let unit = match *unit {
            // ("45 s", "1 min 55 s", "1 h 5 min", as the turn says it; not what an apostrophe leaves.)
            "s" if word(k.checked_sub(1)).starts_with(|c: char| c.is_ascii_digit()) => 1e3,
            "seconds" => 1e3,
            "minute" | "minutes" | "min" => 6e4,
            "h" if word(k.checked_sub(1)).starts_with(|c: char| c.is_ascii_digit()) => 36e5,
            "hour" | "hours" => 36e5,
            _ => continue,
        };
        let back = |n: usize| word(k.checked_sub(n));
        let much = if back(2) == "half" && matches!(back(1), "a" | "an") {
            Some(0.5)
        } else if (back(3), back(2), back(1)) == ("and", "a", "half") {
            number(back(4)).map(|n| n + 0.5)
        } else {
            let to = number(back(1));
            let from = if matches!(back(2), "or" | "to") { number(back(3)) } else { None };
            to.map(|to| from.map_or(to, |from| (from + to) / 2.0))
        };
        let more = match (word(Some(k + 1)), word(Some(k + 2)), word(Some(k + 3))) {
            ("and", "a", "half") => 0.5,
            ("and", "a", "quarter") => 0.25,
            _ => 0.0,
        };
        let one = much.map(|n| ((n + more) * unit) as i64).filter(|ms| *ms > 0);
        let on = match of[k] {
            "s" => matches!(back(2), "min" | "minute" | "minutes"),
            "min" | "minute" | "minutes" => matches!(back(2), "h" | "hour" | "hours"),
            _ => false,
        };
        out = one.map(|ms| if on { out.unwrap_or(0) + ms } else { ms }).or(out);
    }
    out
}
fn number(word: &str) -> Option<f64> {
    const WORDS: [&str; 13] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    match word {
        "" => None,
        "a" | "an" => Some(1.0),
        "few" => Some(3.0),
        "fifteen" => Some(15.0),
        "twenty" => Some(20.0),
        "thirty" => Some(30.0),
        "forty" => Some(40.0),
        "fifty" => Some(50.0),
        _ => WORDS.iter().position(|w| *w == word).map(|n| n as f64).or_else(|| word.parse().ok()),
    }
}

/// How long one took, as a logarithm: twice as long is as far off as half.
fn took(d: &Done) -> f64 {
    ((d.ended - d.ticket.started.unwrap_or(d.ended)).max(1) as f64).ln()
}
fn middle(mut of: Vec<f64>) -> Option<f64> {
    of.sort_by(f64::total_cmp);
    of.get(of.len() / 2).copied()
}
/// How much each turn counts beside the one that came after it.
const LESS: f64 = 0.7;
/// The mean of a session's own, the newest first, each counting for less than the one after it, drawn towards everybody's as if by `BY` more: a session
/// of which little is known goes by the others.
fn drawn(own: &[f64], all: f64) -> f64 {
    const BY: f64 = 2.0;
    let (sum, of) = own.iter().rev().fold((0.0, 0.0), |(sum, of), x| (x + LESS * sum, 1.0 + LESS * of));
    (sum + BY * all) / (of + BY)
}

/// How long such a turn should take, of those done before it: by the tests it is to run, where it says that; by the time its session told, by as much as that session's own last eight, the latest
/// the most, took more or less than told; where none is told, the middle one of its last three for the same thing, else its last ones of that kind; none, where nothing is known.
pub fn usual(done: &[Done], t: &Ticket) -> Option<i64> {
    if t.play {
        return None;
    }
    // (Its tests say it best, and again as each of them ends.)
    if let Some(ms) = t.tested.and(t.lasts) {
        return Some(ms);
    }
    // (One that opens a copy goes on until it is closed; a timing has the computer alone: each by its own.)
    let class = |t: &Ticket| (t.kept || t.kind == OPENS, t.timing);
    let like = || done.iter().rev().filter(|d| d.good && !d.ticket.play && !d.ticket.away && class(&d.ticket) == class(t));
    let own = || like().filter(|d| d.ticket.who == t.who);
    let guess = if let Some(ms) = said(&t.purpose) {
        let off = |d: &Done| said(&d.ticket.purpose).map(|ms| took(d) - (ms as f64).ln());
        let all = middle(like().filter_map(off).take(60).collect()).unwrap_or(0.0);
        (ms as f64).ln() + drawn(&own().filter_map(off).take(8).collect::<Vec<_>>(), all)
    } else {
        let same = own().filter(|d| d.ticket.what == t.what || plain(&d.ticket) == plain(t)).take(3).map(took).collect();
        middle(same).or_else(|| {
            let kind = |d: &&Done| t.timing || (!t.kind.is_empty() && d.ticket.kind == t.kind);
            let all = middle(like().filter(kind).take(60).map(took).collect())?;
            Some(drawn(&own().filter(kind).take(8).map(took).collect::<Vec<_>>(), all))
        })?
    };
    Some(guess.exp().round() as i64)
}

/// How much longer than they had run already those went on for that were past their guess: of 739 turns the 380 past theirs ended at 1.48 times it, the
/// middle one of them, the 189 past that at 1.43 times that, the 94 past that one at 1.41 times it again.
pub const MORE: f64 = 1.45;
/// How long one is reckoned to take in all once it has run for `ran`: its guess, and past that the next, by as much more as it goes on for.
pub fn whole(guess: i64, ran: i64) -> i64 {
    let mut all = guess.max(1000);
    while all <= ran {
        all = (all as f64 * MORE).round() as i64;
    }
    all
}

/// Tests or a build of this long at most go before a timing while another runs past its time (`fits` of scripts/turnTimed.mjs).
pub const SHORT_MS: i64 = 3 * 60_000;
pub(super) fn short(t: &Ticket) -> bool {
    t.lasts.is_some_and(|long| long <= SHORT_MS) && !plays(t)
}
/// Until when one past the time it told holds its turn to those, by what it ran already: none makes such room that was itself let in so.
pub(super) fn late(t: &Ticket, now: i64) -> Option<i64> {
    let (from, long) = t.started.filter(|_| !t.timing && !short(t) && t.held.until.is_none()).zip(t.lasts)?;
    (from + long <= now).then(|| now + ((now - from) as f64 * (MORE - 1.0)) as i64)
}

/// When one that runs should be over: at its guess; one near it or past it goes on for as much more as those before it did.
pub fn over(done: &[Done], t: &Ticket, now: i64) -> Option<i64> {
    let from = t.started.unwrap_or(now);
    usual(done, t).map(|ms| (from + ms).max(now + ((now - from) as f64 * (MORE - 1.0)).round() as i64))
}
