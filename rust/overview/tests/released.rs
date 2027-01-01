//! The game's releases, as git tells them.
use std::path::Path;
use std::process::Command;

use overview::read::git::Reading;
use overview::read::released::{Released, of};

fn git(at: &Path, args: &[&str], when: &str) -> String {
    let mut c = Command::new("git");
    c.arg("-C").arg(at).args(["-c", "user.name=T", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"]).args(args).env("GIT_COMMITTER_DATE", when);
    let out = c.output().expect("git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// What came in after the release the friends have is to come; a fix made on `live` is a release too; one gone back from is none.
#[test]
fn what_is_live_is_the_release_the_friends_have() {
    let dir = std::env::temp_dir().join(format!("overview-released-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("a folder");
    let g = |args: &[&str]| git(&dir, args, "2026-12-20T10:00:00Z");
    let commit = |words: &str| {
        g(&["commit", "-q", "--allow-empty", "-m", words]);
        g(&["rev-parse", "HEAD"])
    };
    let release = |version: &str, id: &str, when: &str| {
        git(&dir, &["tag", "-a", &format!("game-v{version}"), id, "-m", version], when);
        g(&["update-ref", "refs/heads/live", id]);
    };
    g(&["init", "-q", "-b", "rust-conversion"]);
    let one = commit("One");
    let mut reading = Reading::default();
    let mut read = || reading.read(&dir).released.clone();
    let told = |all: &[Released]| all.iter().map(|r| (r.version.clone(), r.lacks)).collect::<Vec<_>>();
    assert_eq!(read(), [], "nothing out yet");
    // (Pushed for the test site: that is no release.)
    g(&["update-ref", "refs/remotes/origin/rebuild", &one]);
    assert_eq!(read(), []);
    // (The first ones went out without their `a`.)
    release("0.9.0", &one, "2026-12-21T10:00:00Z");
    commit("Two");
    let three = commit("Three");
    release("a0.10.0", &three, "2026-12-22T10:00:00Z");
    commit("Four");
    let all = read();
    assert_eq!(told(&all), [("a0.10.0".into(), 1), ("a0.9.0".into(), 3)], "0.10 is after 0.9");
    assert_eq!((all[0].at, all[0].till > 0), (1_797_933_600_000, true), "the day it went out, not its commit's");
    assert_eq!([0, 1, 2, 3, 9].map(|k| of(&all, k).map(|r| r.version.as_str())), [None, Some("a0.10.0"), Some("a0.10.0"), Some("a0.9.0"), Some("a0.9.0")]);
    // An urgent fix, made on `live` and brought back: all the trunk had then is not in it.
    g(&["checkout", "-q", "live"]);
    let fix = commit("A fix");
    release("a0.10.1", &fix, "2026-12-23T10:00:00Z");
    g(&["checkout", "-q", "rust-conversion"]);
    g(&["merge", "-q", "--no-ff", "-m", "The fix", "live"]);
    assert_eq!(told(&read()), [("a0.10.1".into(), 2), ("a0.10.0".into(), 2), ("a0.9.0".into(), 4)]);
    // Gone back to the first.
    g(&["update-ref", "refs/heads/live", &one]);
    assert_eq!(told(&read()), [("a0.9.0".into(), 4)]);
    std::fs::remove_dir_all(&dir).ok();
}

/// The last of the release's games on this computer, by its log's name, with the version it says; one that stopped before it said any is passed over.
#[test]
fn the_release_s_last_game_is_found_where_the_player_keeps_theirs() {
    use overview::read::mine::{Played, last};
    let dir = std::env::temp_dir().join(format!("overview-mine-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    let (home, saved) = (dir.join("home"), dir.join("saved"));
    let logs = saved.join("Live/logs/runs");
    std::fs::create_dir_all(&home).expect("a folder");
    assert_eq!(last(&home), None, "no launcher there");
    std::fs::write(home.join("places.json"), serde_json::json!({ "saved": saved, "branch": "live" }).to_string()).expect("a file");
    assert_eq!(last(&home), None, "nothing played");
    std::fs::create_dir_all(&logs).expect("a folder");
    let game = |at: i64, page: &str| std::fs::write(logs.join(format!("{at:014}.jsonl")), page).expect("a log");
    game(900, "{\"t\":0.1}\n{\"version\":\"0.1.0\"}\n{\"first\":true}\n");
    game(1000, "{\"t\":0.1}\n{\"computer\":{},\"version\":\"0.2.0\"}\n{\"fir");
    game(1100, "{\"t\":0.1}\n{\"computer\":{},\"vers");
    std::fs::write(logs.join("notes.txt"), "{\"version\":\"9.0.0\"}").expect("a file");
    assert_eq!(last(&home), Some(Played { at: 1000, version: "a0.2.0".into() }));
    std::fs::remove_dir_all(&dir).ok();
}
