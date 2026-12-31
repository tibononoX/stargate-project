//! A fault made on purpose leaves its report: there, whole, with nobody's name in it, and it opens the place again.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use base::report::said;
use desk::told::Told;
use world::worlds::Which;

fn run(logs: &Path, more: &[&str]) -> (bool, String) {
    let logs = format!("--logs={}", logs.display());
    let out = Command::new(env!("CARGO_BIN_EXE_desk")).args(["--size=320x180", &logs]).args(more).output().unwrap();
    (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
}
fn reports(logs: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(logs).unwrap().map(|f| f.unwrap().path());
    all.filter(|p| p.file_name().unwrap().to_str().unwrap().starts_with("fault-")).collect()
}

/// On the main thread, in a job of the pool's, and a card lost for good.
#[test]
fn a_fault_leaves_its_report() {
    if common::card(false).is_none() {
        return;
    }
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let picture = |name: &str| tmp.join(name).display().to_string();
    for (kind, says, goes_on) in
        [("main", "a fault made on purpose at ", false), ("pool", "a fault made on purpose, in a job at ", true), ("card", "the card was lost and did not come back", false)]
    {
        let logs = tmp.join(format!("logs-{kind}"));
        let _ = std::fs::remove_dir_all(&logs);
        let (well, _) = run(&logs, &["--world=3000", "--from=40,-30,25,20,8", "--hour=16", "--now=0", &format!("--shot={}", picture("first.rgba")), &format!("--fault={kind}")]);
        assert_eq!(well, goes_on, "{kind}");
        let all = reports(&logs);
        assert_eq!(all.len(), 1, "{kind}: {all:?}");
        let text = std::fs::read_to_string(&all[0]).unwrap();
        assert!(said(&text, "fault").is_some_and(|f| f.contains(says)), "{kind}: {text}");
        for name in ["build", "world", "settings", "doing", "card", "driver", "eye", "now", "pass", "after"] {
            assert!(said(&text, name).is_some_and(|v| !v.is_empty()), "{kind}: no {name} in\n{text}");
        }
        assert!(text.contains("its world drawn"), "{kind}: its log is not in\n{text}");
        for name in ["USERNAME", "USER", "COMPUTERNAME", "USERPROFILE"] {
            let hidden = std::env::var(name).ok().filter(|v| v.len() >= 3);
            assert!(!hidden.is_some_and(|v| text.to_lowercase().contains(&v.to_lowercase())), "{kind}: {name} is in\n{text}");
        }
        // It opens the place: the same world, the same eye, the same moment; and, where the run went on to its picture, the same picture.
        let file = all[0].display().to_string();
        let t = Told::of([format!("--from-report={file}")].into_iter()).unwrap();
        assert_eq!(t.world, Some(Which::gate(3000)));
        assert!(t.from.at.is_some_and(|at| (at[3] - 25.0).abs() < 30.0) && t.from.now.is_some());
        let (well, told) = run(&logs, &[&format!("--from-report={file}"), &format!("--shot={}", picture("again.rgba"))]);
        assert!(well, "{kind}: {told}");
        assert_eq!(told.contains("did not end well"), !goes_on, "{kind}: {told}");
        if goes_on {
            let (first, again) = (std::fs::read(picture("first.rgba")).unwrap(), std::fs::read(picture("again.rgba")).unwrap());
            let other = first.iter().zip(&again).filter(|(a, b)| a.abs_diff(**b) > 2).count();
            assert!(first.len() == again.len() && other * 1000 < first.len(), "{other} of {} numbers are others", first.len());
        }
        assert!(!logs.join("running.txt").exists(), "{kind}: a run that ended well left its file");
    }
}

/// Stopped on a visit, the next start goes on from the save as if there had been none; stopped in the save, it does not.
#[test]
fn a_visit_that_stops_says_nothing_of_the_save() {
    use desk::reports::Reports;
    let logs = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("logs-visit");
    let _ = std::fs::remove_dir_all(&logs);
    let well = |visit: bool| {
        // (Never told it ended.)
        let r = Reports::start(&logs, &Told { visit, ..Told::default() });
        assert!(logs.join("running.txt").exists());
        drop(r);
        Reports::ended_well(&logs)
    };
    assert_eq!([well(true), well(false), well(true)], [true, false, true]);
    // Cut short while it was played for long (the power, Windows shut): gone on from; within its first minute, that place may be why.
    let cut = |played: f64, fault: bool| {
        let r = Reports::start(&logs, &Told::default());
        r.plays(played);
        // (What it knows is written again every five seconds.)
        if fault {
            r.write("a fault").expect("its report");
        } else {
            std::thread::sleep(std::time::Duration::from_millis(5500));
        }
        Reports::ended_well(&logs)
    };
    assert_eq!([cut(12.0, true), cut(400.0, true), cut(400.0, false)], [false, true, true]);
}

/// The last ten are kept.
#[test]
fn the_oldest_reports_go() {
    let logs = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("logs-many");
    let _ = std::fs::remove_dir_all(&logs);
    std::fs::create_dir_all(&logs).unwrap();
    for k in 0..14 {
        std::fs::write(logs.join(format!("fault-{k:014}.txt")), "old").unwrap();
    }
    let t = Told::default();
    let r = desk::reports::Reports::start(&logs, &t);
    r.ended();
    let mut left = reports(&logs);
    left.sort();
    assert_eq!(left.len(), 10);
    assert!(left[0].ends_with("fault-00000000000004.txt"));
}
