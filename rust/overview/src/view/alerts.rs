//! The notices to the owner, over every page until they put each away (the owner, 2026-12-24: "it needs to catch my attention no matter which tab I'm on").
use super::{Read, called};
use crate::clock::{Clock, ago};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Alert {
    pub id: String,
    pub title: String,
    pub text: String,
    /// Whose it is, since when, until when.
    pub under: String,
    /// What its button opens; none, empty.
    pub open: String,
    /// The time it mattered is over.
    pub late: bool,
}

/// Those not put away: the ones that still hold first, the newest first.
pub fn alerts(r: &Read, clock: Clock, now: i64) -> Vec<Alert> {
    let mut all: Vec<_> = r.told.alerts.iter().filter(|a| !r.told.away.contains(&a.id)).collect();
    let late = |a: &crate::read::told::Alert| a.until.is_some_and(|u| u <= now);
    all.sort_by_key(|a| (late(a), -a.at));
    all.into_iter()
        .map(|a| {
            let until = a.until.map_or(String::new(), |u| format!(", {} {}", if late(a) { "too late since" } else { "until" }, clock.when(u, now)));
            Alert { id: a.id.clone(), title: a.title.clone(), text: a.text.clone(), under: format!("{}, {}{until}", called(r, &a.who), ago(now - a.at)), open: a.open.clone(), late: late(a) }
        })
        .collect()
}
/// Whether one came that was not there before and still holds.
pub fn came(before: &[Alert], after: &[Alert]) -> bool {
    after.iter().any(|a| !a.late && before.iter().all(|b| b.id != a.id))
}

impl super::View {
    /// The window's own title, read on the taskbar: the notice that holds first, else how many things wait for the owner.
    pub fn title(&self) -> String {
        let waits = match (self.alerts.iter().find(|a| !a.late), self.waits.len()) {
            (Some(a), _) => format!("{}, ", a.title),
            (None, 0) => String::new(),
            (None, 1) => "1 waits for you, ".into(),
            (None, n) => format!("{n} wait for you, "),
        };
        format!("{waits}Stargate Galaxy Overview")
    }
}
