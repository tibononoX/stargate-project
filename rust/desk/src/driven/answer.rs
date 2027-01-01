//! What an answer says: one line of sum, what failed and why, what was asked for, the pictures; the whole of it, order by order, beside
//! (`answer.txt`). Sessions cut most whole ones short before reading them (docs/ascended-editor-plan/13-driving-better.md, DG5).
use std::path::Path;

use super::Order;

/// Told in an answer where it closes though nothing was done.
pub const CLOSED: &str = "closed all the same, as its last order says\n";

/// The picture taken by itself as an order goes wrong, in the orders' folder: the first of a list's, the second.
pub fn wrong(nth: usize) -> String {
    if nth > 1 { format!("wrong-{nth}.png") } else { "wrong.png".into() }
}
/// Whether a picture is one of those.
pub fn is_wrong(name: &str) -> bool {
    name.starts_with("wrong") && name.ends_with(".png")
}

/// An order that went wrong: which of its list, itself, why; its picture; those left undone with it.
#[derive(Clone, Debug, Default)]
pub struct Failed {
    pub nth: usize,
    pub line: String,
    pub why: String,
    pub picture: String,
    pub left: Vec<String>,
}

/// What a list's answer is made of as it is done: the whole of it, and what is of use.
#[derive(Default)]
pub struct Answer {
    pub whole: String,
    pub short: String,
    pub failed: Vec<Failed>,
}
impl Answer {
    /// An order gone right, in so many s: what it says, what it changed.
    pub fn done(&mut self, (line, order): (&str, &Order), s: f64, [said, changed]: [&str; 2]) {
        let all: Vec<&str> = [said, changed].into_iter().filter(|s| !s.is_empty()).collect();
        self.whole += &told(&format!("ok    {s:>6.2} s  "), line, &all.join(if all.iter().any(|s| s.contains('\n')) { "\n" } else { "; " }));
        match order {
            Order::Shot(..) | Order::Sheet(_) | Order::Look(_) => self.short += &format!("{said}\n"),
            _ if asks(order) && !said.is_empty() => self.short += &told("", line, said),
            _ if acts(order) && !changed.is_empty() => self.short += &told("", line, changed),
            _ => {}
        }
    }
    /// One that could not be done; `here`: where one is.
    pub fn wrong(&mut self, s: f64, failed: Failed, here: &str) {
        self.whole += &told(&format!("wrong {s:>6.2} s  "), &failed.line, &format!("{}\n{here}", failed.why));
        self.failed.push(failed);
    }
    /// The last one's picture, taken; those left undone with it.
    pub fn left(&mut self, picture: Option<String>, left: Vec<String>) {
        let Some(f) = self.failed.last_mut() else { return };
        self.whole += &picture.as_ref().map_or(String::new(), |p| format!("    as it was: {p}\n"));
        self.whole += &left.iter().map(|l| format!("not done  {l}\n")).collect::<String>();
        (f.picture, f.left) = (picture.map_or(String::new(), |p| p.split(',').next().map_or(p.clone(), |p| Path::new(p).file_name().map_or(p.into(), |n| n.to_string_lossy().into_owned()))), left);
    }
    /// A list at its end, of `many` orders: its first words, "done" if all of them were.
    pub fn sum(&self, many: usize) -> String {
        if self.failed.is_empty() {
            return format!("done {many} of {many}");
        }
        let one = |f: &Failed| {
            let seen = if f.picture.is_empty() { String::new() } else { format!(" ({})", f.picture) };
            let left = if f.left.is_empty() { String::new() } else { format!("; left with it: {}", f.left.join(", ")) };
            format!("the {} not: {}: {}{seen}{left}", nth(f.nth), f.line, f.why)
        };
        let undone: usize = self.failed.iter().map(|f| 1 + f.left.len()).sum();
        format!("{} of {many} done; {}", many.saturating_sub(undone), self.failed.iter().map(one).collect::<Vec<_>>().join("\n"))
    }
}

/// One that asks for words: they are its answer.
fn asks(o: &Order) -> bool {
    use Order as O;
    matches!(
        o,
        O::Here(_) | O::Held | O::Fly(_) | O::Find(_) | O::What(_) | O::Screen(..) | O::Frames(_) | O::Passes(_) | O::Sound(_) | O::Sounds(..) | O::Ground(_) | O::Grounds(..) | O::Wormhole(_) | O::Wormholes(..) | O::Worn(_) | O::Set(..) | O::Spot(_) | O::Help
    )
}
/// One that does as a hand would: what it changed is its answer.
fn acts(o: &Order) -> bool {
    use Order as O;
    matches!(o, O::Key(..) | O::Goal(_) | O::Hold(_) | O::Release(_) | O::Type(_) | O::Mouse(..) | O::Pad(..) | O::Click(..) | O::Drag(..) | O::Wheel(_) | O::Pick(..))
}

/// An order, how it went before it, then what it tells, further in.
pub fn told(how: &str, line: &str, said: &str) -> String {
    let mut out = format!("{how}{line}");
    match said.lines().count() {
        0 => out.push('\n'),
        1 => out += &format!("  ->  {said}\n"),
        _ => {
            out.push('\n');
            said.lines().for_each(|l| out += &format!("    {l}\n"));
        }
    }
    out
}
fn nth(n: usize) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::Command;

    #[test]
    fn a_short_answer_says_what_failed_what_was_asked_for_and_the_pictures() {
        let mut a = Answer::default();
        a.done(("go 1,2", &Order::Does(Command::Go([1.0, 2.0], 60.0))), 3.0, ["", "the jumper: far"]);
        a.done(("shot a.png", &Order::Shot("a.png".into(), false)), 0.1, ["F:/x/a.png, 8 x 6", ""]);
        a.done(("here", &Order::Here(false)), 0.0, ["World 3000\non foot", ""]);
        a.done(("key L", &Order::Key(vec![], None)), 0.1, ["", "the lamp: lit"]);
        assert_eq!((a.sum(4), &*a.short), ("done 4 of 4".into(), "F:/x/a.png, 8 x 6\nhere\n    World 3000\n    on foot\nkey L  ->  the lamp: lit\n"));
        assert!(a.whole.contains("ok      3.00 s  go 1,2  ->  the jumper: far"), "{}", a.whole);
        a.wrong(1.0, Failed { nth: 5, line: "leave".into(), why: "not seated".into(), ..Failed::default() }, "World 3000");
        a.left(Some("F:/x/wrong.png, 8 x 6".into()), vec!["shot b.png".into()]);
        assert_eq!(a.sum(6), "4 of 6 done; the 5th not: leave: not seated (wrong.png); left with it: shot b.png");
        assert!(a.whole.ends_with("    not seated\n    World 3000\n    as it was: F:/x/wrong.png, 8 x 6\nnot done  shot b.png\n"), "{}", a.whole);
        assert_eq!([1, 2, 3, 4, 11, 12, 21, 112].map(nth), ["1st", "2nd", "3rd", "4th", "11th", "12th", "21st", "112th"]);
        assert!(is_wrong(&wrong(1)) && is_wrong(&wrong(2)) && wrong(1) != wrong(2) && !is_wrong("a.png"));
    }
}
