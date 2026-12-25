//! Tabs taken out into windows of their own (docs/ascended-editor-plan/02-the-program.md §7, A3 step 4): one egui context for all, each
//! window one of its viewports, its pass run by the editor.
#![allow(clippy::unwrap_used)]
use std::sync::{Arc, Mutex};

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
fn pass(ctx: &egui::Context, layout: &mut Layout, views: &mut Views, (pool, root): (&Pool, &std::path::Path), out: Option<Which>) {
    let mut toast = None;
    let viewport = out.map_or(ViewportId::ROOT, Out::viewport_of);
    let mut full = ctx.run_ui(input(viewport), |ui| {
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
