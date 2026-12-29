//! Tabs taken out into windows of their own (docs/ascended-editor-plan/02-the-program.md §7, A3 step 4): one egui context for all, each
//! window one of its viewports, its pass run by the editor.
#![allow(clippy::unwrap_used)]
use std::sync::{Arc, Mutex};

use ascended::dock::Kept;
use ascended::layout::{Layout, Out};
use ascended::outs::redraws;
use ascended::sounds::aside::Where;
use ascended::tab::Host;
use ascended::tabs::Which;
use ascended::views::{Shown, Views};
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};
use egui::{RawInput, ViewportId};

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    ctx.set_embed_viewports(false);
    ctx
}

/// egui's input for a pass of `viewport` (the editor's window, or a window out under it).
fn input(viewport: ViewportId) -> RawInput {
    let mut raw = RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 860.0))), viewport_id: viewport, ..Default::default() };
    raw.viewports.entry(viewport).or_default().parent = (viewport != ViewportId::ROOT).then_some(ViewportId::ROOT);
    raw
}

/// A pass of the editor's window (`out`: none) or of a tab's window out.
fn pass(ctx: &egui::Context, layout: &mut Layout, views: &mut Views, with: (&Pool, &std::path::Path), out: Option<Which>) {
    passed(ctx, layout, views, with, (out, Vec::new()));
}
/// The left button pressed at the first place of the window, taken to the second, let go of there, a pass each.
fn hand(ctx: &egui::Context, layout: &mut Layout, views: &mut Views, with: (&Pool, &std::path::Path), (out, [from, to]): (Option<Which>, [egui::Pos2; 2])) {
    use egui::Event::PointerMoved;
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    let half = from + 0.5 * (to - from);
    for events in [vec![PointerMoved(from)], vec![button(from, true)], vec![PointerMoved(half)], vec![PointerMoved(to)], vec![button(to, false)], Vec::new()] {
        passed(ctx, layout, views, with, (out, events));
    }
}
fn passed(ctx: &egui::Context, layout: &mut Layout, views: &mut Views, (pool, root): (&Pool, &std::path::Path), (out, events): (Option<Which>, Vec<egui::Event>)) {
    let mut toast = None;
    let viewport = out.map_or(ViewportId::ROOT, Out::viewport_of);
    let mut full = ctx.run_ui(RawInput { events, ..input(viewport) }, |ui| {
        let mut host = Host { views, pool, toast: &mut toast, keyed: true, ctx, root, front: layout.front };
        match out {
            Some(w) => drop(layout.ui_out(ui, &mut host, w, false)),
            None => drop(layout.ui(ui, &mut host, false)),
        }
    });
    full.textures_delta.clear();
}

fn views(card: &Card, pool: &Pool, root: &std::path::Path) -> Views {
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).unwrap();
    Views::new(ascended::view::View::open(card, pool, (&told, root), ([320, 184], wgpu::TextureFormat::Rgba8Unorm), None).expect("a world"))
}

/// On as much stack as the editor's own thread has (`build.rs`): a test's has a quarter, which a world's view and the tabs have outgrown.
fn roomy(run: fn()) {
    let ran = std::thread::Builder::new().stack_size(8 << 20).spawn(run).expect("a thread");
    if let Err(e) = ran.join() {
        std::panic::resume_unwind(e);
    }
}

/// The Worlds tab taken out of the dock: in a window of its own, laid out there by that window's pass, and back in the dock as it shuts,
/// never made again (what it holds goes with it); where its window was, kept for the next run and read again; the View never taken out.
#[test]
fn a_tab_taken_out_keeps_what_it_holds() {
    roomy(out_and_back);
}
fn out_and_back() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let mut vs = views(&card, &pool, &root);
    let ctx = context();
    let mut layout = Layout::new(Which::Worlds, serde_json::Map::new(), (None, &[]));
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    assert!(layout.made >= 3 && layout.dock.has(Which::Worlds), "the View, the Worlds and the Helpbook made: {}", layout.made);

    layout.take_out(Which::Worlds);
    layout.take_out(Which::View);
    assert!(!layout.dock.has(Which::Worlds) && layout.dock.has(Which::View), "out of the dock, the View in it");
    assert_eq!(layout.out.iter().map(|o| o.which).collect::<Vec<_>>(), [Which::Worlds], "one window out");
    // (The tab that shared its place, the Light and layers, is shown and made now: counted from here.)
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    let made = layout.made;
    for _ in 0..3 {
        pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
        pass(&ctx, &mut layout, &mut vs, (&pool, &root), Some(Which::Worlds));
    }
    assert_eq!(layout.made, made, "laid out in its window, not made again");

    let kept = Out { which: Which::Worlds, at: Some([-1200, 40]), size: [700, 900] };
    assert_eq!(Out::read(&kept.written()), Some(kept), "its window's place read again");
    assert_eq!(Out::read(&Out { which: Which::View, ..kept }.written()), None, "never the View");
    let again = Layout::new(Which::View, serde_json::Map::new(), (Some(&layout.dock.kept().written()), &[kept]));
    assert!(!again.dock.has(Which::Worlds) && again.out == [kept], "out again on the next run");

    layout.put_back(Which::Worlds);
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    assert!(layout.dock.has(Which::Worlds) && layout.out.is_empty(), "back in the dock");
    assert_eq!(layout.made, made, "as it was");
}

/// A tool's thread asking egui to repaint (the frame tiles' do, as their frames come), with no pass running, asks for the editor's window:
/// every window out is drawn again with it; one window's own ask draws only it.
#[test]
fn a_tab_taken_out_redraws_when_its_thread_asks() {
    let ctx = context();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let told = asked.clone();
    ctx.set_request_repaint_callback(move |a| told.lock().unwrap().push(a.viewport_id));
    let outs = [Out { which: Which::FrameTiles, at: None, size: Out::SIZE }, Out { which: Which::Helpbook, at: None, size: Out::SIZE }];
    // (Some passes, till none asks for another: egui calls back only for an ask sooner than one already waiting.)
    for _ in 0..4 {
        let mut full = ctx.run_ui(input(ViewportId::ROOT), |ui| {
            for o in &outs {
                ui.ctx().show_viewport_deferred(o.viewport(), egui::ViewportBuilder::default(), |_, _| {});
            }
        });
        full.textures_delta.clear();
    }
    asked.lock().unwrap().clear();
    let thread = ctx.clone();
    std::thread::spawn(move || thread.request_repaint()).join().unwrap();
    let by_thread = asked.lock().unwrap().clone();
    assert!(!by_thread.is_empty(), "the thread's ask reached the editor");
    for a in by_thread {
        assert_eq!(redraws(a, &outs), [outs[0].viewport(), outs[1].viewport()], "every window out drawn again");
    }
    assert_eq!(redraws(outs[1].viewport(), &outs), [outs[1].viewport()], "its own ask: it alone");
    // (One that asks at once is drawn again in a while: the editor's window has its turn between.)
    let ms = std::time::Duration::from_millis;
    assert_eq!([ms(0), ms(40), ms(90_000)].map(ascended::outs::again), [Some(ms(8)), Some(ms(40)), None]);
}

/// The card lost with a window out: every tab made again from what it kept, the one out still out and laid out in its window.
#[test]
fn ae_meets_a_lost_card() {
    roomy(lost);
}
fn lost() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let mut vs = views(&card, &pool, &root);
    let ctx = context();
    let mut layout = Layout::new(Which::View, serde_json::Map::new(), (None, &[Out { which: Which::Helpbook, at: None, size: Out::SIZE }]));
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), Some(Which::Helpbook));
    let made = layout.made;
    layout.again();
    let ctx = context();
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), Some(Which::Helpbook));
    assert_eq!(layout.out.iter().map(|o| o.which).collect::<Vec<_>>(), [Which::Helpbook], "still out");
    assert!(!layout.dock.has(Which::Helpbook), "not in the dock");
    assert_eq!(layout.made, 2 * made, "each made again once");
}

/// The editor's own window: where it stood and how large, and whether maximised, written in its state file and read again on the next run;
/// its corner dropped where no screen has its title bar now (one unplugged since), its size kept (the owner, 2026-12-22: "have the editor
/// remember its window size and position").
#[test]
fn the_editor_s_window_is_where_it_was_left() {
    use ascended::state::{self, Placed};
    let file = std::env::temp_dir().join(format!("ascended-placed-{}.json", std::process::id()));
    let placed = Placed { at: Some([-1700, 120]), size: [1500, 900], whole: true };
    let mut s = state::read(&file);
    assert_eq!(s.window, None, "none at first");
    s.window = Some(placed);
    state::write(&file, &s);
    let again = state::read(&file);
    std::fs::remove_file(&file).ok();
    assert_eq!(again.window, Some(placed), "read again");
    // (Two screens, the left one at -1920; then the left one unplugged.)
    let two = [([-1920, 0], [1920, 1080]), ([0, 0], [2560, 1440])];
    assert_eq!(placed.on(&two), placed, "on the left screen");
    assert_eq!(placed.on(&two[1..]), Placed { at: None, ..placed }, "its screen gone: Windows places it, its size kept");
    // (Less than its least is brought up to it; a file that says nothing of it, none.)
    let small = Placed::read(&serde_json::json!({ "size": [10, 10] })).expect("a size");
    assert!(small.size[0] >= 640 && small.size[1] >= 400 && small.at.is_none() && !small.whole, "{small:?}");
    assert_eq!(Placed::read(&serde_json::json!({ "at": [0, 0] })), None);
}

/// The Sound Map, beside the View then in its window: the world's view is shown, and it is the world itself that is heard, as one looks; another place chosen is
/// heard in its stead; both shut, the world's sound is its own again (none: it was silent).
#[test]
fn the_sound_map_hears_the_world_one_flies() {
    roomy(beside_then_out);
}
fn beside_then_out() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let mut vs = views(&card, &pool, &root);
    let ctx = context();
    let mut layout = Layout::new(Which::View, serde_json::Map::new(), (None, &[]));
    // (Some frames, the map's pass with them where it is out.)
    let frames = |layout: &mut Layout, vs: &mut Views, n: usize| {
        for _ in 0..n {
            pass(&ctx, layout, vs, (&pool, &root), None);
            if layout.out.iter().any(|o| o.which == Which::SoundMap) {
                pass(&ctx, layout, vs, (&pool, &root), Some(Which::SoundMap));
            }
            let mut encoder = card.device.create_command_encoder(&Default::default());
            vs.world.frame((&card, &pool, &reports), &mut encoder).unwrap();
            card.queue.submit([encoder.finish()]);
            vs.world.sent();
            let Views { sounds, world, .. } = &mut *vs;
            match sounds {
                Some(s) => s.frame(world, (&pool, &root)),
                None => world.sounds_as(ascended::view::Its::Own),
            }
        }
    };
    vs.want_sounds();
    frames(&mut layout, &mut vs, 1);
    assert_eq!((vs.shown, layout.dock.has(Which::SoundMap)), (Shown::Sounds, false), "a view to begin with");
    for by in [Where::Beside, Where::Window] {
        vs.sounds.as_mut().unwrap().wants = Some(by);
        frames(&mut layout, &mut vs, 5);
        // (The world in, the recordings read, then a while.)
        let began = std::time::Instant::now();
        while began.elapsed().as_secs() < 90 && vs.sounds.as_ref().is_none_or(|s| !(s.lives() && s.settled() && s.figures.is_some())) {
            frames(&mut layout, &mut vs, 1);
        }
        assert_eq!((layout.dock.has(Which::SoundMap), layout.out.len()), (by == Where::Beside, usize::from(by == Where::Window)), "{by:?}");
        assert!(vs.shown == Shown::World && vs.world.rect.is_some() && vs.choices().all(|s| s != Shown::Sounds), "the world's view, seen beside it");
        let s = vs.sounds.as_ref().unwrap();
        assert!(s.lives() && s.figures.is_some_and(|f| f.lasting > 0.0) && !s.marks.is_empty(), "{}", s.said());
        let look = vs.world.flown.at.in_sky();
        let turned = look[0].atan2(look[2]).to_degrees().rem_euclid(360.0);
        assert!((s.look.turned - turned).abs() < 0.5, "it looks where one looks: {} and {turned}", s.look.turned);
        let compass = desk::whereabouts::heading(&vs.world.flown, &vs.world.flown.at);
        assert!(s.said().contains(&format!("; facing {:.0}\u{b0}", compass.round() % 360.0)), "by the world's own north, {compass}: {}", s.said());
        assert!(vs.world.sounding().is_some(), "heard by the world's own sound");
        // (Turned, the next time.)
        vs.world.flown.at.yaw -= 1.0;
    }
    vs.sounds.as_mut().unwrap().look.placed(4);
    frames(&mut layout, &mut vs, 40);
    let s = vs.sounds.as_ref().unwrap();
    assert!(!s.lives() && s.said().starts_with("Woods") && vs.world.sounding().is_none(), "a wood in its stead: {}", s.said());
    layout.put_back(Which::SoundMap);
    vs.sounds_shut(true, false);
    layout.dock.remove(Which::SoundMap);
    frames(&mut layout, &mut vs, 1);
    assert!(vs.sounds.is_none() && vs.world.sounding().is_none() && vs.shown == Shown::World);
}

/// A tab dragged past the window's edge and let go there is taken out into a window of its own, its heading under the pointer; let go inside, it stays in the
/// dock; the View, dragged out, stays.
#[test]
fn a_tab_dragged_past_the_edge_is_taken_out() {
    roomy(dragged_out);
}
fn dragged_out() {
    use ascended::brought::Stand;
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let mut vs = views(&card, &pool, &root);
    let ctx = context();
    // (Beside the View, alone under its title.)
    let alone = |w| Kept::Tabs(vec![Kept::Tab(w)], 0);
    let dock = Kept::Row(vec![(alone(Which::View), 3.0), (alone(Which::Worlds), 1.0)]).written();
    let mut layout = Layout::new(Which::Worlds, serde_json::Map::new(), (Some(&dock), &[]));
    layout.stands.main = Stand { at: [100.0, 50.0], ppp: 1.5 };
    // (From a tab's title, just over what it holds, to a place; or from the bar it is alone in, beside it.)
    let mut drag_by = |layout: &mut Layout, which: Which, by: f32, to: egui::Pos2| {
        pass(&ctx, layout, &mut vs, (&pool, &root), None);
        let from = layout.dock.rect_of(which).unwrap().left_top() + egui::vec2(by, -10.0);
        hand(&ctx, layout, &mut vs, (&pool, &root), (None, [from, to]));
    };
    drag_by(&mut layout, Which::Worlds, 300.0, egui::pos2(1600.0, 200.0));
    assert!(!layout.dock.has(Which::Worlds) && layout.out.len() == 1, "by its bar");
    layout.put_back(Which::Worlds);
    let mut drag = |layout: &mut Layout, which: Which, to: egui::Pos2| drag_by(layout, which, 20.0, to);
    drag(&mut layout, Which::Worlds, egui::pos2(300.0, 300.0));
    assert!(layout.dock.has(Which::Worlds) && layout.out.is_empty(), "let go inside, it stays");
    drag(&mut layout, Which::Worlds, egui::pos2(1600.0, 200.0));
    assert!(!layout.dock.has(Which::Worlds), "out of the dock");
    let [out] = layout.out[..] else { panic!("one window out: {:?}", layout.out) };
    let [x, y] = out.at.expect("where it was let go").map(|v| v as f32);
    // (Let go at 1600, 200 points: 2500, 350 px of the screen.)
    assert!(out.which == Which::Worlds && (2200.0..2500.0).contains(&x) && (280.0..350.0).contains(&y), "under the pointer: {out:?}");
    drag(&mut layout, Which::View, egui::pos2(1600.0, 200.0));
    assert!(layout.dock.has(Which::View) && layout.out.len() == 1, "the View never");
    // (Back, then past its left edge.)
    layout.put_back(Which::Worlds);
    drag(&mut layout, Which::Worlds, egui::pos2(-400.0, 300.0));
    assert!(!layout.dock.has(Which::Worlds) && layout.out.len() == 1, "past its left edge as past its right one");
    // (Back, then on the left of all: as wide there as a tab one can use.)
    layout.put_back(Which::Worlds);
    drag(&mut layout, Which::Worlds, egui::pos2(6.0, 400.0));
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    let r = layout.dock.rect_of(Which::Worlds).unwrap();
    assert!(r.left() < 100.0 && r.width() > 200.0, "on the left, half of what the View had: {r:?}");
}

/// A window out brought back by its handle: pressed, its tab is back in the dock; dragged over the editor's window, it shows where it would land and lands
/// there, half of the place it was let go in or with its tabs; let go over nothing, it stays out.
#[test]
fn a_window_out_lands_where_it_is_let_go() {
    roomy(brought_back);
}
fn brought_back() {
    use ascended::brought::{Stand, placed};
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let mut vs = views(&card, &pool, &root);
    let ctx = context();
    let alone = |w| Kept::Tabs(vec![Kept::Tab(w)], 0);
    let dock = Kept::Row(vec![(alone(Which::View), 3.0), (alone(Which::Light), 1.0)]).written();
    let mut layout = Layout::new(Which::View, serde_json::Map::new(), (Some(&dock), &[]));
    // (The window out 2000 px right of the editor's, at another scale.)
    (layout.stands.main, layout.stands.out) = (Stand { at: [100.0, 50.0], ppp: 1.0 }, Stand { at: [2100.0, 50.0], ppp: 2.0 });
    let mut heading = egui::Pos2::ZERO;
    for (part, side) in [(egui::vec2(0.5, 0.95), "below"), (egui::vec2(0.03, 0.5), "left"), (egui::vec2(0.5, 0.52), "with")] {
        layout.take_out(Which::Worlds);
        pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
        pass(&ctx, &mut layout, &mut vs, (&pool, &root), Some(Which::Worlds));
        // (The heading's row as `ui::chrome::window` lays it, three buttons at its right.)
        let u = ui::look::UNIT;
        let row = egui::Rect::from_min_max(egui::pos2(0.0, 0.8 * u), egui::pos2(1400.0 - 1.0 * u - 3.0 * 2.4 * u - 1.0 * u, 3.2 * u));
        heading = placed(row).0.center();
        let light = layout.dock.rect_of(Which::Light).unwrap();
        let to = light.min + part * light.size();
        let t = layout.dock.target(to).unwrap();
        assert_eq!(format!("{:?}", t.side).to_lowercase(), side, "at {to:?}");
        let held = layout.stands.out.within(layout.stands.main.on_screen(to));
        hand(&ctx, &mut layout, &mut vs, (&pool, &root), (Some(Which::Worlds), [heading, held]));
        assert!(layout.out.is_empty() && layout.brought.is_none() && layout.front == Which::Worlds, "{side}: back in the editor");
        let Kept::Row(parts) = layout.dock.kept() else { panic!("a row: {:?}", layout.dock.kept()) };
        assert_eq!(parts[0].0, alone(Which::View), "{side}: the View as it was");
        match side {
            "below" => assert!(matches!(&parts[1].0, Kept::Column(c) if c[0].0 == alone(Which::Light) && c[1].0 == alone(Which::Worlds)), "{parts:?}"),
            "left" => assert!(parts[1].0 == alone(Which::Worlds) && parts[2].0 == alone(Which::Light), "{parts:?}"),
            _ => assert_eq!(parts[1].0, Kept::Tabs(vec![Kept::Tab(Which::Light), Kept::Tab(Which::Worlds)], 1)),
        }
    }
    layout.take_out(Which::Worlds);
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), None);
    pass(&ctx, &mut layout, &mut vs, (&pool, &root), Some(Which::Worlds));
    hand(&ctx, &mut layout, &mut vs, (&pool, &root), (Some(Which::Worlds), [heading, egui::pos2(1500.0, 200.0)]));
    assert!(layout.out.len() == 1 && layout.brought.is_none(), "let go past the editor's window, it stays out");
    hand(&ctx, &mut layout, &mut vs, (&pool, &root), (Some(Which::Worlds), [heading, heading]));
    assert!(layout.out.is_empty() && layout.dock.has(Which::Worlds), "pressed, it is back");
}
