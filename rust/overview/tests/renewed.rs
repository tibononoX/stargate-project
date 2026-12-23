//! The overview renewed while it is open: when, and what the new one is told.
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
        let s = Shown { page, all: page == Page::Home, plan: Some("Better land".into()), phase: Some(2), which: 3, issue: Some(Picked::Ticket(12)), branch: Some("claude/a b".into()), run: Some("F:/x/fault 1.txt".into()), span: SPANS[2].0, over: 3, used: 2, place: Some("By the gate".into()), at: 41.5, ..Shown::default() };
        let told = args(&s, at);
        let new = shown(&told);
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
    for s in [Shown { draft: Some(Draft::default()), ..Shown::default() }, Shown { reply: draft, ..Shown::default() }, Shown { typing: true, ..Shown::default() }, Shown { large: Some(Large { all: Vec::new(), at: 0 }), ..Shown::default() }, Shown { busy: true, ..Shown::default() }] {
        assert!(!rests(&s));
    }
}
