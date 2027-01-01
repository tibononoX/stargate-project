//! The friends' runs, from made-up ones laid as scripts/players.mjs brings them.
use std::path::Path;

use overview::read::players::{Reading, plain, told};
use overview::read::runs::End;

use super::*;

const AT: i64 = 1_790_000_000_000;

fn lines(all: &[Value]) -> String {
    all.iter().map(|l| format!("{l}\n")).collect()
}
fn stretch(t: f64, gb: u64) -> Value {
    json!({"t": t, "for": 10.0, "frames": 600, "longest": 20.0, "world": "3000", "high": 1.7, "foot": true, "times": [[16.7, 599], [20.0, 1]],
        "card": [["sky", 1.0]], "work": 2.5, "wait": 1.0, "cpu": [["drawn", 4.0]], "ram": [gb << 30, 32u64 << 30]})
}

#[test]
fn a_friend_s_run_tells_its_computer_what_was_done_and_what_failed() {
    let page = lines(&[
        json!({"t": 0.1, "at": 5, "who": "somebody", "size": [1600, 900], "facts": {"card": "NVIDIA GeForce RTX 9999, Dx12", "world": "3000"}}),
        json!({"t": 0.2, "computer": {"processor": "Made-up 5"}, "version": "0.1.0", "fresh": true}),
        json!({"t": 0.3, "settings": {"graphics.quality": "High"}}),
        json!({"t": 0.4, "first": true}),
        json!({"t": 9.0, "loaded": 8.5, "world": "3000", "steps": []}),
        json!({"t": 15.0, "did": "a dial begun"}),
        stretch(30.0, 4),
        json!({"t": 31.0, "set": {"graphics.quality": "Low"}}),
        json!({"t": 32.0, "set": {"game.hints": false}}),
        json!({"t": 33.0, "fault": "Stargate Galaxy, a fault\nfault: no room at water.rs:12:5\nworld: 3000\n"}),
        stretch(40.0, 5),
        json!({"t": 41.0, "end": false, "how": "a fault"}),
        json!({"closed": 101}),
    ]) + "{\"t\": 42, \"cut sh";
    let (run, more) = told(&page, Path::new("x/live-1.jsonl"), AT);
    assert_eq!((run.at, run.last, run.end, run.points.is_empty()), (AT, AT + 41_000, End::Fault, false), "by its name's time, whatever its own clock said");
    assert_eq!((more.version.as_str(), more.fresh, more.processor.as_str(), more.how.as_str(), more.closed), ("a0.1.0", true, "Made-up 5", "a fault", Some(101)));
    assert_eq!((more.levels.join(" "), more.did.len(), more.loads[0].took, more.loads[0].gate), ("High Low".into(), 1, 8.5, false));
    assert!(more.faults[0].1.contains('\n') && more.faults[0].1.contains("water.rs:12:5"), "a report keeps its lines: {:?}", more.faults);
    assert_eq!((more.most(), more.memory), (5.0, 32.0));
    assert!(run.facts.contains(&("Quality", "High, then Low".into())), "{:?}", run.facts);
}

/// What comes is a stranger's: words alone, no longer than they should be, and no figure that breaks what counts them.
#[test]
fn a_stranger_s_words_are_plain_and_their_figures_bounded() {
    assert_eq!(plain("  Jo\u{202e}e\u{7}\u{200b}\n\t ", 24, false), "Joe");
    assert_eq!(plain(&"a".repeat(90), 24, false).len(), 24);
    assert_eq!(plain("a\nb\r", 9, true), "a\nb");
    let page = lines(&[
        json!({"t": 1e300, "did": "x".repeat(9000)}),
        json!({"t": -5, "for": 10.0, "frames": 1e300, "times": [[1e12, 5], [16.7, 100], [5.0, 1e18], ["a", {}], null], "world": {"a": 1}, "ram": ["a"], "card": 7}),
        json!({"t": [], "fault": ["no words"], "closed": "x", "end": 7, "loaded": 1e40, "computer": 3}),
        json!([1, 2]),
        json!(null),
    ]);
    let (run, more) = told(&page, Path::new("x"), AT);
    assert!(more.did[0].1.len() == 300 && more.lasted <= 604_800.0 && run.last - AT <= 604_800_000);
    assert!(run.rates().iter().flatten().all(|r| r.is_finite()));
}

/// Only what the site lists is read, by names that are a code and a time; what it has no more is forgotten here at once.
#[test]
fn what_the_site_has_no_more_is_forgotten() {
    let f = Folder::new("players");
    let name = |k: i64| format!("live-{}", AT + k);
    let list = |at: i64, code: &str, runs: &[String]| {
        let runs: Vec<Value> = runs.iter().map(|r| json!({"run": r, "whole": true, "at": at})).collect();
        json!({"at": at, "players": [{"code": code, "name": "Jo\u{202e}", "runs": runs}]}).to_string()
    };
    for k in 0..2 {
        f.write(&format!("AAA-111/{}.jsonl", name(k)), &lines(&[json!({"t": 0.4, "first": true}), stretch(30.0, 4)]));
    }
    f.write("secret.jsonl", &lines(&[stretch(30.0, 4)]));
    let mut r = Reading::default();
    assert!(!r.read(&f.0) && r.told().players.is_empty(), "nothing was ever brought");
    f.write("list.json", &list(1, "AAA-111", &[name(0), name(1), "../secret".into(), name(7)]));
    assert!(r.read(&f.0) && !r.read(&f.0), "read once");
    let of = &r.told().players[0];
    assert_eq!((of.name.as_str(), of.runs.iter().map(|r| r.run.at - AT).collect::<Vec<_>>()), ("Jo", vec![1, 0]), "the newest first, no other file followed");
    f.write("list.json", &list(20, "AAA-111", &[name(1)]));
    assert!(r.read(&f.0) && r.told().players[0].runs.len() == 1 && r.told().at == 20);
    f.write("list.json", &list(300, "..", &[name(1)]));
    assert!(r.read(&f.0) && r.told().players.is_empty(), "a folder that is no code is not opened");
}
