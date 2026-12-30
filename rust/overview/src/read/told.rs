//! What must be told, since nothing keeps it: a question or a thing to try, a figure measured. What was brought from the
//! two dashboards of before (`plan.json`, once: the first plan, finished, among it), then a line for each thing told since
//! (`told.jsonl`, written by scripts/tell.mjs). Kept beside the repository, never in it.
use std::path::Path;

use serde_json::Value;

use super::record::At;
use super::{lines, mark, text, texts, whole};

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub id: String,
    pub name: String,
    pub at: At,
    /// What is in hand of it, in plain words, and when that was said.
    pub note: String,
    pub since: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Phase {
    pub n: i64,
    /// What it is called by, where its number is not it ("9a").
    pub label: String,
    pub name: String,
    pub plain: String,
    /// The hours guessed, from and to: none where nobody guessed.
    pub hours: Option<(i64, i64)>,
    pub took: Option<f64>,
    pub brings: Vec<String>,
    pub results: Vec<String>,
    pub left: Vec<String>,
    pub steps: Vec<Step>,
    /// What ends it, where that is written.
    pub ends: String,
    /// Said done as a whole: a phase of before whose steps moved on, or one its plan's page says done.
    pub closed: bool,
    /// Said in hand as a whole.
    pub hand: bool,
    /// Told so by a branch not merged yet.
    pub early: bool,
    pub began: Option<i64>,
    pub ended: Option<i64>,
    /// It counts no more.
    pub gone: Option<Gone>,
    /// A category of plans: what its steps weigh.
    pub sum: Option<Sum>,
}
/// Why a phase counts no more: another plan has it, or it was given up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone {
    Moved,
    Dropped,
}
/// The steps of several plans weighed by their hours: those done, all of them; how many of those left nobody guessed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sum {
    pub done: f32,
    pub all: f32,
    pub none: usize,
}
/// What the index has a plan under: one of its categories, those finished before they were made, or nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Under {
    Category(i64),
    Before,
    #[default]
    Nothing,
}
impl Phase {
    pub fn at(&self) -> At {
        if self.closed || (!self.steps.is_empty() && self.steps.iter().all(|s| s.at == At::Done)) {
            At::Done
        } else if self.hand || self.steps.iter().any(|s| s.at == At::Now || (s.at == At::Done && self.sum.is_none())) {
            At::Now
        } else {
            At::Ahead
        }
    }
    /// How far along, 0 to 1, by its steps.
    pub fn part(&self) -> f32 {
        if self.at() == At::Done {
            return 1.0;
        }
        if let Some(sum) = self.sum {
            return if sum.all > 0.0 { sum.done / sum.all } else { 0.0 };
        }
        self.steps.iter().filter(|s| s.at == At::Done).count() as f32 / self.steps.len().max(1) as f32
    }
}
/// A plan: told, or read of its pages (`plans`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub name: String,
    /// What it is about, and how it stands beyond what its phases tell.
    pub line: String,
    pub said: String,
    pub under: Under,
    pub phases: Vec<Phase>,
    /// Its phases that count no more.
    pub gone: Vec<Phase>,
    /// A new one, on a branch not merged yet.
    pub early: bool,
}
impl Plan {
    /// How far along the whole, by its phases' steps, each phase weighing the hours guessed for it.
    pub fn part(&self) -> f32 {
        let weigh = |p: &Phase| p.sum.map(|s| s.all).or(p.hours.map(|(lo, hi)| (lo + hi) as f32 / 2.0)).unwrap_or(1.0);
        let sum = |of: &dyn Fn(&Phase) -> f32| self.phases.iter().map(|p| f64::from(of(p))).sum::<f64>();
        let all = sum(&weigh);
        if all > 0.0 { (sum(&|p| weigh(p) * p.part()) / all) as f32 } else { 0.0 }
    }
    /// The chevrons of its gate that are locked, one for each ninth of it that is done, by that same share, never the rounded one (the owner, 2026-12-24:
    /// "chevrons should light up base on percentage of total completion divided by 9"); the ninth once all of it is.
    pub fn locked(&self) -> usize {
        ninths(self.part())
    }
}
fn ninths(part: f32) -> usize {
    // (What so many hours added up are off by is a hundredth of this: a ninth reached counts as reached.)
    (9.0 * part + 1e-4) as usize
}
/// A part of a whole as it is written, percent: never 100 while something is left, as the gate's ninth chevron is dark until then.
pub fn percent(part: f32) -> u32 {
    if ninths(part) >= 9 { 100 } else { ((100.0 * part).round() as u32).min(99) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub at: i64,
    pub who: String,
    pub text: String,
}
/// A question, or a thing to try: `id` settles it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wait {
    pub id: String,
    pub at: i64,
    pub who: String,
    pub text: String,
    pub to_try: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figure {
    pub name: String,
    pub is: f64,
    pub was: Option<f64>,
    pub unit: String,
    pub note: String,
    pub at: i64,
}
/// A week's limit of the plan: percent used when it was told, when it starts again; of one model alone, or of all (no name).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limit {
    pub at: i64,
    pub of: String,
    pub used: f64,
    pub resets: i64,
}
/// What the owner is to act on soon, or asked to be told: shown over every page until they put it away.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Alert {
    pub id: String,
    /// When it was first told, and last.
    pub at: i64,
    pub last: i64,
    pub who: String,
    pub title: String,
    pub text: String,
    /// A page of the web or a folder; none, empty.
    pub open: String,
    pub until: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub alerts: Vec<Alert>,
    /// The first plan, as it was brought.
    pub plans: Vec<Plan>,
    /// What the sessions wrote on their board, the newest first.
    pub log: Vec<Line>,
    pub waits: Vec<Wait>,
    pub figures: Vec<Figure>,
    /// How much of the Claude plan was used, as the Claude app told a session: the last told of each limit; the owner's goal for it, percent.
    pub limits: Vec<Limit>,
    /// Every time the limit of all models was told, the oldest first: what a percent costs is measured between them.
    pub readings: Vec<Limit>,
    pub goal: Option<i64>,
    /// What the owner has put away here.
    pub away: Vec<String>,
    /// The plan the owner pinned to the first page, by its name.
    pub pinned: Option<String>,
    /// The sessions in the order the owner has them go on where the plan has not enough for all, by their names in the Claude app.
    pub order: Vec<String>,
}

fn at(state: &str) -> At {
    match state {
        "done" => At::Done,
        "now" | "active" => At::Now,
        _ => At::Ahead,
    }
}
fn list<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key).and_then(Value::as_array).into_iter().flatten()
}
fn line(v: &Value, key: &str) -> Line {
    Line { at: whole(v, "at").unwrap_or(0), who: text(v, "who"), text: text(v, key) }
}
fn number(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}
fn phase(v: &Value) -> Phase {
    let step = |s: &Value| Step { id: text(s, "id"), name: text(s, "name"), at: at(&text(s, "state")), note: text(s, "note"), since: whole(s, "at") };
    Phase {
        n: whole(v, "n").unwrap_or(0),
        label: text(v, "label"),
        name: text(v, "name"),
        plain: text(v, "plain"),
        hours: whole(v, "lo").zip(whole(v, "hi")),
        took: number(v, "took"),
        brings: texts(v, "brings"),
        results: texts(v, "results"),
        left: texts(v, "left"),
        steps: list(v, "steps").map(step).collect(),
        closed: super::yes(v, "closed"),
        began: whole(v, "began"),
        ended: whole(v, "ended"),
        ..Phase::default()
    }
}
fn figure(v: &Value, name: String) -> Figure {
    Figure { name, is: number(v, "is").unwrap_or(0.0), was: number(v, "was"), unit: text(v, "unit"), note: text(v, "note"), at: whole(v, "at").unwrap_or(0) }
}

/// The sum of every plan left (`view/plans.rs`): it was told step by step until 2026-12-23, and those lines are read past.
pub const WHOLE: &str = "Finishing the game";

/// What was brought, then each thing told since.
pub fn told(plan: &Value, since: &[Value]) -> Told {
    let mut out = Told {
        plans: list(plan, "dials").filter(|d| text(d, "name") != WHOLE).map(|d| Plan { name: text(d, "name"), line: text(d, "line"), phases: list(d, "phases").map(phase).collect(), ..Plan::default() }).collect(),
        log: list(plan, "log").map(|n| line(n, "text")).collect(),
        waits: list(plan, "waits").map(|w| wait(w, "text", !super::yes(w, "ask"))).collect(),
        figures: list(plan, "figures").map(|f| figure(f, text(f, "name"))).collect(),
        ..Told::default()
    };
    for v in since {
        out.take(v);
    }
    out.log.sort_by_key(|n| -n.at);
    out.waits.sort_by_key(|n| -n.at);
    out
}
fn wait(v: &Value, key: &str, to_try: bool) -> Wait {
    Wait { id: text(v, "id"), at: whole(v, "at").unwrap_or(0), who: text(v, "who"), text: text(v, key), to_try }
}

impl Told {
    fn take(&mut self, v: &Value) {
        let has = |k: &str| v.get(k).is_some();
        if has("ask") || has("try") {
            let to_try = has("try");
            self.waits.push(wait(v, if to_try { "try" } else { "ask" }, to_try));
        } else if has("settled") {
            let id = text(v, "settled");
            self.waits.retain(|w| w.id != id);
            self.alerts.retain(|a| a.id != id);
        } else if has("alert") {
            self.alert(v);
        } else if has("figure") {
            self.measured(figure(v, text(v, "figure")));
        } else if let (Some(used), Some(resets)) = (v.get("plan").and_then(Value::as_f64), whole(v, "resets")) {
            let one = Limit { at: whole(v, "at").unwrap_or(0), of: text(v, "of"), used, resets };
            if one.of.is_empty() {
                self.readings.push(one.clone());
            }
            self.limits.retain(|l| l.of != one.of);
            self.limits.push(one);
        }
    }

    /// The same words of the same session, within an hour of the last or while they still held, are the one notice, put away or not.
    fn alert(&mut self, v: &Value) {
        let at = whole(v, "at").unwrap_or(0);
        let one = Alert { id: text(v, "id"), at, last: at, who: text(v, "who"), title: text(v, "alert"), text: text(v, "text"), open: text(v, "open"), until: whole(v, "until") };
        let same = |a: &&mut Alert| a.who == one.who && a.title == one.title && at < a.until.unwrap_or(0).max(a.last + crate::clock::HOUR);
        match self.alerts.iter_mut().rev().find(same) {
            Some(old) => *old = Alert { id: old.id.clone(), at: old.at, ..one },
            None => self.alerts.push(one),
        }
    }

    /// The same thing measured again takes the place of its last figure, which it is set beside.
    fn measured(&mut self, mut f: Figure) {
        match self.figures.iter_mut().find(|o| o.name == f.name && o.unit == f.unit) {
            Some(old) => {
                f.was = f.was.or(Some(old.is));
                *old = f;
            }
            None => self.figures.push(f),
        }
    }
}

/// What was read of it, kept from one look to the next.
#[derive(Default)]
pub struct Reading {
    marks: [Option<(i64, u64)>; 6],
    told: Told,
}
impl Reading {
    pub fn read(&mut self, dir: &Path) -> &Told {
        let files = ["plan.json", "told.jsonl", "away.json", "pinned.json", "goal.json", "order.json"].map(|f| dir.join(f));
        let marks = [0, 1, 2, 3, 4, 5].map(|k| mark(&files[k]));
        if marks != self.marks {
            self.marks = marks;
            let whole = |f: &Path| std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
            self.told = told(&whole(&files[0]), &lines(&files[1]));
            self.told.away = away(&whole(&files[2]));
            self.told.goal = whole(&files[4]).as_i64();
            self.told.order = away(&whole(&files[5]));
            self.told.pinned = whole(&files[3]).as_str().map(String::from);
        }
        &self.told
    }
}
/// A file that is a list of names.
fn away(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect()
}
/// The one plan pinned to the first page, in the place of any before it; none, it is let go.
pub fn pin(dir: &Path, plan: Option<&str>) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("pinned.json"), Value::from(plan).to_string())
}
/// The sessions in the owner's order, the first to go on first.
pub fn rank(dir: &Path, ids: &[String]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("order.json"), Value::from(ids).to_string())
}
/// How much of the plan the owner means to have used when it starts again, percent.
pub fn aim(dir: &Path, goal: i64) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("goal.json"), goal.to_string())
}
/// What the owner puts away here is kept, so it does not come back; many at once, a line each.
pub fn put_away(dir: &Path, id: &str) -> std::io::Result<()> {
    let file = dir.join("away.json");
    // (One that is there and cannot be read is left as it is: what was put away before would come back.)
    let mut all = match std::fs::read_to_string(&file) {
        Ok(t) => away(&serde_json::from_str(&t)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e),
    };
    for one in id.lines() {
        if !all.iter().any(|a| a == one) {
            all.push(one.to_string());
        }
    }
    std::fs::create_dir_all(dir)?;
    let new = file.with_extension("new");
    std::fs::write(&new, Value::from(all).to_string())?;
    std::fs::rename(new, file)
}
