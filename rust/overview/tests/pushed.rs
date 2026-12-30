//! The build everybody can play, as git tells it.
use std::path::Path;
use std::process::Command;

use overview::read::git::Reading;

fn git(at: &Path, args: &[&str]) -> String {
    let mut c = Command::new("git");
    c.arg("-C").arg(at).args(["-c", "user.name=T", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"]).args(args);
    let out = c.output().expect("git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// What came in after the commit pushed last is to come, by whatever way that commit has it.
#[test]
fn the_live_build_is_the_one_pushed_last() {
    let dir = std::env::temp_dir().join(format!("overview-pushed-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("a folder");
    let g = |args: &[&str]| git(&dir, args);
    let commit = |words: &str| {
        g(&["commit", "-q", "--allow-empty", "-m", words]);
        g(&["rev-parse", "HEAD"])
    };
    let push = |of: &str| {
        g(&["update-ref", "refs/remotes/origin/rebuild", of]);
    };
    g(&["init", "-q", "-b", "rust-conversion"]);
    commit("One");
    let mut reading = Reading::default();
    let mut read = || reading.read(&dir).pushed.clone();
    assert_eq!(read(), None, "nothing pushed yet");
    // The game goes to the site by a branch that merges it, with work of its own.
    g(&["checkout", "-q", "-b", "rebuild"]);
    commit("The site's own");
    g(&["checkout", "-q", "rust-conversion"]);
    commit("Two");
    g(&["checkout", "-q", "rebuild"]);
    g(&["merge", "-q", "--no-ff", "-m", "The game in the site", "rust-conversion"]);
    let sent = g(&["rev-parse", "HEAD"]);
    g(&["checkout", "-q", "rust-conversion"]);
    commit("Three");
    commit("Four");
    push(&sent);
    let first = read().expect("a build is live");
    assert_eq!((first.lacks, first.at > 0, first.till > 0), (2, true, true));
    push(&g(&["rev-parse", "HEAD"]));
    assert_eq!(read().map(|p| p.lacks), Some(0));
    // Its time is the game's own on that branch: the site pushed alone, later, is the same build.
    let dated = |file: &str, when: &str| {
        std::fs::create_dir_all(dir.join(file).parent().expect("a folder")).expect("a folder");
        std::fs::write(dir.join(file), when).expect("a file");
        g(&["add", "."]);
        let made = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["-c", "user.name=T", "-c", "user.email=t@example.com", "commit", "-q", "-m", file])
            .env("GIT_COMMITTER_DATE", when)
            .status();
        assert!(made.expect("git").success());
        g(&["rev-parse", "HEAD"])
    };
    dated("rust/world/a.rs", "2026-12-20T10:00:00Z");
    dated("rust/docs/a.md", "2026-12-21T10:00:00Z");
    push(&dated("server/a.ts", "2026-12-22T10:00:00Z"));
    assert_eq!(read().map(|p| p.at), Some(1_797_760_800_000));
    std::fs::remove_dir_all(&dir).ok();
}
