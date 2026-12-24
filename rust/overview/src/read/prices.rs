//! What tokens cost at the list prices of Anthropic (platform.claude.com/docs/en/about-claude/pricing, read on 2026-12-24): dollars a million. The owner's
//! plan is not billed by them: they weigh the kinds of tokens and the models against each other (the owner, 2026-12-24: "it has a tokens tab and can improve it").
use super::tokens::{Of, Spent};

/// A model, what it is sent, what it reads again of what was kept, what it writes.
const LIST: [(&str, f64, f64, f64); 21] = [
    ("fable-5-2", 8.0, 0.2, 40.0),
    ("mythos-5-2", 8.0, 0.2, 40.0),
    ("fable-5-1", 10.0, 0.25, 50.0),
    ("mythos-5-1", 10.0, 0.25, 50.0),
    ("fable-5", 10.0, 1.0, 50.0),
    ("mythos-5", 10.0, 1.0, 50.0),
    ("opus-5-6", 4.0, 0.2, 20.0),
    ("opus-5-5", 4.0, 0.2, 20.0),
    ("opus-5", 5.0, 0.5, 25.0),
    ("opus-4-8", 5.0, 0.5, 25.0),
    ("opus-4-7", 5.0, 0.5, 25.0),
    ("opus-4-6", 5.0, 0.5, 25.0),
    ("opus-4-5", 5.0, 0.5, 25.0),
    ("sonnet-5-6", 2.0, 0.1, 10.0),
    ("sonnet-5-5", 2.0, 0.1, 10.0),
    ("sonnet-5", 2.0, 0.2, 10.0),
    ("sonnet-4-6", 3.0, 0.3, 15.0),
    ("sonnet-4-5", 3.0, 0.3, 15.0),
    ("haiku-5-5", 0.1, 0.01, 0.5),
    ("haiku-4-5", 1.0, 0.1, 5.0),
    ("opus-4-1", 15.0, 1.5, 75.0),
];
/// What is sent and kept for the next answers costs so many times what is only sent: for an hour, for five minutes.
const HOUR: f64 = 2.0;
const FIVE: f64 = 1.25;
/// An answer in fast mode; one of Haiku 5.5 sent more than `LARGE` tokens.
const FAST: f64 = 2.0;
pub const LARGE: i64 = 100_000;
const HAIKU_LARGE: f64 = 5.0;

/// A cost in dollars, by what it went to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    pub written: f64,
    pub new: f64,
    pub again: f64,
}
impl Cost {
    pub fn all(&self) -> f64 {
        self.written + self.new + self.again
    }
}
impl std::ops::AddAssign for Cost {
    fn add_assign(&mut self, o: Cost) {
        (self.written, self.new, self.again) = (self.written + o.written, self.new + o.new, self.again + o.again);
    }
}

/// None, where the model has no price here: that is told, not counted as nothing.
pub fn cost(of: &Of, s: &Spent) -> Option<Cost> {
    if of.old {
        return None;
    }
    // (Its date and the size of its window, where they are said, are not its name.)
    let name = of.model.trim_start_matches("claude-").split('[').next().unwrap_or("");
    let name = name.rsplit_once('-').filter(|(_, d)| d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit())).map_or(name, |n| n.0);
    let (_, sent, again, written) = LIST.iter().find(|p| p.0 == name)?;
    let times = if of.fast { FAST } else { 1.0 } * if of.large && name == "haiku-5-5" { HAIKU_LARGE } else { 1.0 } / 1e6;
    let new = s.hour as f64 * HOUR + s.five as f64 * FIVE + s.plain as f64;
    Some(Cost { written: s.written as f64 * written * times, new: new * sent * times, again: s.again as f64 * again * times })
}
