//! What waits though a turn is free, as scripts/turnRest.mjs has it: timings by day, for the night; a third job that builds beside two (the owner, 2026-12-26: "Build both").
use overview::read::turns::{BUILDS, Done, GATHER_MS, Mode, Reading, Ticket, building, compiles, door_closed, queue, starts};
use overview::read::steps::Step;
use serde_json::json;

fn ticket(id: &str, asked: i64, started: Option<i64>) -> Ticket {
    Ticket { id: id.into(), who: id.into(), what: id.into(), asked, started, ..Ticket::default() }
}
fn builds(id: &str, asked: i64, started: Option<i64>) -> Ticket {
    Ticket { plan: vec!["build".into(), "test".into()], ..ticket(id, asked, started) }
}

#[test]
fn the_scripts_say_the_same() {
    let script = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/turnRest.mjs")).expect("scripts/turnRest.mjs");
    assert!(script.contains(&format!("export const BUILDS = {BUILDS};")));
    // (The hours stand in the words of the page and of a row.)
    assert!(script.contains("export const NIGHT = [0, 7];"));
    let line = include_str!("../src/pages/line.rs");
    assert!(overview::pages::help(overview::pages::Page::Turns).contains("0:00 to 7:00") && line.contains("0:00 to 7:00"));
}

/// It stands behind all the others and holds none of them, however long it has waited, until the owner puts it first; what it waited is told from the night on.
#[test]
fn a_timing_waits_for_the_night() {
    let timing = Ticket { timing: true, night: true, ..ticket("t", 1, None) };
    let late = 1 + 5 * GATHER_MS;
    let all = [ticket("a", 1, Some(1)), timing.clone(), ticket("b", 9, None)];
    assert!(!door_closed(&all, late, false) && !door_closed(&all, late, true));
    let ids = |all: &[Ticket]| queue(all, late, Mode::Normal).into_iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!(ids(&all), ["b", "t"]);
    assert_eq!(starts(&all[..1], &[ticket("b", 9, None), timing.clone()], &[], late, Mode::Normal)[1], None);
    let put = Ticket { put: Some(0), ..timing.clone() };
    let first = [all[0].clone(), put, all[2].clone()];
    assert!(door_closed(&first, late, false));
    assert_eq!(ids(&first), ["t", "b"]);
    assert!(door_closed(&[Ticket { night: false, ..timing }, all[0].clone()], late, false), "the night has come");

    let dir = std::env::temp_dir().join(format!("overview-waits-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let now = overview::clock::now();
    let ran = |rested: serde_json::Value| json!({"who": "load", "timing": true, "asked": now - 9900, "started": now - 1000, "ended": now - 500, "code": 0, "rested": rested});
    std::fs::write(dir.join("done.jsonl"), format!("{}\n{}\n", ran(json!(null)), ran(json!(now - 2000)))).expect("done.jsonl");
    std::fs::write(dir.join("t.ticket"), json!({"id": "t", "who": "load", "timing": true, "asked": now - 5 * GATHER_MS, "rests": true, "rested": now}).to_string()).expect("a ticket");
    let read = Reading::default().read(&dir, now);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(read.past.iter().map(|p| p.started - p.asked).collect::<Vec<_>>(), [8900, 1000]);
    assert!(read.next[0].rests() && read.gather.is_none());
}

/// One that runs builds by the step it is at, one that waits by what its scripts say.
#[test]
fn a_third_that_builds_starts_once_one_of_two_is_over() {
    let at = |kind: &str, t: Ticket| Ticket { steps: vec![Step { kind: kind.into(), ..Step::default() }], ..t };
    let on = builds("a", 0, Some(0));
    let all = [on.clone(), at("check", on.clone()), at("test", on.clone()), Ticket { kept: true, ..on.clone() }, Ticket { brief: true, ..builds("b", 1, None) }, ticket("c", 1, None)];
    assert_eq!(all.each_ref().map(compiles), [true, true, false, false, false, false]);
    let two = [on, builds("b", 0, Some(0))];
    assert!(building(&two) && !building(&two[..1]));
    let done: Vec<Done> = [("a", 100), ("b", 60), ("c", 30), ("d", 20), ("e", 10)].map(|(who, long)| Done { ticket: ticket(who, 0, Some(0)), ended: long, good: true, load: None }).into();
    let next = [builds("c", 1, None), ticket("d", 2, None), builds("e", 3, None)];
    // c once b is over, d at once in the third place, e in the place d leaves, once c is over.
    assert_eq!(starts(&two, &next[..2], &done, 10, Mode::Normal), [Some(60), Some(10)]);
    let first = [Ticket { put: Some(0), ..next[0].clone() }];
    assert_eq!(starts(&two, &first, &done, 10, Mode::Normal), [Some(10)], "put first by hand");
    assert_eq!(starts(&[at("test", two[0].clone()), two[1].clone()], &next, &done, 10, Mode::Normal)[0], Some(10));
}
