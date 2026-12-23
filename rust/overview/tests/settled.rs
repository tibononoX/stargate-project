//! What the game's telemetry counts: play alone, once a world is settled.
use overview::clock::now;
use overview::read::runs::Reading;
use serde_json::{Value, json};

/// The owner, 2026-12-23: "only once the world has been loaded and settled a little, we don't want spikes from initial load".
#[test]
fn a_world_s_load_counts_for_nothing_each_time_one_is_gone_to() {
    let dir = std::env::temp_dir().join(format!("overview-settled-{}", std::process::id()));
    let runs = dir.join("repo/.claude/worktrees/sea/rust/logs/runs");
    std::fs::create_dir_all(&runs).expect("a folder");
    let mut lines: Vec<Value> = vec![json!({"at": now(), "t": 0.0, "who": "a", "facts": {"world": "1"}}), json!({"t": 4.0, "first": true})];
    for k in 1..=30 {
        let t = 4.0 + 2.0 * f64::from(k);
        // (Another world from the 40th second on; the first five stretches of each are slow, a late frame in each.)
        let world = if t > 40.0 { "2" } else { "1" };
        let slow = t <= 14.0 || (t > 40.0 && t <= 50.0);
        if slow {
            lines.push(json!({"t": t - 0.5, "late": 700.0, "of": [["pages", 690.0]]}));
        }
        let (frames, ms) = if slow { (20, 700.0) } else { (120, 17.0) };
        lines.push(json!({"t": t, "for": 2.0, "frames": frames, "longest": ms, "world": world, "times": [[ms, frames]]}));
    }
    let page: String = lines.iter().map(|l| format!("{l}\n")).collect();
    let log = runs.join("1.jsonl");
    std::fs::write(&log, page).expect("written");
    let kept = dir.join("runs.jsonl");
    let read = |file: &std::path::Path| Reading::default().read(&dir.join("repo"), file, true, now() + 60_000).to_vec();
    let all = read(&kept);
    let run = &all[0];
    assert_eq!((run.points.len(), run.rate(), run.longest, run.lates()), (20, 60.0, 17.0, 0), "twenty stretches of thirty: neither load");
    assert_eq!(run.rates()[2].map(f32::round), Some(59.0), "no stutter of a load among the slowest");

    // One kept with its load, from before: read again from its log; that gone, cut by what is kept of it.
    let old = json!({"path": log.to_string_lossy(), "tree": "sea", "at": 1, "last": 2, "first": 4.0, "frames": 200.0, "time": 10.0, "longest": 900.0, "times": [[900.0, 200]],
        "causes": [["pages", 2]], "late": [{"t": 5.0, "took": 900.0, "of": [["pages", 890.0]]}, {"t": 30.0, "took": 120.0, "of": [["woods", 90.0]]}],
        "points": [[6.0, 20.0, 10.0, 900.0], [16.0, 100.0, 50.0, 20.0], [18.0, 100.0, 50.0, 25.0]]});
    let before = dir.join("before.jsonl");
    std::fs::write(&before, format!("{old}\n")).expect("written");
    assert_eq!(read(&before)[0].points.len(), 20, "its log is there");
    std::fs::write(&before, format!("{old}\n")).expect("written");
    std::fs::remove_dir_all(dir.join("repo")).expect("the checkout gone");
    let all = read(&before);
    let run = &all[0];
    assert_eq!((run.points.len(), run.rate(), run.longest, run.causes.clone()), (2, 50.0, 120.0, vec![("woods".to_string(), 1)]));
    assert_eq!(run.rates()[1], None, "how long each frame took cannot be parted: not told");
    std::fs::remove_dir_all(&dir).expect("cleaned");
}
