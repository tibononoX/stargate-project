//! The build everybody can play, as git tells it.
use std::path::Path;
use std::process::Command;

use overview::read::git::Reading;
use overview::read::pushed::{Pushed, due, image};

const HOUR: i64 = 3_600_000;

fn git(at: &Path, args: &[&str]) -> String {
    let mut c = Command::new("git");
    c.arg("-C").arg(at).args(["-c", "user.name=T", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"]).args(args);
    let out = c.output().expect("git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// What came in after the commit the image is made of is to come, by whatever way that commit has it; one pushed since is awaited until its image is there.
#[test]
fn the_live_build_is_the_one_its_image_names() {
    let dir = std::env::temp_dir().join(format!("overview-pushed-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("a folder");
    let g = |args: &[&str]| git(&dir, args);
    let commit = |words: &str| {
        g(&["commit", "-q", "--allow-empty", "-m", words]);
        g(&["rev-parse", "HEAD"])
    };
    let names = |of: &str| {
        // (As GitHub writes it: a commit with no parent, on a branch of its own.)
        let tree = g(&["write-tree"]);
        let id = g(&["commit-tree", &tree, "-m", &format!("Run the image of {of}")]);
        g(&["update-ref", "refs/remotes/origin/rebuild-image", &id]);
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
    g(&["update-ref", "refs/remotes/origin/rebuild", &sent]);
    names(&sent);
    let first = read().expect("a build is live");
    assert_eq!((first.lacks, first.next, first.at > 0, first.till > 0), (2, None, true, true));
    // Another is pushed: what is live is the same till its image is there.
    let more = g(&["rev-parse", "HEAD"]);
    g(&["update-ref", "refs/remotes/origin/rebuild", &more]);
    let waits = read().expect("still live");
    assert!(waits.lacks == 2 && waits.next.is_some());
    names(&more);
    assert_eq!(read().map(|p| (p.lacks, p.next)), Some((0, None)));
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
    names(&dated("server/a.ts", "2026-12-22T10:00:00Z"));
    assert_eq!(read().map(|p| p.at), Some(1_797_760_800_000));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn github_is_asked_while_a_build_is_awaited_alone() {
    let of = |next| Pushed { next, ..Pushed::default() };
    let now = 100 * HOUR;
    assert!(!due(&of(None), 0, now), "all that was pushed is there");
    assert!(due(&of(Some(now - HOUR)), now - 130_000, now) && !due(&of(Some(now - HOUR)), now - 60_000, now));
    assert!(!due(&of(Some(now - 9 * HOUR)), now - 130_000, now) && due(&of(Some(now - 9 * HOUR)), now - 2 * HOUR, now), "one whose making failed");
    let id = "6d69309c307ae8c4223837d14cac4dcb2e248024";
    assert_eq!(image(&format!("5\u{1f}Run the image of {id}\n")), Some((5000, id)));
    assert_eq!(image("5\u{1f}Something else"), None);
}
