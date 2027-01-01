//! Every session beside the one picked (the owner, 2026-12-24: "rethink/improve the sessions tab fully").
use overview::pages::Asked;
use overview::pages::sessions::cells;
use overview::read::sessions::unlinked;
use overview::view::sessions::{How, One, To};

use super::*;

fn one<'a>(v: &'a View, title: &str) -> &'a One {
    v.sessions.iter().find(|s| s.title == title).expect("a session")
}

#[test]
fn every_session_keeps_its_place_and_says_how_it_is() {
    let mut all = All::made();
    let said = |all: &All| all.view(NOW).sessions.iter().map(|s| (s.title.clone(), s.how, s.tag.clone(), s.now.clone())).collect::<Vec<_>>();
    let is = |title: &str, how, tag: &str, now: &str| (title.to_string(), how, tag.to_string(), now.to_string());
    assert_eq!(
        said(&all),
        [
            is("All done", How::Quiet, "3 h 00 ago", "All done said so."),
            is("Load time", How::Asks, "Asks you", "Which?"),
            is("Old moons", How::Stopped, "Stopped 3 h 00 ago", "Next: step 1"),
            is("Plants", How::Asks, "Asks you", "Which?"),
            is("Sea waves", How::Turn, "Has a turn", "Tests of the land"),
        ]
    );
    // Its question put away by the owner, one in line, one at work with no turn, one on hold: each where it was.
    all.told.away = vec![format!("b@{}", NOW - HOUR)];
    all.sessions[3].report = "On hold until you say so.".into();
    all.sessions[4].record = record(steps(&[At::Done, At::Now]), None, false);
    all.sessions[4].last = NOW;
    all.turns.next = vec![Ticket { id: "2".into(), who: "sea-waves".into(), asked: NOW - MINUTE, purpose: "The reef".into(), ..Ticket::default() }];
    all.turns.running.clear();
    all.sessions.reverse();
    let then = said(&all);
    assert_eq!(then.iter().map(|s| (s.0.as_str(), s.1, s.2.as_str())).collect::<Vec<_>>(), [
        ("All done", How::Work, "At work"),
        ("Load time", How::Asks, "Asks you"),
        ("Old moons", How::Stopped, "On hold"),
        ("Plants", How::Quiet, "1 h 00 ago"),
        ("Sea waves", How::Line, "Waits for a turn"),
    ]);
    assert_eq!(then[0].3, "step 1");
    let v = all.view(NOW);
    let line = one(&v, "Sea waves").line.as_ref().expect("in line");
    assert_eq!((line.when.as_str(), line.text.as_str(), line.since), ("1", "The reef", Some(NOW - MINUTE)));
}

/// Its turns of today, the one that runs too, and nobody else's; what it wrote each hour; what it works on, and what came of it.
#[test]
fn a_session_s_day_and_its_work_are_its_own() {
    let mut all = All::made();
    let midnight = Clock::default().midnight(NOW);
    let turn = |who: &str, asked: i64, from: i64, to: i64, good| Past { who: who.into(), kind: "tests".into(), asked, started: from, ended: to, good, ..Past::default() };
    all.turns.past = Arc::new(vec![
        turn("sea-waves", midnight - 9 * MINUTE, midnight - 8 * MINUTE, midnight - MINUTE, true),
        turn("sea-waves", NOW - 60 * MINUTE, NOW - 50 * MINUTE, NOW - 40 * MINUTE, false),
        turn("plants", NOW - 60 * MINUTE, NOW - 50 * MINUTE, NOW - 40 * MINUTE, true),
    ]);
    all.turns.running[0].asked = NOW - 5 * MINUTE;
    all.told.log = vec![overview::read::told::Line { at: NOW - 2 * HOUR, who: "sea-waves".into(), text: "The reef is in".into() }];
    let v = all.view(NOW);
    let s = one(&v, "Sea waves");
    assert_eq!(s.day.turns.iter().map(|t| (t.good, NOW - t.from)).collect::<Vec<_>>(), [(false, 50 * MINUTE), (true, 3 * MINUTE)]);
    let tip = s.day.turns[0].tip.words(NOW);
    assert!(tip.starts_with("Sea waves\nTests or checks\nWhen: ") && tip.ends_with("\nFailed: after 10min 00s\nWaited: 10min 00s"), "{tip}");
    assert_eq!(s.day.figures.iter().map(|f| f.1.as_str()).collect::<Vec<_>>(), ["Turns, 1 failed", "At the computer", "Waited in line", "Tokens written"]);
    assert_eq!((s.day.figures[0].0.as_str(), s.day.figures[1].0.as_str(), s.day.figures[2].0.as_str()), ("2", "13 min", "12 min"));
    let words = |all: &[(Row, To)]| all.iter().map(|(r, to)| (r.text.clone(), r.end.clone(), to.clone())).collect::<Vec<_>>();
    assert_eq!(words(&s.lately), [("The reef is in".into(), "Wrote".into(), To::Nothing), ("Commit abf".into(), "Merged".into(), To::Branch("abc".into()))]);
    let work = words(&s.work);
    assert!(work.contains(&("Now: Phase 2, Phase 3".into(), "In hand".into(), To::Plan("Now".into()))), "{work:?}");
    assert_eq!(work.iter().filter(|w| w.2 == To::Branch("claude/a".into())).count(), 1, "{work:?}");
    let other = one(&v, "Plants");
    assert_eq!((other.day.turns.len(), words(&other.lately)[0].1.as_str(), other.lately.len()), (1, "Not merged", 2));
    assert!(one(&v, "All done").work.is_empty());
}

/// The one picked stays, whatever it and the others do; a click or an arrow takes another.
#[test]
fn the_session_picked_stays_until_another_is() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut all = All::made();
    let mut shown = Shown { page: Page::Sessions, ..Shown::default() };
    let mut time = 0.0;
    let mut go = |all: &All, shown: &mut Shown, events: Vec<egui::Event>| {
        time += 0.5;
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1760.0, 990.0))), events, time: Some(time), ..RawInput::default() };
        let v = all.view(NOW);
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
        shown.session.clone().unwrap_or_default()
    };
    assert_eq!(go(&all, &mut shown, vec![]), "c", "the first that asks something");
    all.sessions[2].record = record(steps(&[At::Done]), None, true);
    all.sessions.insert(0, session("n", "A new one", NOW, record(Vec::new(), ask(NOW, true), true)));
    assert_eq!(go(&all, &mut shown, vec![]), "c", "it asks no more, another does");
    let key = |key| vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }];
    assert_eq!(go(&all, &mut shown, key(egui::Key::ArrowDown)), "d");
    assert_eq!(go(&all, &mut shown, key(egui::Key::ArrowUp)), "c");
    for _ in 0..9 {
        go(&all, &mut shown, key(egui::Key::ArrowUp));
    }
    assert_eq!(shown.session.as_deref(), Some("n"), "the first is the last upwards");
    let button = |at: Pos2, pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut met = Vec::new();
    for k in 0..12 {
        let at = Pos2::new(300.0, 130.0 + 30.0 * k as f32);
        go(&all, &mut shown, vec![egui::Event::PointerMoved(at)]);
        go(&all, &mut shown, vec![button(at, true)]);
        met.push(go(&all, &mut shown, vec![button(at, false)]));
    }
    met.dedup();
    assert_eq!(met, ["n", "e", "c", "d", "b", "a"], "each by its line, in their order");
    assert!(shown.asked.is_empty());
    // Its icon asks for it in the Claude app.
    for k in 0..40 {
        let at = Pos2::new(1755.0 - 5.0 * k as f32, 98.0);
        go(&all, &mut shown, vec![egui::Event::PointerMoved(at)]);
        go(&all, &mut shown, vec![button(at, true)]);
        go(&all, &mut shown, vec![button(at, false)]);
    }
    assert_eq!(shown.asked.first(), Some(&Asked::Session("a".into())));
    // What waits, on the first page: each line its own session, whoever is the first the Claude app would show.
    (shown.page, shown.asked) = (overview::pages::Page::Home, Vec::new());
    for k in 0..40 {
        let at = Pos2::new(300.0, 100.0 + 8.0 * k as f32);
        go(&all, &mut shown, vec![egui::Event::PointerMoved(at)]);
        go(&all, &mut shown, vec![button(at, true)]);
        go(&all, &mut shown, vec![button(at, false)]);
        if shown.page != overview::pages::Page::Home {
            break;
        }
    }
    shown.asked.dedup();
    let waits: Vec<_> = all.view(NOW).waits.iter().take(3).map(|w| Asked::Session(w.session.clone().expect("a session's"))).collect();
    assert_eq!(shown.asked, waits);
}

/// Opens one in the owner's Claude app: SESSION=local_... cargo test ... -- --ignored a_session_opens
#[test]
#[ignore = "it changes what the Claude app shows"]
fn a_session_opens_in_the_claude_app() {
    overview::opens::session(&std::env::var("SESSION").expect("SESSION, a session's name"));
}

#[test]
fn a_session_is_opened_by_its_own_name_alone() {
    assert_eq!(overview::opens::link("local_0f68f3d8-e931-44b1").as_deref(), Some("claude://code/continue?session=local_0f68f3d8-e931-44b1"));
    for bad in ["", "local_", "0f68f3d8", "local_0f&source=x", "local_../new"] {
        assert_eq!(overview::opens::link(bad), None, "{bad}");
    }
}

#[test]
fn an_answer_is_read_without_its_marks() {
    assert_eq!(unlinked("See [Tool - Merging](#local_ea) and [a](b), not [this]"), "See Tool - Merging and a, not [this]");
    assert_eq!(cells("| Threads | **Time** |"), Some(vec!["Threads", "**Time**"]));
    assert_eq!(cells("|---|:-:|"), Some(vec![]));
    assert_eq!(cells("No table"), None);
}
