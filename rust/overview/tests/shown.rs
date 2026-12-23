//! What the overview shows of what was read, and that it is drawn only when it changed.
use egui::{Color32, Pos2, RawInput, Rect, vec2};
use overview::clock::{Clock, HOUR, MINUTE};
use overview::pages::{self, PAGES, Shown};
use overview::paint::{Painter, Sheet, glass, rgb};
use overview::read::docs::{Bug, Mend};
use overview::read::git::{Commit, Trunk};
use overview::read::issues::{Issue, State};
use overview::read::machine::{Disk, Machine, Open};
use overview::read::record::{Ask, At, Followed, Step};
use overview::read::sessions::{Session, slug};
use overview::read::told::{Dial, Phase, Told, Wait};
use overview::read::turns::{Ticket, Turns};
use overview::view::{Doing, Kind, Names, Read, View, view};

const NOW: i64 = 1_800_000_000_000 + 30_000;

fn session(id: &str, title: &str, last: i64, record: Followed) -> Session {
    Session { id: id.into(), title: title.into(), short: slug(title), trees: vec![format!("x:/repo/.claude/worktrees/{id}")], last, record, report: format!("{title} said so.") }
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

struct All {
    turns: Turns,
    sessions: Vec<Session>,
    trunk: Trunk,
    told: Told,
    machine: Machine,
    issues: Vec<Issue>,
    bugs: Vec<Bug>,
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
        let phase = |n, at: &[At]| Phase {
            n,
            name: format!("Phase {n}"),
            steps: at.iter().map(|at| overview::read::told::Step { id: String::new(), name: "a step".into(), at: *at, note: String::new(), since: None }).collect(),
            hours: Some((2, 4)),
            ..Phase::default()
        };
        let told = Told {
            dials: vec![Dial { name: "Now".into(), phases: vec![phase(1, &[At::Done]), phase(2, &[At::Now, At::Ahead]), phase(3, &[])] }],
            waits: vec![Wait { id: "t1".into(), at: NOW - 5, who: "sea-waves".into(), text: "Try the sea".into(), to_try: true }],
            ..Told::default()
        };
        let machine = Machine {
            disks: vec![Disk { name: 'C', free: 12, whole: 500 }],
            open: vec![Open { name: "The game".into(), path: "x:/repo/.claude/worktrees/b/rust/target/live/desk.exe".into() }],
        };
        let commit =
            Commit { id: "abc".into(), at: NOW - HOUR, merged: Some("claude/a".into()), text: "Merge claude/a (def), into rust-conversion: the waves break (on the shore)".into() };
        All {
            turns: Turns { running: vec![running], ..Turns::default() },
            sessions,
            trunk: Trunk { commits: vec![commit], ..Trunk::default() },
            told,
            machine,
            issues: Vec::new(),
            bugs: Vec::new(),
        }
    }
    fn view(&self, now: i64) -> View {
        let read = Read {
            turns: &self.turns,
            sessions: &self.sessions,
            trunk: &self.trunk,
            issues: &self.issues,
            logs: &[],
            bugs: &self.bugs,
            later: &[],
            budgets: &[],
            told: &self.told,
            machine: &self.machine,
            names: Names::default(),
        };
        view(&read, Clock::default(), now)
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
    let v = All::made().view(NOW);
    assert_eq!(v.cards.iter().map(|c| (c.title.as_str(), c.doing, c.done, c.of)).collect::<Vec<_>>(), [("Sea waves", Doing::Turn, 1, 3)]);
    assert_eq!(v.quiet.len(), 4);
    assert_eq!((v.slots[0].who.as_str(), v.slots[0].doing.as_str(), v.slots[0].time.as_str(), v.free), ("Sea waves", "Tests of the land", "3 min", 1));
    assert_eq!((v.open[0].text.as_str(), v.commits[0].text.as_str(), v.commits[0].who.as_str()), ("Plants", "The waves break (on the shore)", "Sea waves"));
}

/// The window is drawn again only for a view that differs: time alone must not make one, but by the minute.
#[test]
fn nothing_changes_within_a_minute_when_nothing_was_done() {
    let all = All::made();
    assert_eq!(all.view(NOW), all.view(NOW + 20_000));
    assert_ne!(all.view(NOW), all.view(NOW + 2 * MINUTE));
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
    assert_eq!((v.bugs.len(), v.tickets[0].by.as_str(), v.tiles[1].under.as_str(), v.tiles[1].marked), (1, "You", "2 to review", true));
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
    painter.paint(&mut Sheet { pixels, size }, &ctx.tessellate(out.shapes, out.pixels_per_point), ppp);
}

#[test]
fn every_page_is_drawn_with_everything_or_with_nothing_to_show() {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    ui::look::set(&ctx);
    let size = [1280, 720];
    let mut all = All::made();
    all.issues = vec![Issue { n: 4, title: "Holes".into(), text: "There".into(), files: vec!["x.png".into(), "x.mp4".into(), "x.txt".into()], ..Issue::default() }];
    all.bugs = vec![bug("Too dark", Mend::Open)];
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
