//! What is read of the game's runs: a log as it is written, one that failed, those kept.
use overview::read::runs::{End, Reading};

use super::*;

/// A run's own log, two seconds a line, read on as it is written; and the log of a report from before there was one.
#[test]
fn a_run_of_the_game_is_read_from_its_log_as_it_is_written() {
    const GB: u64 = 1 << 30;
    let at = overview::clock::now() - 60_000;
    let f = Folder::new("runs");
    let stretch = |t: f64, frames: u32, sky: f64| {
        format!(
            "{}\n",
            json!({"t": t, "for": 2.0, "frames": frames, "longest": 20.0 + t, "world": "3000", "high": 1.7, "foot": true,
        "times": [[10.0, frames - 1], [20.0 + t * 10.0, 1]], "card": [["sky", sky], ["the land", 3.0]], "work": 2.5, "wait": 1.0, "cpu": [["drawn", 4.0]], "ram": [2 * GB, 32 * GB], "vram": [GB, 8 * GB]})
        )
    };
    let head = format!("{}\n{}\n", json!({"at": at, "t": 1.0, "who": "a trial", "size": [1600, 900], "facts": {"world": "3000", "card": "one"}}), json!({"t": 4.5, "first": true}))
        + &stretch(6.5, 4, 90.0)
        + &format!("{}\n", json!({"t": 6.6, "late": 900.0, "of": [["pages", 890.0]]}))
        + &stretch(12.5, 60, 30.0);
    let name = ".claude/worktrees/sea/rust/logs/runs/1.jsonl";
    let last = stretch(18.5, 40, 3.0);
    let (whole, cut) = last.split_at(30);
    f.write(name, &(head.clone() + &stretch(16.5, 120, 1.0) + whole));
    f.write(
        ".claude/worktrees/old/rust/logs/fault-1.txt",
        "Stargate Galaxy, a fault\nfault: the run did not end\nafter: 40.0 s\nworld: 7\ncard: two\nlog:\n      \
2.100 s  3 frames a second, the land 80.0 ms, 1.7 m up, on foot\n      12.000 s  9 frames a second, the land 80.0 ms, 1.7 m up, on foot\n      12.500 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n      13.000 s  60 frames a second, the land 4.0 ms, 2.5 km up\n      13.100 s  the card was lost\n",
    );
    f.write(".claude/worktrees/old/rust/logs/fault-2.txt", "Stargate Galaxy, a fault\nfault: one\nafter: 1.0 s\nlog:\n");
    let mut r = Reading::default();
    let now = overview::clock::now();
    let kept = f.0.join("runs.jsonl");
    let all = r.read(&f.0, &kept, true, now).to_vec();
    assert_eq!(all.len(), 2, "one that tells of no frame is left out");
    let sea = all.iter().find(|r| r.tree == "sea").expect("its run");
    assert_eq!(
        (sea.points.len(), sea.first, sea.at, sea.world.as_str(), sea.size, sea.end),
        (1, Some(4.5), at - 1000, "3000", [1600, 900], End::None),
        "a line cut short waits for its end; what came before the world was settled counts for nothing"
    );
    assert_eq!((sea.points[0].rate, sea.points[0].card, sea.points[0].ram, sea.points[0].vram), (60.0, 4.0, 2.0, 1.0));
    let old = all.iter().find(|r| r.tree == "old").expect("its report");
    assert_eq!((old.old, old.points.len(), old.rate(), old.points[1].high, old.points[0].foot, old.said.len()), (true, 2, 45.0, 2500.0, true, 1));

    let late = json!({"t": 19.0, "late": 312.0, "of": [["pages", 250.0]]});
    f.write(name, &(head + &stretch(16.5, 120, 1.0) + whole + cut + &format!("{late}\n{}\n", json!({"t": 19.5, "end": true}))));
    let all = r.read(&f.0, &kept, false, now).to_vec();
    let sea = all.iter().find(|r| r.tree == "sea").expect("its run");
    assert_eq!((sea.points.len(), sea.rate(), sea.longest, sea.end), (2, 40.0, 312.0, End::Well));
    assert_eq!(sea.card, [("the land".to_string(), 3.0), ("sky".to_string(), 1.5)], "a mean over its frames, the greatest first");
    assert_eq!((sea.late[0].took, sea.late[0].of[0].0.as_str(), sea.lates()), (312.0, "pages", 1));
    assert_eq!(sea.rates().map(|r| r.map(f32::round)), [Some(40.0), Some(5.0), Some(5.0)], "its frames' own times, both stretches of them");

    // Over, it is kept: its checkout may go. It is told the same, by this reading and by one begun anew.
    assert!(!kept.exists(), "none is over yet");
    let was = sea.clone();
    let told = |all: &[std::sync::Arc<overview::read::runs::Run>]| {
        let r = all.iter().find(|r| r.tree == "sea").expect("kept").clone();
        assert_eq!((r.as_ref(), &r.times, &r.late, &r.card, &r.facts, &r.points), (was.as_ref(), &was.times, &was.late, &was.card, &was.facts, &was.points));
        assert_eq!((r.first, r.size, r.world.as_str(), r.time, r.longest), (was.first, was.size, "3000", was.time, was.longest));
        all.len()
    };
    let later = now + 60_000;
    assert_eq!(told(r.read(&f.0, &kept, true, later)), 2);
    assert_eq!(told(r.read(&f.0, &kept, true, later + 1)), 2);
    let page = std::fs::read_to_string(&kept).expect("kept");
    assert_eq!(page.lines().count(), 2, "each once");
    std::fs::remove_dir_all(f.0.join(".claude")).expect("the checkouts gone");
    assert_eq!(told(Reading::default().read(&f.0, &kept, true, later)), 2);
    assert_eq!(std::fs::read_to_string(&kept).expect("still there"), page);
}

/// A run that stopped on a fault says so in its own log, and what it tells of what was done is no fault of the reading's.
#[test]
fn a_run_that_failed_is_told_as_one() {
    let f = Folder::new("failed");
    let now = overview::clock::now();
    let lines = [
        json!({"at": now, "t": 0.0, "who": "a trial", "size": [1600, 900], "facts": {"world": "3000", "card": "one"}}),
        json!({"first": true, "t": 0.1}),
        json!({"computer": {"threads": 16}, "version": "0.1.0", "fresh": true, "t": 0.1}),
        json!({"settings": {"graphics.trees": "Low"}, "t": 0.2}),
        json!({"loaded": 9.0, "world": "3000", "steps": [["its trees", 0.0, 9.0]], "t": 9.0}),
        json!({"did": "taken off", "t": 12.0}),
        json!({"t": 14.0, "for": 2.0, "frames": 100, "world": "3000"}),
        json!({"fault": "Stargate Galaxy, a fault", "t": 15.0}),
        json!({"end": false, "how": "a fault", "t": 15.0}),
    ]
    .map(|l| l.to_string() + "\n")
    .concat();
    f.write(".claude/worktrees/sea/rust/logs/runs/1.jsonl", &lines);
    // (The one that may be sent is the same run told again.)
    f.write(".claude/worktrees/sea/rust/logs/sent/1.jsonl", &lines);
    let all = Reading::default().read(&f.0, &f.0.join("runs.jsonl"), true, now).to_vec();
    assert_eq!(all.iter().map(|r| (r.end, r.points.len(), r.frames)).collect::<Vec<_>>(), [(End::Fault, 1, 100.0)]);
}

/// Two reports of one run are one; and what is kept stays within its bounds while the overview is open, not only as it starts.
#[test]
fn the_runs_kept_are_the_newest_and_each_once() {
    use overview::read::kept::{MANY, MOST};
    let f = Folder::new("many");
    let now = overview::clock::now();
    let kept = f.0.join("runs.jsonl");
    let line = |k: usize| json!({"path": format!("Q:/{k}.jsonl"), "at": k, "last": k + 1, "from": 0.0, "points": [[1.0, 60.0, 60.0]]}).to_string() + "\n";
    f.write("runs.jsonl", &(0..MANY).map(line).collect::<String>());
    let report = |after: &str, more: &str| format!("Stargate Galaxy, a fault\nfault: one\nafter: {after} s\nworld: 7\nlog:\n      1.000 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n      12.000 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n{more}");
    f.write(".claude/worktrees/old/rust/logs/fault-1.txt", &report("1.0", ""));
    f.write(".claude/worktrees/old/rust/logs/fault-2.txt", &report("1.0", "      13.000 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n"));
    let mut r = Reading::default();
    let all = r.read(&f.0, &kept, true, now).to_vec();
    assert_eq!((all.len(), all.iter().filter(|r| r.old).map(|r| r.points.len()).collect::<Vec<_>>()), (MOST + 1, vec![2]), "the longer of the two");
    for k in 0..MANY - MOST {
        f.write(&format!(".claude/worktrees/sea/rust/logs/runs/{k}.jsonl"), &format!("{}\n{}\n", json!({"at": now, "t": 0.0, "first": true}), json!({"t": 14.0, "for": 2.0, "frames": 100})));
    }
    r.read(&f.0, &kept, true, now + 60_000);
    let lines = |f: &std::path::Path| std::fs::read_to_string(f).expect("kept").lines().count();
    assert!(lines(&kept) <= MOST, "{} lines kept", lines(&kept));
    let was = lines(&kept);
    r.read(&f.0, &kept, true, now + 60_001);
    assert_eq!(lines(&kept), was, "those let go are not taken up again");
}
