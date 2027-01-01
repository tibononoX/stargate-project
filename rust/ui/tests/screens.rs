use sim::binds::{Key, Press};
use ui::controls::{self, Bound, Controls, Slot};
use ui::settings::{Level, Person, Settings, Units};
use ui::stored::Stored;
use ui::{Here, Input, Page, Screens, Shown};

fn pressed(s: &mut Screens, code: &str, t: f64) -> ui::Asked {
    let mut i = Input { size: [1920, 1080], time: t, keys: vec![(Key::of(code), true), (Key::of(code), false)], ..Input::default() };
    s.frame(&mut i, &Here::default()).1
}
fn idle(s: &mut Screens, t: f64) -> (usize, ui::Asked) {
    let mut i = Input { size: [1920, 1080], time: t, ..Input::default() };
    let (shapes, asked) = s.frame(&mut i, &Here::default());
    (shapes.runs.len(), asked)
}

#[test]
fn settings_are_written_and_read_again() {
    let mut s = Settings::default();
    (s.game.units, s.game.person) = (Units::Feet, Person::Woman);
    s.graphics.at(Level::Low);
    s.sound.kinds[2] = 0.25;
    s.book.tried = true;
    let mut c = s.controls.controls();
    controls::set(&mut c, Slot::Foot(0), Some(Bound::Press(Press::Key(Key::of("ArrowUp")))));
    controls::set(&mut c, Slot::Button { button: 0, index: 2 }, Some(Bound::Press(Press::Button(Some("Its stick".into()), 7))));
    s.controls = Stored::from(&c);
    let again = Settings::read(&s.written());
    assert_eq!(again, s);
    assert_eq!(again.controls.controls(), c);
    // (What a file cannot say is the default; what is out of bounds, brought in.)
    assert_eq!(Settings::read("not json"), Settings::default());
    // One word of another release's: the rest is as it was left, in its own part too.
    let newer = Settings::read(r#"{"graphics":{"edges":"Some new way","limit":90},"game":{"wide":70},"sound":null}"#);
    assert_eq!((newer.game.wide, newer.graphics.limit, newer.graphics.edges), (70.0, 90, Settings::default().graphics.edges));
    assert_eq!(Settings::read(r#"{"game":{"wide":400}}"#).game.wide, ui::settings::WIDES[1]);
    // (A file from when a player could hold the worlds' clock: that forgotten, the rest kept.)
    let old = Settings::read(r#"{"game":{"clock":"Held","wide":70,"units":"Feet"},"sound":{"whole":0.5}}"#);
    assert_eq!((old.game.wide, old.game.units, old.sound.whole, old.game.person), (70.0, Units::Feet, 0.5, Person::Man));
    assert!(!old.written().contains("clock"));
    // (A quality has all the points of the window; fewer are the player's own pick, kept.)
    use ui::settings::{Drawn, Graphics};
    let low = Settings::read(r#"{"graphics":{"quality":"Low","land":"Low","ground":"Low","trees":"Low","grass":"Low"}}"#).graphics;
    assert_eq!((low.drawn, low.drawn.points()), (Drawn::Window, None));
    // (The surf goes with the quality, off at Low; in a file of before it was, set one by one, it is there, as the game had it.)
    assert!(!low.surf);
    // (A quality leaves them as the player has them, picked or read again.)
    let mut held = Graphics { drawn: Drawn::P1440, ..Graphics::default() };
    held.at(Level::Low);
    assert_eq!((held.quality, held.trees, held.drawn), (Some(Level::Low), Level::Low, Drawn::P1440));
    assert_eq!(Settings::read(r#"{"graphics":{"quality":"Low","drawn":"P1080"}}"#).graphics.drawn, Drawn::P1080);
    let own = Settings::read(r#"{"graphics":{"quality":null,"land":"Low","ground":"Ultra","drawn":"P1080"}}"#).graphics;
    // (Of before the land from the air and the ground's depth were set apart: as the one each was a part of; once there, as they say.)
    assert_eq!((own.aloft, own.depth), (Level::Low, Level::Ultra));
    assert!(own.surf);
    let apart = Settings { graphics: Graphics { aloft: Level::Medium, surf: false, ..own.clone() }, ..Settings::default() };
    assert_eq!(Settings::read(&apart.written()), apart);
    assert_eq!((own.quality, own.drawn, own.drawn.points()), (None, Drawn::P1080, Some(1920 * 1080)));
}

#[test]
fn every_slot_is_read_and_set_the_same_way() {
    let mut c = Controls::default();
    let rows = controls::rows(&c);
    assert!(rows.len() >= 3 + 8 + 6 + 7);
    for row in &rows {
        for s in &row.slots {
            let was = controls::get(&c, *s);
            if let Some(b) = was.clone() {
                controls::set(&mut c, *s, Some(b));
                assert_eq!(controls::get(&c, *s), was, "{} {s:?}", row.name);
            }
        }
    }
    assert_eq!(c, Controls::default());
    assert_eq!(controls::key_name(&Key::of("ShiftLeft"), &Default::default()), "Left Shift");
    assert_eq!(controls::key_name(&Key::of("KeyW"), &Default::default()), "W");
    assert_eq!(controls::key_name(&Key::of("KeyW"), &controls::Caps(vec![("KeyW", 'z')])), "Z", "a French one's");
}

/// A controller's Menu opens Esc's menu; its cross goes down it, A does what is in hand, B goes back; a bar in hand is set left and right.
#[test]
fn a_controller_goes_about_in_the_menus() {
    let mut s = Screens::new(Settings::default(), false);
    let mut t = 1.0;
    // (A button pressed, then half a second for what it opens to be there.)
    let mut press = |s: &mut Screens, k: usize| {
        let mut i = Input { size: [1920, 1080], time: t, pad: vec![(None, k)], ..Input::default() };
        s.frame(&mut i, &Here::default());
        for _ in 0..10 {
            t += 0.05;
            idle(s, t);
        }
    };
    let [a, b, after, menu, down, left, right] = [0, 1, 5, 9, 13, 14, 15];
    press(&mut s, a);
    assert_eq!(s.shown, None, "in play A is play's");
    press(&mut s, menu);
    assert_eq!(s.shown, Some(Shown::Paused));
    press(&mut s, a);
    assert_eq!(s.shown, None, "the first in hand: Resume");
    press(&mut s, menu);
    press(&mut s, down);
    press(&mut s, down);
    press(&mut s, a);
    assert_eq!(s.shown, Some(Shown::Encyclopedia), "two down");
    press(&mut s, b);
    assert_eq!(s.shown, Some(Shown::Paused));
    // (Back in the menu, what one came from is in hand.)
    press(&mut s, down);
    press(&mut s, a);
    assert!(matches!(s.shown, Some(Shown::Options(_))), "one more: Options: {:?}", s.shown);
    press(&mut s, down);
    press(&mut s, after);
    assert_eq!(s.shown, Some(Shown::Options(Page::Graphics)), "a control in hand is no typing");
    press(&mut s, b);
    assert_eq!(s.shown, Some(Shown::Paused));
    s.show(Some(Shown::Options(Page::Interface)));
    press(&mut s, down);
    let was = s.settings.interface.clone();
    press(&mut s, right);
    press(&mut s, left);
    assert_ne!(s.settings.interface, was, "from the pages to a bar, and it set lower");
    assert!(matches!(s.shown, Some(Shown::Options(Page::Interface))));
    press(&mut s, after);
    assert_eq!(s.shown, Some(Shown::Options(Page::Interface)), "the last page");
    press(&mut s, b);
    press(&mut s, b);
    assert_eq!(s.shown, None);
    s.show(Some(Shown::Map(ui::MapLevel::Ground)));
    press(&mut s, after);
    assert_eq!(s.shown, Some(Shown::Map(ui::MapLevel::Planet)));
    press(&mut s, 8);
    assert_eq!(s.shown, None, "View shuts the map");
    press(&mut s, 8);
    assert_eq!(s.shown, None, "in play it is play's, which asks for the map as it is held");
    s.frame(&mut Input { size: [1920, 1080], time: 60.0, map: true, ..Input::default() }, &Here::default());
    assert!(matches!(s.shown, Some(Shown::Map(_))), "{:?}", s.shown);
}

#[test]
fn esc_opens_the_menu_and_shuts_it() {
    let mut s = Screens::new(Settings::default(), false);
    assert_eq!(idle(&mut s, 0.0).0, 0, "nothing shown, nothing drawn");
    assert!(pressed(&mut s, "Escape", 0.01).holds);
    assert_eq!(s.shown, Some(Shown::Paused));
    let (runs, asked) = idle(&mut s, 0.5);
    assert!(runs > 0 && asked.holds);
    s.show(Some(Shown::Options(Page::Graphics)));
    idle(&mut s, 0.6);
    pressed(&mut s, "Escape", 0.7);
    assert_eq!(s.shown, Some(Shown::Paused), "Esc goes back a step");
    pressed(&mut s, "Escape", 0.8);
    assert_eq!(s.shown, None);
    // (Shut, but drawn until it is switched off.)
    assert!(idle(&mut s, 0.85).0 > 0);
    assert_eq!(idle(&mut s, 1.2).0, 0);
    // (The map's key opens the map; the developer's panel is not there in a game for players.)
    pressed(&mut s, "KeyM", 1.3);
    assert!(matches!(s.shown, Some(Shown::Map(_))));
    pressed(&mut s, "KeyM", 1.4);
    pressed(&mut s, "F3", 1.5);
    assert_eq!((s.shown, s.dev.0), (None, false));
}

#[test]
fn the_menus_open_at_once_without_motion() {
    let mut settings = Settings::default();
    settings.game.motion = 0.0;
    let mut s = Screens::new(settings, true);
    pressed(&mut s, "Escape", 0.0);
    pressed(&mut s, "Escape", 0.001);
    assert_eq!(idle(&mut s, 0.002).0, 0, "shut at once");
    pressed(&mut s, "F3", 0.01);
    assert!(s.dev.0 && idle(&mut s, 0.02).0 > 0);
}

#[test]
fn options_is_opened_by_a_click() {
    const SIZE: [u32; 2] = [1920, 1080];
    let mut s = Screens::new(Settings::default(), false);
    s.show(Some(Shown::Paused));
    let mut t = 0.0;
    let at = |s: &mut Screens, t: &mut f64, pointer: [f32; 2], clicks: Vec<(usize, bool)>| {
        *t += 0.05;
        let mut i = Input { size: SIZE, time: *t, pointer: Some(pointer), clicks, ..Input::default() };
        s.frame(&mut i, &Here::default());
    };
    for _ in 0..20 {
        at(&mut s, &mut t, [0.0, 0.0], Vec::new());
    }
    // (Down the pause menu's column at the left, a click every 6 px, the menu opened again if one shut it or opened another screen, till the options come.)
    let ppp = ui::look::pixels_per_point(SIZE);
    let x = (5.0 + 10.0) * ui::look::UNIT * ppp;
    let mut y = 0.0;
    // (A click on a button is heard, one beside them is not.)
    let (mut heard, mut quiet) = (false, false);
    while y < SIZE[1] as f32 && !matches!(s.shown, Some(Shown::Options(_))) {
        if s.shown != Some(Shown::Paused) {
            s.show(Some(Shown::Paused));
            for _ in 0..20 {
                at(&mut s, &mut t, [0.0, 0.0], Vec::new());
            }
        }
        at(&mut s, &mut t, [x, y], Vec::new());
        let was = s.shown;
        s.did = ui::Did::default();
        at(&mut s, &mut t, [x, y], vec![(0, true)]);
        at(&mut s, &mut t, [x, y], vec![(0, false)]);
        assert!(s.shown == was || s.did.pressed, "a button pressed and not heard, {y} down");
        (heard, quiet) = (heard | s.did.pressed, quiet | !s.did.pressed);
        y += 6.0;
    }
    assert!(heard && quiet, "every click heard, or none");
    assert!(matches!(s.shown, Some(Shown::Options(_))), "a click on Options opens them");
    for _ in 0..20 {
        at(&mut s, &mut t, [0.0, 0.0], Vec::new());
    }
    assert!(matches!((s.shown, s.drawn()), (Some(Shown::Options(_)), Some(Shown::Options(_)))), "and they are drawn, and stay");
}

/// Looking round, each axis's tuning, binds added and taken off: all kept with the settings; a file from before them reads the game's own.
#[test]
fn the_controls_options_are_kept() {
    use sim::binds::{AxisBind, Source};
    let mut s = Settings::default();
    let mut c = s.controls.controls();
    c.looks = sim::binds::Looks { invert: true, turn: 140.0, turn_up: 80.0, soft: 0.3, curve_x: 1.0, curve_y: 2.5, curve_walk: 1.0, dead: 0.1, dead_walk: 0.3 };
    let throttle = c.binds.axes[0].len();
    let slot = controls::new_axis(&c, 0);
    controls::set(&mut c, slot, Some(Bound::Source(Source::Axis(Some("Lever".into()), 2))));
    let t = controls::tuning(&mut c, 0, throttle).expect("a stick");
    assert_eq!(t.dead, sim::binds::DEAD[0]);
    (t.full, t.curve, t.sat_y) = (true, 0.4, 0.9);
    assert!(controls::rows(&c).iter().any(|r| r.name == "Throttle reverse"), "reverse once a throttle has its full range");
    let roll = c.binds.axes[5].len();
    assert_eq!(controls::add_keys(&mut c, 5), Some(Slot::AxisKey { axis: 5, bind: roll, plus: false }));
    controls::drop_bind(&mut c, 3, 0);
    assert!(!c.binds.axes[3].iter().any(|b| matches!(b, AxisBind::Axis(Source::MouseX, _))));
    s.controls = Stored::from(&c);
    let again = Settings::read(&s.written());
    assert_eq!(again.controls.controls(), c);
    let old = Settings::read(r#"{"controls":{"look":2.0}}"#).controls.controls();
    assert_eq!((old.look, old.looks), (2.0, sim::binds::Looks::default()));
    assert!(!controls::rows(&Controls::default()).iter().any(|r| r.name == "Throttle reverse"));
}

/// The developer's panel, its figures unchanged, drawn the same frame after frame: anchored at the bottom by its own height, it moved by a
/// fraction of a pixel each frame and its rows were seen to jump (the owner's video, 2026-12-21).
#[test]
fn the_developer_s_panel_holds_still() {
    use ui::DevLine::{Head, Row};
    let mut s = Screens::new(Settings::default(), true);
    s.dev.0 = true;
    let lines = vec![
        Head("FRAMES"),
        Row("Frames", "30 a second, longest 41.3 ms".into()),
        Row("Card", "NVIDIA GeForce RTX 4060 Ti, Dx12, 2560 x 1440".into()),
        Head("CAMERA"),
        Row("Facing", "330°, 1° down".into()),
        Row("Width", "89°".into()),
    ];
    let here = Here { dev: Some(lines), ..Here::default() };
    let mut drawn = Vec::new();
    for k in 0..40 {
        let mut i = Input { size: [2560, 1437], time: f64::from(k) / 60.0, ..Input::default() };
        drawn.push(s.frame(&mut i, &here).0.corners.clone());
    }
    for k in 30..40 {
        assert!(drawn[k] == drawn[k - 1], "frame {k} drawn otherwise than the one before");
    }
}

/// The developer's panel open, the pointer is its own only over it: a click elsewhere in the view catches the mouse again (the owner,
/// 2026-12-21: "When debug panel is opened, the mouse cannot get recaptured by the game").
#[test]
fn the_developer_s_panel_has_the_pointer_over_it_alone() {
    let mut s = Screens::new(Settings::default(), true);
    s.dev.0 = true;
    let here = Here { dev: Some(vec![ui::DevLine::Row("Frames", "60 a second".into())]), ..Here::default() };
    let at = |s: &mut Screens, p: [f32; 2], k: u32| {
        let mut i = Input { size: [1920, 1080], time: f64::from(k) / 60.0, pointer: Some(p), ..Input::default() };
        s.frame(&mut i, &here);
        s.has_pointer()
    };
    for k in 0..3 {
        at(&mut s, [960.0, 540.0], k);
    }
    assert!(!at(&mut s, [960.0, 540.0], 3), "the view's middle is the game's");
    assert!(at(&mut s, [60.0, 1030.0], 4), "its bottom left corner is the panel's");
    assert!(!at(&mut s, [1800.0, 1030.0], 5), "the bottom right is the game's");
}

/// However many its lines, and in a small window, its buttons are on the screen, those that are on told so by their light; the pointer over one is the panel's.
#[test]
fn the_developer_s_buttons_are_always_on_the_screen() {
    for size in [[1920, 1080], [1280, 720], [1024, 768], [3440, 1440]] {
        let mut s = Screens::new(Settings::default(), true);
        s.dev.0 = true;
        s.tells();
        let figure = |n: &'static str| ui::DevLine::Graph(n, "1.00 ms".into(), vec![1.0, 2.0, 1.0], 16.7);
        let lines = [vec![ui::DevLine::Head("WORLD")], vec![figure("Clock"); 30], vec![ui::DevLine::Head("FRAMES")], vec![figure("sky"); 60], vec![ui::DevLine::Head("TO COME BACK"), ui::DevLine::Row("Spot", "3000 5.1N".into())]].concat();
        let here = Here { dev: Some(lines), pace: Some(sim::clock::Pace::Live), hour: Some(14.0), ..Here::default() };
        for k in 0..10 {
            s.frame(&mut Input { size, time: f64::from(k) * 0.05, ..Input::default() }, &here);
        }
        for name in ["F12 mark", "F5 no HUD", "test gates"] {
            let [x, y] = on_card(&s, name).unwrap_or_else(|| panic!("{name} at {size:?}"));
            assert!(x > 0.0 && x < size[0] as f32 && y > 0.0 && y < size[1] as f32 - 8.0, "{name} at {size:?}: {x},{y}");
        }
        let words = &s.told.as_ref().expect("told").words;
        assert!(words.iter().any(|w| w.text == "Spot"), "what one comes back by is kept: {size:?}");
    }
}

/// The paused menu open, the panel stands beside it: a click on its buttons is the menu's (seen on a picture, 2026-12-24: it lay over them).
#[test]
fn the_developer_s_panel_stands_beside_the_menu() {
    let mut s = Screens::new(Settings::default(), true);
    s.dev.0 = true;
    s.show(Some(Shown::Paused));
    let lines = (0..45).map(|_| ui::DevLine::Row("Frames", "60 a second".into())).collect();
    let here = Here { dev: Some(lines), ..Here::default() };
    let mut t = 0.0;
    let mut at = |s: &mut Screens, y: f32, clicks: Vec<(usize, bool)>| {
        t += 0.05;
        // (In its buttons' left half, where the panel lay.)
        let mut i = Input { size: [1920, 1080], time: t, pointer: Some([200.0, y]), clicks, ..Input::default() };
        s.frame(&mut i, &here).1.quit
    };
    for _ in 0..20 {
        at(&mut s, 0.0, Vec::new());
    }
    // (Quit is under the view's middle, the last of them: clicked every 6 px up from the bottom, till it is met.)
    let quits = (90..180).rev().any(|k| {
        let y = k as f32 * 6.0;
        at(&mut s, y, Vec::new());
        at(&mut s, y, vec![(0, true)]);
        at(&mut s, y, vec![(0, false)])
    });
    assert!(quits, "the menu's Quit is clicked");
}

/// The worlds' clock is the developer's alone: its pace and its hour in the panel of a development build, by a dropdown and a bar; nowhere in what a
/// player opens, their options' Game page or the panel's own key in a game for players.
#[test]
fn the_worlds_clock_is_set_in_the_developer_s_panel_alone() {
    use sim::clock::Pace;
    let here = Here { dev: Some(Vec::new()), pace: Some(Pace::Live), hour: Some(14.0), ..Here::default() };
    let shown = |s: &mut Screens| {
        s.tells();
        for k in 0..30 {
            s.frame(&mut Input { size: [1920, 1080], time: f64::from(k) * 0.05, ..Input::default() }, &here);
        }
        let said = |c: &&ui::told::Control| c.what == "combobox" || c.what == "slider";
        s.told.as_ref().expect("told").controls.iter().filter(said).map(|c| (c.name.clone(), c.value.clone())).collect::<Vec<_>>()
    };
    let mut dev = Screens::new(Settings::default(), true);
    dev.dev.0 = true;
    let clock = [("Its pace".to_string(), "The real moment".to_string()), ("The hour here".to_string(), "14:00".to_string())];
    assert_eq!(shown(&mut dev), clock);
    let mut player = Screens::new(Settings::default(), false);
    pressed(&mut player, "F3", 0.0);
    player.show(Some(Shown::Options(Page::Game)));
    let game = shown(&mut player);
    assert!(!player.dev.0 && !game.is_empty() && !game.iter().any(|c| clock.iter().any(|d| d.0 == c.0)), "{game:?}");
}

/// A world being opened: its loading screen drawn over all the view, its bar's pulse moving, nothing taken from the player, a menu left
/// open shut and Esc opening none; gone once it is not told, play's keys its own again.
#[test]
fn a_world_being_opened_has_its_loading_screen() {
    use ui::loading::Opening;
    let mut s = Screens::new(Settings::default(), false);
    let steps: &'static [&'static str] = &["Generating its maps", "Placing its gate", "Loading the land in view"];
    let loading = Here { loading: Some(Opening { name: "World 3001".into(), steps, shares: &[0.1, 0.2, 0.7], step: 2, within: 0.4 }), ..Here::default() };
    let mut i = Input { size: [1920, 1080], time: 1.0, ..Input::default() };
    let (shapes, asked) = s.frame(&mut i, &loading);
    assert!(!shapes.runs.is_empty() && asked.holds, "drawn, the keys its own");
    let o = loading.loading.as_ref().expect("told");
    assert!((o.done() - (0.3 + 0.4 * 0.7)).abs() < 1e-9, "its bar by how much of it each step is: {}", o.done());
    // (Its bar's pulse sweeps it from left to right, so the same screen is coloured otherwise a moment later; held still with less motion.)
    let coloured = |s: &mut Screens, time: f64| s.frame(&mut Input { size: [1920, 1080], time, ..Input::default() }, &loading).0.colours.clone();
    assert_ne!(coloured(&mut s, 1.2), coloured(&mut s, 1.6), "its pulse moves");
    let mut still = Settings::default();
    still.game.motion = 0.0;
    let mut held = Screens::new(still, false);
    coloured(&mut held, 1.0);
    assert_eq!(coloured(&mut held, 1.2), coloured(&mut held, 1.6), "still, with less motion");
    let all = |time| Input { size: [1920, 1080], time, pointer: Some([960.0, 540.0]), clicks: vec![(0, true), (0, false)], keys: vec![(Key::of("Escape"), true), (Key::of("Escape"), false)], ..Input::default() };
    let mut i = all(1.1);
    s.frame(&mut i, &loading);
    assert!(s.shown.is_none() && i.keys.is_empty() && i.clicks.is_empty(), "no menu over it, nothing kept for after");
    pressed(&mut s, "Escape", 1.2);
    assert_eq!(s.shown, Some(Shown::Paused), "Esc's menu, no world being opened");
    s.frame(&mut all(1.3), &loading);
    assert_eq!(s.shown, None, "shut as one is");
    let (_, asked) = idle(&mut s, 5.0);
    assert!(!asked.holds, "gone, play's keys its own");
}

/// The address book with every world there is stays on the screen and its list is scrolled by the wheel (ticket 107: its 183 addresses ran off the
/// bottom); it fades to nothing where there is more past its end; a short one does not.
#[test]
fn a_long_address_book_stays_on_the_screen_and_fades_where_it_goes_on() {
    use ui::book::{Book, Entry};
    let entry = |id: u32| Entry { id, name: format!("World {id:03}"), address: "ABCDEF".into(), poo: 'z', ..Entry::default() };
    let here = |many: u32| Here { book: Some(Book { here: entry(0), others: (1..=many).map(entry).collect(), lit: None }), ..Here::default() };
    let mut s = Screens::new(Settings::default(), false);
    s.tells();
    let mut t = 0.0;
    // (Some frames on: the book's lowest corner that is not cut away, px, the hint at the bottom right apart; the names seen; the faintest letter at the list's end, of 255.)
    let mut seen = |here: &Here, wheel: f32| {
        let mut out = (0.0_f32, Vec::new(), 255);
        for k in 0..40 {
            t += 0.03;
            let mut i = Input { size: [1920, 1080], time: t, pointer: Some([300.0, 700.0]), wheel: if k == 5 { wheel } else { 0.0 }, ..Input::default() };
            let (shapes, _) = s.frame(&mut i, here);
            out = (0.0, Vec::new(), 255);
            for r in &shapes.runs {
                for at in &shapes.indices[r.first as usize..(r.first + r.count) as usize] {
                    let [x, y] = [shapes.corners[*at as usize][0], shapes.corners[*at as usize][1]];
                    if x < 960.0 {
                        out.0 = out.0.max(y.min((r.cut[1] + r.cut[3]) as f32));
                    }
                }
                if (r.cut[1] + r.cut[3]) > 900 && r.cut[3] < 20 {
                    let most = shapes.indices[r.first as usize..(r.first + r.count) as usize].iter().map(|at| shapes.colours[*at as usize] >> 24).max();
                    out.2 = out.2.min(most.unwrap_or(255));
                }
            }
        }
        let told = s.told.as_ref().expect("told");
        out.1 = told.controls.iter().filter(|c| c.at.is_some() && c.name.starts_with("World")).map(|c| c.name.clone()).collect();
        out
    };
    let (low, first, faint) = seen(&here(183), 0.0);
    assert!((900.0..1000.0).contains(&low), "it ends at {low} px");
    assert!(faint < 40, "its end fades: {faint} of 255");
    let (low, later, _) = seen(&here(183), -30.0);
    assert!((900.0..1000.0).contains(&low), "scrolled, it ends at {low} px");
    assert_ne!(first, later, "the wheel scrolls it");
    let (short, _, faint) = seen(&here(3), 0.0);
    assert!(short < 700.0 && faint == 255, "a short one is as tall as its rows, whole: {short} px, {faint}");
}

/// In the wormhole between two gates (the owner, 2026-12-23): nothing of play's is drawn over it, the developer's panel and the build's word with the
/// rest, the map shut at once, no key heard, but Esc's menu and its pages, which work as in play; none of it is play's meanwhile.
#[test]
fn over_the_tunnel_only_esc_s_menu_shows() {
    let mut s = Screens::new(Settings::default(), true);
    let hints = vec![(ui::help::Verb::Press, "F".to_string(), "Use the DHD")];
    let tunnel = Here { tunnel: true, aim: true, hints, ..Here::default() };
    let with = |time: f64, key: Option<&str>| Input { size: [1920, 1080], time, keys: key.map(|k| (Key::of(k), true)).into_iter().collect(), ..Input::default() };
    // The map open, and the developer's panel, as one steps in.
    s.dev.0 = true;
    s.show(Some(Shown::Map(ui::MapLevel::System)));
    let (shapes, asked) = s.frame(&mut with(1.0, None), &tunnel);
    assert!(shapes.none() && asked.holds, "nothing over it, and nothing play's");
    assert_eq!(s.shown, None, "the map shut");
    // The map's key: nothing.
    let mut i = with(1.1, Some("KeyM"));
    assert!(s.frame(&mut i, &tunnel).0.none() && s.shown.is_none() && i.keys.is_empty(), "no map over it, nothing kept for after");
    // Esc: its menu, drawn; its options; back; and shut.
    let mut time = 2.0;
    let mut at = |s: &mut Screens, key: Option<&str>| {
        time += 1.0;
        s.frame(&mut with(time, key), &tunnel);
        // (A menu takes a few frames to come and to go.)
        for _ in 0..8 {
            time += 1.0;
            s.frame(&mut with(time, None), &tunnel);
        }
        time += 1.0;
        let (shapes, asked) = s.frame(&mut with(time, None), &tunnel);
        (!shapes.none(), asked.holds, s.shown)
    };
    assert_eq!(at(&mut s, Some("Escape")), (true, true, Some(Shown::Paused)), "Esc's menu");
    s.show(Some(Shown::Options(Page::Sound)));
    assert_eq!(at(&mut s, None), (true, true, Some(Shown::Options(Page::Sound))), "its pages");
    assert_eq!(at(&mut s, Some("Escape")), (true, true, Some(Shown::Paused)), "back to it");
    assert_eq!(at(&mut s, Some("Escape")), (false, true, None), "and shut, the tunnel alone again");
}

/// In a page, a browser shows 32 of a device's buttons at most: one is picked to be read whole on the Controls page (the owner, 2026-12-24: "you'll need to
/// let the browser use other peripherals like my virpil"); on a computer each is read whole, and nothing is asked.
#[test]
fn a_device_is_picked_to_be_read_whole_in_a_page_alone() {
    const SIZE: [u32; 2] = [1920, 1080];

    let mut s = Screens::new(Settings::default(), false);
    s.tells();
    s.show(Some(Shown::Options(Page::Controls)));
    let mut t = 0.0;
    let mut beat = |s: &mut Screens, may_ask: bool, pointer: [f32; 2], clicks: Vec<(usize, bool)>| {
        t += 0.05;
        let mut i = Input { size: SIZE, time: t, pointer: Some(pointer), clicks, may_ask, ..Input::default() };
        s.frame(&mut i, &Here::default()).1.device
    };
    let there = |s: &Screens| s.told.as_ref().expect("told").controls.iter().find(|c| c.name.starts_with("Add a device")).and_then(|c| c.at);
    for _ in 0..20 {
        assert!(!beat(&mut s, false, [0.0, 0.0], Vec::new()));
    }
    assert_eq!(there(&s), None, "nothing to pick on a computer");
    for _ in 0..3 {
        beat(&mut s, true, [0.0, 0.0], Vec::new());
    }
    let [x, y, w, h] = there(&s).expect("the button, in a page");
    let at = [x + w / 2.0, y + h / 2.0];
    beat(&mut s, true, at, Vec::new());
    beat(&mut s, true, at, vec![(0, true)]);
    assert!(beat(&mut s, true, at, vec![(0, false)]), "a click asks for the browser's list");
    assert!(!beat(&mut s, true, at, Vec::new()), "once");
}

/// Over a system on the star map the pointer is a hand, as it asks; over nothing, as it is (ticket 53: asked of egui, never told to the window).
#[test]
fn the_pointer_is_a_hand_over_a_system_of_the_star_map() {
    use ui::book::{Book, Entry};
    let entry = |id: u32| Entry { id, name: format!("World {id}"), address: rules::address::seeded_address(id, |_| false).map(|a| a.0).unwrap_or_default(), poo: 'a', ..Entry::default() };
    let book = Book { here: entry(3000), others: (1..=60).map(entry).collect(), lit: None };
    let here = Here { map: Some(ui::Map { world: "World 3000".into(), seed: 3000, book: Some(book), ..Default::default() }), ..Here::default() };
    let mut s = Screens::new(Settings::default(), false);
    s.show(Some(Shown::Map(ui::MapLevel::Galaxy)));
    let mut t = 0.0;
    let mut looks = |s: &mut Screens, p: [f32; 2]| {
        t += 0.05;
        s.frame(&mut Input { size: [1920, 1080], time: t, pointer: Some(p), ..Input::default() }, &here);
        s.pointer
    };
    for _ in 0..60 {
        looks(&mut s, [0.0, 0.0]);
    }
    // (The wheel over its list of systems is the list's: the map behind stays as far as it was; over the map itself, it is nearer. Ticket 251.)
    let mut wheels = |s: &mut Screens, p: [f32; 2]| {
        looks(s, p);
        let far = s.mapped_far();
        s.frame(&mut Input { size: [1920, 1080], time: 3.0, pointer: Some(p), wheel: 1.0, ..Input::default() }, &here);
        s.mapped_far() / far
    };
    let row = |s: &Screens| s.told.as_ref().and_then(|t| t.controls.iter().filter(|c| c.name.contains("World ")).find_map(|c| c.at.filter(|a| a[2] > 100.0))).unwrap_or_else(|| panic!("a row: {:?}", s.told.as_ref().map(|t| t.told(true))));
    s.tells();
    wheels(&mut s, [960.0, 700.0]);
    let [x, y, w, h] = row(&s);
    let (on_row, on_map) = (wheels(&mut s, [x + w / 2.0, y + h / 2.0]), wheels(&mut s, [960.0, 700.0]));
    assert!(on_row == 1.0 && on_map < 0.9, "over a row {on_row}, over the map {on_map}");
    let mut looks = |s: &mut Screens, p: [f32; 2]| {
        t += 0.05;
        s.frame(&mut Input { size: [1920, 1080], time: t, pointer: Some(p), ..Input::default() }, &here);
        s.pointer
    };
    let all: Vec<ui::CursorIcon> = (0..27 * 48).map(|k| looks(&mut s, [(k % 48 * 40 + 10) as f32, (k / 48 * 40 + 10) as f32])).collect();
    let hands = all.iter().filter(|c| **c == ui::CursorIcon::PointingHand).count();
    assert!(hands > 0 && hands < all.len() / 2, "a hand at {hands} of {} places", all.len());
    s.show(None);
    for _ in 0..20 {
        looks(&mut s, [960.0, 540.0]);
    }
    assert_eq!(looks(&mut s, [960.0, 540.0]), ui::CursorIcon::Default, "the map shut");
}

/// On foot, where one goes is on the compass, how far it is under it, and off it once let go.
#[test]
fn where_one_goes_is_on_the_compass() {
    let mut s = Screens::new(Settings::default(), false);
    s.tells();
    let mut t = 0.0;
    let mut far = |s: &mut Screens, set: bool| {
        t += 0.05;
        let compass = Some(ui::ground::Compass { heading: 30.0, to: set.then_some(ui::ground::Pointed { bearing: 60.0, far: 4240.0, rise: 300.0, sign: ui::going::Sign::Gate }), beside: Default::default() });
        s.frame(&mut Input { size: [1920, 1080], time: t, ..Input::default() }, &Here { compass, ..Here::default() });
        s.told.as_ref().is_some_and(|told| told.told(true).contains("4.2 km"))
    };
    assert_eq!([false, true, true, false].map(|set| far(&mut s, set)), [false, true, true, false], "there while one goes there");
}

/// One's own marks are on the planet's ball and its card at the star map, and each is told where it is there; P marks the place under the pointer, which is asked of the game as the
/// ball has it: a mark put back there is where the pointer was. One pressed has its card, whose words change it.
#[test]
fn a_mark_is_made_and_seen_on_the_planet_s_ball() {
    use sim::places::store::{Change, Mark, Marks};
    use sim::places::{Key as Of, Place, Spot};
    let world = Place::world("3000").expect("a world");
    let mut here = Here {
        map: Some(ui::Map { world: "World 3000".into(), seed: 3000, now: 1.765e12, chart: Some(ui::Chart { radius: 6100.0, gate: Some([31.0, 12.0]), here: Some([31.2, 12.4]), ..Default::default() }), ..Default::default() }),
        places: ui::Places { marks: Some(Default::default()), land: 1, made: None, going: None, said: None },
        ..Here::default()
    };
    let env = rules::environment::seeded_planet(3000);
    here.map.as_mut().expect("it").on = Some(rules::bodies::system_bodies(&rules::system::star_system(&env, 3000), &env, 3000).gate().id.clone());
    let mut s = Screens::new(Settings::default(), false);
    s.tells();
    s.show(Some(Shown::Map(ui::MapLevel::Planet)));
    let mut t = 0.0;
    let mut frame = |s: &mut Screens, here: &Here, p: [f32; 2], keys: &[&str], clicks: &[(usize, bool)]| {
        t += 0.05;
        let keys = keys.iter().flat_map(|k| [(Key::of(k), true), (Key::of(k), false)]).collect();
        s.frame(&mut Input { size: [1920, 1080], time: t, pointer: Some(p), keys, clicks: clicks.to_vec(), ..Input::default() }, here).1.places
    };
    let at = [1010.0, 500.0];
    for _ in 0..60 {
        assert!(frame(&mut s, &here, at, &[], &[]).is_empty());
    }
    let asked = frame(&mut s, &here, at, &["KeyP"], &[]);
    let [ui::Placing::At(place, body)] = &asked[..] else { panic!("{asked:?}") };
    assert!(matches!(place.spot, Some(Spot::On { .. })) && (&place.system, &place.body) == (&world.system, &world.body), "{place}");
    assert_eq!(body, "World 3000");
    let mut marks = Marks::default();
    marks.does(Change::Put(Mark::new(7, place.clone(), "Taiga 1").with("taiga", body, (1.0, 1))));
    here.places.marks = Some(marks.into());
    for _ in 0..3 {
        frame(&mut s, &here, [5.0, 5.0], &[], &[]);
    }
    // (Its icon is as wide as high; its row on the card has its name too.)
    let mark = |s: &Screens| s.told.as_ref().and_then(|told| told.controls.iter().filter(|c| c.name == "Taiga 1").filter_map(|c| c.at).find(|a| (a[2] - a[3]).abs() < 2.0));
    let [x, y, w, h] = mark(&s).expect("on the ball");
    assert!((x + w / 2.0 - at[0]).abs() < 2.0 && (y + h / 2.0 - at[1]).abs() < 2.0, "{x} {y} {w} {h}: under the pointer");
    for clicks in [&[][..], &[(0, true)], &[(0, false)], &[], &[]] {
        frame(&mut s, &here, at, &[], clicks);
    }
    let told = s.told.as_ref().expect("told").told(true);
    assert!(told.contains("Take off") && told.contains("YOUR MARKS") && told.contains("taiga"), "its card, and the body's: {told}");
    assert_eq!(here.places.marks.as_ref().map(|m| m.many(Of::Gate(3000))), Some(1));
}
/// What stands on a world is seen at a glance on its ball: the gate and the ships by it in a row, named, a ship on the far side at the ball's edge, pressed, the ball turns to it; the sights of the
/// near side; the card of the one picked; a kind put out by its icon is on the ball no more.
#[test]
fn what_stands_on_a_world_is_seen_at_a_glance() {
    use sim::craft::{Craft, ShipId};
    use ui::map::sights::{Kind, Sight};
    use ui::map::stands::Ship;
    let ship = |home, craft, name: &str, at| Ship { id: ShipId::own(home, craft), name: name.into(), seed: 3000, body: String::new(), at: Some(at), stands: true, moved: true };
    let sight = |what, at| Sight { kind: Kind::Lake, what, fact: "4,200 km²".into(), at };
    let ships = vec![ship(3000, Craft::Jumper, "Jumper", [31.0, 12.0]), ship(3000, Craft::Teltak, "Tel'tak", [31.001, 12.0]), ship(42, Craft::Jumper, "Jumper from afar", [-31.0, -168.0])];
    let stands = ui::Stands { ships, sights: std::sync::Arc::new(vec![sight("Largest lake", [31.0, 40.0]), sight("Lake", [-31.0, -150.0])]) };
    let env = rules::environment::seeded_planet(3000);
    let on = rules::bodies::system_bodies(&rules::system::star_system(&env, 3000), &env, 3000).gate().id.clone();
    let chart = ui::Chart { radius: 6100.0, gate: Some([31.0, 12.0]), here: Some([31.2, 12.4]), ..Default::default() };
    let map = ui::Map { world: "World 3000".into(), called: "World 3000".into(), seed: 3000, now: 1.765e12, on: Some(on), chart: Some(chart), stands, ..Default::default() };
    let here = Here { map: Some(map), ..Here::default() };
    let mut s = Screens::new(Settings::default(), false);
    s.tells();
    s.show(Some(Shown::Map(ui::MapLevel::Planet)));
    let mut t = 0.0;
    let mut frames = |s: &mut Screens, n: usize, p: [f32; 2], clicks: &[(usize, bool)]| {
        for k in 0..n {
            t += 0.05;
            let clicks = if k == 0 { clicks.to_vec() } else { Vec::new() };
            s.frame(&mut Input { size: [1920, 1080], time: t, pointer: Some(p), clicks, ..Input::default() }, &here);
        }
    };
    const AWAY: [f32; 2] = [5.0, 5.0];
    // (On the ball: as wide as high, where a list's row is not.)
    let on = |s: &Screens, name: &str| s.told.as_ref().expect("told").controls.iter().filter(|c| c.name == name).filter_map(|c| c.at).find(|a| (a[2] - a[3]).abs() < 2.0).map(|a| [a[0] + a[2] / 2.0, a[1] + a[3] / 2.0]);
    let click = |s: &mut Screens, frames: &mut dyn FnMut(&mut Screens, usize, [f32; 2], &[(usize, bool)]), at: [f32; 2]| {
        frames(s, 1, at, &[]);
        frames(s, 1, at, &[(0, true)]);
        frames(s, 1, at, &[(0, false)]);
        frames(s, 60, AWAY, &[]);
    };
    frames(&mut s, 60, AWAY, &[]);
    let [gate, jumper, teltak, far] = ["The Stargate", "Jumper", "Tel'tak", "Jumper from afar"].map(|n| on(&s, n).unwrap_or_else(|| panic!("no {n} on the ball")));
    assert!((gate[1] - jumper[1]).abs() < 1.0 && (gate[1] - teltak[1]).abs() < 1.0, "in a row: {gate:?} {jumper:?} {teltak:?}");
    assert!(jumper[0] - gate[0] > 20.0 && teltak[0] - jumper[0] > 20.0, "none over another: {gate:?} {jumper:?} {teltak:?}");
    assert!(on(&s, "Largest lake, 4,200 km²").is_some() && on(&s, "Lake, 4,200 km²").is_none(), "the sight one sees, not that of the far side");
    // (The far one pressed: its card, and its side turned to one, the gate now on the far one.)
    click(&mut s, &mut frames, far);
    let told = s.told.as_ref().expect("told").told(true);
    assert!(told.contains("From you") && told.contains("31.00° S"), "its card: {told}");
    let now = on(&s, "Jumper from afar").expect("still there");
    assert!((now[0] - 960.0).hypot(now[1] - 540.0) < 40.0, "turned to: {now:?}");
    assert!(on(&s, "Lake, 4,200 km²").is_some() && on(&s, "Largest lake, 4,200 km²").is_none());
    // (The ships put out by their icon over the list.)
    let icon = on_card(&s, "Ships").expect("their icon");
    click(&mut s, &mut frames, icon);
    assert!(on(&s, "Jumper from afar").is_none() && on(&s, "The Stargate").is_some());
}
/// Where a control of that name is, its middle.
fn on_card(s: &Screens, name: &str) -> Option<[f32; 2]> {
    s.told.as_ref()?.controls.iter().filter(|c| c.name == name).find_map(|c| c.at).map(|a| [a[0] + a[2] / 2.0, a[1] + a[3] / 2.0])
}

/// The console: its key opens it, what is typed is its own, play hears nothing meanwhile, and the line given is asked of the game.
#[test]
fn while_one_types_in_the_console_play_hears_nothing() {
    let mut s = Screens::new(Settings::default(), false);
    idle(&mut s, 0.0);
    let typed = |s: &mut Screens, text: &str, t: f64| s.frame(&mut Input { size: [1920, 1080], time: t, text: text.into(), ..Input::default() }, &Here::default()).1;
    assert!(pressed(&mut s, "Backquote", 0.1).holds && s.holds() && s.shown().is_none());
    assert_eq!(s.console.wants(), Some(""));
    s.console.told(vec![ui::console::Fit { line: "hour ".into(), as_in: "hour 18".into(), says: "The hour where you are".into() }], false);
    typed(&mut s, "ho", 0.2);
    assert_eq!(s.console.wants(), Some("ho"), "from its first letter");
    pressed(&mut s, "Tab", 0.3);
    typed(&mut s, "18", 0.4);
    // (M is the star map's key, H the address book's: letters here.)
    assert!(pressed(&mut s, "KeyM", 0.5).holds && s.shown().is_none());
    assert_eq!(pressed(&mut s, "Enter", 0.6).typed.as_deref(), Some("hour 18"), "gone on where Tab left it");
    s.console.answered("hour 18", Ok(String::new()));
    // (Esc shuts it, and opens no menu.)
    let asked = pressed(&mut s, "Escape", 0.7);
    assert!(!asked.holds && !s.holds() && s.shown().is_none());
    assert!(idle(&mut s, 1.0).0 > 0, "its answer read a while still");
    pressed(&mut s, "Escape", 1.1);
    assert_eq!(s.shown(), Some(Shown::Paused));
    pressed(&mut s, "Backquote", 1.2);
    assert!(!s.console.is_open(), "over play alone");
}
