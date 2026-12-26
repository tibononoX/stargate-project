//! What the overview shows of what was read, and that it is drawn only when it changed.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{Color32, Pos2, RawInput, Rect, vec2};
use overview::clock::{Clock, HOUR, MINUTE};
use overview::pages::{self, PAGES, Page, Shown, jobs};
use overview::paint::{Kept, Painter, Sheet, cut_corners, glass, rgb};
use overview::read::docs::{Bug, Mend};
use overview::read::git::{Branch, Commit, Trunk};
use overview::read::issues::{Issue, Said, State};
use overview::read::machine::{Disk, Machine, Open};
use overview::read::plans::Hand;
use overview::read::paces::Times;
use overview::read::record::{Ask, At, Followed, Step};
use overview::read::runs::{Point, Run};
use overview::read::sessions::{Session, slug};
use overview::read::told::{Phase, Plan, Told, Wait};
use overview::read::turns::{Done, Load, Note, Past, Ticket, Turns};
use overview::view::runs::Span;
use overview::view::{Doing, Job, Kind, Names, Read, Row, Stand, Stem, View, view};
use serde_json::json;

#[path = "shown/came.rs"]
mod came;
#[path = "shown/figures.rs"]
mod figures;
#[path = "shown/gate.rs"]
mod gate;
#[path = "shown/issues.rs"]
mod issues;
#[path = "shown/modes.rs"]
mod modes;
#[path = "shown/pages.rs"]
mod pages_of;
#[path = "shown/spending.rs"]
mod spending;
#[path = "shown/sessions.rs"]
mod sessions;

const NOW: i64 = 1_800_000_000_000 + 30_000;

fn session(id: &str, title: &str, last: i64, record: Followed) -> Session {
    Session { id: id.into(), title: title.into(), short: slug(title), called: String::new(), trees: vec![format!("x:/repo/.claude/worktrees/{id}")], last, record, report: format!("{title} said so.") }
}
fn record(list: Vec<Step>, ask: Option<Ask>, stopped: bool) -> Followed {
    let mut f = Followed::default();
    (f.list, f.ask, f.stopped) = (list, ask, stopped);
    f
}
fn steps(at: &[At]) -> Vec<Step> {
    at.iter().enumerate().map(|(k, at)| Step { text: format!("step {k}"), at: *at }).collect()
}
fn ask(at: i64, blocked: bool) -> Option<Ask> {
    Some(Ask { at, text: "Which?".into(), answers: vec!["This".into()], blocked })
}

fn own(id: &str, hours: i64) -> Commit {
    Commit { id: id.into(), at: NOW - hours * HOUR, text: format!("Commit {id}"), ..Commit::default() }
}
fn phase(n: i64, at: &[At]) -> Phase {
    let step = |at: &At| overview::read::told::Step { id: String::new(), name: "a step".into(), at: *at, note: String::new(), since: None };
    Phase { n, name: format!("Phase {n}"), steps: at.iter().map(step).collect(), hours: Some((2, 4)), ..Phase::default() }
}

fn hand(plan: &str, phase: &str, who: &str) -> Hand {
    Hand { plan: plan.into(), phase: phase.into(), who: who.into() }
}

struct All {
    tokens: overview::read::tokens::Tokens,
    turns: Turns,
    sessions: Vec<Session>,
    trunk: Trunk,
    told: Told,
    machine: Machine,
    issues: Vec<Issue>,
    pictured: Vec<overview::read::pictured::Sent>,
    bugs: Vec<Bug>,
    runs: Vec<Arc<Run>>,
    written: BTreeMap<PathBuf, Vec<String>>,
}
impl All {
    fn made() -> All {
        let sessions = vec![
            session("a", "Sea waves", NOW - 1000, record(steps(&[At::Done, At::Now, At::Ahead]), None, false)),
            session("b", "Plants", NOW - HOUR, record(Vec::new(), ask(NOW - HOUR, false), true)),
            session("c", "Load time", NOW - 2 * MINUTE, record(Vec::new(), ask(NOW - 2 * HOUR, true), true)),
            session("d", "Old moons", NOW - 3 * HOUR, record(steps(&[At::Done, At::Ahead]), None, true)),
            session("e", "All done", NOW - 3 * HOUR, record(steps(&[At::Done]), None, true)),
        ];
        let running = Ticket { id: "1".into(), who: "sea-waves".into(), what: "cargo test -p world".into(), started: Some(NOW - 3 * MINUTE), ..Ticket::default() };
        let told = Told {
            plans: vec![Plan { name: "Now".into(), phases: vec![phase(1, &[At::Done]), phase(2, &[At::Now, At::Ahead]), phase(3, &[])], ..Plan::default() }],
            waits: vec![Wait { id: "t1".into(), at: NOW - 5, who: "sea-waves".into(), text: "Try the sea".into(), to_try: true }],
            ..Told::default()
        };
        let machine = Machine {
            disks: vec![Disk { name: 'C', free: 12, whole: 500 }],
            open: vec![Open { name: "The game".into(), path: "x:/repo/.claude/worktrees/b/rust/target/live/desk.exe".into() }],
            low: Vec::new(),
        };
        let commit = Commit {
            id: "abc".into(),
            at: NOW - HOUR,
            merged: Some("claude/a".into()),
            text: "Merge claude/a (def), into rust-conversion: the waves break (on the shore)".into(),
            brought: vec![own("abf", 3)],
            ..Commit::default()
        };
        let branches = vec![
            Branch {
                name: "claude/b".into(),
                id: "cb2".into(),
                at: NOW - HOUR,
                tree: "x:/repo/.claude/worktrees/b".into(),
                own: vec![own("cb2", 1), own("cb1", 2)],
                behind: 3,
                met: Some(0),
                ..Branch::default()
            },
            Branch { name: "claude/a".into(), id: "abf".into(), at: NOW - 3 * HOUR, tree: "x:/repo/.claude/worktrees/a".into(), met: Some(0), ..Branch::default() },
        ];
        All {
            turns: Turns { running: vec![running], ..Turns::default() },
            sessions,
            tokens: overview::read::tokens::Tokens::default(),
            trunk: Trunk {
                commits: vec![commit],
                branches,
                hands: vec![hand("Now", "Phase 1", "Plants"), hand("Now", "Phase 3", "Sea waves"), hand("Now", "Phase 2", "Sea waves"), hand("Now", "Phase 3", "Old moons")],
                ..Trunk::default()
            },
            told,
            machine,
            issues: Vec::new(),
            pictured: Vec::new(),
            bugs: Vec::new(),
            runs: Vec::new(),
            written: BTreeMap::from([("x:/repo/.claude/worktrees/a".into(), vec!["rust/sea.rs".to_string()])]),
        }
    }
    fn view(&self, now: i64) -> View {
        view(&self.read(Some(Span::Week)), Clock::default(), now)
    }
    fn read(&self, span: Option<Span>) -> Read<'_> {
        Read {
            turns: &self.turns,
            sessions: &self.sessions,
            trunk: &self.trunk,
            written: &self.written,
            issues: &self.issues,
            logs: &[],
            runs: &self.runs,
            span,
            over: Some(Span::Today),
            tokens: &self.tokens,
            pictured: &self.pictured,
            spent: Some(Span::Today),
            bugs: &self.bugs,
            later: &[],
            budgets: &[],
            told: &self.told,
            machine: &self.machine,
            names: Names::default(),
        }
    }
}

#[test]
fn what_stops_a_session_waits_first_then_questions_then_things_to_try_then_the_stopped() {
    let mut all = All::made();
    let v = all.view(NOW);
    assert_eq!(
        v.waits.iter().map(|w| (w.kind, w.who.as_str())).collect::<Vec<_>>(),
        [(Kind::Blocked, "Load time"), (Kind::Question, "Plants"), (Kind::Try, "Sea waves"), (Kind::Stopped, "Old moons")]
    );
    assert_eq!(v.waits.iter().map(|w| w.session.as_deref()).collect::<Vec<_>>(), ["c", "b", "a", "d"].map(Some), "each opens its own");
    all.told.away = vec!["t1".into(), v.waits[3].id.clone()];
    assert_eq!(all.view(NOW).waits.len(), 2, "what the owner put away stays away");
    all.sessions[3].record.listed = 5;
    assert_eq!(all.view(NOW).waits.len(), 3, "stopped again since, it is told again");
}

#[test]
fn a_session_is_at_work_in_line_or_quiet_by_what_it_does() {
    let all = All::made();
    let v = all.view(NOW);
    assert_eq!(v.cards.iter().map(|c| (c.title.as_str(), c.doing, c.done, c.of)).collect::<Vec<_>>(), [("Sea waves", Doing::Turn, 1, 3)]);
    assert_eq!(v.sessions.len(), 5);
    assert_eq!((v.slots[0].who.as_str(), v.slots[0].doing.as_str(), v.slots[0].since, v.free), ("Sea waves", "Tests of the land", all.turns.running[0].started.unwrap_or(0), 1));
    assert_eq!((v.open[0].text.as_str(), v.tree.knots[0].row.text.as_str(), v.tree.knots[0].row.who.as_str()), ("Plants", "The waves break (on the shore)", "Sea waves"));
}

/// A session is the one that calls itself so, wherever it asks from: not the one whose folder it once asked from.
#[test]
fn a_turn_is_told_of_the_session_that_calls_itself_so() {
    let mut all = All::made();
    let asked = |who: &str, tree: &str| Ticket { id: who.into(), who: who.into(), root: format!("x:/repo/.claude/worktrees/{tree}"), started: Some(NOW), ..Ticket::default() };
    all.turns.running = vec![asked("speed", "a"), asked("before", "a"), asked("a", "a"), asked("moons", "d")];
    all.sessions[0].called = "sea".into();
    all.sessions[2].called = "speed".into();
    let v = all.view(NOW);
    assert_eq!(v.slots.iter().map(|s| s.who.as_str()).collect::<Vec<_>>(), ["Load time", "Before", "A", "Old moons"], "by its name; one gone, by its own words, though its folder is another's now; one with no name yet, by its folder");
    assert_eq!(v.people.iter().find(|p| p.title == "Load time").map(|p| p.short.as_str()), Some("speed"), "the name its notes are read by");
}

/// What a timing in line means for the others, in words.
#[test]
fn a_timing_that_waits_says_whether_others_still_start() {
    let mut all = All::made();
    all.turns.next = vec![Ticket { id: "2".into(), who: "plants".into(), timing: true, asked: NOW - MINUTE, ..Ticket::default() }];
    let said = |all: &All| all.view(NOW).gather.unwrap_or_default();
    let v = all.view(NOW);
    assert!(v.next[0].timing && v.next[0].since == Some(NOW - MINUTE), "marked as one, its wait counted as it is drawn");
    assert_eq!(said(&all), "The timing is next: until it is done, only what should be over before it can start does.");
    assert_eq!(v.next[0].starts, None, "how long the one that runs takes is not known");
    let ran = Ticket { started: Some(NOW - 5 * MINUTE), ..all.turns.running[0].clone() };
    all.turns.done = vec![Done { ticket: ran, ended: NOW - MINUTE, good: true, load: None }];
    assert_eq!(all.view(NOW).next[0].starts, Some(NOW + MINUTE), "as that one should end: three of its four minutes gone");
    all.turns.done.clear();
    all.turns.gather = Some(NOW + 14 * MINUTE);
    assert!(said(&all).starts_with("Others go on starting as a turn frees, until "), "{}", said(&all));
    all.turns.next[0].copies = vec!["sea-waves".into()];
    assert_eq!(said(&all), "The timing waits for an open copy to be closed: Sea waves. Others go on.");
    all.turns.next[0].copies.clear();
    all.turns.running[0].timing = true;
    assert_eq!(said(&all), "", "one runs already: nothing starts as a turn frees");
    all.turns.gather = None;
    assert_eq!(said(&all), "");
}

/// What the computer did while a turn ran is under the mouse; the time there was room for one more is with the day's.
#[test]
fn a_finished_turn_says_what_the_computer_did_meanwhile() {
    let mut all = All::made();
    let ticket = Ticket { what: "cargo test".into(), asked: NOW - 5 * MINUTE, started: Some(NOW - 5 * MINUTE), ..Ticket::default() };
    let load = Load { cpu: 52, high: 80, free: 21, card: Some(9), room: 125, alone: None };
    all.turns.done = vec![Done { ticket: ticket.clone(), ended: NOW - 1000, good: true, load: Some(load) }, Done { ticket, ended: NOW, good: true, load: None }];
    all.turns.past = Arc::new(all.turns.done.iter().map(Done::past).collect());
    let v = all.view(NOW);
    assert_eq!(v.done[0].whole, "Tests");
    // (What it is for, whole; never the command, a script's path.)
    all.turns.next = vec![Ticket { what: "bash C:/x/go.sh".into(), purpose: "The bushes up close, from one start".into(), kind: "pictures".into(), ..Ticket::default() }];
    assert_eq!(all.view(NOW).next[0].whole, "The bushes up close, from one start\n\nIt runs the game to take pictures.");
    assert!(v.done[1].whole.ends_with("its processor at 52 %, 80 at its height, its graphics card at 9 %, 21 GB of memory free at least."), "{}", v.done[1].whole);
    assert!(v.today.ends_with(", 2 min to spare"), "{}", v.today);
}

fn turn(who: &str, asked: i64, started: i64, ended: i64) -> Past {
    let at = |minutes: i64| NOW - 30_000 - minutes * MINUTE;
    Past { who: who.into(), kind: "tests".into(), asked: at(asked), started: at(started), ended: at(ended), good: true, ..Past::default() }
}

/// Paused by the owner's button: kept beside the turns for the script to read, said wherever a turn is told, with no guess of a start; undone the same way.
#[test]
fn the_turns_are_paused_and_started_again() {
    let dir = std::env::temp_dir().join(format!("overview-pause-{}", std::process::id()));
    let read = || overview::read::turns::Reading::default().read(&dir, NOW);
    assert_eq!(read().paused, None);
    overview::read::turns::pause(&dir, true, NOW).expect("written");
    // (A game whose asker is long gone: it has its place while its window is open, which the script looks at.)
    std::fs::write(dir.join("9.ticket"), r#"{"id":"9","who":"owner","timing":true,"play":true,"kept":[1],"asked":1,"started":2}"#).expect("written");
    let late = overview::read::turns::Reading::default().read(&dir, NOW + 100 * 365 * 24 * 60 * MINUTE);
    assert_eq!((late.paused, late.running.len()), (Some(NOW), 1));
    let mut all = All::made();
    all.turns.next = vec![Ticket { id: "2".into(), who: "plants".into(), asked: NOW - MINUTE, ..Ticket::default() }];
    assert_eq!((all.view(NOW).paused, all.view(NOW).idle), (false, "Free: the next heavy job starts at once"));
    all.turns.paused = Some(NOW);
    let v = all.view(NOW);
    assert_eq!((v.paused, v.idle, v.next[0].starts), (true, "Paused: nothing starts here", None));
    assert_eq!(v.gather.as_deref(), Some("Paused: what runs ends, then nothing starts until you press Start."));
    overview::read::turns::pause(&dir, false, NOW).expect("taken away");
    assert_eq!(read().paused, None);
    // The game's hidden runs, seen or not, the same way: a file of its own, there while they are.
    for on in [true, false] {
        overview::read::turns::show(&dir, on, NOW).expect("put");
        assert_eq!((read().shown, read().heard, dir.join("show.json").exists()), (on, false, on));
    }
    for on in [true, false] {
        overview::read::turns::hear(&dir, on, NOW).expect("put");
        assert_eq!((read().shown, read().heard, dir.join("sound.json").exists()), (false, on, on));
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// The owner's own game: theirs by name, before all, with no guess of how long they play; its hours are no job's.
#[test]
fn the_owner_s_own_game_is_told_as_theirs() {
    let mut all = All::made();
    let play = |started| Ticket { id: "9".into(), who: "owner".into(), purpose: "The game, rust-conversion".into(), timing: true, play: true, kept: true, asked: NOW - MINUTE, started, ..Ticket::default() };
    all.turns.next = vec![play(None)];
    let v = all.view(NOW);
    assert_eq!((v.next[0].who.as_str(), v.next[0].play), ("You", true));
    assert!(v.gather.is_some_and(|g| g.starts_with("Your game opens once what runs is done")));
    all.turns.next.clear();
    all.turns.running = vec![play(Some(NOW))];
    all.turns.past = Arc::new(vec![Past { play: true, timing: true, kind: String::new(), ..turn("owner", 60, 60, 1) }, turn("plants", 9, 9, 7)]);
    let v = all.view(NOW);
    assert_eq!((v.slots[0].who.as_str(), v.slots[0].play, v.slots[0].kept, v.slots[0].usual, v.free), ("You", true, false, None, 0));
    let b = v.past.expect("asked for");
    assert_eq!((b.tiles[0].figure.as_str(), b.kinds[0].name.as_str(), b.sessions[0].name.as_str()), ("1", "Your game", "You"));
    assert!(b.longest.iter().all(|r| r.who != "You"));
}

/// Of an hour: one alone for 20 minutes, then a timing for 20, then nothing; what each waited stands where it was waited, and what was not read is not told.
#[test]
fn the_turns_looked_back_on_add_up() {
    let mut all = All::made();
    all.turns.running.clear();
    let load = Load { cpu: 60, room: 120, ..Load::default() };
    let timing = Past { timing: true, kind: String::new(), good: false, ..turn("plants", 50, 40, 20) };
    all.turns.past = Arc::new(vec![Past { load: Some(load), ..turn("sea-waves", 60, 60, 40) }, timing]);
    all.turns.caught = Arc::new(vec![(NOW - 10 * MINUTE, "plants".into()), (NOW - 9 * MINUTE, "gone".into()), (NOW - 900 * MINUTE, "plants".into())]);
    let b = all.view(NOW).past.expect("asked for");
    let figures: Vec<_> = b.tiles.iter().map(|t| (t.figure.as_str(), t.under.as_str())).collect();
    assert_eq!(figures[0], ("2", "1 failed"));
    assert_eq!(figures[4], ("20 min", "0 within a minute, 2 caught in line"));
    assert_eq!(b.sessions.iter().map(|s| s.caught).collect::<Vec<_>>(), [1, 0]);
    assert_eq!(figures[1], ("10 min", "1 in 10 over 10 min"));
    // (A third of the hour by one of the two, a third by both.)
    assert_eq!(figures[3], ("1.0", "of 3, the processor at 60 %"));
    let taken: Vec<i64> = b.stretches.iter().map(|s| (s.taken * 100.0).round() as i64).collect();
    assert_eq!(taken, [50, 50, 50, 50, 100, 100, 100, 100, 0, 0, 0, 0], "five minutes each");
    // (Where it began, what it had waited.)
    assert_eq!(b.stretches.iter().filter_map(|s| s.waited).map(|w| w / MINUTE).collect::<Vec<_>>(), [0, 10]);
    assert_eq!(b.failed.iter().chain(&b.longest).map(|r| (r.who.as_str(), r.end.as_str())).collect::<Vec<_>>(), [("Plants", "20 min"), ("Plants", "20 min"), ("Sea waves", "20 min")]);
    assert_eq!((b.stretches[0].processor, b.stretches[5].processor), (Some(0.6), None));
    assert_eq!(b.sessions.iter().map(|s| (s.name.as_str(), s.turns, s.failed)).collect::<Vec<_>>(), [("Plants", 1, 1), ("Sea waves", 1, 0)]);
    assert_eq!(b.sessions.iter().map(|s| (s.ran, s.lost)).collect::<Vec<_>>(), [(20 * MINUTE, 20 * MINUTE), (20 * MINUTE, 0)], "what failed ran as long as it did");
    assert_eq!(b.kinds.iter().map(|k| (k.name.as_str(), k.usual)).collect::<Vec<_>>(), [("Timings", None), ("Tests and checks", Some(20 * MINUTE))]);
    all.turns.past = Arc::default();
    assert!(all.view(NOW).past.is_some_and(|b| b.tiles.is_empty() && b.stretches.is_empty()));
}

/// The wheel takes the whole page down, wherever the mouse is on it, the list of those done too; opened again, it is at its top.
#[test]
fn the_turns_page_goes_down_as_one() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut all = All::made();
    all.turns.done = (0..40).map(|k| Done { ticket: Ticket { who: "plants".into(), what: "cargo test".into(), asked: NOW - HOUR, started: Some(NOW - HOUR), ..Ticket::default() }, ended: NOW - k, good: true, load: None }).collect();
    all.turns.past = Arc::new((1..40).map(|k| turn("plants", k + 2, k + 1, k)).collect());
    let (v, mut time) = (all.view(NOW), 0.0);
    let mut look = |shown: &mut Shown, events: Vec<egui::Event>| {
        time += 0.1;
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1900.0, 1000.0))), time: Some(time), events, ..RawInput::default() };
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
    };
    for x in [300.0, 1400.0] {
        let mut shown = Shown { page: Page::Turns, down: Some(0.0), ..Shown::default() };
        look(&mut shown, vec![egui::Event::PointerMoved(Pos2::new(x, 800.0))]);
        assert!(shown.at < 0.1);
        for _ in 0..8 {
            look(&mut shown, vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -200.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::NONE }]);
        }
        assert!(shown.at > 20.0, "from {x}: {}", shown.at);
        // (The wheel glides on for a few pictures: it comes to rest first.)
        shown.page = Page::Plans;
        (0..10).for_each(|_| look(&mut shown, Vec::new()));
        shown.page = Page::Turns;
        look(&mut shown, Vec::new());
        assert!(shown.at < 0.1, "at its top: {}", shown.at);
    }
}

/// The window is drawn again only for a view that differs: time alone must not make one, but by the minute.
#[test]
fn nothing_changes_within_a_minute_when_nothing_was_done() {
    let all = All::made();
    assert_eq!(all.view(NOW), all.view(NOW + 20_000));
    assert_ne!(all.view(NOW), all.view(NOW + 2 * MINUTE));
}

/// A branch waits to be merged once its session has handed over its last commit, by its name in a note; a turn asked from its folder is its own.
#[test]
fn a_branch_stands_by_what_was_committed_handed_over_and_merged() {
    let mut all = All::made();
    let stands = |all: &All| all.view(NOW).tree.stems.iter().map(|s| (s.title.clone(), s.stand, s.commits.len(), s.turn.clone())).collect::<Vec<_>>();
    let sea = ("Sea waves".to_string(), Stand::Written, 0, "Has a turn: Tests of the land".to_string());
    assert_eq!(stands(&all), [("Plants".to_string(), Stand::Committed, 2, String::new()), sea.clone()]);
    let mut say = |text: &str| all.turns.notes.push(Note { at: NOW - MINUTE, from: "plants".into(), text: text.into() });
    say("take cb1 later, not a name here: cb2x");
    all.trunk.branches[0].id = "cb2cb2cb".into();
    all.trunk.branches[0].own[0].id = "cb2cb2cb".into();
    all.trunk.branches[0].own[1].id = "cb1cb1cb".into();
    assert_eq!(all.view(NOW).tree.stems[0].stand, Stand::Committed, "a name too short is none");
    all.turns.notes.push(Note { at: NOW - MINUTE, from: "plants".into(), text: "The first piece, cb1cb1cb.".into() });
    assert_eq!(all.view(NOW).tree.stems[0].tag, "Committed, 1 of 2 handed over");
    all.turns.notes.push(Note { at: NOW - MINUTE, from: "plants".into(), text: "The plants are finished: cb2cb2c on claude/b".into() });
    let v = all.view(NOW);
    assert_eq!((v.tree.stems[0].stand, v.tree.stems[0].commits[1].end.as_str(), v.tree.counts[1].0), (Stand::Waits, "Handed over", 1));
    all.trunk.branches[0].merging = true;
    assert_eq!((stands(&all)[0].1, all.view(NOW).tree.trunk.tag.as_str()), (Stand::Merging, "Merging Plants"));
    // (Merged whole, its session at nothing: no more on its way; the work of the other still goes on.)
    (all.trunk.branches[0].merging, all.trunk.branches[0].own) = (false, Vec::new());
    let v = all.view(NOW);
    assert_eq!(stands(&all), vec![sea]);
    assert_eq!((v.tree.stems[0].files.len(), v.tree.knots[0].row.end.as_str()), (1, "1 commit"));
}

/// What came in is new once the owner last began to play before it, if it changes the game; a feature is by when its name came in; what is in hand is said.
#[test]
fn the_game_s_page_tells_what_is_new_since_it_was_played() {
    use overview::read::features::{Area, Feature};
    use overview::read::git::{Kind, TRUNK};
    use overview::read::runs::Run;
    let mut all = All::made();
    let feature = |name: &str, since: Option<i64>| Feature { name: name.into(), words: "Seen".into(), since };
    all.trunk.features = vec![Area { n: 1, name: "The land".into(), features: vec![feature("Seas", None), feature("Caves", Some(NOW - HOUR))], ..Area::default() }];
    all.trunk.commits[0].kind = Kind::Game;
    let v = all.view(NOW);
    assert_eq!((v.tree.played.as_str(), v.tree.counts[5].0, v.tree.knots[0].fresh), ("", 0, false), "never played: nothing is told as new");
    let mut play = |ago: i64, who: &str| all.runs.push(Arc::new(Run { who: who.into(), tree: TRUNK.into(), at: NOW - ago, last: NOW, ..Run::default() }));
    play(2 * HOUR, TRUNK);
    play(0, "plants");
    let v = all.view(NOW);
    assert_eq!((v.tree.counts[5].0, v.tree.areas[0].features.iter().map(|f| f.fresh).collect::<Vec<_>>()), (1, vec![false, true]), "a session's own copy is not the owner's");
    all.trunk.commits[0].kind = Kind::Tool;
    assert_eq!(all.view(NOW).tree.counts[5].0, 0);
}

#[test]
fn a_session_at_work_in_two_folders_is_one_on_the_way_in() {
    let of = |title: &str, stand: Stand, n: usize| Stem { title: title.into(), stand, commits: vec![Row::default(); n], ..Stem::default() };
    let t = overview::view::Tree { stems: vec![of("HUD", Stand::Written, 0), of("HUD", Stand::Written, 0), of("HUD", Stand::Waits, 2), of("Old", Stand::Left, 1)], ..Default::default() };
    assert_eq!(pages::game::places(&t).map(|p| p.1.len()), [1, 1, 1, 0]);
}

fn bug(short: &str, mend: Mend) -> Bug {
    Bug { mend, under: String::new(), short: short.into(), text: short.into(), seen: String::new() }
}

#[test]
fn a_ticket_to_review_waits_for_the_owner_and_stands_for_the_bug_it_was_made_from() {
    let mut all = All::made();
    let one =
        Issue { n: 4, title: "Holes".into(), state: State::Review, moved: "sea-waves".into(), by: "owner".into(), last: NOW - HOUR, bug: "Holes in it".into(), ..Issue::default() };
    all.bugs = vec![bug("Holes in it", Mend::ToConfirm), bug("Too dark", Mend::ToConfirm)];
    all.issues = vec![one];
    let v = all.view(NOW);
    assert_eq!(v.waits.iter().map(|w| (w.kind, w.ticket)).collect::<Vec<_>>()[2], (Kind::Review, Some(4)), "after the questions, before what is to try");
    assert_eq!((v.bugs.len(), v.tickets[0].by.as_str(), v.counts), (1, "You", overview::view::Counts { review: 1, confirm: 1, new: 1, ..Default::default() }), "a bug that has its ticket is counted once");
    let one = all.issues[0].clone();
    all.issues.extend((5..9).map(|n| Issue { n, bug: String::new(), ..one.clone() }));
    let many: Vec<_> = all.view(NOW).waits.into_iter().filter(|w| w.kind == Kind::Review).map(|w| w.text).collect();
    assert_eq!(many, ["Holes", "Holes", "3 more tickets to review"], "the last two each on its own, the others one line");
    all.issues.truncate(1);
    all.issues[0].moved = "owner".into();
    assert!(all.view(NOW).waits.iter().all(|w| w.ticket.is_none()), "what the owner moved there waits for nobody");
    assert_eq!(all.view(NOW).counts.new, 0);
    assert_eq!(v.people[0].short, "sea-waves");
}

#[test]
fn what_nobody_said_is_nobody_s() {
    let mut all = All::made();
    all.told.news = vec![overview::read::told::Line { at: NOW, who: String::new(), text: "Reefs".into() }];
    assert_eq!(all.view(NOW).news[0].who, "", "not the first session with no name of its own");
}

/// It is told why it could not be checked, whatever is said after; it is new until it is opened, and put away with the others of its line it stays so.
#[test]
fn a_ticket_given_to_the_owner_says_why_and_is_new_until_it_is_opened() {
    let mut all = All::made();
    let said = |at: i64, text: &str, to: Option<State>| Said { at, who: "sea-waves".into(), text: text.into(), to };
    let given = vec![said(NOW - HOUR, "No pad here to feel it with", Some(State::Review)), said(NOW - 5, "One more picture", None)];
    all.issues = vec![Issue { n: 4, title: "Holes".into(), state: State::Review, moved: "sea-waves".into(), last: NOW - 5, said: given, ..Issue::default() }];
    let v = all.view(NOW);
    let wait = v.waits.iter().find(|w| w.kind == Kind::Review).expect("it waits");
    assert_eq!((wait.more.as_str(), v.tickets[0].why.as_str(), v.counts.new), ("No pad here to feel it with", "No pad here to feel it with", 1));
    all.told.away = vec![v.tickets[0].new.clone().expect("new")];
    let opened = all.view(NOW);
    assert_eq!((opened.counts.new, opened.counts.review, opened.waits.len()), (0, 1, v.waits.len()), "opened, it still waits");
    all.told.away.push(wait.id.clone());
    all.issues[0].last = NOW;
    assert_eq!(all.view(NOW).waits.len(), v.waits.len() - 1, "more said of it does not bring it back");
    // Given to them once more, it is new again.
    all.issues[0].said.push(said(NOW, "Nor now", Some(State::Review)));
    assert_eq!((all.view(NOW).counts.new, all.view(NOW).waits.len()), (1, v.waits.len()));
    // (One made to review from the page of bugs, as it was opened: it waits, but is no news.)
    (all.issues[0].bug, all.issues[0].at) = ("Holes in it".into(), NOW);
    assert_eq!((all.view(NOW).counts.new, all.view(NOW).counts.review), (0, 1));
}

fn drawn(ctx: &egui::Context, painter: &mut Painter, size: [usize; 2], pixels: &mut [u32], ui: impl FnMut(&mut egui::Ui)) {
    let ppp = ui::look::pixels_per_point(size.map(|s| s as u32));
    let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32) / ppp)), ..RawInput::default() };
    raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
    let out = ctx.run_ui(raw, ui);
    painter.take(&out.textures_delta);
    painter.paint(&mut Sheet { pixels, size }, &ctx.tessellate(out.shapes, out.pixels_per_point), &overview::parts::fades(ctx), ppp);
}

#[test]
fn every_page_is_drawn_with_everything_or_with_nothing_to_show() {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    ui::look::set(&ctx);
    let size = [1280, 720];
    let mut all = All::made();
    all.issues = vec![Issue { n: 4, title: "Holes".into(), text: "There".into(), files: vec!["x.png".into(), "x.mp4".into(), "x.txt".into()], ..Issue::default() }];
    all.bugs = vec![bug("Too dark", Mend::Open)];
    all.turns.past = Arc::new(vec![turn("plants", 50, 40, 20)]);
    let points = (0..400).map(|k| Point { t: k as f32, rate: 60.0, longest: 18.0, card: 6.0, ..Point::default() }).collect();
    all.runs = vec![Arc::new(Run {
        world: "7".into(),
        tree: "a".into(),
        at: NOW - HOUR,
        points,
        card: vec![("sky".into(), 2.0)],
        frames: 24000.0,
        time: 400.0,
        times: Times::of(Some(&json!([[16.7, 23000], [120.0, 9]]))),
        ..Run::default()
    })];
    for v in [View::default(), all.view(NOW)] {
        for page in PAGES {
            let mut pixels = vec![0; size[0] * size[1]];
            let mut shown = Shown { page: page.0, ..Shown::default() };
            glass(&mut Sheet { pixels: &mut pixels, size }, 0.0, 30.0);
            let before = pixels.clone();
            for _ in 0..2 {
                drawn(&ctx, &mut painter, size, &mut pixels, |ui| pages::draw(ui, &v, &mut shown, true));
            }
            let changed = pixels.iter().zip(&before).filter(|(a, b)| a != b).count();
            assert!(changed > 2000, "{}: {changed} pixels drawn", page.1);
            assert!(shown.asked.is_empty(), "drawn alone, it asks nothing");
        }
    }
}

/// Told by the turns' own word, on the cards, in line and among those done; no two icons are alike, and each keeps to its room.
#[test]
fn each_kind_of_job_has_an_icon_of_its_own() {
    let of = |kind: &str, timing: bool, play: bool| Ticket { id: format!("{kind}{timing}{play}"), kind: kind.into(), timing, play, started: Some(NOW), ..Ticket::default() };
    let tickets = [of("", true, true), of("", true, false), of("open", false, false), of("pictures", false, false), of("tests", false, false), of("build", false, false), Ticket { id: "m".into(), who: "merging".into(), ..of("tests", false, false) }, of("", false, false)];
    let kinds = [Job::Yours, Job::Timing, Job::Copy, Job::Pictures, Job::Tests, Job::Build, Job::Merge, Job::Other];
    let mut all = All::made();
    all.turns.done = tickets.iter().rev().map(|t| Done { ticket: t.clone(), ended: NOW, good: true, load: None }).collect();
    (all.turns.running, all.turns.next) = (tickets.to_vec(), tickets.to_vec());
    let v = all.view(NOW);
    assert_eq!(v.slots.iter().map(|s| s.job).collect::<Vec<_>>(), kinds);
    for rows in [&v.next, &v.done] {
        assert_eq!(rows.iter().filter_map(|n| n.job).collect::<Vec<_>>(), kinds);
    }
    let size = [64, 64];
    let mut seen: Vec<Vec<u32>> = Vec::new();
    for job in kinds {
        let (ctx, mut painter, mut pixels) = (egui::Context::default(), Painter::default(), vec![0; size[0] * size[1]]);
        ui::look::set(&ctx);
        drawn(&ctx, &mut painter, size, &mut pixels, |ui| {
            let c = ui.ctx().content_rect().center();
            jobs::icon(ui.painter(), job, c, 0.36 * ui.ctx().content_rect().width(), false);
        });
        let lit = |k: &usize| pixels[*k] & 0xff_ffff != 0;
        let all: Vec<usize> = (0..pixels.len()).filter(lit).collect();
        // (The plainest is two thin strokes.)
        assert!(all.len() > 60, "{job:?}: {} pixels drawn", all.len());
        assert!(all.iter().all(|k| (4..60).contains(&(k % 64)) && (4..60).contains(&(k / 64))), "{job:?} keeps to its room");
        assert!(!seen.contains(&pixels), "{job:?} is like another");
        seen.push(pixels);
    }
}

/// Painted only where it differs from the frame before, each picture is what it would be painted whole: the mouse going over it, a list scrolled, another
/// page, figures that changed; and what changed little is little painted.
#[test]
fn what_is_painted_in_part_is_what_it_would_be_whole() {
    let (ctx, mut painter, mut kept) = (egui::Context::default(), Painter::default(), Kept::default());
    ui::look::set(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let size = [1280, 720];
    let ppp = ui::look::pixels_per_point(size.map(|s| s as u32));
    let mut all = All::made();
    let turns = |many: i64| Arc::new((0..many).map(|k| turn("plants", 50 + 7 * k, 40 + 7 * k, 20)).collect::<Vec<_>>());
    all.turns.past = turns(30);
    let mut views = vec![all.view(NOW)];
    all.turns.past = turns(31);
    views.push(all.view(NOW + 61_000));
    let (mut shown, mut pixels) = (Shown::default(), vec![0; size[0] * size[1]]);
    let mut shares = Vec::new();
    for (k, page) in PAGES.iter().chain(&PAGES).enumerate() {
        shown.page = page.0;
        for step in 0..9 {
            let at = Pos2::new(90.0 + 150.0 * (step % 4) as f32, 80.0 + 60.0 * step as f32) / ppp;
            let mut events = vec![egui::Event::PointerMoved(at)];
            if step > 4 {
                let delta = vec2(0.0, if step % 2 == 0 { 60.0 } else { -90.0 });
                events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::NONE });
            }
            let time = Some((k * 9 + step) as f64);
            let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0) / ppp)), events, time, focused: true, ..RawInput::default() };
            raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
            let out = ctx.run_ui(raw, |ui| pages::draw(ui, &views[usize::from(step > 2)], &mut shown, false));
            painter.take(&out.textures_delta);
            let fades = overview::parts::fades(&ctx);
            kept.take(out.shapes.clone(), fades.clone(), size, [9.0, 30.0], ppp);
            let parts = kept.paint(&painter, &ctx, &mut pixels, ppp);
            let mut whole = vec![0; size[0] * size[1]];
            glass(&mut Sheet { pixels: &mut whole, size }, 9.0, 30.0);
            painter.paint(&mut Sheet { pixels: &mut whole, size }, &ctx.tessellate(out.shapes, ppp), &fades, ppp);
            cut_corners(&mut Sheet { pixels: &mut whole, size }, 9.0);
            let wrong: Vec<_> = (0..whole.len()).filter(|k| whole[*k] != pixels[*k]).map(|k| [k % size[0], k / size[0]]).collect();
            assert!(wrong.is_empty(), "{}, step {step}: {} pixels, the first at {:?}, painted {parts:?}", page.1, wrong.len(), wrong[0]);
            shares.push(parts.iter().map(|c| (c[2] - c[0]) * (c[3] - c[1])).sum::<i32>() as f32 / (size[0] * size[1]) as f32);
        }
    }
    assert_eq!(shares[0], 1.0, "the first, whole");
    shares.sort_by(f32::total_cmp);
    assert!(shares[shares.len() / 2] < 0.3, "half of them over a third of the window: {shares:?}");
}

/// A list longer than its place fades into what is behind it where there is more, little by little; at its own end it stands whole.
#[test]
fn a_list_fades_where_it_goes_on() {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    let size = [300, 300];
    let ppp = ui::look::pixels_per_point([300, 300]);
    let place = Rect::from_min_max(Pos2::ZERO, Pos2::new(300.0, 200.0) / ppp);
    for (long, fades) in [(2.0, true), (0.9, false)] {
        let mut pixels = vec![0; 300 * 300];
        drawn(&ctx, &mut painter, size, &mut pixels, |ui| {
            overview::parts::fades_anew(ui.ctx());
            overview::parts::scrolled(ui, place, "list", |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(place.width(), place.height() * long), egui::Sense::hover());
                ui.painter().rect_filled(r, 0.0, Color32::WHITE);
            });
        });
        let tone = |y: usize| pixels[y * 300 + 100] & 255;
        assert_eq!([tone(2), tone(90)], [255; 2], "whole at its top");
        if fades {
            let end = 200 - (overview::paint::FADES * ui::look::UNIT * ppp) as usize;
            assert_eq!((end..199).filter(|y| tone(y + 1) > tone(*y)).count(), 0, "less and less seen");
            assert!(tone(end - 2) == 255 && (90..165).contains(&tone((end + 200) / 2)) && tone(198) < 60, "{} {} {}", tone(end - 2), tone((end + 200) / 2), tone(198));
        } else {
            assert_eq!(tone(170), 255, "nothing past its end");
        }
    }
}

/// A click at a place of the window, in pixels; `time` goes on by more than a double click's.
fn click(ctx: &egui::Context, v: &View, shown: &mut Shown, full: bool, at: Pos2, time: &mut f64) {
    let size = [2560.0, 1440.0];
    let ppp = ui::look::pixels_per_point(size.map(|s| s as u32));
    let pos = at / ppp;
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    for event in [egui::Event::PointerMoved(pos), button(true), button(false)] {
        *time += 0.4;
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]) / ppp)), time: Some(*time), ..RawInput::default() };
        raw.events.push(event);
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, v, shown, full));
    }
}

/// Clicked all along the heading, from each page, in a window and over the whole screen: a tab opens its page wherever one stands. (One and a tile of
/// the first page were the same thing to egui: the tile had the clicks of both.)
#[test]
fn each_page_is_opened_by_its_tab_from_every_other() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let v = All::made().view(NOW);
    let mut time = 0.0;
    for full in [false, true] {
        for from in PAGES {
            let mut shown = Shown { page: from.0, ..Shown::default() };
            let mut reached = Vec::new();
            for k in 0..64 {
                click(&ctx, &v, &mut shown, full, Pos2::new((k as f32 + 0.5) * 40.0, 46.0), &mut time);
                if shown.page != from.0 {
                    reached.push(shown.page);
                    shown.page = from.0;
                }
            }
            reached.dedup();
            let others: Vec<_> = PAGES.iter().map(|p| p.0).filter(|p| *p != from.0).collect();
            assert_eq!(reached, others, "from {}, the whole screen: {full}", from.1);
        }
    }
    // (Down the plan opened: its sessions, and nothing else there, open their page.)
    let sessions = (10..60).filter(|k| {
        let mut shown = Shown { page: Page::Plans, plan: Some("Now".into()), ..Shown::default() };
        click(&ctx, &v, &mut shown, false, Pos2::new(1100.0, *k as f32 * 20.0), &mut time);
        shown.page == Page::Sessions
    });
    assert!((3..8).contains(&sessions.count()), "two lines of some 39 pixels each");
}

/// What is behind the window is seen in its cut corners alone. They are cut by what is painted: given a region, it has Windows' old grey frame drawn
/// over it at each new title and each change of the focus.
#[test]
fn the_cut_corners_are_clear_and_the_window_is_never_given_a_region() {
    let size = [40, 30];
    let cut = |by: f32| {
        let mut pixels = vec![0; size[0] * size[1]];
        glass(&mut Sheet { pixels: &mut pixels, size }, by, 30.0);
        cut_corners(&mut Sheet { pixels: &mut pixels, size }, by);
        pixels
    };
    let three = cut(3.0);
    assert_eq!([three[0], three[2], three[39], three[40 * 29], three[40 * 30 - 1]], [0; 5]);
    let clear = |p: &[u32]| (p.iter().filter(|p| **p == 0).count(), p.iter().filter(|p| **p >> 24 == 255).count());
    assert_eq!((clear(&three), clear(&cut(0.0))), ((24, 1176), (0, 1200)), "three pixels, two, one, at each corner; none in a window that fills the screen");
    let mut folders = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
    while let Some(folder) = folders.pop() {
        for file in std::fs::read_dir(folder).expect("the sources").map(|e| e.expect("a file").path()) {
            if file.is_dir() {
                folders.push(file);
            } else {
                assert!(!std::fs::read_to_string(&file).expect("words").contains("SetWindowRgn"), "{}", file.display());
            }
        }
    }
}

/// The "?" is a tip: it must hold on the screen, whole.
#[test]
fn what_a_page_says_of_itself_is_short() {
    for (page, name, _) in PAGES {
        let words = pages::help(page);
        assert!((60..900).contains(&words.len()), "{name}: {} letters", words.len());
    }
}

#[test]
fn the_first_page_shows_the_plan_pinned_else_the_one_followed() {
    use overview::view::plans::first;
    let mut all = All::made();
    all.trunk.plans = vec![Plan { name: "Reefs".into(), phases: vec![phase(1, &[At::Done]), phase(2, &[At::Now]), phase(3, &[At::Ahead])], ..Plan::default() }];
    let name = |all: &All| first(&all.view(NOW).plans).map(|p| p.plan.name.clone());
    assert_eq!(name(&all).as_deref(), Some("Now"));
    all.told.pinned = Some("Reefs".into());
    assert_eq!(name(&all).as_deref(), Some("Reefs"));
    let v = all.view(NOW);
    assert_eq!(v.plans.iter().filter(|p| p.pinned).count(), 1);
    assert_eq!(first(&v.plans).expect("one").plan.locked(), 3, "a third of it, a third of the chevrons");
    all.told.pinned = Some("Gone".into());
    assert_eq!(name(&all).as_deref(), Some("Now"), "one that is no more leaves its place");
}

/// The sessions the docs give a plan to, each as it is now: nobody else, and nobody once it is done.
#[test]
fn a_plan_names_the_sessions_it_is_given_to_those_at_work_first() {
    let mut all = All::made();
    let reefs = Plan { name: "Reefs".into(), phases: vec![phase(1, &[At::Done])], ..Plan::default() };
    all.trunk.plans = vec![reefs, Plan { name: "Kelp".into(), phases: vec![phase(1, &[At::Now])], ..Plan::default() }];
    all.trunk.hands.extend([hand("Reefs", "", "Plants"), hand("Kelp", "", "Load time"), hand("Kelp", "", "Nobody"), hand("Gone", "", "Plants")]);
    all.sessions[3].report = "The moons stay on hold.".into();
    let v = all.view(NOW);
    let of = |name: &str| v.plans.iter().find(|p| p.plan.name == name).expect("a plan");
    let said = |name: &str| of(name).hands.iter().map(|h| format!("{}: {}, {}", h.who, h.tag, h.phases.join(" "))).collect::<Vec<_>>();
    assert_eq!(said("Now"), ["Sea waves: Has a turn, Phase 3 Phase 2", "Old moons: On hold, Phase 3"], "whose phase is done is on it no more");
    assert_eq!(said("Reefs"), [""; 0], "it is done");
    assert_eq!(said("Kelp"), ["Load time: Stopped 2 min ago, ", "Nobody: No such session now, "]);
    let now = of("Now");
    let beside = |k: usize| now.of(&now.plan.phases[k]).collect::<Vec<_>>();
    assert_eq!((beside(0), beside(1), beside(2)), (vec![], vec![("Sea waves", true)], vec![("Sea waves", false), ("Old moons", false)]), "on the one in hand alone");
}

#[test]
fn a_rectangle_fills_its_own_pixels_and_no_other() {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    let size = [200, 100];
    let ppp = ui::look::pixels_per_point([200, 100]);
    let mut pixels = vec![0; 200 * 100];
    drawn(&ctx, &mut painter, size, &mut pixels, |ui| {
        ui.painter().rect_filled(Rect::from_min_max(Pos2::new(20.0, 10.0) / ppp, Pos2::new(60.0, 40.0) / ppp), 0.0, Color32::from_rgb(10, 200, 30));
    });
    let at = |x: usize, y: usize| pixels[y * 200 + x] & 0x00ff_ffff;
    assert_eq!([at(40, 25), at(22, 12), at(57, 37)], [0x000a_c81e; 3]);
    assert_eq!([at(10, 25), at(40, 5), at(70, 25), at(40, 50)], [0; 4]);
    assert_eq!(rgb(&pixels).len(), 200 * 100 * 3);
}

#[test]
fn what_is_opened_is_the_newest_finished_one_by_its_own_runner_and_known_when_open() {
    use overview::opens::What;
    let repo = std::path::Path::new("Q:/it's/stargate-react");
    let game = What::Game.line(repo);
    assert!(game.contains(r"& 'Q:\it''s\stargate-react\.claude\worktrees\rust-conversion\rust\tools\dev.ps1' -WithGame '--who=rust-conversion'"), "{game}");
    // (Its turn first, kept until that window is closed; the editor and the launcher open at once.)
    let turn = r"& node 'Q:\it''s\stargate-react\.claude\worktrees\rust-conversion\scripts\turn.mjs' --who=owner --play '--for=The game, rust-conversion' ('--until=' + $PID)";
    assert!(game.find(turn).is_some_and(|at| Some(at) < game.find("dev.ps1")), "{game}");
    assert!([What::Editor, What::Launcher].iter().all(|w| !w.line(repo).contains("turn.mjs")));
    assert!(What::Editor.line(repo).contains(r"dev.ps1' -Program ascended -WithGame"));
    assert!(What::Launcher.line(repo).ends_with(r"tools\launcher.ps1'"));
    let of = |tree: &str, exe: &str| format!(r"Q:\it's\stargate-react\.claude\worktrees\{tree}\rust\target\{exe}");
    assert!(What::Game.runs(repo, &of("rust-conversion", r"dev-run\desk-1.exe")));
    assert!(What::Editor.runs(repo, &of("rust-conversion", r"live\ascended.exe")));
    // (Another session's, another program, the editor taken for the game.)
    assert!(!What::Game.runs(repo, &of("rust-land", r"dev-run\desk-1.exe")));
    assert!(!What::Game.runs(repo, &of("rust-conversion", r"live\ascended.exe")));
    assert!(!What::Launcher.runs(repo, &of("rust-conversion", r"live\desk.exe")));
    // (Being built, as the launcher names it.)
    assert!(What::Game.begins("Dev runner: rust-conversion, a session"));
    assert!(!What::Game.begins("Dev runner: rust-land"));
}
