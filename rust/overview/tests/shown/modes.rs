//! How much of the computer the sessions may take (the owner, 2026-12-24: "there'll be 3 modes "Slow, normal, full""), as the overview reads, tells and picks it.
use overview::read::turns::{Mode, Reading, pick, queue, starts};

use overview::live::{Live, Point};
use overview::read::turns::Load;
use overview::view::third::{Third, takes, third};

use super::*;

fn ticket(id: &str, who: &str, asked: i64) -> Ticket {
    Ticket { id: id.into(), who: who.into(), asked, ..Ticket::default() }
}

/// Two run the game at once, one in slow mode: the next is after all that may go meanwhile, and starts once one of them should be over.
#[test]
fn a_game_too_many_waits_for_one_to_be_closed() {
    let open = |id: &str, asked: i64, started: Option<i64>| Ticket { kind: "open".into(), started, ..ticket(id, id, asked) };
    let ids = |all: &[Ticket], mode| queue(all, 9, mode).into_iter().map(|t| t.id).collect::<Vec<_>>();
    let tests = ticket("tests", "land", 5);
    let shot = |id: &str, asked: i64, started: Option<i64>| Ticket { kind: "pictures".into(), ..open(id, asked, started) };
    assert_eq!(ids(&[open("a", 1, Some(1)), open("b", 2, None), tests.clone()], Mode::Slow), ["tests", "b"]);
    assert_eq!(ids(&[open("b", 2, None), open("c", 3, None), tests.clone()], Mode::Slow), ["b", "tests", "c"]);
    assert_eq!(ids(&[open("a", 1, Some(1)), shot("s", 1, Some(1)), open("b", 2, None), shot("d", 3, None), tests.clone()], Mode::Full), ["tests", "b", "d"]);
    // (Slow, a timing waits behind all; as usual it goes once nothing runs.)
    let timing = Ticket { timing: true, ..ticket("load", "load", 1) };
    assert_eq!([Mode::Slow, Mode::Normal].map(|m| ids(&[timing.clone(), tests.clone()], m)), [["tests", "load"], ["load", "tests"]]);
    let done = [Done { ticket: Ticket { kept: true, ..open("a", 0, Some(0)) }, ended: 100, good: true, load: None }];
    assert_eq!(starts(&[open("a", 1, Some(10))], &[open("b", 2, None)], &done, 20, Mode::Slow), [Some(110)], "though a turn is free");
    assert_eq!(starts(&[open("a", 1, Some(10))], &[open("b", 2, None), open("c", 3, None)], &done, 20, Mode::Normal)[0], Some(20));
    assert_eq!(starts(&[], &[timing], &done, 20, Mode::Slow), [None], "until another mode is picked");
    assert_eq!(starts(&[open("new", 1, Some(10))], &[tests.clone(), open("b", 2, None)], &done, 20, Mode::Slow), [Some(20), Some(110)], "one of a session never seen: as the others'");
    assert_eq!(starts(&[shot("new", 1, Some(10))], &[tests, open("b", 2, None)], &done, 20, Mode::Slow), [Some(20), None], "nothing known of pictures");
}

/// Kept beside the turns for the script and its helper to read; as usual where nothing is told, or something unknown.
#[test]
fn the_mode_is_picked_and_read_again() {
    let dir = std::env::temp_dir().join(format!("overview-mode-{}", std::process::id()));
    let read = || Reading::default().read(&dir, NOW).mode;
    assert_eq!(read(), Mode::Normal);
    for mode in [Mode::Slow, Mode::Full] {
        pick(&dir, mode, NOW).expect("written");
        assert_eq!(read(), mode);
    }
    std::fs::write(dir.join("mode.json"), r#"{"mode":"fast"}"#).expect("written");
    assert_eq!(read(), Mode::Normal);
    pick(&dir, Mode::Normal, NOW).expect("taken away");
    assert_eq!((read(), dir.join("mode.json").exists()), (Mode::Normal, false));
    std::fs::remove_dir_all(&dir).ok();
}

/// The place of a third turn stands while there may be one; why some wait is said, by the mode.
#[test]
fn a_mode_tells_what_starts_and_what_waits() {
    let game = |id: &str, started: Option<i64>| Ticket { kind: "open".into(), started, ..ticket(id, id, NOW - MINUTE) };
    let mut all = All::made();
    let mut told = |mode: Mode, running: Vec<Ticket>, next: Vec<Ticket>| {
        (all.turns.mode, all.turns.running, all.turns.next) = (mode, running, next);
        let v = all.view(NOW);
        (v.free, matches!(v.third, Third::By { .. }), v.gather.clone().unwrap_or_default())
    };
    let on = Some(NOW - MINUTE);
    let timing = Ticket { timing: true, ..ticket("t", "t", NOW - MINUTE) };
    assert_eq!(told(Mode::Normal, vec![game("a", on)], vec![]), (1, false, String::new()), "a turn is free");
    assert!(!told(Mode::Full, vec![game("a", on), game("b", on), Ticket { started: on, ..ticket("c", "c", 1) }], vec![]).1, "it runs");
    let two = told(Mode::Normal, vec![game("a", on), game("b", on)], vec![game("c", None)]);
    assert!(!two.1 && two.2.starts_with("Two turns run the game, the most at once"), "{two:?}");
    let one = told(Mode::Slow, vec![game("a", on)], vec![game("c", None)]);
    assert!((one.0, one.1) == (1, false) && one.2.starts_with("Slow: one turn at a time runs the game"), "{one:?}");
    assert!(told(Mode::Slow, vec![], vec![timing.clone()]).2.starts_with("Slow: timings wait"));
    assert!(!told(Mode::Normal, vec![Ticket { started: on, ..timing }], vec![]).1, "it is alone");
}

/// Three buttons, Slow first, on the page Turns and on the first page, clicked where they stand; the one picked already asks nothing.
#[test]
fn a_mode_is_picked_on_both_pages() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut painter = Painter::default();
    let v = All::made().view(NOW);
    let press = |at: Pos2, pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut click = |page: Page, at: Pos2| {
        let mut shown = Shown { page, ..Shown::default() };
        for events in [vec![egui::Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)]] {
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 1100.0))), events, ..RawInput::default() };
            painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true)).textures_delta);
        }
        shown.asked.iter().find_map(|a| if let pages::Asked::Mode(m) = a { Some(*m) } else { None })
    };
    assert_eq!(v.mode, Mode::Normal);
    for page in [Page::Turns, Page::Home] {
        let mut across = |y: f32| {
            let mut picked: Vec<Mode> = (0..115).filter_map(|k| click(page, Pos2::new(300.0 + 14.0 * k as f32, y))).collect();
            picked.dedup();
            picked
        };
        let picked = [90.0, 80.0, 100.0, 110.0].into_iter().map(&mut across).find(|p| !p.is_empty());
        assert_eq!(picked, Some(vec![Mode::Slow, Mode::Full]), "{page:?}, from the left");
    }
}

/// The place of a third is shut or open, and says by what: the turns first, then the computer as it is, by what the next job takes and the last begun do.
#[test]
fn the_third_turn_says_what_opens_it() {
    let on = |id: &str, kind: &str, since: i64| Ticket { kind: kind.into(), started: Some(NOW - since), ..ticket(id, id, NOW - since) };
    let two = vec![on("a", "tests", MINUTE), on("b", "open", MINUTE)];
    let build = Ticket { kind: "build".into(), ..ticket("c", "c", NOW) };
    // (Its session's own three count, not the others'; the owner's programs' 8 are left out.)
    let ran = |who: &str, alone| Done { ticket: Ticket { kind: "build".into(), ..ticket("d", who, 1) }, ended: 2, good: true, load: Some(Load { alone: Some(alone), ..Load::default() }) };
    let done = vec![ran("c", 40), ran("c", 28), ran("c", 30), ran("z", 90)];
    assert_eq!([takes(&done, &build), takes(&done, &ticket("x", "c", 1)), takes(&done[2..], &build)], [22, 26, 82], "of a kind never seen: 26");
    let all = |mode, running: &[Ticket], next: &[Ticket]| Turns { mode, running: running.to_vec(), next: next.to_vec(), done: done.clone(), ..Turns::default() };
    let live = |busy: f32, free: f32| Live { points: (0..40).map(|k| Point { at: NOW - 1000 * k, processor: if k > 30 { 1.0 } else { busy }, ..Point::default() }).collect(), memory: [64.0 - free, 64.0], ..Live::default() };
    let told = |t: &Turns, l: &Live| third(t).told(l, NOW).map(|t| (t.open, t.words));
    let of = |open, words: &str| Some((open, words.to_string()));
    let quiet = live(0.4, 30.0);
    let normal = all(Mode::Normal, &two, std::slice::from_ref(&build));
    assert_eq!(told(&normal, &quiet), of(true, "processor at 40 %, shuts over 48 %"));
    assert_eq!(told(&normal, &live(0.61, 30.0)), of(false, "processor at 61 %, opens under 48 %"));
    assert_eq!(told(&all(Mode::Full, &two, std::slice::from_ref(&build)), &live(0.61, 30.0)), of(true, "processor at 61 %, shuts over 73 %"));
    assert_eq!(told(&normal, &live(0.4, 9.0)), of(false, "9 GB of memory free, opens from 12"));
    assert_eq!(told(&normal, &Live::default()), of(false, "the computer is being read"));
    let young = [two[0].clone(), on("c", "build", 5000)];
    assert_eq!(told(&all(Mode::Normal, &young, std::slice::from_ref(&build)), &quiet), of(false, "processor at 40 %, opens under 26 %"), "the one begun isn't seen yet");
    // (By the turns alone, whatever the computer does.)
    let timing = Ticket { timing: true, ..ticket("t", "t", 1) };
    let play = Ticket { play: true, timing: true, ..ticket("p", "p", 1) };
    let game = Ticket { kind: "open".into(), ..ticket("g", "g", 1) };
    for (turns, words) in [
        (all(Mode::Slow, &two, &[]), "two at most in Slow"),
        (all(Mode::Full, &two[..1], &[]), "opens once two run"),
        (all(Mode::Full, &two, std::slice::from_ref(&timing)), "a timing is next, alone"),
        (all(Mode::Full, &[Ticket { started: Some(1), ..timing }], &[]), "a timing runs alone"),
        (all(Mode::Full, &two, &[play]), "your own game goes alone"),
        (all(Mode::Full, &[two[1].clone(), on("e", "pictures", MINUTE)], &[game]), "two run the game already, only games wait"),
        (Turns { paused: Some(1), ..all(Mode::Full, &two, &[]) }, "paused"),
    ] {
        assert_eq!(told(&turns, &quiet), of(false, words));
    }
    assert_eq!(told(&all(Mode::Full, &[two.clone(), young.to_vec()].concat(), &[]), &quiet), None, "three run");
}
