//! What every tab of the Ascended Editor keeps (docs/ascended-editor-plan/03-tabs.md §2), and its view drawing the game's world with the game's
//! overlays, on the card.
#![allow(clippy::unwrap_used)]
use ascended::tab::Group;
use ascended::tabs::Which;
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};

#[test]
fn every_tab_has_its_helpbook_page() {
    for w in Which::ALL {
        let page = w.help();
        assert!(!page.about.is_empty() && page.about.len() < 200, "{}: what it is for, two lines at most", w.name());
        for p in page.parts {
            assert!(!p.name.is_empty() && !p.does.is_empty(), "{}: {}", w.name(), p.name);
        }
        for k in page.keys {
            assert!(!k.key.is_empty() && !k.does.is_empty(), "{}: {}", w.name(), k.key);
        }
        assert_eq!(Which::named(w.name()), Some(*w), "named once");
    }
}

/// A tab renamed is found by the names it had: the Nature Viewer, the Tree viewer till 2026-12-22, as a layout or a state kept then names it.
#[test]
fn a_renamed_tab_is_found_by_its_old_name() {
    assert_eq!(Which::Trees.name(), "Nature Viewer");
    assert_eq!(Which::named("Tree viewer"), Some(Which::Trees));
    assert_eq!(Which::Trees.group(), Group::Families);
}

#[test]
fn the_editor_s_own_tabs_are_its_group() {
    for w in [Which::View, Which::Light, Which::Helpbook] {
        assert_eq!(w.group(), Group::Editor, "{}", w.name());
    }
}

/// Every "?" of the view's hints is in its Helpbook page: a key hinted is a key told.
#[test]
fn every_key_hinted_is_in_the_helpbook() {
    let page = Which::View.help();
    for k in ascended::editor::seen::HINTED.iter().flat_map(|h| h.iter()) {
        assert!(page.keys.iter().any(|p| p.key == k.key), "{} is hinted, not in the Helpbook", k.key);
    }
}

fn world(card: &Card, pool: &Pool, root: &std::path::Path) -> ascended::view::View {
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).unwrap();
    ascended::view::View::open(card, pool, (&told, root), ([320, 184], wgpu::TextureFormat::Rgba8Unorm), None).expect("a world")
}

/// The view opens flying over the world, draws it into its picture and the game's overlays into theirs, and on foot the game's aim lies over it.
#[test]
fn the_view_draws_the_world_flying_then_on_foot() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let mut v = world(&card, &pool, &root);
    assert!(!v.flown.walks && !v.flown.seated, "it opens flying");
    v.rect = Some([0, 0, 320, 184]);
    v.keyed = true;
    let frame = |v: &mut ascended::view::View| {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        v.frame((&card, &pool, &reports), &mut encoder).unwrap();
        card.queue.submit([encoder.finish()]);
        v.sent();
    };
    for _ in 0..240 {
        frame(&mut v);
    }
    let picture = draw::pictures::read(&card.device, &card.queue, v.scene.picture()).unwrap();
    let first = &picture[..4];
    assert!(picture.chunks_exact(4).any(|p| p != first), "the world is drawn");
    v.key(winit::keyboard::KeyCode::F6, true, None);
    v.key(winit::keyboard::KeyCode::F6, false, None);
    frame(&mut v);
    assert!(v.flown.walks, "F6: on foot");
    v.clicked(true, true);
    assert!(v.catches(), "a click on foot catches the mouse: the aim is shown");
    v.key(winit::keyboard::KeyCode::Escape, true, None);
    v.key(winit::keyboard::KeyCode::Escape, false, None);
    assert!(!v.catches(), "Esc frees it");
}
