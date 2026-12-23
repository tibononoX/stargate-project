//! What the overview shows of what was read, and that it is drawn only when it changed.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{Color32, Pos2, RawInput, Rect, vec2};
use overview::clock::{Clock, HOUR, MINUTE};
use overview::pages::{self, PAGES, Page, Shown};
use overview::paint::{Kept, Painter, Sheet, cut_corners, glass, rgb};
use overview::read::docs::{Bug, Mend};
use overview::read::git::{Branch, Commit, Trunk};
use overview::read::issues::{Issue, State};
use overview::read::machine::{Disk, Machine, Open};
use overview::read::plans::Hand;
use overview::read::paces::Times;
use overview::read::record::{Ask, At, Followed, Step};
use overview::read::runs::{End, Late, Point, Run};
use overview::read::sessions::{Session, slug};
use overview::read::told::{Phase, Plan, Told, Wait};
use overview::read::turns::{Done, Load, Note, Past, Ticket, Turns};
use overview::view::runs::{Span, named};
use overview::view::{Doing, Kind, Names, Read, Stand, Stem, View, view};
use serde_json::json;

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
    assert_eq!(v.quiet.len(), 4);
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
    assert_eq!(said(&all), "The timing is next: nothing else starts until it is done.");
    assert_eq!(v.next[0].starts, None, "how long the one that runs takes is not known");
    let ran = Ticket { started: Some(NOW - 5 * MINUTE), ..all.turns.running[0].clone() };
    all.turns.done = vec![Done { ticket: ran, ended: NOW - MINUTE, good: true, load: None }];
    let ends = all.turns.running[0].started.map(|s| s + 4 * MINUTE);
    assert_eq!(all.view(NOW).next[0].starts, ends.map(|e| e.max(NOW - NOW.rem_euclid(MINUTE))), "as that one should end");
    all.turns.done.clear();
    all.turns.gather = Some(NOW + 14 * MINUTE);
    assert!(said(&all).starts_with("Others go on starting as a turn frees, until "), "{}", said(&all));
    all.turns.next[0].copies = vec!["sea-waves".into()];
    assert_eq!(said(&all), "The timing waits for an open copy to be closed: Sea waves. Others go on.");
    all.turns.next[0].copies.clear();
    all.turns.running[0].timing = true;
    all.turns.gather = None;
    assert_eq!(said(&all), "", "one runs already");
}

/// What the computer did while a turn ran is under the mouse; the time there was room for one more is with the day's.
#[test]
fn a_finished_turn_says_what_the_computer_did_meanwhile() {
    let mut all = All::made();
    let ticket = Ticket { what: "cargo test".into(), asked: NOW - 5 * MINUTE, started: Some(NOW - 5 * MINUTE), ..Ticket::default() };
    let load = Load { cpu: 52, high: 80, free: 21, card: Some(9), room: 125 };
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
}

/// Of an hour: one alone for 20 minutes, then a timing for 20, then nothing; what each waited stands where it was waited, and what was not read is not told.
#[test]
fn the_turns_looked_back_on_add_up() {
    let mut all = All::made();
    all.turns.running.clear();
    let load = Load { cpu: 60, room: 120, ..Load::default() };
    let timing = Past { timing: true, kind: String::new(), good: false, ..turn("plants", 50, 40, 20) };
    all.turns.past = Arc::new(vec![Past { load: Some(load), ..turn("sea-waves", 60, 60, 40) }, timing]);
    let b = all.view(NOW).past.expect("asked for");
    let figures: Vec<_> = b.tiles.iter().map(|t| (t.figure.as_str(), t.under.as_str())).collect();
    assert_eq!(figures[0], ("2", "1 failed"));
    assert_eq!(figures[1], ("10 min", "10 min longest, 10 min in all"));
    // (A third of the hour by one of the two, a third by both.)
    assert_eq!(figures[3], ("50 %", "over 1 h 00"));
    assert_eq!(figures[4], ("60 %", "read for 1 of them"));
    assert_eq!(figures[5].0, "2 min");
    let taken: Vec<i64> = b.stretches.iter().map(|s| (s.taken * 100.0).round() as i64).collect();
    assert_eq!(taken, [50, 50, 50, 50, 100, 100, 100, 100, 0, 0, 0, 0], "five minutes each");
    assert_eq!(b.stretches.iter().map(|s| s.waited / MINUTE).collect::<Vec<_>>(), [0, 0, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!((b.stretches[0].processor, b.stretches[5].processor), (Some(0.6), None));
    assert_eq!(b.sessions.iter().map(|s| (s.name.as_str(), s.turns, s.failed)).collect::<Vec<_>>(), [("Plants", 1, 1), ("Sea waves", 1, 0)]);
    assert_eq!(b.kinds.iter().map(|k| (k.name.as_str(), k.usual)).collect::<Vec<_>>(), [("Tests and checks", Some(20 * MINUTE)), ("Timings", None)]);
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
    // (Merged whole, its session at nothing: among those merged; the work of the other still goes on.)
    (all.trunk.branches[0].merging, all.trunk.branches[0].own) = (false, Vec::new());
    let v = all.view(NOW);
    assert_eq!((stands(&all), v.tree.merged.iter().map(|m| m.who.as_str()).collect::<Vec<_>>()), (vec![sea], vec!["Plants"]));
    assert_eq!((v.tree.stems[0].files.len(), v.tree.knots[0].row.end.as_str()), (1, "1 commit"));
}

#[test]
fn no_branch_crosses_another_on_its_way_to_the_trunk() {
    let of = |met: Option<usize>| Stem { met, ..Stem::default() };
    // (The nearest line to the trunk is that of the one that met it last; one that met it before all that is shown, the furthest.)
    assert_eq!(pages::branches::lanes(&[of(Some(7)), of(None), of(Some(0)), of(Some(7))]), [2, 4, 1, 3]);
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
    assert_eq!((v.bugs.len(), v.tickets[0].by.as_str(), v.counts), (1, "You", overview::view::Counts { review: 1, confirm: 1, ..Default::default() }), "a bug that has its ticket is counted once");
    let one = all.issues[0].clone();
    all.issues.extend((5..9).map(|n| Issue { n, bug: String::new(), ..one.clone() }));
    let many: Vec<_> = all.view(NOW).waits.into_iter().filter(|w| w.kind == Kind::Review).map(|w| w.text).collect();
    assert_eq!(many, ["5 tickets to review"], "many are one line");
    all.issues.truncate(1);
    all.issues[0].moved = "owner".into();
    assert!(all.view(NOW).waits.iter().all(|w| w.ticket.is_none()), "what the owner moved there waits for nobody");
    assert_eq!(v.people[0].short, "sea-waves");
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

/// Whatever the sessions do, a card read stays where it is; opened again, the page has those at work first.
#[test]
fn a_session_s_card_stays_where_it_is_while_its_page_is_shown() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut shown = Shown { page: Page::Sessions, ..Shown::default() };
    let look = |all: &All, shown: &mut Shown| {
        let v = all.view(NOW);
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1900.0, 1000.0))), ..RawInput::default() };
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
        shown.laid.cards.iter().map(|k| (k.card.title.clone(), k.side, k.high, k.card.tag.clone())).collect::<Vec<_>>()
    };
    let mut all = All::made();
    for (k, id) in ["f", "g", "h"].into_iter().enumerate() {
        all.sessions.push(session(id, &format!("More {k}"), NOW - 1000, record(steps(&[At::Now, At::Ahead, At::Ahead]), None, false)));
    }
    let first = look(&all, &mut shown);
    assert_eq!(first.iter().map(|c| (c.0.as_str(), c.1)).collect::<Vec<_>>(), [("Sea waves", 0), ("More 0", 1), ("More 1", 2), ("More 2", 0)]);
    // One has the turn the first had, another has no step left and stopped, one is new.
    all.turns.running[0].who = "more-2".into();
    all.sessions[5].record = record(steps(&[At::Done, At::Done, At::Done]), None, true);
    all.sessions[0].record = record(steps(&[At::Done, At::Done, At::Now]), None, false);
    all.sessions.insert(0, session("i", "New", NOW, record(steps(&[At::Now]), None, false)));
    let then = look(&all, &mut shown);
    let place = |c: &(String, usize, f32, String)| (c.0.clone(), c.1, c.2);
    assert_eq!(then[..4].iter().map(place).collect::<Vec<_>>(), first.iter().map(place).collect::<Vec<_>>(), "its rank, its column, its height");
    assert_eq!((then[1].3.as_str(), then[3].3.as_str(), then[4].0.as_str(), then.len()), ("Stopped just now", "Has a turn", "New", 5));
    shown.page = Page::Turns;
    assert_eq!(look(&all, &mut shown), []);
    shown.page = Page::Sessions;
    let again = look(&all, &mut shown);
    assert_eq!((again[0].0.as_str(), again.len()), ("More 2", 4), "laid out anew");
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
        let mut shown = Shown { page: Page::Plans, ..Shown::default() };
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
fn a_run_goes_on_until_it_says_nothing_more() {
    let run = |ago: i64, end: End| {
        Arc::new(Run { world: "7".into(), tree: "a".into(), at: NOW - HOUR, last: NOW - ago, end, points: vec![Point { foot: true, ..Point::default() }], ..Run::default() })
    };
    let mut all = All::made();
    all.runs = vec![run(1000, End::Well), run(60_000, End::None), run(1000, End::None), Arc::new(Run::default())];
    let v = all.view(NOW);
    let runs = v.runs.as_ref().expect("its page asks for them");
    assert_eq!(
        runs.each.iter().map(|r| (r.going, r.end)).collect::<Vec<_>>(),
        [(true, ""), (false, ""), (false, "Stopped from outside")],
        "one that goes on first, one that told of no frame left out"
    );
    let one = &runs.each[0];
    assert_eq!((one.place.as_str(), one.who.as_str()), ("World 7, on foot", v.cards.iter().find(|c| c.title == one.who).map_or("", |c| c.title.as_str())));
}

/// The runs of a time, all their frames together: a long run weighs as many frames as it drew, a world and a session have their own.
#[test]
fn the_runs_of_a_time_are_told_together() {
    let run = |ago: i64, world: &str, tree: &str, frames: f32, time: f32, times: serde_json::Value| {
        let points = vec![Point { frames, rate: frames / time, card: 1000.0 / frames, ..Point::default() }];
        let causes = vec![("woods".to_string(), 2)];
        Arc::new(Run { world: world.into(), tree: tree.into(), at: NOW - ago, last: NOW - ago, points, frames, time, causes, times: Times::of(Some(&times)), ..Run::default() })
    };
    let mut all = All::made();
    all.runs = vec![
        run(HOUR / 2, "7", "a", 5400.0, 90.0, json!([[16.7, 5399], [250.0, 1]])),
        run(30 * HOUR, "7", "b", 600.0, 60.0, json!([[100.0, 600]])),
        run(40 * 24 * HOUR, "8", "b", 10.0, 10.0, json!(null)),
    ];
    let over = |span: Span| {
        let read = view(&all.read(Some(span)), Clock::default(), NOW).runs.expect("asked for");
        (read.each.len(), read.timed, read.all.rates().map(|r| r.map(f32::round)), read.all.lates())
    };
    assert_eq!(over(Span::Hour), (1, 1, [Some(60.0), Some(48.0), Some(18.0)], 2));
    assert_eq!(over(Span::Week), (2, 2, [Some(40.0), Some(10.0), Some(8.0)], 4), "6000 frames in 150 s; nearly all of the slowest sixty took 100 ms");
    assert_eq!(over(Span::All).0, 3);
    let week = view(&all.read(Some(Span::All)), Clock::default(), NOW).runs.expect("asked for");
    let named: Vec<(&str, usize)> = week.worlds.iter().map(|g| (g.name.as_str(), g.runs)).collect();
    assert_eq!((named, week.people.len(), week.timed), (vec![("World 7", 2), ("World 8", 1)], 2, 2), "the most played first");
    assert!((week.all.mean(|p| p.card) - 0.499).abs() < 0.01, "each weighs its frames: {}", week.all.mean(|p| p.card));
    assert!(view(&all.read(None), Clock::default(), NOW).runs.is_none(), "not made while nobody looks");
}

/// The owner's own steps: "green at or above 60, red below 30".
#[test]
fn a_rate_has_its_colour() {
    use overview::pages::telemetry::hue;
    assert_eq!([60.0, 59.6, 144.0].map(hue), [ui::look::GREEN; 3], "as it is read");
    assert_eq!([59.0, 45.0].map(hue), [ui::look::LIME; 2]);
    assert_eq!([44.0, 30.0].map(hue), [ui::look::AMBER; 2]);
    assert_eq!(hue(29.0), hue(4.0));
    assert!(![ui::look::GREEN, ui::look::LIME, ui::look::AMBER].contains(&hue(29.0)));
}

/// A pass added to the game's frame needs its words here.
#[test]
fn every_pass_of_a_frame_has_plain_words() {
    let list = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../draw/src/list.rs")).expect("the game's passes").replace("\r\n", "\n");
    let frame = list.split_once("FRAME: &[Pass]").and_then(|l| l.1.split_once("\n];")).expect("its frame").0;
    let names: Vec<&str> =
        frame.lines().filter(|l| !l.trim().starts_with("//")).filter_map(|l| l.split_once("drawn(\"").or_else(|| l.split_once("name: \""))?.1.split('"').next()).collect();
    assert!(names.len() >= 19, "{names:?}");
    let without: Vec<&&str> = names.iter().filter(|n| named(n) == **n).collect();
    assert!(without.is_empty(), "no words for {without:?}: view/runs.rs, PASSES");
}

#[test]
fn a_late_frame_is_told_by_the_part_that_made_it() {
    let late = |took: f32, of: &[(&str, f32)]| Late { t: 0.0, took, of: of.iter().map(|(n, ms)| (n.to_string(), *ms)).collect() };
    let (deep, wide) = (
        late(150.0, &[("drawn", 140.0), ("the woods", 130.0), ("the meadow", 120.0), ("the pads", 1.0)]),
        late(130.0, &[("drawn", 67.0), ("the screen's picture", 60.0), ("the woods", 50.0)]),
    );
    assert_eq!((deep.cause(), wide.cause()), ("the meadow", "the screen's picture"));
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
    let at = first(&v.plans).expect("one").chevrons();
    assert_eq!((at.len(), at.iter().filter(|a| **a == At::Done).count(), at[3]), (9, 3, At::Now), "a third of its phases, a third of the chevrons");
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

/// The tokens of a time by session and by model, those who wrote the most first; one deleted is told by the title it had, or among those gone.
#[test]
fn tokens_are_told_by_the_hour_the_session_and_the_model() {
    use overview::read::tokens::{Of, Spent};
    use overview::view::tokens::count;
    let mut all = All::made();
    let mut add = |hours: i64, who: &str, model: &str, helper: bool, written: i64| {
        let of = Of { hour: (NOW - hours * HOUR).div_euclid(HOUR) * HOUR, who: who.into(), model: model.into(), helper };
        all.tokens.by.insert(of, Spent { new: 10, again: 1000, written, answers: 2 });
    };
    add(0, "a", "claude-opus-5-6", false, 300);
    add(1, "a", "claude-haiku-5-5-20261001", true, 100);
    add(1, "b", "claude-opus-5-6", false, 900);
    add(24 * 30, "a", "claude-opus-5-6", false, 7);
    all.tokens.names.insert("a".into(), "Sea waves".into());
    let u = all.view(NOW).tokens;
    let said = |p: &[overview::view::tokens::Part]| p.iter().map(|p| format!("{} {} {}", p.name, p.spent.written, p.helpers)).collect::<Vec<_>>();
    assert_eq!(said(&u.sessions), ["Sessions deleted, or long idle 900 0", "Sea waves 400 100"]);
    assert_eq!(said(&u.models), ["Opus 5.6 1200 0", "Haiku 5.5 100 100"]);
    assert_eq!((u.all.again, u.all.answers, u.helpers, u.stretches.len()), (3000, 6, 100, 2));
    assert_eq!([count(850), count(12_400), count(999_960), count(3_440_000), count(1_204_000_000)], ["850", "12.4 k", "1.0 M", "3.4 M", "1.20 billion"]);
}

/// A trend is told like for like: the same world, size and way of going; a place run once, a short run and one that goes on count for nothing.
#[test]
fn a_trend_is_each_place_s_later_runs_against_its_earlier_ones() {
    use overview::view::trend::{changes, trend};
    let run = |ago: i64, world: &str, wide: i64, rate: f32, woods: f32| {
        let (time, frames) = (100.0, 100.0 * rate);
        let points = vec![Point { frames, rate, card: woods, ..Point::default() }];
        let times = Times::of(Some(&json!([[1000.0 / f64::from(rate), frames as u64]])));
        let (at, last) = (NOW - ago * HOUR, NOW - ago * HOUR + MINUTE);
        Arc::new(Run { world: world.into(), size: [wide, 720], at, last, end: End::Well, points, frames, time, times, card: vec![("woods".into(), woods)], ..Run::default() })
    };
    let mut all = All::made();
    let short = Arc::new(Run { time: 5.0, ..(*run(1, "7", 1280, 5.0, 90.0)).clone() });
    // (World 9, run once, and World 7 larger, once: slow both, and compared with nothing.)
    all.runs = vec![run(1, "9", 1280, 10.0, 50.0), run(2, "7", 1920, 10.0, 50.0), run(3, "7", 1280, 50.0, 4.0), run(8, "7", 1280, 40.0, 6.0), short];
    let v = all.view(NOW);
    let t = &v.runs.as_ref().expect("asked for").trend;
    assert_eq!((t.runs, t.places.len(), t.places[0].name.as_str(), t.places[0].earlier), (2, 1, "World 7, 1280 x 720", 1));
    let by = changes(t.before, t.after).map(|c| c.map(|c| (100.0 * c).round()));
    assert_eq!(by, [Some(25.0); 3], "40 to 50 a second");
    let woods = &t.parts[0][0];
    assert!((woods.before - 6.0).abs() < 0.01 && (woods.after - 4.0).abs() < 0.01, "{woods:?}");
    assert_eq!(trend(&[]).places.len(), 0);
}
