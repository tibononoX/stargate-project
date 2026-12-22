//! The tabs docked (docs/ascended-editor-plan/02-the-program.md §7): their arrangement kept in our own words.
use ascended::dock::{Dock, Kept};
use ascended::tabs::Which;

/// An arrangement written to the state file and read again, laid out and read back, is the same; one that is not whole (no View, a tab
/// twice) or not one at all gives the first; a tab shown is brought in once, beside the others of the column.
#[test]
fn a_layout_kept_is_read_again_the_same() {
    let tabs = |w: &[Which], front| Kept::Tabs(w.iter().map(|w| Kept::Tab(*w)).collect(), front);
    let kept = Kept::Column(vec![
        (Kept::Row(vec![(tabs(&[Which::View], 0), 2.5), (tabs(&[Which::Worlds, Which::Trees, Which::Light], 1), 1.0)]), 3.0),
        (Kept::Grid(vec![tabs(&[Which::Helpbook], 0), tabs(&[Which::FrameTiles], 0)]), 1.25),
    ]);
    let written = kept.written();
    let text = serde_json::to_string(&written).expect("written");
    let read: serde_json::Value = serde_json::from_str(&text).expect("read");
    assert_eq!(Kept::read(&read), Some(kept.clone()), "read again from {text}");
    assert_eq!(Dock::new(Some(&read)).kept(), kept, "laid out and read back");

    let twice = Kept::Row(vec![(tabs(&[Which::View], 0), 1.0), (tabs(&[Which::Light, Which::Light], 0), 1.0)]).written();
    for wrong in [twice, Kept::Tab(Which::Light).written(), serde_json::json!({ "row": "nothing" })] {
        assert_eq!(Dock::new(Some(&wrong)).kept(), Kept::first(), "{wrong} gives the first");
    }

    let mut d = Dock::new(None);
    d.show(Which::Worlds);
    d.show(Which::Worlds);
    let all = d.kept().tabs();
    assert_eq!(all.iter().filter(|w| **w == Which::Worlds).count(), 1, "once: {all:?}");
    let Kept::Row(parts) = d.kept() else { panic!("a row") };
    assert!(parts[1].0.tabs().contains(&Which::Worlds), "in the column at the right: {:?}", d.kept());
}
