//! What a window tells while all is being read (the owner, 2026-12-30: "Overviewer takes a lot of time to open up").
use std::sync::mpsc::channel;
use std::time::Duration;

use overview::read::Come;
use overview::read::place::Place;
use overview::reader;

/// The turns at once, the rest as it comes; one that takes another's place is told all in one, that one being shown meanwhile.
#[test]
fn the_turns_are_told_before_the_rest_is_read() {
    let home = std::env::temp_dir().join(format!("overview-opening-{}", std::process::id()));
    std::fs::create_dir_all(home.join("turns")).expect("made");
    let ticket = serde_json::json!({ "id": "1", "who": "sea", "pid": std::process::id(), "asked": overview::clock::now(), "words": "its waves" });
    std::fs::write(home.join("turns/1.ticket"), ticket.to_string()).expect("written");
    let file = |n: &str| home.join(n);
    let place = Place { repo: home.clone(), turns: file("turns"), told: file("told"), issues: file("issues"), web: file("web"), app: file("app"), records: file("records"), own: true, ..Place::default() };
    for patient in [false, true] {
        let (ask, asked) = channel();
        let (send, views) = channel();
        let place = place.clone();
        let reads = std::thread::spawn(move || reader::run(&place, patient, &asked, |v| send.send((v.come, v.next.len() + v.slots.len())).expect("heard")));
        let mut told = Vec::new();
        while told.last().is_none_or(|(come, _)| *come < Come::All) {
            told.push(views.recv_timeout(Duration::from_secs(60)).expect("another, till all has come"));
        }
        drop(ask);
        reads.join().expect("it ends with its window");
        assert_eq!(told[0], (if patient { Come::All } else { Come::Turns }, 1));
        assert!(told.is_sorted_by_key(|(come, _)| *come), "{told:?}");
    }
    std::fs::remove_dir_all(&home).ok();
}
