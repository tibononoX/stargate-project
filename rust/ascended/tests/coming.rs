//! The editor's worlds made beside its window (`ascended::coming`): its tabs before there is one, a viewer's own copy, and what a view hears
//! while its loading screen is up.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;
use std::time::{Duration, Instant};

use ascended::coming::{With, viewers};
use ascended::layout::Layout;
use ascended::tab::{Bare, Over};
use ascended::tabs::Which;
use ascended::views::{Shown, Views};
use base::jobs::Pool;
use desk::card::Card;
use desk::loading::{Loading, ROUND};
use desk::reports::Reports;
use desk::told::{By, Told};
use winit::keyboard::KeyCode;
use world::worlds::Which as World;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Every text a pass laid out.
fn texts(shape: &egui::Shape, all: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(t) => all.push(t.galley.text().to_string()),
        egui::Shape::Vec(v) => v.iter().for_each(|s| texts(s, all)),
        _ => {}
    }
}

/// Before there is a world: the View holds its loading screen, the Helpbook its page; a tab that needs a world waits, and what it kept is not lost
/// if the editor is shut then.
#[test]
fn before_a_world_the_tabs_that_need_none_work() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut kept = serde_json::Map::new();
    kept.insert(Which::Light.name().into(), serde_json::json!({ "hidden": 5 }));
    let mut layout = Layout::new(Which::Light, kept.clone(), (None, &[]));
    let mut said = Vec::new();
    for _ in 0..3 {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 960.0))), ..Default::default() };
        let mut full = ctx.run_ui(raw, |ui| {
            let mut bare = Bare { loading: Loading { which: World::gate(3000), step: 3, within: 0.42 }, keyed: true, ctx: &ctx, front: Which::View };
            layout.ui(ui, Over::Coming(&mut bare), false);
        });
        full.textures_delta.clear();
        said.clear();
        full.shapes.iter().for_each(|s| texts(&s.shape, &mut said));
    }
    for words in ["World 3000", "42 %", "WAITING FOR THE WORLD…", Which::Light.help().about] {
        assert!(said.iter().any(|s| s == words), "{words:?} is not among {said:?}");
    }
    assert_eq!(layout.made, 2, "the View and the Helpbook alone");
    assert_eq!(layout.kept(), kept, "what a tab kept is still kept");
}

/// A session's copy says whose it is and what for in its heading, between the menus and the window's three buttons, cut short where there is no room;
/// a tab's window out too; the owner's own says nothing.
#[test]
fn a_session_s_copy_says_whose_it_is() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    // (What is laid out in a window so wide, a tab's own (`out`) or the editor's: each text, where, and whether it was cut.)
    let laid = |whose: Option<[&str; 2]>, wide: f32, out: Option<Which>| {
        let mut layout = Layout::new(Which::View, serde_json::Map::new(), (None, &[])).run_by(whose.map(|w| w.map(String::from)));
        let mut all = Vec::new();
        for _ in 0..3 {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(wide, 800.0))), ..Default::default() };
            let mut full = ctx.run_ui(raw, |ui| {
                let mut bare = Bare { loading: Loading { which: World::gate(3000), step: 3, within: 0.42 }, keyed: true, ctx: &ctx, front: Which::View };
                match out {
                    Some(w) => layout.ui_out(ui, Over::Coming(&mut bare), w, false),
                    None => layout.ui(ui, Over::Coming(&mut bare), false),
                };
            });
            full.textures_delta.clear();
            all.clear();
            for s in &full.shapes {
                if let egui::Shape::Text(t) = &s.shape {
                    all.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()), t.galley.elided));
                }
            }
        }
        all
    };
    let (who, why) = ("Tool - A trial", "The rocks' lichens looked at on four worlds, the Nature Viewer's stones beside the web's, from near and from afar, by day and by night");
    let find = |all: &[(String, egui::Rect, bool)], of: &str| all.iter().find(|t| t.0.starts_with(of)).cloned();
    for (what, wide, out, cut) in [("Rocks", 1600.0, None, false), (why, 1600.0, None, true), (why, 1024.0, None, true), (why, 720.0, Some(Which::Helpbook), true)] {
        let all = laid(Some([who, what]), wide, out);
        let (text, at, elided) = find(&all, who).unwrap_or_else(|| panic!("{wide}: {all:?}"));
        assert!(text == format!("{who}: {what}") && elided == cut, "{wide}: {text}, cut: {elided}");
        let past = find(&all, if out.is_some() { "HELPBOOK" } else { "Settings" }).unwrap().1.right();
        // (The three buttons and their margin: some nine units.)
        assert!(at.left() > past && at.right() < wide - 8.0 * ui::look::UNIT && at.top() > 0.0 && at.bottom() < 3.6 * ui::look::UNIT, "{wide}: {at}, past {past}");
    }
    assert_eq!(find(&laid(Some([who, ""]), 1600.0, None), who).unwrap().0, who, "its turn says nothing: its name alone");
    assert_eq!(find(&laid(None, 1600.0, None), who), None, "the owner's own");
    assert_eq!(ascended::whose::titled("Worlds", None), "Ascended Editor: Worlds");
    assert_eq!(ascended::whose::titled("Worlds", Some(&[who.into(), "Rocks".into()])), "Tool - A trial: Rocks | Worlds");
}

/// The first world and the Nature Viewer's own copy each made beside the thread that draws, which is given back at once; till all of it is in, its
/// view hears nothing: no key, no button, no wheel, and what was held is let go of; the world behind a viewer's loading screen neither.
#[test]
fn a_view_hears_nothing_till_its_world_is_in() {
    // (On a thread of the program's main thread's 8 MB, `build.rs`: a test's 2 MB are too few for two views of a world.)
    std::thread::Builder::new().stack_size(8 << 20).spawn(heard).expect("a thread").join().expect("passed");
}
fn heard() {
    let (Ok(card), pool) = (Card::new(By::default()), Arc::new(Pool::for_this_computer())) else { return };
    let root = desk::files::root().unwrap();
    let reports = Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).unwrap();
    let with = With { pool: &pool, card: &card, format: FORMAT, told: &told, root: &root };
    let first = with.first([320, 184]).unwrap();
    let (from, mut steps) = (Instant::now(), Vec::new());
    while !first.there() && from.elapsed() < Duration::from_secs(200) {
        steps.push(first.loading().step);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!steps.is_empty() && steps.is_sorted() && steps.iter().all(|s| *s < ROUND), "its steps told in order while it is made: {steps:?}");
    let mut views = Views::new(with.view(first, None).unwrap());
    views.world.rect = Some([0, 0, 320, 184]);
    views.world.keyed = true;

    // (All that is asked of the view shown, and whether any of it was taken.)
    let asked = |views: &mut Views| {
        let was = (views.world.flown.walks, views.world.flown.now(), views.world.fly.speed);
        let over = Some([100.0, 100.0]);
        for key in [KeyCode::F6, KeyCode::PageUp, KeyCode::KeyW] {
            assert!(views.key(key, (true, false), None), "the view has the keys: they are not egui's");
        }
        views.clicked(over, Some(false), true);
        views.wheel(over, 2.0);
        let w = &views.world;
        (w.flown.walks, w.flown.now(), w.fly.speed) != was || !w.fly.held.is_empty() || views.hears().is_some_and(ascended::view::View::catches)
    };
    let frame = |views: &mut Views| {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        for v in views.each() {
            v.frame((&card, &pool, &reports), &mut encoder).unwrap();
        }
        card.queue.submit([encoder.finish()]);
        views.each().for_each(ascended::view::View::sent);
        std::thread::sleep(Duration::from_millis(5));
    };
    let settled = |views: &mut Views| {
        let from = Instant::now();
        while views.waits() && from.elapsed() < Duration::from_secs(100) {
            frame(views);
        }
        assert!(!views.waits(), "all of it in, before its longest wait");
    };
    assert!(views.waits() && !asked(&mut views), "nothing is taken while its land, its trees and its light come");
    settled(&mut views);
    assert!(asked(&mut views), "all of it is once they are in");
    assert!(views.world.flown.walks && views.world.fly.held.contains(&KeyCode::KeyW));

    views.want_trees();
    viewers(&mut views, &with, &reports);
    assert!(views.making() && views.trees_coming.is_some() && views.loading().is_some_and(|l| l.step < ROUND), "begun, not waited for");
    views.hushed();
    assert!(views.world.fly.held.is_empty() && !views.world.catches(), "what was held is let go of");
    assert!(!asked(&mut views), "nor is anything taken by the world behind its loading screen");
    views.want_trees();
    views.follow();
    assert!(!views.wanted && views.trees_coming.is_some(), "asked again, the same one");
    let from = Instant::now();
    while views.trees.is_none() && from.elapsed() < Duration::from_secs(200) {
        viewers(&mut views, &with, &reports);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(views.trees.is_some() && views.loading().is_some_and(|l| l.step >= ROUND), "then what is round its eye");
    assert!(views.hears().is_none(), "it hears nothing yet");
    // (Neither laid out nor looked at, as with another window worked in meanwhile: it loads all the same.)
    views.world.rect = None;
    views.each().for_each(|v| v.focus(false));
    settled(&mut views);
    assert!(views.hears().is_some_and(|v| v.orbits()), "its view hears now");
    let hour = views.trees.as_ref().and_then(|v| v.here().hour).expect("a day there");
    assert!((hour - 15.0).abs() < 0.1, "it opens in daylight, whatever the hour there: {hour}");

    views.want_models();
    views.shut(Shown::Models);
    assert!(!views.models_wanted && views.shown == Shown::World, "its tab shut: asked for no more");
    // (The Spaceship editor's is the same view: kept while either's tab is open.)
    views.want_models();
    views.want_ship();
    assert!(views.models_wanted && views.shown == Shown::Ship);
    views.shut(Shown::Models);
    assert!(views.models_wanted && views.shown == Shown::Ship, "the other tab shut: the ship is still asked for");
    views.shut(Shown::Ship);
    assert!(!views.models_wanted && views.shown == Shown::World, "both shut: no more");
}
