//! The laptop's place, over the network (the owner, 2026-12-29: "show a separate "over network" turn slot, with its status"), and its own small overview.
use overview::read::laptop::{Asking, CARD, Laptop, Link, Said, Takes::{self, *}, switch};
use overview::read::place::Place;
use overview::read::turns::{Mode, Reading};
use overview::reader::Small;
use overview::view::laptop::{ALONE, Empty, Far, Stands};

use super::pages_of::clicks;
use super::spending::texts;
use super::*;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("overview-laptop-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("made");
    dir
}
/// One lost on the Wi-Fi is not told; since when it is gone is, where it was there.
#[test]
fn it_is_gone_once_it_missed_two() {
    let mut a = Asking::default();
    assert_eq!(
        [(false, 1), (true, 2), (false, 3), (true, 4), (false, 5), (false, 6), (false, 7), (true, 8)].map(|(yes, at)| a.answered(if yes { Said::Yes } else { Said::Nothing }, at)),
        [Link::Away(None), Link::Here, Link::Here, Link::Here, Link::Here, Link::Away(Some(6)), Link::Away(Some(6)), Link::Here]
    );
    // Paused by its owner on the laptop itself: there, and taking nothing.
    assert_eq!([(Said::No, 9), (Said::Nothing, 10), (Said::Yes, 11)].map(|(said, at)| a.answered(said, at)), [Link::Refuses, Link::Refuses, Link::Here]);
    // Its own overview closed there.
    assert_eq!([(Said::Shut, 12), (Said::Nothing, 13), (Said::Nothing, 14)].map(|(said, at)| a.answered(said, at)), [Link::Shut, Link::Shut, Link::Away(Some(14))]);
}

/// Its job takes no turn of this computer; no file that tells of it, no such place; switched off by the owner, and on again.
#[test]
fn its_job_is_apart_from_the_turns() {
    // (The real hour: a ticket nobody has written for minutes is a dead one's.)
    let (dir, now) = (folder("apart"), overview::clock::now());
    let put = |id: &str, more: &str| {
        std::fs::write(dir.join(format!("{id}.ticket")), format!(r#"{{"id":"{id}","who":"{id}","kind":"tests","purpose":"The {id}, 2 min","asked":{now},"started":{now}{more}}}"#))
            .expect("written")
    };
    put("here", "");
    let read = || Reading::default().read(&dir, now);
    assert_eq!(read().laptop, None);
    put("far", r#","away":true"#);
    let t = read();
    assert_eq!((t.running.len(), t.laptop.as_ref().map_or(vec![], |l| l.jobs.iter().map(|j| j.id.as_str()).collect())), (1, vec!["far"]));
    assert_eq!(t.at_work().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["here", "far"]);
    std::fs::remove_file(dir.join("far.ticket")).expect("over");
    // (An address nobody has: nothing is reached by a test.)
    std::fs::write(dir.join("laptop.json"), r#"{"host":"l","address":"192.0.2.1","folder":"D:/x"}"#).expect("written");
    assert_eq!(read().laptop, Some(Laptop { link: Link::Asked, jobs: vec![] }));
    switch(&dir, false, now).expect("written");
    assert_eq!(read().laptop.map(|l| l.link), Some(Link::Off));
    switch(&dir, true, now).expect("taken away");
    assert_eq!((read().laptop.map(|l| l.link), dir.join("laptop-off.json").exists()), (Some(Link::Asked), false));
    std::fs::remove_dir_all(&dir).ok();
}

/// How it stands is told in a word, and what it does or why it does nothing in a line; a session whose job it has is at work.
#[test]
fn its_state_is_told() {
    let mut all = All::made();
    assert!(all.view(NOW).far.is_none());
    let job =
        Ticket { id: "2".into(), who: "plants".into(), kind: "tests".into(), purpose: "The leaves, 3 min".into(), away: true, started: Some(NOW - MINUTE), ..Ticket::default() };
    let mut told = |link: Link, jobs: Vec<Ticket>, paused: Option<i64>| {
        (all.turns.laptop, all.turns.paused) = (Some(Laptop { link, jobs }), paused);
        let v = all.view(NOW);
        let f = v.far.clone().expect("told");
        (f.stands(), f.name(), f.words(NOW), v.slots.len(), v.cards.iter().find(|c| c.title == "Plants").map(|c| c.doing))
    };
    let (stands, name, words, slots, plants) = told(Link::Here, vec![job.clone()], None);
    assert_eq!((stands, name, words.as_str(), slots, plants), (Stands::Ready, "Connected", "The leaves, 3 min", 1, Some(Doing::Turn)));
    assert_eq!(told(Link::Here, vec![], None).2, "free, for the next tests that can go there");
    assert_eq!(told(Link::Here, vec![], Some(NOW)).2, "paused");
    let gone = told(Link::Away(Some(NOW - 5 * MINUTE)), vec![], None);
    assert_eq!((gone.0, gone.1), (Stands::Gone, "Not connected"));
    assert!(gone.2.starts_with("for 5"), "{}", gone.2);
    assert_eq!([Link::Off, Link::Refuses, Link::Shut].map(|l| told(l, vec![], None)).map(|t| (t.0, t.1)), [(Stands::Off, "Switched off"), (Stands::Off, "Paused there"), (Stands::Off, "Closed there")]);
}

/// A place of its own with no job is free, or has its padlock and why: by how it is, by the job there, by what comes next in line.
#[test]
fn its_empty_places_are_free_or_locked() {
    let mut all = All::made();
    let of = |id: &str, far: Option<Takes>| Ticket { id: id.into(), far, ..Ticket::default() };
    let there = |takes: Takes| vec![Ticket { away: true, started: Some(NOW), ..of("there", Some(takes)) }];
    let mut stands = |link: Link, jobs: Vec<Ticket>, next: Vec<Ticket>, paused: bool| {
        (all.turns.laptop, all.turns.next, all.turns.paused) = (Some(Laptop { link, jobs }), next, paused.then_some(NOW));
        all.view(NOW).far.expect("told").empty(NOW)
    };
    let locked = |e: Empty, why: &str| matches!(&e, Empty::Locked(w) if w.contains(why)) || panic!("{e:?}, not {why}");
    let light = || vec![of("n", Some(Little))];
    assert_eq!(stands(Link::Here, there(Little), light(), false), Empty::Free("free"));
    assert_eq!(stands(Link::Here, vec![], vec![], false), Empty::Free("free"));
    assert!(matches!(stands(Link::Here, vec![], vec![of("n", None)], false), Empty::Free(w) if w.contains("nothing in line")));
    assert_eq!(stands(Link::Here, vec![], vec![of("n", Some(Whole))], false), Empty::Free("free"), "alone there, it may go");
    locked(stands(Link::Here, there(Little), vec![of("n", Some(Whole))], false), "needs all its memory");
    locked(stands(Link::Here, there(Card(CARD)), vec![of("n", Some(Card(0)))], false), "its graphics card does not hold");
    locked(stands(Link::Here, there(Card(1100)), vec![of("n", Some(Card(1901)))], false), "its graphics card does not hold");
    assert_eq!(stands(Link::Here, there(Card(1100)), vec![of("n", Some(Card(1900)))], false), Empty::Free("free"), "two light ones go together");
    assert_eq!(stands(Link::Here, there(Little), vec![of("n", Some(Card(CARD)))], false), Empty::Free("free"));
    assert_eq!(stands(Link::Here, there(Card(CARD)), vec![of("n", Some(Card(CARD))), of("m", Some(Little))], false), Empty::Free("free"), "the one that does not draw may go");
    assert_eq!(stands(Link::Here, there(Little), vec![of("n", Some(Whole)), of("m", Some(Little))], false), Empty::Free("free"), "the second may go");
    assert_eq!(stands(Link::Here, there(Whole), light(), false), Empty::Locked(ALONE.into()));
    locked(stands(Link::Full, there(Little), light(), false), "Slower");
    locked(stands(Link::Short, there(Little), light(), false), "memory");
    locked(stands(Link::Here, vec![], light(), true), "paused");
    for (link, why) in [(Link::Off, "no job"), (Link::Refuses, "paused"), (Link::Shut, "overview is not open"), (Link::Away(None), "out of reach")] {
        locked(stands(link, vec![], light(), false), why);
    }
}

/// A job it gave back stands among those done, where it ended there, with why; it is no turn that failed.
#[test]
fn a_job_it_gave_back_is_among_those_done() {
    let dir = folder("back");
    let line = format!(r#"{{"who":"weather","purpose":"The clouds, 7 min","asked":{0},"started":{0},"ended":{1},"away":true,"why":"it was cut off"}}"#, NOW - HOUR, NOW - MINUTE);
    std::fs::write(dir.join("laptop-back.jsonl"), format!("{line}\nbroken\n")).expect("written");
    let t = Reading::default().read(&dir, NOW);
    assert_eq!((t.back.len(), t.done.len(), t.past.len()), (1, 0, 0));
    let mut all = All::made();
    (all.turns.back, all.turns.done) = (t.back, vec![Done { ticket: Ticket::default(), ended: NOW, good: true, load: None }]);
    let v = all.view(NOW);
    assert_eq!(v.done.iter().map(|d| (d.laptop.is_some(), d.end.starts_with("given back"), d.tip.words(NOW).contains("gave it back, it was cut off"))).collect::<Vec<_>>(), [(false, false, false), (true, true, true)]);
    std::fs::remove_dir_all(&dir).ok();
}

/// What it is at before anything is built there, and between, is told in its own words.
#[test]
fn it_tells_what_it_sends_and_fetches() {
    use overview::read::steps::{Step, way};
    let mut t = Ticket { plan: vec!["build".into(), "test".into()], started: Some(NOW), now: "> Sending its files, 12 of 53 MB".into(), away: true, ..Ticket::default() };
    let says = |t: &Ticket| way(&[], t).map(|w| w.says);
    assert_eq!(says(&t).as_deref(), Some("Sending its files, 12 of 53 MB"));
    t.steps = vec![Step { kind: "build".into(), from: 9000, ..Step::default() }];
    t.now = "> Fetching code libraries".into();
    assert_eq!(says(&t).as_deref(), Some("Fetching code libraries, 1 of 2"));
    t.now = "world".into();
    assert_eq!(says(&t).as_deref(), Some("Building the land, 1 of 2"));
}

/// Its own overview says that it is open, every so often; that is all scripts/laptopThere.mjs goes by.
#[test]
fn it_says_that_it_is_open() {
    let dir = folder("open");
    let mut last = 0;
    let mut told = |now: i64| {
        overview::read::laptop::open(&dir, &mut last, now);
        std::fs::read_to_string(dir.join("overview-open.json")).unwrap_or_default()
    };
    assert_eq!([100_000, 101_000, 104_000].map(&mut told), [r#"{"at":100000}"#, r#"{"at":100000}"#, r#"{"at":104000}"#]);
    std::fs::remove_dir_all(&dir).ok();
}

/// Its header says whether the desktop is there, by its last call.
#[test]
fn it_says_whether_the_desktop_is_there() {
    let home = folder("joined");
    let turns = home.join("turns");
    std::fs::create_dir_all(&turns).expect("made");
    std::fs::write(turns.join("laptop.json"), r#"{"address":"192.0.2.1"}"#).expect("written");
    let now = overview::clock::now();
    let joined = |now: i64| Small::default().look(&Place::small(&home), now).far.expect("told").joined(now);
    assert!(matches!(joined(now), (false, w) if w.contains("not called this laptop yet")));
    std::fs::write(turns.join("desktop-called.json"), "{}").expect("written");
    assert!(joined(now + 60_000).0);
    assert!(matches!(joined(now + 5 * MINUTE), (false, w) if w.contains("ago")));
    // (A power cut, 2026-12-29: it had a job, and said "Connected" all along.)
    std::fs::write(turns.join("a.ticket"), format!(r#"{{"id":"a","who":"sea","asked":{now},"started":{now},"pid":1}}"#)).expect("written");
    assert!(!joined(now + 95_000).0, "whatever it does");
    assert!(!Far { link: Link::Away(None), ..Far::default() }.joined(now).0, "its own door is shut");
    std::fs::remove_dir_all(&home).ok();
}

/// Its switch, clicked where it stands on the turns' page, asks for the other; without a laptop there is none.
#[test]
fn it_is_switched_off_and_on_by_its_own_icon() {
    let mut all = All::made();
    let begin = Shown { page: Page::Turns, ..Shown::default() };
    let asked = |v: &View| {
        let at = |x: f32| clicks(v, &begin, x, 28..48).into_iter().flat_map(|s| s.asked).find_map(|a| if let pages::Asked::Laptop(on) = a { Some(on) } else { None });
        (3..70).map(|k| 10.0 * k as f32).find_map(at)
    };
    assert_eq!(asked(&all.view(NOW)), None);
    for (link, wants) in [(Link::Here, false), (Link::Away(None), false), (Link::Refuses, false), (Link::Shut, false), (Link::Off, true)] {
        all.turns.laptop = Some(Laptop { link, jobs: vec![] });
        assert_eq!(asked(&all.view(NOW)), Some(wants), "{link:?}");
    }
}

/// Its four figures stand in its card while it answers, a dash where it has not said; out of reach none does, whatever it said last (the owner, 2027-01-01: "live laptop stats").
#[test]
fn its_live_figures_stand_in_its_card() {
    use overview::read::far::{Card as Its, Dials};
    let mut all = All::made();
    let live = Dials { processor: 0.43, memory: [6.0, 16.0], card: Some(Its { load: 0.07, memory: [3.9, 4.0], heat: 60.0, watts: 45.0 }), ..Dials::default() };
    let mut seen = |link: Link, far: Option<Dials>| {
        all.turns.laptop = Some(Laptop { link, jobs: vec![] });
        let mut shown = Shown { page: Page::Turns, ..Shown::default() };
        shown.live.far = far;
        let all = texts(&all.view(NOW), &mut shown, [2000.0, 1100.0], None);
        ["CPU", "RAM", "GPU", "VRAM", "43 %", "38 %", "7 %", "98 %"].map(|w| all.iter().any(|(t, _)| t == w))
    };
    assert_eq!(seen(Link::Here, Some(live.clone())), [true; 8]);
    assert_eq!(seen(Link::Refuses, Some(live.clone())), [true; 8], "paused there, it is still seen");
    assert_eq!(seen(Link::Here, None), [true, true, true, true, false, false, false, false]);
    for link in [Link::Away(None), Link::Off, Link::Shut, Link::Asked] {
        assert_eq!(seen(link, Some(live.clone())), [false; 8], "{link:?}");
    }
}

/// Pointed at, it tells no heat of a graphics card that sleeps: that one says 0.
#[test]
fn a_card_asleep_tells_no_heat() {
    use overview::read::far::{Card as Its, Dials};
    let mut all = All::made();
    all.turns.laptop = Some(Laptop { link: Link::Here, jobs: vec![] });
    let v = all.view(NOW);
    let words = |heat: f32| {
        let live = Dials { card: Some(Its { load: 0.0, memory: [0.0, 4.0], heat, watts: 17.0 }), ..Dials::default() };
        overview::view::tips::laptop(v.far.as_ref().expect("the laptop"), Some(&live), NOW).words(NOW)
    };
    assert!(words(0.0).contains("Graphics card: 0 %, 17 W"), "{}", words(0.0));
    assert!(words(51.0).contains("Graphics card: 0 %, 51 °C, 17 W"), "{}", words(51.0));
}

/// The laptop's own overview: its job and those it did, by the files its side keeps as the turns are kept; nothing of the project's is looked for. Its page alone.
#[test]
fn the_laptop_s_own_shows_its_jobs_alone() {
    let home = folder("small");
    let turns = home.join("turns");
    std::fs::create_dir_all(&turns).expect("made");
    let now = overview::clock::now();
    std::fs::write(
        turns.join("a.ticket"),
        format!(r#"{{"id":"a","who":"sea","kind":"tests","purpose":"The sea's tests, 2 min","lasts":120000,"asked":{now},"started":{now},"pid":1}}"#),
    )
    .expect("written");
    std::fs::write(
        turns.join("done.jsonl"),
        format!("{{\"id\":\"b\",\"who\":\"land\",\"kind\":\"tests\",\"purpose\":\"The land\",\"asked\":{now},\"started\":{now},\"ended\":{now},\"code\":0}}\n"),
    )
    .expect("written");
    let v = Small::default().look(&Place::small(&home), now);
    assert!(v.small);
    assert_eq!((v.slots.len(), v.slots[0].doing.as_str(), v.done.len(), v.sessions.len()), (1, "The sea's tests, 2 min", 1, 0));
    // Its pause: it takes no more jobs, and takes them again.
    std::fs::write(turns.join("laptop.json"), r#"{"address":"192.0.2.1"}"#).expect("written");
    let shown = Shown { page: Page::Turns, ..Shown::default() };
    let asked = |v: &View| clicks(v, &shown, 2488.0, 8..16).into_iter().flat_map(|s| s.asked).find_map(|a| if let pages::Asked::Laptop(on) = a { Some(on) } else { None });
    for on in [false, true] {
        assert_eq!(asked(&Small::default().look(&Place::small(&home), now)), Some(on));
        switch(&turns, on, now).expect("written");
    }
    // Its modes, beside it: the one that holds is not asked for again.
    let modes = |v: &View| {
        let at = |x: f32| clicks(v, &shown, x, 8..16).into_iter().flat_map(|s| s.asked).find_map(|a| if let pages::Asked::Mode(m) = a { Some(m) } else { None });
        let mut all: Vec<_> = (105..124).filter_map(|k| at(20.0 * k as f32)).collect();
        all.dedup();
        all
    };
    let mut last = 0;
    overview::read::laptop::open(&turns, &mut last, now);
    assert_eq!(modes(&Small::default().look(&Place::small(&home), now)), [Mode::Slower, Mode::Slow]);
    overview::read::turns::pick(&turns, Mode::Slow, now).expect("picked");
    overview::read::laptop::open(&turns, &mut 0, now);
    assert_eq!(modes(&Small::default().look(&Place::small(&home), now)), [Mode::Slower, Mode::Normal]);
    // No other page is reached, by a key or a click on where their names would be.
    assert!((30..150).flat_map(|k| clicks(&v, &shown, 10.0 * k as f32, 3..5)).all(|s| s.page == Page::Turns));
    std::fs::remove_dir_all(&home).ok();
}

/// What it did stands with its icon among those done; what was done here has none.
#[test]
fn what_it_did_is_marked_among_those_done() {
    let mut all = All::made();
    let done = |away: bool| Done { ticket: Ticket { who: "plants".into(), away, started: Some(NOW - MINUTE), ..Ticket::default() }, ended: NOW, good: true, load: None };
    all.turns.done = vec![done(true), done(false)];
    assert_eq!(all.view(NOW).done.iter().map(|d| (d.laptop.is_some(), d.tip.words(NOW).contains("Laptop: did it"))).collect::<Vec<_>>(), [(false, false), (true, true)]);
}

/// In line, those that may go there have its icon too, and only those; one that goes alone says so.
#[test]
fn those_in_line_that_may_go_there_are_marked() {
    let mut all = All::made();
    let of = |id: &str, far: Option<Takes>| Ticket { id: id.into(), who: "sea".into(), asked: NOW, far, ..Ticket::default() };
    all.turns.next = vec![of("a", Some(Little)), of("b", None), of("c", Some(Whole)), of("d", Some(Card(CARD)))];
    let marks: Vec<_> = all.view(NOW).next.iter().map(|n| n.laptop).collect();
    assert!(matches!(marks[..], [Some(a), None, Some(c), Some(d)] if a != c && c.contains("all its memory") && d.contains("draw")), "{marks:?}");
}

/// A job's card says there what it says here: whose it is by its session's title, and for how long, as the desktop has it by now; those it did too.
#[test]
fn a_job_has_the_same_words_there_as_here() {
    let home = folder("same");
    let turns = home.join("turns");
    std::fs::create_dir_all(&turns).expect("made");
    let now = overview::clock::now();
    let begun = now - 2 * MINUTE;
    let purpose = "2 of 2, before the hand-over: places, stones; 10 min";
    let own = format!(r#"{{"id":"a","who":"plants","whose":"World - Plant generator","kind":"tests","plan":["build","test"],"purpose":"{purpose}","lasts":600000,"tested":600000,"asked":{begun},"started":{begun}}}"#);
    std::fs::write(turns.join("a.ticket"), &own).expect("written");
    std::fs::write(turns.join("done.jsonl"), format!("{},\"ended\":{now},\"code\":0}}\n", own.trim_end_matches('}'))).expect("written");
    std::fs::write(turns.join("desktop-says.json"), format!(r#"{{"a":{{"at":{now},"lasts":780000}}}}"#)).expect("written");
    let there = Small::default().look(&Place::small(&home), now);
    let mut all = All::made();
    let title = all.sessions.iter().find(|s| !s.called.is_empty()).map(|s| (s.called.clone(), s.title.clone()));
    let (who, title) = title.unwrap_or(("plants".into(), "Plants".into()));
    let job = Ticket { id: "a".into(), who, kind: "tests".into(), plan: vec!["build".into(), "test".into()], purpose: purpose.into(), lasts: Some(780_000), tested: Some(600_000), away: true, started: Some(begun), ..Ticket::default() };
    all.turns.laptop = Some(Laptop { link: Link::Here, jobs: vec![job] });
    let here = all.view(now).far.expect("told").slots.remove(0);
    let one = &there.slots[0];
    assert_eq!((&one.doing, one.usual, &one.tip.what, one.heavy, one.job), (&here.doing, here.usual, &here.tip.what, here.heavy, here.job));
    assert_eq!((one.who.as_str(), there.done[0].who.as_str(), here.who), ("World - Plant generator", "World - Plant generator", title));
    std::fs::remove_dir_all(&home).ok();
}

/// On a job's card, here or there, what it is at stops before how long it should take, however long that is said (the owner's picture, 2026-12-30: "bounded" under "for 21min to 1h 16min").
#[test]
fn what_a_job_is_at_is_not_written_over_its_time() {
    let mut all = All::made();
    let now = overview::clock::now();
    let job = |id: &str, long: i64, away: bool| Ticket {
        id: id.into(),
        who: "World - Better land and its caves".into(),
        purpose: "Rock arches' hand-over tests, 4 of 4: landings, woods, memory, the editor, and what is under them".into(),
        plan: vec!["build".into(), "test".into()],
        now: "> Testing the editor, 2 of 2: bounded, and all the others that come after it".into(),
        tested: Some(long * MINUTE),
        lasts: Some(long * MINUTE),
        started: Some(now - 13 * MINUTE - i64::from(id.as_bytes()[0])),
        away,
        ..Ticket::default()
    };
    all.turns.running = vec![job("a", 43, false), job("b", 9, false)];
    all.turns.laptop = Some(Laptop { link: Link::Here, jobs: vec![job("c", 43, true), job("d", 75, true)] });
    let v = all.view(now);
    for size in [[1400.0, 900.0], [1920.0, 1080.0], [2560.0, 1400.0]] {
        let words = texts(&v, &mut Shown { page: Page::Turns, ..Shown::default() }, size, None);
        assert_eq!(words.iter().filter(|w| w.0.ends_with("(estimated)")).count(), 4, "{size:?}");
        assert!(words.iter().any(|w| w.0.starts_with("Testing the editor")), "{size:?}");
        for (a, time) in words.iter().filter(|w| w.0.ends_with("(estimated)")) {
            for (b, r) in words.iter().filter(|w| w.0 != *a) {
                assert!(!time.shrink(1.0).intersect(r.shrink(1.0)).is_positive(), "{size:?}: \"{b}\" over \"{a}\", {r:?} {time:?}");
            }
        }
    }
}
