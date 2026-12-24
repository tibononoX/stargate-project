//! How long a turn should take, and what is left of one that runs: by what its session says of it ("two or three minutes"), put right by how its last
//! ones turned out, else by those before it. Tried on the 737 turns that ended well of 2026-12-23 and 24, each by those before it alone, by
//! `how_far_off_the_guesses_were`: two in three within twice, where by the last three alike it was fewer than one in two, and none for one in four.
use super::turns::{Done, OPENS, Ticket, plain};

/// The time told in some words, ms, the last one told: "half a minute", "some two minutes", "a minute and a half", "two or three minutes".
pub fn said(words: &str) -> Option<i64> {
    let words = words.to_lowercase();
    let of: Vec<&str> = words.split(|c: char| !c.is_alphanumeric() && c != '.').map(|w| w.trim_matches('.')).filter(|w| !w.is_empty()).collect();
    let word = |k: Option<usize>| k.and_then(|k| of.get(k)).copied().unwrap_or("");
    let mut out = None;
    for (k, unit) in of.iter().enumerate() {
        let unit = match *unit {
            "seconds" => 1e3,
            "minute" | "minutes" | "min" => 6e4,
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
        out = much.map(|n| ((n + more) * unit) as i64).filter(|ms| *ms > 0).or(out);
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
/// The mean of a session's own, drawn towards everybody's as if by `BY` more: a session of which little is known goes by the others.
fn drawn(own: &[f64], all: f64) -> f64 {
    const BY: f64 = 2.0;
    (own.iter().sum::<f64>() + BY * all) / (own.len() as f64 + BY)
}

/// How long such a turn should take, of those done before it: by the time its session told, by as much as that session's own last eight took more or less
/// than told; where none is told, the middle one of its last three for the same thing, else its last ones of that kind; none, where nothing is known.
pub fn usual(done: &[Done], t: &Ticket) -> Option<i64> {
    if t.play {
        return None;
    }
    // (One that opens a copy goes on until it is closed; a timing has the computer alone: each by its own.)
    let class = |t: &Ticket| (t.kept || t.kind == OPENS, t.timing);
    let like = || done.iter().rev().filter(|d| d.good && !d.ticket.play && class(&d.ticket) == class(t));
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

/// When one that runs should be over. One at its guess or past it has two thirds of it still to go, most often: 404 of 811 went past theirs, and the
/// middle one of those ended at 1.6 times it; of the 139 past twice, at 2.9 times.
pub fn over(done: &[Done], t: &Ticket, now: i64) -> Option<i64> {
    usual(done, t).map(|ms| (t.started.unwrap_or(now) + ms).max(now + 2 * ms / 3))
}
