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
    assert_eq!(ids(&[open("a", 1, Some(1)), open("b", 2, None), tests.clone()], Mode::Slower), ["tests", "b"]);
    assert_eq!(ids(&[open("b", 2, None), open("c", 3, None), tests.clone()], Mode::Slower), ["b", "tests", "c"]);
    assert_eq!(ids(&[open("a", 1, Some(1)), shot("s", 1, Some(1)), open("b", 2, None), shot("d", 3, None), tests.clone()], Mode::Normal), ["tests", "b", "d"]);
    // (In the slower, a timing waits behind all; as usual it goes once nothing runs.)
    let timing = Ticket { timing: true, ..ticket("load", "load", 1) };
    assert_eq!([Mode::Slower, Mode::Slow].map(|m| ids(&[timing.clone(), tests.clone()], m)), [["tests", "load"], ["load", "tests"]]);
    let done = [Done { ticket: Ticket { kept: true, ..open("a", 0, Some(0)) }, ended: 100, good: true, load: None }];
    assert_eq!(starts(&[open("a", 1, Some(10))], &[open("b", 2, None)], &done, 20, Mode::Slower), [Some(110)], "though a turn is free");
    assert_eq!(starts(&[open("a", 1, Some(10))], &[open("b", 2, None), open("c", 3, None)], &done, 20, Mode::Slow)[0], Some(20));
    assert_eq!(starts(&[], &[timing], &done, 20, Mode::Slower), [None], "until another mode is picked");
    assert_eq!(starts(&[open("new", 1, Some(10))], &[tests.clone(), open("b", 2, None)], &done, 20, Mode::Slower), [Some(20), Some(110)], "one of a session never seen: as the others'");
    assert_eq!(starts(&[shot("new", 1, Some(10))], &[tests, open("b", 2, None)], &done, 20, Mode::Slower), [Some(20), None], "nothing known of pictures");
}

/// Turned off by the owner, the timings gather behind all the others and shut nobody out; let go, those of before run first, and none asked for since (2026-12-30).
#[test]
fn the_timings_turned_off_gather_until_they_are_let_go() {
    use overview::read::turns::{Ways, run_timings, untime};
    let time = |id: &str, asked: i64| Ticket { timing: true, ..ticket(id, id, asked) };
    let line = [time("one", 1), ticket("build", "land", 2), time("two", 3)];
    let ids = |off| queue(&line, 9, Ways { mode: Mode::Slow, off }).into_iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!([ids(None), ids(Some(0)), ids(Some(2))], [["one", "two", "build"], ["build", "one", "two"], ["one", "build", "two"]]);
    assert_eq!(starts(&[], &[time("one", 1)], &[], 9, Ways { mode: Mode::Slow, off: Some(0) }), [None]);
    let dir = std::env::temp_dir().join(format!("overview-untimed-{}", std::process::id()));
    let read = || Reading::default().read(&dir, NOW).off;
    assert!(include_str!("../../../../scripts/turnTimed.mjs").contains(&format!("path.join(dir, '{}')", overview::read::turns::UNTIMED)));
    assert_eq!(read(), None);
    untime(&dir, true, NOW).expect("off");
    assert_eq!(read(), Some(0));
    run_timings(&dir, NOW).expect("let go");
    assert_eq!(read(), Some(NOW));
    untime(&dir, false, NOW).expect("on");
    assert_eq!(read(), None);
    std::fs::remove_dir_all(&dir).expect("taken away");
    // What is told of it, and how many the button lets go.
    let mut all = All::made();
    (all.turns.next, all.turns.off) = (queue(&line, 9, Ways { mode: Mode::Slow, off: Some(0) }), Some(0));
    let told = |all: &All| (all.view(NOW).timings, all.view(NOW).gathered, all.view(NOW).shut, all.view(NOW).gather.unwrap_or_default());
    assert_eq!(told(&all), (false, 2, false, "Timings are off: 2 wait until you let them go. Others go on.".into()));
    (all.turns.next, all.turns.off) = (queue(&line, 9, Ways { mode: Mode::Slow, off: Some(2) }), Some(2));
    assert_eq!((told(&all).1, told(&all).2), (1, true), "one asked for since waits; the one let go is next, alone");
}

/// Kept beside the turns for the script and its helper to read; as usual where nothing is told, or something unknown.
#[test]
fn the_mode_is_picked_and_read_again() {
    let dir = std::env::temp_dir().join(format!("overview-mode-{}", std::process::id()));
    let read = || Reading::default().read(&dir, NOW).mode;
    assert_eq!(read(), Mode::Slow);
    // (By the words they had first: one picked before their names were changed stays what it was.)
    assert_eq!(Mode::ALL.map(|m| (m.name(), m.word(), m.cap())), [("Slower", "slow", 50), ("Slow", "normal", 75), ("Normal", "full", 0)]);
    for mode in [Mode::Slower, Mode::Normal] {
        pick(&dir, mode, NOW).expect("written");
        assert_eq!(read(), mode);
    }
    std::fs::write(dir.join("mode.json"), r#"{"mode":"fast"}"#).expect("written");
    assert_eq!(read(), Mode::Slow);
    pick(&dir, Mode::Slow, NOW).expect("taken away");
    assert_eq!((read(), dir.join("mode.json").exists()), (Mode::Slow, false));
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
    assert_eq!(told(Mode::Slow, vec![game("a", on)], vec![]), (1, false, String::new()), "a turn is free");
    assert!(!told(Mode::Normal, vec![game("a", on), game("b", on), Ticket { started: on, ..ticket("c", "c", 1) }], vec![]).1, "it runs");
    let two = told(Mode::Slow, vec![game("a", on), game("b", on)], vec![game("c", None)]);
    assert!(!two.1 && two.2.starts_with("Two turns run the game, the most at once"), "{two:?}");
    let one = told(Mode::Slower, vec![game("a", on)], vec![game("c", None)]);
    assert!((one.0, one.1) == (1, false) && one.2.starts_with("Slower: one turn at a time runs the game"), "{one:?}");
    assert!(told(Mode::Slower, vec![], vec![timing.clone()]).2.starts_with("Slower: timings wait"));
    assert!(!told(Mode::Slow, vec![Ticket { started: on, ..timing }], vec![]).1, "it is alone");
}

/// Three buttons, Slower first, on the page Turns and on the first page, clicked where they stand; the one picked already asks nothing.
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
    assert_eq!(v.mode, Mode::Slow);
    for page in [Page::Turns, Page::Home] {
        let mut across = |y: f32| {
            let mut picked: Vec<Mode> = (0..115).filter_map(|k| click(page, Pos2::new(300.0 + 14.0 * k as f32, y))).collect();
            picked.dedup();
            picked
        };
        let picked = [90.0, 80.0, 100.0, 110.0].into_iter().map(&mut across).find(|p| !p.is_empty());
        assert_eq!(picked, Some(vec![Mode::Slower, Mode::Normal]), "{page:?}, from the left");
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
    let slow = all(Mode::Slow, &two, std::slice::from_ref(&build));
    assert_eq!(told(&slow, &quiet), of(true, "processor at 40 %, shuts over 98 %"));
    assert_eq!(told(&slow, &live(0.99, 30.0)), of(false, "processor at 99 %, opens under 98 %"));
    let light = Turns { done: vec![ran("c", 12); 3], ..slow.clone() };
    assert_eq!(told(&light, &live(1.0, 30.0)), of(true, "processor at 100 %, room for one more"));
    assert_eq!(told(&all(Mode::Normal, &two, std::slice::from_ref(&build)), &live(0.61, 30.0)), of(true, "30 GB of memory free, shuts under 12"));
    // (Two that build keep no third out that builds: a crate takes its usual time beside two others.)
    let builds = |t: &Ticket| Ticket { plan: vec!["build".into()], ..t.clone() };
    let heavy = all(Mode::Normal, &[builds(&two[0]), builds(&two[1])], &[builds(&build)]);
    assert_eq!(told(&heavy, &live(0.61, 30.0)), of(true, "30 GB of memory free, shuts under 12"));
    assert_eq!(told(&slow, &live(0.4, 9.0)), of(false, "9 GB of memory free, opens from 12"));
    assert_eq!(told(&slow, &Live::default()), of(false, "the computer is being read"));
    let young = [two[0].clone(), on("c", "build", 5000)];
    let free = all(Mode::Normal, &young, std::slice::from_ref(&build));
    assert_eq!([told(&free, &live(1.0, 30.0)), told(&free, &live(0.1, 9.0))], [of(true, "30 GB of memory free, shuts under 12"), of(false, "9 GB of memory free, opens from 12")]);
    assert_eq!(told(&all(Mode::Slow, &young, std::slice::from_ref(&build)), &live(0.8, 30.0)), of(false, "processor at 80 %, opens under 76 %"), "the one begun isn't seen yet");
    // (By the turns alone, whatever the computer does.)
    let timing = Ticket { timing: true, ..ticket("t", "t", 1) };
    let timing_waits = timing.clone();
    let play = Ticket { play: true, timing: true, ..ticket("p", "p", 1) };
    let game = Ticket { kind: "open".into(), ..ticket("g", "g", 1) };
    for (turns, words) in [
        (all(Mode::Slower, &two, &[]), "two at most in Slower"),
        (all(Mode::Normal, &two[..1], &[]), "opens once two run"),
        (all(Mode::Normal, &two, std::slice::from_ref(&timing)), "a timing is next, alone"),
        (all(Mode::Normal, &two, &[play]), "your own game goes alone"),
        (all(Mode::Normal, &[two[1].clone(), on("e", "pictures", MINUTE)], std::slice::from_ref(&game)), "two run the game already, only games wait"),
        (Turns { paused: Some(1), ..all(Mode::Normal, &two, &[]) }, "paused"),
    ] {
        assert_eq!(told(&turns, &quiet), of(false, words));
    }
    // (A turn that is free is shut by it too; in Slower no timing starts, so it holds nobody back.)
    let mut seen = All::made();
    let mut idle = |turns: Turns| {
        seen.turns = turns;
        let v = seen.view(NOW);
        (v.shut, v.idle)
    };
    let one = |mode| all(mode, &two[..1], std::slice::from_ref(&timing_waits));
    assert_eq!(idle(one(Mode::Normal)), (true, "Locked: a timing is next, alone"));
    for free in [one(Mode::Slower), all(Mode::Normal, &two[..1], &[])] {
        assert_eq!(idle(free), (false, "Free: the next heavy job starts at once"));
    }
    assert_eq!(idle(Turns { paused: Some(1), ..one(Mode::Normal) }), (true, "Paused: nothing starts here"));
    assert_eq!(told(&all(Mode::Normal, &[two.clone(), young.to_vec()].concat(), &[]), &quiet), None, "three run");
    assert_eq!(told(&all(Mode::Normal, &[Ticket { started: Some(1), ..timing }], &[]), &quiet), None, "it has the place of all three");
}

/// What the owner puts first by hand goes before all, as scripts/turn.mjs has it; the file is written here alone, and forgets those that wait no more.
#[test]
fn one_in_line_is_put_first_by_hand() {
    use overview::read::turns::{FIRST, put_first};
    let first = Ticket { first: true, ..ticket("m", "merging", 4) };
    let line = [Ticket { started: Some(1), ..ticket("a", "a", 1) }, ticket("b", "b", 2), Ticket { timing: true, ..ticket("c", "c", 3) }, first, ticket("e", "e", 6)];
    let ids = |put: &[&str]| {
        let all: Vec<Ticket> = line.iter().map(|t| Ticket { put: put.iter().position(|p| *p == t.id), ..t.clone() }).collect();
        queue(&all, 9, Mode::Normal).into_iter().map(|t| t.id).collect::<String>()
    };
    assert_eq!([ids(&[]), ids(&["e"]), ids(&["e", "b"]), ids(&["c"]), ids(&["e", "c"])], ["mcbe", "emcb", "ebmc", "cmbe", "ecmb"]);

    let dir = std::env::temp_dir().join(format!("put-first-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let kept = || std::fs::read_to_string(dir.join(FIRST)).expect("kept");
    for id in ["b", "e"] {
        std::fs::write(dir.join(format!("{id}.ticket")), "{}").expect("written");
        put_first(&dir, id).expect("put");
    }
    assert_eq!(kept(), r#"{"ids":["e","b"]}"#, "the last one put goes before");
    put_first(&dir, "b").expect("put");
    assert_eq!(kept(), r#"{"ids":["b","e"]}"#, "one put before goes to the top again");
    std::fs::remove_file(dir.join("b.ticket")).expect("gone");
    put_first(&dir, "e").expect("put");
    assert_eq!(kept(), r#"{"ids":["e"]}"#, "one that waits no more is let go");
    std::fs::remove_dir_all(&dir).ok();

    let mut seen = All::made();
    seen.turns = Turns { running: vec![line[0].clone()], next: vec![line[1].clone(), Ticket { put: Some(0), ..line[4].clone() }, line[2].clone()], ..Turns::default() };
    let puts = |all: &All| all.view(NOW).next.into_iter().map(|r| r.put.map(|p| p.1)).collect::<Vec<_>>();
    assert_eq!(puts(&seen), [None, Some(true), Some(false)], "the next one has nobody to pass");
    seen.turns.mode = Mode::Slower;
    assert_eq!(puts(&seen), [None, Some(true), None]);
}

/// A run that uses what its session asked for before it is never before that (the owner, 2026-12-25: "can't be pushed further up than the ones they depend
/// on"): put first, it takes it along. The same cases as in scripts/turn.test.mjs.
#[test]
fn a_run_is_never_before_what_it_waits_for() {
    use overview::read::{guess::usual, turns::{lifted, starts}};
    let build = Ticket { kind: "build".into(), purpose: "Built, 10 min".into(), ..ticket("a", "suns", 1) };
    let shots = Ticket { kind: "pictures".into(), purpose: "Ten pictures, 2 min".into(), ..ticket("b", "suns", 2) };
    let other = ticket("c", "editor", 3);
    let ids = |all: &[Ticket]| queue(all, 9, Mode::Normal).into_iter().map(|t| t.id).collect::<String>();
    assert_eq!(ids(&[build.clone(), Ticket { put: Some(0), brief: true, ..shots.clone() }, other.clone()]).replace('c', ""), "ab");
    assert_eq!(ids(&[build.clone(), Ticket { timing: true, put: Some(0), ..shots.clone() }]), "ab");
    let put = |put: &[&str], all: &[Ticket]| lifted(&put.iter().map(|p| p.to_string()).collect::<Vec<_>>(), all).concat();
    let all = [build.clone(), shots.clone(), other];
    assert_eq!([put(&["b"], &all), put(&["c", "b", "a", "gone"], &all)], ["ab", "cab"]);
    let on = Ticket { started: Some(1), ..build.clone() };
    assert_eq!(put(&["b"], &[on.clone(), shots.clone()]), "b");
    assert_eq!(put(&["b"], &[Ticket { root: "y".into(), ..build.clone() }, shots.clone()]), "b", "in another folder it uses nothing of it");
    // Beside the build a turn is free, but it starts once that is over.
    let long = usual(&[], &build).expect("told");
    assert_eq!(starts(&[on], std::slice::from_ref(&shots), &[], 1, Mode::Normal), [Some(1 + long)]);
    assert_eq!(starts(&[], &[build, shots], &[], 1, Mode::Normal), [Some(1), Some(1 + long)]);
}

/// The kinds of sessions the owner favours: theirs go before the others, as scripts/turn.mjs has it, which knows them by the names written for it here.
#[test]
fn a_kind_of_session_is_favoured_in_line() {
    use overview::read::turns::{FAIR_MS, FAVOUR, Favour, SOON_MS, favour};
    let line = [Ticket { started: Some(1), ..ticket("a", "a", 1) }, ticket("b", "b", 2), Ticket { fav: true, ..ticket("c", "hud", 3) }, Ticket { first: true, ..ticket("m", "merging", 4) }];
    let ids = |now| queue(&line, now, Mode::Normal).into_iter().map(|t| t.id).collect::<String>();
    assert_eq!([ids(9), ids(2 + FAIR_MS)], ["mcb", "mbc"], "one that has waited long is passed no more");

    // A short job goes before the longer ones, after those: as in scripts/turn.test.mjs.
    let short = [line[0].clone(), line[1].clone(), Ticket { brief: true, ..ticket("s", "sea", 5) }];
    let ids = |all: &[Ticket], now| queue(all, now, Mode::Normal).into_iter().map(|t| t.id).collect::<String>();
    assert_eq!([ids(&short, 9), ids(&short, 2 + SOON_MS)], ["sb", "bs"]);
    assert_eq!(ids(&[&short[..], &line[2..]].concat(), 9), "mcsb");

    let mut seen = All::made();
    seen.sessions[0].title = "UI - Sea waves".into();
    seen.sessions[1].title = "Debug - Plants".into();
    seen.turns.next = vec![ticket("b", "sea-waves", 2), ticket("c", "plants", 3)];
    let v = seen.view(NOW);
    assert_eq!((v.kinds, v.favour), (vec![("UI", false), ("Debug", false)], Favour::default()), "those there are, none favoured");
    seen.turns.favour.tags = vec!["UI".into()];
    let v = seen.view(NOW);
    assert_eq!((v.kinds, v.favour.whos), (vec![("UI", true), ("Debug", false)], vec!["sea-waves".to_string()]));

    let dir = std::env::temp_dir().join(format!("favour-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    favour(&dir, &Favour { tags: vec!["UI".into()], whos: vec!["hud".into()] }).expect("written");
    std::fs::write(dir.join("c.ticket"), r#"{"id":"c","who":"hud","asked":1}"#).expect("written");
    let read = Reading::default().read(&dir, overview::clock::now());
    assert!(read.next[0].fav && read.favour.tags == ["UI"], "{read:?}");
    favour(&dir, &Favour::default()).expect("let go");
    assert!(!dir.join(FAVOUR).exists());
    std::fs::remove_dir_all(&dir).ok();
}

/// Clicked where they stand: each card's arrow is its own, and a kind's button lights it beside those lit.
#[test]
fn the_line_s_buttons_are_clicked() {
    use pages::Asked;
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut all = All::made();
    all.sessions[0].title = "UI - Sea waves".into();
    all.sessions[1].title = "Debug - Plants".into();
    all.turns.next = vec![Ticket { put: Some(0), ..ticket("b", "b", 2) }, ticket("c", "c", 3), ticket("d", "d", 4)];
    let mut time = 0.0;
    let mut asked = |all: &All, places: &mut dyn Iterator<Item = Pos2>| {
        let v = all.view(NOW);
        let mut shown = Shown { page: Page::Turns, ..Shown::default() };
        for at in places {
            click(&ctx, &v, &mut shown, true, at, &mut time);
        }
        let mut out: Vec<(String, bool)> = shown.asked.iter().filter_map(|a| match a {
            Asked::First(id) => Some((id.clone(), true)),
            Asked::Favour(tags) => Some((tags.join("+"), true)),
            _ => None,
        }).collect();
        out.dedup();
        out
    };
    let of = |all: &[(&str, bool)]| all.iter().map(|(id, on)| (id.to_string(), *on)).collect::<Vec<_>>();
    // (Down the arrows' column, then along the heading's line, wherever it stands.)
    let mut arrows = asked(&all, &mut (0..60).map(|k| Pos2::new(1565.0, 400.0 + 10.0 * k as f32)));
    arrows.retain(|(id, _)| ["b", "c", "d"].contains(&id.as_str()));
    assert_eq!(arrows, of(&[("b", true), ("c", true), ("d", true)]));
    all.turns.favour.tags = vec!["UI".into()];
    let mut along = |y: f32| asked(&all, &mut (0..45).map(|k| Pos2::new(1050.0 + 13.0 * k as f32, y)));
    // (Auto lets all go; so does UI, the one lit; Debug is lit beside it.)
    let kinds = (0..12).map(|k| along(360.0 + 20.0 * k as f32)).find(|f| !f.is_empty());
    assert_eq!(kinds, Some(of(&[("", true), ("UI+Debug", true)])));
}

/// A weight beside those that build Rust (the owner, 2026-12-26: "have jobs marked as "heavy" display it in the turns tab"): in its place, in line and once done; it stays while the job
/// goes on to its tests, and none has it for a build that is short, nor a timing.
#[test]
fn a_job_that_builds_is_marked_heavy() {
    let plan = |plan: &[&str]| Ticket { id: plan.concat(), who: "plants".into(), plan: plan.iter().map(|p| (*p).to_string()).collect(), ..Ticket::default() };
    let builds = plan(&["build", "test"]);
    let at_tests = Ticket { started: Some(NOW - MINUTE), steps: ["build", "test"].iter().map(|k| overview::read::steps::Step { kind: (*k).into(), ..Default::default() }).collect(), ..builds.clone() };
    let mut all = All::made();
    all.turns.running = vec![at_tests.clone(), Ticket { started: Some(NOW), ..plan(&["test"]) }];
    all.turns.next = vec![builds.clone(), plan(&["test"]), Ticket { brief: true, ..builds.clone() }, Ticket { timing: true, ..builds }];
    all.turns.done = vec![Done { ticket: at_tests, ended: NOW, good: true, load: None }];
    let v = all.view(NOW);
    assert_eq!(v.slots.iter().map(|s| (s.heavy, s.tip.words(NOW).contains("Heavy: builds Rust"))).collect::<Vec<_>>(), [(true, true), (false, false)]);
    assert_eq!(v.next.iter().map(|n| n.heavy).collect::<Vec<_>>(), [true, false, false, false]);
    assert!(v.done[0].heavy && v.done[0].tip.words(NOW).contains("Heavy: built Rust"));
}

/// The processor whole or thread by thread (the owner, 2026-12-27: "show each threads individually? With a little switch in that window"): the icon clicked
/// gives its way, a second click leaves it, and nothing under it moves. Where its threads are not told, there is no icon.
#[test]
fn the_processor_is_seen_whole_or_thread_by_thread() {
    use overview::pages::computer::by_steps;
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let v = All::made().view(NOW);
    let points = |threads: usize| (0..100).map(|k| Point { at: NOW + 1000 * k, processor: 0.5, threads: (0..threads).map(|t| (t % 2) as f32).collect(), ..Point::default() }).collect();
    let mut shown = Shown { page: Page::Turns, live: Live { points: points(16), ..Live::default() }, ..Shown::default() };
    let mut time = 0.0;
    let nowhere = egui::Pos2::new(5.0, 1400.0);
    click(&ctx, &v, &mut shown, false, nowhere, &mut time);
    let ppp = ui::look::pixels_per_point([2560, 1440]);
    let way = |k: usize| ctx.read_response(egui::Id::unique(("the processor's ways", k))).map(|r| r.rect.center() * ppp);
    let thread = |k: usize| ctx.read_response(egui::Id::unique(("a thread", k))).map(|r| r.rect);
    let (whole, each) = (way(0).expect("an icon"), way(1).expect("an icon"));
    for (at, is) in [(whole, false), (each, true), (each, true), (whole, false), (each, true)] {
        click(&ctx, &v, &mut shown, false, at, &mut time);
        click(&ctx, &v, &mut shown, false, nowhere, &mut time);
        assert_eq!((shown.threads, thread(15).is_some(), thread(16)), (is, is, None));
        assert_eq!((way(0), way(1)), (Some(whole), Some(each)), "where they were");
    }
    // Its heat beside them, whichever is lit; none, where Core Temp does not run.
    let heat = || ctx.read_response(egui::Id::unique("the processor's heat")).map(|r| r.rect.right());
    assert_eq!(heat(), None);
    shown.live.heat = Some(overview::read::heat::Heat { heat: 100.4, watts: Some(142.0) });
    for at in [whole, each] {
        click(&ctx, &v, &mut shown, false, at, &mut time);
        click(&ctx, &v, &mut shown, false, nowhere, &mut time);
        let icon = ctx.read_response(egui::Id::unique(("the processor's ways", 0usize))).expect("an icon").rect.left();
        assert!(heat().is_some_and(|right| right <= icon + 1.0 && right > icon - 24.0), "{:?} beside {icon}", heat());
        if at == each {
            // (The owner, 2026-12-29, a picture: "56 %75 °C, 76 W".)
            let [figure, heat] = ["the processor's figure", "the processor's heat"].map(|id| ctx.read_response(egui::Id::unique(id)).expect("drawn").rect);
            assert!(figure.right() + 8.0 < heat.left(), "{figure:?} runs into {heat:?}");
        }
    }
    let (first, last) = (thread(0).expect("drawn"), thread(15).expect("drawn"));
    assert!(first.right() < last.left() && first.bottom() < last.top(), "two rows of them: {first:?} {last:?}");
    shown.live.points = points(0);
    for _ in 0..2 {
        click(&ctx, &v, &mut shown, false, nowhere, &mut time);
    }
    assert_eq!((way(0), thread(0)), (None, None));
    // A thread by steps of the clock: the same ones as time goes on, but for the last.
    let mut of: Vec<Point> = (0..20).map(|k| Point { at: NOW + 1000 * k, threads: vec![k as f32], ..Point::default() }).collect();
    let before = by_steps(&of, 0);
    of.push(Point { at: NOW + 20_000, threads: vec![9.0], ..Point::default() });
    let after = by_steps(&of, 0);
    assert_eq!(before[..before.len() - 1], after[..before.len() - 1]);
    assert!(before.iter().all(|s| s.0 % 4000 == 0) && by_steps(&of, 1).is_empty(), "{before:?}");
}

/// A line longer than the window goes down to its foot and is scrolled in its place (the owner, 2026-12-29: "should have its height clamped to fit the screen at
/// all times", "go down to the bottom"); over it the wheel never moves the page, at its end neither ("should prevent you from scrolling the main page").
#[test]
fn a_long_line_is_scrolled_in_its_place() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut all = All::made();
    all.turns.next = (0..30).map(|k| ticket(&format!("t{k}"), "plants", NOW - k * MINUTE)).collect();
    let (v, mut time) = (all.view(NOW), 0.0);
    let mut shown = Shown { page: Page::Turns, down: Some(0.0), ..Shown::default() };
    let line = egui::Pos2::new(500.0, 600.0);
    // (The line's own ends that fade: the page's clip reaches wider than the line's.)
    let mut look = |shown: &mut Shown, at: egui::Pos2, down: f32| {
        time += 0.1;
        let wheel = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -down), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::NONE };
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1900.0, 1000.0))), time: Some(time), events: vec![egui::Event::PointerMoved(at), wheel], ..RawInput::default() };
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
        overview::parts::fades(&ctx).into_iter().filter(|f| f.clip.right() < 1400.0 && f.clip.contains(line)).map(|f| (f.clip, f.ends)).collect::<Vec<_>>()
    };
    let first = look(&mut shown, line, 0.0);
    assert_eq!((first.len(), first[0].1), (1, [0.0, 1.0]), "it goes on at its foot: {first:?}");
    assert!((1000.0 - 7.0 * ui::look::UNIT..1000.0).contains(&first[0].0.bottom()), "down to the foot of the window: {first:?}");
    (0..12).for_each(|_| _ = look(&mut shown, line, 20.0));
    let on = look(&mut shown, line, 0.0);
    assert!(shown.at < 0.1 && on[0].1[0] > 0.0 && on[0].0 == first[0].0, "the line alone: {} {on:?}", shown.at);
    (0..40).for_each(|_| _ = look(&mut shown, line, 200.0));
    let end = look(&mut shown, line, 0.0);
    assert!(shown.at < 0.1 && end[0].1[1] == 0.0, "at its end, and the page still where it was: {} {end:?}", shown.at);
    (0..5).for_each(|_| _ = look(&mut shown, egui::Pos2::new(1600.0, 600.0), 200.0));
    assert!(shown.at > 5.0, "beside it, the page: {}", shown.at);
}
