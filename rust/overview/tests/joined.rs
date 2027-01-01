//! The line held open between the two overviews (`read/joined.rs`), its other side the laptop's own script, run here.
use std::path::{Path, PathBuf};
use std::process::Command;

use overview::clock::now;
use overview::live::{Card, Live, Point};
use overview::read::far::{self, look, tell};
use overview::read::heat::Heat;
use overview::read::joined::{Line, there};
use overview::read::laptop::{Asking, Link, Said, as_there, silent};
use overview::read::turns::Ticket;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("overview-joined-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(dir.join("turns")).expect("made");
    dir
}
/// Looks as the overview does, until it is so.
fn until(what: &str, mut is: impl FnMut() -> bool) {
    let end = now() + 40_000;
    while !is() {
        assert!(now() < end, "{what}");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
fn told(dir: &Path) -> Option<(Vec<String>, bool)> {
    there(dir, now()).filter(|t| t.holds).map(|t| (t.jobs, t.paused))
}

/// The laptop's jobs, the turns' pause and the laptop's own reach the other side by themselves; closed, it is asked as before.
#[test]
fn each_side_hears_what_is_new() {
    let (here, home) = (folder("here"), folder("home"));
    let (dir, far) = (here.join("turns"), home.join("turns"));
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/laptopThere.mjs"), home.join("there.mjs")).expect("its side");
    std::fs::write(far.join("overview-open.json"), "{}").expect("written");
    let job = |id: &str, more: &str| std::fs::write(dir.join(format!("{id}.ticket")), format!(r#"{{"id":"{id}","who":"sea","asked":1,"lasts":9000{more}}}"#)).expect("written");
    job("1-a", r#","away":true,"started":2"#);
    job("2-b", r#","started":2"#);
    let mut line = Line::default();
    let keep = |line: &mut Line| {
        std::fs::write(far.join("overview-open.json"), "{}").ok();
        line.keep(&dir, now(), || {
            let mut c = Command::new("node");
            c.arg(home.join("there.mjs")).arg("joined");
            Some(c)
        })
    };
    let mut new = 0;
    until("its job is told there", || {
        new += u8::from(keep(&mut line));
        told(&far) == Some((vec!["1-a".into()], false)) && line.said() == Some(Said::Yes)
    });
    assert!((1..=2).contains(&new), "a look for what is new alone: {new}");
    // It begins one more there, being written at a look; the turns are paused here; the laptop is, there.
    std::fs::write(dir.join("1-a.ticket"), "{").expect("written");
    job("2-b", r#","away":true,"started":2"#);
    std::fs::write(dir.join("paused.json"), "{}").expect("written");
    std::fs::write(far.join("laptop-off.json"), "{}").expect("written");
    until("both are told", || {
        keep(&mut line);
        told(&far) == Some((vec!["1-a".into(), "2-b".into()], true)) && line.said() == Some(Said::No)
    });
    let says = std::fs::read_to_string(dir.join("laptop-says.json")).expect("for the turns that wait");
    assert!(says.contains(r#""opens":"no""#), "{says}");
    // What the laptop's processor and the rest are at comes by the same line; ten seconds later it is told no more.
    let p = Point { processor: 0.5, card: 0.25, ..Point::default() };
    let card = Some(Card { name: "A card".into(), memory: [1.0, 4.0], heat: 60, watts: 45 });
    let live = Live { points: vec![p], memory: [6.0, 16.0], card, heat: Some(Heat { heat: 71.0, watts: None }), ..Live::default() };
    assert_eq!(look(&dir, now()), None);
    until("its figures come", || {
        tell(&far, &live);
        keep(&mut line);
        look(&dir, now()).is_some()
    });
    let card = Some(far::Card { load: 0.25, memory: [1.0, 4.0], heat: 60.0, watts: 45.0 });
    assert_eq!(look(&dir, now()), Some(far::Dials { processor: 0.5, heat: Some(71.0), watts: None, memory: [6.0, 16.0], card }));
    assert_eq!(look(&dir, now() + 11_000), None);
    // Switched off here, it is let go of: the other side knows.
    std::fs::write(dir.join("laptop-off.json"), "{}").expect("written");
    until("it is closed", || {
        keep(&mut line);
        told(&far).is_none()
    });
    assert_eq!(line.said(), None);
    drop(line);
    for d in [here, home] {
        std::fs::remove_dir_all(d).ok();
    }
}

/// By the line it is told at once, not asked; and there only what the desktop has is shown, whatever another job's file still says (2026-12-31: a second job there that this side had not).
#[test]
fn the_desktop_s_list_is_what_the_laptop_shows() {
    let home = folder("shown");
    let dir = home.join("turns");
    std::fs::write(dir.join("laptop.json"), r#"{"host":"l","address":"192.0.2.1","folder":"D:/x"}"#).expect("written");
    let mut asks = Asking::default();
    let mut says = |said| {
        asks.joined = Some(said);
        asks.look(&dir, &[], 1)
    };
    assert_eq!([says(Said::No), says(Said::Yes)], [Some(Link::Refuses), Some(Link::Here)]);
    assert!(asks.line(&dir).is_some() && Asking::default().line(&dir).is_none(), "only where it answered");

    let at = now();
    let jobs = |line| {
        let mut all: Vec<Ticket> = ["a", "ghost"].map(|id| Ticket { id: id.into(), ..Ticket::default() }).to_vec();
        as_there(&dir, &mut all, Option::as_ref(&line));
        all.len()
    };
    assert_eq!((jobs(there(&dir, at)), silent(&dir, None, at)), (2, Some(None)));
    std::fs::write(dir.join("desktop-joined.json"), format!(r#"{{"at":{at},"jobs":["a"],"paused":true}}"#)).expect("written");
    let line = there(&dir, at);
    assert_eq!((silent(&dir, line.as_ref(), at), jobs(line)), (None, 1));
    // It says nothing for a quarter of a minute: it is gone, and what the files tell is all there is.
    let later = there(&dir, at + 20_000);
    assert!(matches!(silent(&dir, later.as_ref(), at + 20_000), Some(Some(_))));
    assert_eq!(jobs(later), 2);
    std::fs::remove_dir_all(&home).ok();
}
