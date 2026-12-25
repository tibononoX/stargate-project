//! The tabs docked (docs/ascended-editor-plan/02-the-program.md §7): their arrangement kept in our own words.
use ascended::dock::{Dock, Kept};
use ascended::tabs::Which;

/// An arrangement written to the state file and read again, laid out and read back, is the same; one that is not whole (no View, a tab
/// twice) or not one at all gives the first; a tab shown is brought in once, beside the others of the column.
#[test]
fn a_layout_kept_is_read_again_the_same() {
    let tabs = |w: &[Which], front| Kept::Tabs(w.iter().map(|w| Kept::Tab(*w)).collect(), front);
    let kept = Kept::Column(vec![
        (Kept::Row(vec![(tabs(&[Which::View], 0), 2.5), (tabs(&[Which::Worlds, Which::Nature, Which::Light], 1), 1.0)]), 3.0),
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

    // (The families' tabs, one with the Nature Viewer since 2026-12-22: a layout kept with them keeps the rest as it was, it once, where it was
    // if it was there, else in the first one's place; the tab in front still in front, a part left empty gone.)
    let old = |right: serde_json::Value| serde_json::json!({ "row": [[3.0, { "tabs": ["View"], "front": 0 }], [1.0, right]] });
    let both = old(serde_json::json!({ "column": [[1.0, { "tabs": ["Grass", "Nature Viewer", "Worlds"], "front": 2 }], [0.5, { "tabs": ["Low cacti"], "front": 0 }]] }));
    let want = |k| Kept::Row(vec![(tabs(&[Which::View], 0), 3.0), (k, 1.0)]);
    assert_eq!(Dock::new(Some(&both)).kept(), want(Kept::Column(vec![(tabs(&[Which::Nature, Which::Worlds], 1), 1.0)])));
    let alone = old(serde_json::json!({ "tabs": ["Column cacti", "Light and layers", "Grass"], "front": 0 }));
    assert_eq!(Dock::new(Some(&alone)).kept(), want(tabs(&[Which::Nature, Which::Light], 0)));

    let mut d = Dock::new(None);
    d.show(Which::Worlds);
    d.show(Which::Worlds);
    let all = d.kept().tabs();
    assert_eq!(all.iter().filter(|w| **w == Which::Worlds).count(), 1, "once: {all:?}");
    let Kept::Row(parts) = d.kept() else { panic!("a row") };
    assert!(parts[1].0.tabs().contains(&Which::Worlds), "in the column at the right: {:?}", d.kept());
}

/// The window made larger, then smaller: all of it given to the View, the tabs beside it as wide and as high as they were (the owner,
/// 2026-12-22: "it should just make the viewport bigger and keep the texts and bars/menus/sidebar the same size").
#[test]
fn a_window_sized_otherwise_grows_the_view_alone() {
    let ctx = egui::Context::default();
    let mut d = Dock::new(None);
    let mut laid = |[w, h]: [f32; 2]| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| drop(d.ui(ui, &[], |_, _| {})));
        out.textures_delta.clear();
        let at = |w| d.rect_of(w).expect("laid out");
        [at(Which::View), at(Which::Light), at(Which::Helpbook)]
    };
    let first = laid([1600.0, 960.0]);
    for size in [[2560.0, 1400.0], [1200.0, 760.0]] {
        // (A frame for the change, another as it then stays.)
        laid(size);
        let now = laid(size);
        let grown = [size[0] - 1600.0, size[1] - 960.0];
        assert!((now[0].width() - first[0].width() - grown[0]).abs() < 1.5, "the View as wide as the window grew: {:?} then {:?}", first[0], now[0]);
        assert!((now[1].width() - first[1].width()).abs() < 1.5 && (now[2].width() - first[2].width()).abs() < 1.5, "the column beside as wide: {:?}, {:?}", first[1], now[1]);
        assert!(now[1].height() > first[1].height() - 1.5 || size[1] < 960.0, "the tabs beside keep the window's height: {:?}", now[1]);
    }
}

/// The Sound Map is laid at the right of the View, half of what the View had each, the column as wide as it was; the View has it all again once the map is taken
/// away. Another tab shown goes to the column, never over the map. A View under another in a column makes a row there.
#[test]
fn the_sound_map_lies_beside_the_view() {
    let shares = |d: &Dock| match d.kept() {
        Kept::Row(parts) => parts.iter().map(|(k, s)| (k.tabs(), *s)).collect::<Vec<_>>(),
        k => panic!("a row: {k:?}"),
    };
    let mut d = Dock::new(None);
    let was = shares(&d);
    d.show(Which::SoundMap);
    d.show(Which::SoundMap);
    let now = shares(&d);
    assert_eq!((&now[0].0[..], &now[1].0[..]), (&[Which::View][..], &[Which::SoundMap][..]), "side by side: {now:?}");
    assert_eq!((now[0].1, now[1].1, now[2].1), (0.5 * was[0].1, 0.5 * was[0].1, was[1].1), "half each, the column as it was");
    d.show(Which::Worlds);
    assert_eq!(shares(&d)[1].0, [Which::SoundMap], "nothing else over it");
    d.remove(Which::SoundMap);
    assert_eq!(shares(&d)[0].1, was[0].1, "the View has it all again");

    let tabs = |w: Which| Kept::Tabs(vec![Kept::Tab(w)], 0);
    let mut d = Dock::new(Some(&Kept::Column(vec![(tabs(Which::View), 3.0), (tabs(Which::Light), 1.0)]).written()));
    d.show(Which::SoundMap);
    assert_eq!(d.kept(), Kept::Column(vec![(Kept::Row(vec![(tabs(Which::View), 1.0), (tabs(Which::SoundMap), 1.0)]), 3.0), (tabs(Which::Light), 1.0)]));
}
