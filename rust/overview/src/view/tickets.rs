//! A ticket in words: whose it is, when, and how far it has come.
use super::{Read, Row, called, unseen};
use crate::clock::{Clock, DAY, ago};
use crate::read::issues::{Issue, OWNER, State};
use crate::read::record::At;

#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub issue: Issue,
    pub by: String,
    pub hand: String,
    pub since: String,
    /// Why it is the owner's to check, where it is; and the name that being looked at is kept under, until it is.
    pub why: String,
    pub new: Option<String>,
    pub said: Vec<Row>,
    /// Opened, in hand, to check, fixed.
    pub way: [Step; 4],
    /// When it was closed, and that day by name; not closed, 0 and none.
    pub ended: i64,
    pub day: String,
}
/// A step of its way: who took it there, and when; nobody, where it never was.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub name: &'static str,
    pub who: String,
    pub when: String,
    pub at: At,
}

pub(super) fn ticket(r: &Read, i: &Issue, clock: Clock, now: i64) -> Ticket {
    let person = |who: &str| if who == OWNER { "You".to_string() } else { called(r, who) };
    let does = |to: State| match to {
        State::Open => "opened it again",
        State::Hand => "has it in hand",
        State::Review => "gave it to you to check",
        State::Fixed => "fixed",
        State::Dropped => "dropped it",
    };
    let said = i.said.iter().map(|s| Row {
        when: clock.when(s.at, now),
        who: person(&s.who),
        text: s.text.clone(),
        end: s.to.map_or(String::new(), |t| does(t).into()),
        good: true,
        ..Row::default()
    });
    // (Those made from docs/BUGS.md were opened by nobody: that page is said.)
    let by = if i.bug.is_empty() || i.by == OWNER { person(&i.by) } else { "docs/BUGS.md".into() };
    let ended = if i.state.closed() { i.said.iter().rev().find(|s| s.to.is_some()).map_or(i.last, |s| s.at) } else { 0 };
    let today = clock.midnight(now);
    let day = match ended {
        0 => String::new(),
        at if at >= today => "Today".into(),
        at if at >= today - DAY => "Yesterday".into(),
        at => clock.day(at),
    };
    let why = i.given().map_or(String::new(), |s| s.text.clone());
    let way = way(i, &by, person, |at| clock.when(at, now));
    Ticket { why, new: unseen(r, i), hand: person(&i.hand), since: ago(now - i.last), said: said.collect(), way, ended, day, by, issue: i.clone() }
}

/// Its way as it is now: what came before it was last opened again counts no more.
fn way(i: &Issue, by: &str, person: impl Fn(&str) -> String, when: impl Fn(i64) -> String) -> [Step; 4] {
    let again = i.said.iter().rposition(|s| s.to == Some(State::Open));
    let since = &i.said[again.map_or(0, |k| k + 1)..];
    let here = match i.state {
        State::Open => 0,
        State::Hand => 1,
        State::Review => 2,
        State::Fixed | State::Dropped => 3,
    };
    std::array::from_fn(|k| {
        let of = [State::Open, State::Hand, State::Review, if i.state == State::Dropped { State::Dropped } else { State::Fixed }][k];
        let (who, at) = match (k, again) {
            (0, None) => (by.to_string(), Some(i.at)),
            (0, Some(a)) => (person(&i.said[a].who), Some(i.said[a].at)),
            _ if k > here => (String::new(), None),
            _ => since.iter().rev().find(|s| s.to == Some(of)).map_or((String::new(), None), |s| (person(&s.who), Some(s.at))),
        };
        let name = match (k, again) {
            (0, None) => "Opened",
            (0, Some(_)) => "Opened again",
            (2, _) => "Yours to check",
            _ => of.words(),
        };
        // (One closed is done; opened, and nobody on it yet, is too.)
        let step = if at.is_none() { At::Ahead } else if k == here && (1..3).contains(&k) { At::Now } else { At::Done };
        Step { name, who, when: at.map_or(String::new(), &when), at: step }
    })
}
