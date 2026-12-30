//! The overview renewed while it is open: when, and what the new one is told.
use overview::pages::came::Go;
use overview::pages::game::{Game, Which};
use overview::pages::issues::Picked;
use overview::pages::large::Large;
use overview::pages::{PAGES, Page, Shown};
use overview::read::issues::Draft;
use overview::renew::{Own, Stands, args, rests, shown, stands};
use overview::view::runs::SPANS;

/// Once it is another file and stays the same at two looks; not while it is moved aside or written, nor for the same one put there again.
#[test]
fn a_new_version_is_told_of_once_it_is_whole() {
    let file = std::env::temp_dir().join(format!("overview-own-{}", std::process::id()));
    std::fs::write(&file, "one").expect("written");
    let mut own = Own::of(file.clone());
    assert_eq!((own.renewed(), own.renewed()), (None, None));
    std::fs::remove_file(&file).expect("moved aside");
    assert_eq!((own.renewed(), own.renewed()), (None, None));
    std::fs::write(&file, "the second").expect("written");
    assert_eq!(own.renewed(), None, "seen for the first time");
    assert!(own.renewed().is_some() && own.renewed().is_some(), "said till it is taken");
    std::fs::remove_file(&file).ok();
}

#[test]
fn the_new_one_shows_what_the_old_one_did_where_it_was() {
    let at = Stands { at: [-8, 40], size: [1760, 1000], full: true, keys: false };
    for (page, _, _) in PAGES {
        let s = Shown { page, threads: page == Page::Turns, all: page == Page::Home, plan: Some("Better land".into()), phase: Some(2), which: 3, issue: Some(Picked::Ticket(12)), branch: Some("claude/a b".into()), game: Game { which: Which::All, area: Some(2), way: true, at: Some(1234.4), ..Game::default() }, session: Some("local_a1".into()), run: Some("F:/x/fault 1.txt".into()), span: SPANS[2].0, over: 3, used: 2, trends: page == Page::Tokens, place: Some("By the gate".into()), at: 41.5, ..Shown::default() };
        let told = args(&s, at);
        let new = shown(&told);
        assert_eq!((&new.session, new.trends, new.threads), (&s.session, s.trends, s.threads));
        assert_eq!((new.game.which, new.game.area, new.game.way), (Which::All, Some(2), true));
        assert_eq!(new.game.go, if page == Page::Game { Go::At(1234) } else { Go::Now });
        assert_eq!((new.page, new.all, &new.plan, new.phase, new.which, &new.issue, &new.branch, &new.run, new.span), (s.page, s.all, &s.plan, s.phase, s.which, &s.issue, &s.branch, &s.run, s.span));
        assert_eq!((new.over, new.down, new.used, &new.place), (3, Some(41.5), 2, &s.place), "as far down the turns' page");
        assert_eq!(stands(&told), Some(at));
    }
    assert_eq!(stands(&["--page=turns".into()]), None);
}

#[test]
fn nothing_being_written_is_lost() {
    assert!(rests(&Shown::default()));
    let draft = Draft { text: "a".into(), ..Draft::default() };
    for s in [Shown { draft: Some(Draft::default()), ..Shown::default() }, Shown { reply: draft, ..Shown::default() }, Shown { typing: true, ..Shown::default() }, Shown { large: Some(Large::default()), ..Shown::default() }, Shown { busy: true, ..Shown::default() }] {
        assert!(!rests(&s));
    }
}

/// Started again as the new one is, its first word said into a pipe that is then closed: what it opens writes in a window of its own, not in that pipe.
#[test]
fn what_a_renewed_one_opens_has_nothing_of_the_closed_pipe() {
    use std::io::BufRead;
    use std::process::{Command, Stdio};
    let told = "OVERVIEW_TEST_SAYS";
    if let Ok(file) = std::env::var(told) {
        // (Its other end is closed by now.)
        std::thread::sleep(std::time::Duration::from_millis(300));
        let line = format!("$a = [Console]::IsOutputRedirected; \"$a it's & so\" | Out-File -Encoding ascii '{file}'");
        return overview::opens::apart("powershell.exe", &["-NoProfile", "-Command", &line], &std::env::temp_dir(), false);
    }
    let file = std::env::temp_dir().join(format!("overview-apart-{}.txt", std::process::id()));
    let mut new = Command::new(std::env::current_exe().expect("itself"));
    new.args(["--exact", "what_a_renewed_one_opens_has_nothing_of_the_closed_pipe", "--nocapture"]).env(told, &file).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut new = new.spawn().expect("started");
    // (Closed once it has begun: the tests' own runner ends at a pipe closed before.)
    let mut out = std::io::BufReader::new(new.stdout.take().expect("its words")).lines();
    assert!(out.by_ref().map_while(Result::ok).any(|l| l.contains("running 1 test")));
    drop(out);
    new.wait().ok();
    let said = (0..150).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        std::fs::read_to_string(&file).ok().filter(|t| t.ends_with('\n'))
    });
    std::fs::remove_file(&file).ok();
    assert_eq!(said.as_deref().map(str::trim), Some("False it's & so"));
}

/// The new one is waited for a while, not without end (the owner, 2026-12-30: "I still have the old dashboard"): one that says nothing is ended, to be tried again.
#[test]
fn a_new_one_that_is_not_seen_is_ended() {
    use overview::renew::seen;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let new = |words: &str| Command::new("cmd").args(["/c", words]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("started");
    let long = Duration::from_secs(60);
    assert_eq!(seen(new("echo a word& echo seen"), long), Some(true));
    assert_eq!(seen(new("echo a word"), long), Some(false), "it fell");
    let from = Instant::now();
    assert_eq!(seen(new("ping -n 30 127.0.0.1"), Duration::from_millis(500)), None);
    assert!(from.elapsed() < Duration::from_secs(20), "it is not waited for");
}

#[test]
fn what_is_told_to_a_program_is_read_back_the_same() {
    use overview::opens::quoted;
    assert_eq!([quoted("-Command"), quoted("a b"), quoted("")], ["-Command", "\"a b\"", "\"\""]);
    assert_eq!([quoted(r#"say "a b""#), quoted(r"C:\a b\")], [r#""say \"a b\"""#, r#""C:\a b\\""#]);
}
