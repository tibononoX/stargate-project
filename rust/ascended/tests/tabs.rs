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

/// A tab or a dropdown's list longer than its place fades where it goes on, never cut through a row (the owner, 2026-12-23): each is shown by `look::list` or
/// `look::dropped`, and both of the editor's passes, its own window's and a window out's, fade what they told.
#[test]
fn every_tab_fades_where_it_goes_on() {
    fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).expect("its sources").flatten().map(|e| e.path()) {
            if e.is_dir() {
                sources(&e, out);
            } else {
                out.push((e.display().to_string(), std::fs::read_to_string(&e).expect("a source")));
            }
        }
    }
    let mut all = Vec::new();
    sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
    let count = |s: &str, what: &str| s.matches(what).count();
    for (at, s) in &all {
        assert_eq!(count(s, "ScrollArea::"), count(s, "look::list(ui, egui::ScrollArea::"), "{at}: scrolled by look::list");
        assert_eq!(count(s, "ComboBox::"), count(s, "look::dropped(ui, "), "{at}: dropped by look::dropped");
        assert_eq!(count(s, ".run_ui("), count(s, "look::fade(&"), "{at}: what is laid out is faded before it is drawn");
    }
    assert!(all.iter().any(|(_, s)| s.contains("look::list(")) && all.iter().any(|(_, s)| s.contains("look::fade(")));
}

/// A tab renamed is found by the names it had: the Nature Viewer, the Tree viewer till 2026-12-22, and the families' tabs, one with it since,
/// as a layout or a state kept then names them.
#[test]
fn a_renamed_tab_is_found_by_its_old_name() {
    assert_eq!(Which::Nature.name(), "Nature Viewer");
    for old in ["Tree viewer", "Grass", "Column cacti", "Low cacti"] {
        assert_eq!(Which::named(old), Some(Which::Nature), "{old}");
    }
    assert_eq!(Which::Nature.group(), Group::Families);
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

/// A bar of the Audio Tuner is held on while the first move of it brings a row over it: the mouse goes on moving it (one with no name of its own is let go of).
#[test]
fn a_bar_is_held_on_as_a_row_comes_over_it() {
    use ascended::families::rows::{fact, lasting, number};
    use egui::{Event, PointerButton, Pos2, Rect, pos2, vec2};
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let at = std::cell::Cell::new(Pos2::ZERO);
    let frame = |named: bool, rows: usize, events: Vec<Event>| {
        let mut to = None;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500.0, 400.0))), events, ..Default::default() };
        let _ = ctx.run_ui(input, |ui| {
            (0..rows).for_each(|_| fact(ui, "A row", "more", ui::look::TEXT));
            let top = ui.cursor().top();
            let bar = |ui: &mut egui::Ui| number(ui, "A bar", ("0", "", ui::look::TEXT), 0.5);
            to = if named { lasting(ui, "A bar", bar) } else { bar(ui) };
            at.set(pos2(250.0, (top + ui.cursor().top()) / 2.0));
        });
        to
    };
    let press = |pressed| Event::PointerButton { pos: at.get(), button: PointerButton::Primary, pressed, modifiers: Default::default() };
    let held = |named: bool| {
        frame(named, 1, Vec::new());
        frame(named, 1, vec![Event::PointerMoved(at.get())]);
        frame(named, 1, vec![press(true)]);
        let first = frame(named, 1, vec![Event::PointerMoved(at.get() + vec2(20.0, 0.0))]).expect("it moves");
        let then = frame(named, 2, vec![Event::PointerMoved(at.get() + vec2(60.0, 0.0))]);
        frame(named, 1, vec![press(false)]);
        then.map(|then| then > first)
    };
    assert_eq!((held(true), held(false)), (Some(true), None));
}

/// The owner, 2026-12-24: "In the AE, hide the control tips under a ? display on hover": the "?" alone in the view's corner, its keys while it is pointed at.
#[test]
fn the_controls_show_while_their_mark_is_pointed_at() {
    use egui::{Pos2, Rect, pos2, vec2};
    let (r, ctx) = (Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)), egui::Context::default());
    ui::look::set(&ctx);
    let flying = ascended::editor::seen::HINTED[0];
    let keys: Vec<_> = flying.iter().map(|k| (k.verb, k.key, k.does)).collect();
    let drawn = |at: Pos2| {
        let mut words = String::new();
        // (What is under the pointer is told by the frame before.)
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(r), events: vec![egui::Event::PointerMoved(at)], ..Default::default() };
            let out = ctx.run_ui(input, |ui| _ = ascended::editor::seen::hints(ui, r, &keys));
            words = out.shapes.iter().filter_map(|s| if let egui::Shape::Text(t) = &s.shape { Some(format!("{}|", t.galley.text())) } else { None }).collect();
        }
        words
    };
    assert_eq!(drawn(pos2(300.0, 300.0)), "?|");
    let all = drawn(pos2(800.0 - 1.4 * ui::look::UNIT, 600.0 - 1.4 * ui::look::UNIT));
    assert!(flying.iter().all(|k| all.contains(k.key) && all.contains(k.does)), "{all}");
    assert_eq!(drawn(pos2(300.0, 300.0)), "?|", "and hidden again");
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

/// On foot in a View however narrow, the seed's corner is under the compass where both would not fit side by side, in its place elsewhere (ticket 157).
#[test]
fn the_seed_s_corner_leaves_the_compass_clear() {
    use ascended::editor::seed::corner;
    for wide in [420.0_f32, 520.0, 600.0, 780.0, 1200.0, 1600.0] {
        let r = egui::Rect::from_min_size(egui::pos2(11.0, 131.0), egui::vec2(wide, 740.0));
        let [l, t, w, h] = ui::map::ground::compass_in([wide as u32, 740], 1.0);
        let compass = egui::Rect::from_min_size(r.min + egui::vec2(l, t) * r.size(), egui::vec2(w, h) * r.size());
        let (alone, under) = (corner(r, None), corner(r, Some(compass)));
        assert!(!under.intersects(compass.shrink(0.1)) && r.contains_rect(under), "{wide}: {under:?} over {compass:?}");
        assert_eq!(under == alone, !alone.intersects(compass), "{wide}: moved only where it covered it");
    }
}

/// A seed rolled has a world one can open, its own for its salt and its roll, another for the next roll.
#[test]
fn a_seed_rolled_has_a_world() {
    use ascended::editor::seed::rolled;
    let seeds: Vec<u32> = (0..6).map(|n| rolled(77, n)).collect();
    for s in &seeds {
        assert!(world::worlds::Facts::new(world::worlds::Which::gate(*s)).is_some(), "{s}: a world with its facts");
    }
    assert_eq!(seeds[2], rolled(77, 2), "the same for its salt and its roll");
    assert!(seeds.windows(2).all(|w| w[0] != w[1]), "another each roll: {seeds:?}");
}

/// The world's seed in the view's corner: typed over, Enter opens that world in the view; "Roll new", a world drawn, none while one opens; the
/// pointer there is the corner's, not the view's; the Nature Viewer's view follows the world opened (`Views::follow`). Its loading screen's
/// steps told in order, made aside then round the eye, till all of it is in (`Flown::loading`).
#[test]
fn the_seed_s_corner_opens_a_world_and_the_views_follow() {
    // (On a thread of the program's main thread's 8 MB, `build.rs`: a test's 2 MB are too few for two views of a world.)
    std::thread::Builder::new().stack_size(8 << 20).spawn(seed_s_corner).expect("a thread").join().expect("passed");
}
fn seed_s_corner() {
    use ascended::editor::seed::{Seed, corner};
    use egui::{Event, Key, PointerButton, Pos2, RawInput};
    use world::worlds::Which;
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let mut views = ascended::views::Views::new(world(&card, &pool, &root));
    views.trees = Some(world(&card, &pool, &root));
    let r = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
    let c = corner(r, None);
    views.world.rect = Some([0, 0, 800, 600]);
    views.world.corner = Some([c.left() as u32, c.top() as u32, c.width() as u32, c.height() as u32]);
    assert!(!views.world.pointed(Some([f64::from(c.center().x), f64::from(c.center().y)])), "the corner's pointer, not the view's");
    assert!(views.world.pointed(Some([100.0, 300.0])), "the view's elsewhere");
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut seed = Seed::default();
    let mut pass = |views: &mut ascended::views::Views, events: Vec<Event>| {
        let raw = RawInput { screen_rect: Some(r), events, ..Default::default() };
        let mut drawn = [egui::Rect::NOTHING; 2];
        ctx.run_ui(raw, |ui| drawn = seed.ui(ui, (views, &pool), c)).textures_delta.clear();
        drawn
    };
    let click = |at: Pos2| {
        let down = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        vec![Event::PointerMoved(at), down(true), down(false)]
    };
    let key = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    let [field, _] = pass(&mut views, Vec::new());
    assert!(c.contains_rect(field), "its field {field:?} in its corner {c:?}");
    pass(&mut views, click(field.center()));
    let mut typed = vec![key(Key::End)];
    typed.extend((0..12).map(|_| key(Key::Backspace)));
    typed.extend([Event::Text("3001".into()), key(Key::Enter)]);
    pass(&mut views, typed);
    assert_eq!(views.world.flown.opening(), Some(Which::gate(3001)), "Enter opens the seed typed");
    // (While it is opened, Roll new asks for none: another would let go of it.)
    let [_, roll] = pass(&mut views, Vec::new());
    pass(&mut views, click(roll.center()));
    assert_eq!(views.world.flown.opening(), Some(Which::gate(3001)), "Roll new refused while a world opens");
    // (Its steps told in order, made aside then round the eye, till all is in: the loading screen's, `editor::loading`.)
    use desk::loading::{ROUND, STEPS};
    let frame = |views: &mut ascended::views::Views| {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        views.world.frame((&card, &pool, &reports), &mut encoder).unwrap();
        card.queue.submit([encoder.finish()]);
        views.world.sent();
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    let (mut frames, mut steps) = (0, Vec::new());
    while views.world.flown.which() != Which::gate(3001) && frames < 3000 {
        let l = views.world.flown.loading().expect("told while it opens");
        assert!(l.which == Which::gate(3001) && l.step < ROUND && steps.last().is_none_or(|s| *s <= l.step), "{l:?} after {steps:?}");
        steps.push(l.step);
        frame(&mut views);
        frames += 1;
    }
    assert_eq!(views.world.flown.which(), Which::gate(3001), "opened in place");
    let l = views.world.flown.loading().expect("what is round the eye waited for");
    assert!(l.step >= ROUND && l.step < STEPS.len(), "{l:?}");
    let from = std::time::Instant::now();
    while views.world.flown.loading().is_some() && from.elapsed().as_secs() < 100 {
        frame(&mut views);
    }
    steps.dedup();
    println!("its steps made aside {steps:?}, then all of it in after {:.1} s", from.elapsed().as_secs_f64());
    assert!(views.world.flown.loading().is_none(), "all of it in, the loading screen gone, before its longest wait");
    views.follow();
    assert!(views.trees.is_none() && views.wanted, "the Nature Viewer's view made again of the world opened");
    views.shown = ascended::views::Shown::Nature;
    assert_eq!(views.loading().map(|l| l.step), Some(0), "its own copy waited for, from its first step");
    views.shown = ascended::views::Shown::World;
    let [_, roll] = pass(&mut views, Vec::new());
    pass(&mut views, click(roll.center()));
    let rolled = views.world.flown.opening().expect("Roll new opens a world");
    assert!(rolled != Which::gate(3001) && world::worlds::Facts::new(rolled).is_some(), "{rolled:?}: another world, with its facts");
}
