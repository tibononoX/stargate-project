//! The laptop's place, over the network (the owner, 2026-12-29: "show a separate "over network" turn slot, with its status"), and its own small overview.
use overview::read::laptop::{Asking, Laptop, Link, switch};
use overview::read::place::Place;
use overview::read::turns::Reading;
use overview::reader::Small;
use overview::view::laptop::Stands;

use super::pages_of::clicks;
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
        [(false, 1), (true, 2), (false, 3), (true, 4), (false, 5), (false, 6), (false, 7), (true, 8)].map(|(yes, at)| a.answered(yes, at)),
        [Link::Away(None), Link::Here, Link::Here, Link::Here, Link::Here, Link::Away(Some(6)), Link::Away(Some(6)), Link::Here]
    );
}

/// Its job takes no turn of this computer; no file that tells of it, no such place; switched off by the owner, and on again.
#[test]
fn its_job_is_apart_from_the_turns() {
    let dir = folder("apart");
    let put = |id: &str, more: &str| {
        std::fs::write(dir.join(format!("{id}.ticket")), format!(r#"{{"id":"{id}","who":"{id}","kind":"tests","purpose":"The {id}, 2 min","asked":{NOW},"started":{NOW}{more}}}"#))
            .expect("written")
    };
    put("here", "");
    let read = || Reading::default().read(&dir, NOW);
    assert_eq!(read().laptop, None);
    put("far", r#","away":true"#);
    let t = read();
    assert_eq!((t.running.len(), t.laptop.as_ref().and_then(|l| l.job.as_ref()).map(|j| j.id.as_str())), (1, Some("far")));
    assert_eq!(t.at_work().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["here", "far"]);
    std::fs::remove_file(dir.join("far.ticket")).expect("over");
    // (An address nobody has: nothing is reached by a test.)
    std::fs::write(dir.join("laptop.json"), r#"{"host":"l","address":"192.0.2.1","folder":"D:/x"}"#).expect("written");
    assert_eq!(read().laptop, Some(Laptop { link: Link::Asked, job: None }));
    switch(&dir, false, NOW).expect("written");
    assert_eq!(read().laptop.map(|l| l.link), Some(Link::Off));
    switch(&dir, true, NOW).expect("taken away");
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
    let mut told = |link: Link, job: Option<Ticket>, paused: Option<i64>| {
        (all.turns.laptop, all.turns.paused) = (Some(Laptop { link, job }), paused);
        let v = all.view(NOW);
        let f = v.far.clone().expect("told");
        (f.stands(), f.name(), f.words(NOW), v.slots.len(), v.cards.iter().find(|c| c.title == "Plants").map(|c| c.doing))
    };
    let (stands, name, words, slots, plants) = told(Link::Here, Some(job.clone()), None);
    assert_eq!((stands, name, words.as_str(), slots, plants), (Stands::Ready, "Connected", "The leaves", 1, Some(Doing::Turn)));
    assert_eq!(told(Link::Here, None, None).2, "free, for the next tests that can go there");
    assert_eq!(told(Link::Here, None, Some(NOW)).2, "paused");
    let gone = told(Link::Away(Some(NOW - 5 * MINUTE)), None, None);
    assert_eq!((gone.0, gone.1), (Stands::Gone, "Not connected"));
    assert!(gone.2.starts_with("for 5"), "{}", gone.2);
    assert_eq!(told(Link::Off, None, None).0, Stands::Off);
}

/// Its switch, clicked where it stands on the turns' page, asks for the other; without a laptop there is none.
#[test]
fn it_is_switched_off_and_on_by_its_own_icon() {
    let mut all = All::made();
    let begin = Shown { page: Page::Turns, ..Shown::default() };
    let asked = |v: &View| {
        let at = |x: f32| clicks(v, &begin, x, 28..48).into_iter().flat_map(|s| s.asked).find_map(|a| if let pages::Asked::Laptop(on) = a { Some(on) } else { None });
        (20..70).map(|k| 10.0 * k as f32).find_map(at)
    };
    assert_eq!(asked(&all.view(NOW)), None);
    for (link, wants) in [(Link::Here, false), (Link::Away(None), false), (Link::Off, true)] {
        all.turns.laptop = Some(Laptop { link, job: None });
        assert_eq!(asked(&all.view(NOW)), Some(wants), "{link:?}");
    }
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
    assert_eq!((v.slots.len(), v.slots[0].doing.as_str(), v.done.len(), v.sessions.len()), (1, "The sea's tests", 1, 0));
    // No other page is reached, by a key or a click on where their names would be.
    let shown = Shown { page: Page::Turns, ..Shown::default() };
    assert!((30..150).flat_map(|k| clicks(&v, &shown, 10.0 * k as f32, 3..5)).all(|s| s.page == Page::Turns));
    std::fs::remove_dir_all(&home).ok();
}
