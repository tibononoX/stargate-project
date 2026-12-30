//! The Spaceship editor (docs/ascended-editor-plan/12-the-spaceship-editor.md): each ship's sheet read off its own file, how it goes as the game flies it, and where each page
//! sees it from.
#![allow(clippy::unwrap_used)]
use ascended::models::Model;
use ascended::ships::bars::{self, Bar};
use ascended::ships::flown::goes;
use ascended::ships::heard::{Heard, PARTS, Plays, does, told, voiced};
use ascended::ships::sheet::{Told, plain, sheet};
use ascended::ships::tried::Tried;
use ascended::ships::{Page, title};
use ascended::tools::ships::Ships;
use sim::craft::numbers::FIGURES;
use sim::craft::{ALL, Craft};
use sound::clips::Clips;
use sound::craft::tried::State;
use sound::craft::voice::CONTROLS;
use sound::layers::Layer;

fn sheet_told(of: Craft, part: &str, name: &str) -> Told {
    let all = sheet(of, of.numbers(), None, Some(&goes(of, of.flight())));
    let (_, rows) = all.iter().find(|p| p.0 == part).unwrap();
    rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no {name}")).told.clone()
}

/// Every ship has a sheet whole, nothing in it empty; what is the ship's own number is its number.
#[test]
fn a_ship_s_sheet_is_its_own_numbers() {
    for of in ALL {
        for (part, rows) in sheet(of, of.numbers(), None, Some(&goes(of, of.flight()))) {
            assert!(!rows.is_empty(), "{of:?}: {part}");
            for r in rows {
                println!("{} | {part} | {} | {:?}", title(of), r.name, r.told);
                let words = match &r.told {
                    Told::One(w) => vec![w.as_str()],
                    Told::Two(two) => two.iter().map(String::as_str).collect(),
                    Told::Show(w) => vec![*w],
                };
                assert!(words.iter().all(|w| !w.is_empty() && !w.contains("NaN") && !w.contains("inf")), "{of:?}: {}: {words:?}", r.name);
            }
        }
        let f = of.flight();
        assert_eq!(sheet_told(of, "How fast", "Ahead"), Told::Two([&f.closed, &f.open].map(|l| format!("{} m/s", plain(l.forward)))));
        assert_eq!(sheet_told(of, "Aboard", "Seats"), Told::One(of.seats().len().to_string()));
    }
}

/// How it goes is what flying it gives: a jumper is at 100 m/s in a second or so, a Tel'tak in some eleven; each stops from its full speed.
#[test]
fn a_ship_goes_as_the_game_flies_it() {
    let [j, t] = [Craft::Jumper, Craft::Teltak].map(|c| goes(c, c.flight()));
    println!("{j:?}\n{t:?}");
    assert!((j.hundred.unwrap() - 1.3).abs() < 0.2 && (t.hundred.unwrap() - 10.9).abs() < 0.5);
    for (of, g) in [(Craft::Jumper, j), (Craft::Teltak, t)] {
        assert!(g.full > g.hundred.unwrap() && g.hardest > 0.0 && g.slows > 0.0 && g.hover > 0.0, "{of:?}: {g:?}");
        assert!(g.stops[0] < 60.0 && g.stops[1] > 500.0, "{of:?}: it comes to a stop: {g:?}");
    }
}

/// Another page or another ship is seen from where that page tells most; a page seen from where one is already leaves the eye alone.
#[test]
fn a_page_sees_its_ship_from_where_it_tells_most() {
    let mut s = Ships::default();
    for of in ALL {
        for page in Page::ALL {
            s.look(of, page);
            let name = Model::of(of).views()[s.shown.view].name;
            assert_eq!((s.shown.model, name), (Model::of(of), if matches!(page, Page::Specs | Page::Seats) { "Its side" } else { "Aslant" }), "{of:?} {page:?}");
        }
    }
}

fn sounds(s: &mut Heard, seconds: f64) -> usize {
    for _ in 0..(seconds * 30.0) as usize {
        s.beat(1.0 / 30.0);
    }
    s.hearing().unwrap().told().iter().filter(|t| t.played && t.layer == Layer::Jumper).count()
}
/// Each ship is heard alone in each of its states, from inside where one can be; nothing of it once it is silenced, or over.
#[test]
fn a_ship_is_heard_alone_doing_what_is_asked() {
    // (Its doors are recordings alone.)
    let clips = Clips::default().made();
    for of in ALL {
        for state in State::ALL {
            for aboard in [true, false].into_iter().filter(|a| if *a { state.from_within() } else { state.from_outside(voiced(of)) }) {
                let mut s = Heard::unplayed(clips.clone());
                s.plays = Some(Plays { ship: voiced(of), state, aboard });
                // (One faster than sound is heard once it has gone by, some 5 s on.)
                let heard = (0..24).any(|_| sounds(&mut s, 0.5) > 0);
                assert!(heard, "{of:?} {state:?}, aboard: {aboard}: nothing heard");
                assert!(s.hearing().unwrap().told().iter().all(|t| t.layer == Layer::Jumper || !t.played), "it alone");
                s.plays = None;
                // (Its boom, once out, rolls on to its end; the editor is silent at once, `frame`.)
                assert!((0..8).any(|_| sounds(&mut s, 3.0) == 0), "{of:?} {state:?}: silenced");
            }
        }
    }
    let mut s = Heard::unplayed(Clips::default());
    s.plays = Some(Plays { ship: voiced(Craft::Jumper), state: State::PowersUp, aboard: true });
    sounds(&mut s, 10.0);
    assert!(s.plays.is_none(), "over by itself");
}
/// A bar is heard once it is let go of; saved, what differs from the code's is in the ship's own file and read back the same; as the code has it again, no file is left. The
/// other ship's is as it was all along.
#[test]
fn a_ship_s_sound_is_tried_then_saved() {
    let root = std::env::temp_dir().join(format!("ascended-ships-{}", std::process::id()));
    let (tel, engine) = (voiced(Craft::Teltak), CONTROLS.iter().position(|c| c.key == "engine").unwrap());
    let mut s = Heard::unplayed(Clips::default());
    s.begins(&root);
    let code = tel.voice();
    s.plays = Some(Plays { ship: tel, state: State::FullSpeed, aboard: false });
    sounds(&mut s, 0.5);
    s.held = true;
    s.set(tel, engine, -6.0);
    s.set(tel, 3, 1.35);
    sounds(&mut s, 0.2);
    assert_eq!(s.hearing().unwrap().own().ship(tel), code, "held: as it was");
    s.held = false;
    sounds(&mut s, 0.2);
    assert_eq!(s.hearing().unwrap().own().ship(tel).engine, -6.0);
    s.save(&root, tel).unwrap();
    let file = ascended::saved::file(&root, sound::own::SHIPS, tel.key());
    let text = std::fs::read_to_string(&file).unwrap();
    println!("{}: {text}", file.display());
    assert!(text.contains("\"engine\"") && text.contains("1.35") && !text.contains("\"hum\""), "only what differs: {text}");
    let mut again = Heard::default();
    again.begins(&root);
    assert!(again.refused.is_empty() && again.own.ship(tel) == s.own.ship(tel), "{:?}", again.refused);
    assert_eq!(again.own.ship(voiced(Craft::Jumper)), voiced(Craft::Jumper).voice());
    s.set_all(tel, code);
    s.save(&root, tel).unwrap();
    assert!(!file.exists() && s.saved.ship(tel) == code);
    std::fs::remove_dir_all(&root).unwrap();
}
/// Every bar of a ship's is on its page once, and says what it changes.
#[test]
fn every_bar_of_a_ship_s_sound_is_on_its_page() {
    let mut keys: Vec<&str> = PARTS.iter().flat_map(|p| p.1.iter().copied()).collect();
    assert_eq!(keys.len(), CONTROLS.len());
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), CONTROLS.len());
    for (k, c) in CONTROLS.iter().enumerate() {
        assert!(keys.contains(&c.key) && !does(k).is_empty(), "{}", c.key);
        assert!(c.ends.iter().all(|v| !told(k, *v).is_empty()));
    }
}

fn bars() -> impl Iterator<Item = &'static Bar> {
    bars::FLIGHT.iter().chain(&bars::OUTSIDE).flat_map(|p| p.1.iter())
}
/// Every figure a ship may have saved has its bar once, but those that change nothing; each ship's own is within its ends, told in words, and a bar put where it is gives that figure to its step.
#[test]
fn every_figure_of_a_ship_has_its_bar() {
    let mut keys: Vec<&str> = bars().map(|b| b.key).chain(bars::NONE).collect();
    keys.sort_unstable();
    let mut all: Vec<&str> = FIGURES.iter().map(|f| f.key).collect();
    all.sort_unstable();
    assert_eq!(keys, all);
    for b in bars() {
        assert!(!b.does.is_empty() && b.ends[0] < b.ends[1]);
        for of in ALL {
            let own = b.figure().get(*of.numbers());
            let told = own * b.told.0;
            assert!(!own.is_finite() || (b.ends[0]..=b.ends[1]).contains(&told), "{of:?} {}: {told}", b.key);
            let again = b.at(b.share(own), own);
            assert!(again == own || (again - own).abs() * b.told.0 <= 0.51 * b.step, "{of:?} {}: {again} for {own}", b.key);
            let words = b.words(own);
            assert!(!words.contains("inf") && !words.contains("NaN"), "{words}");
            let [low, high] = [0.0, 0.999].map(|t| b.at(t, 1.0) * b.told.0);
            assert!((low - b.ends[0]).abs() < 1e-6 && (high - b.ends[1]).abs() < 1e-6, "{}: {low} {high}", b.key);
        }
    }
}
/// A ship's figures moved are in hand alone till they are saved; saved, only what differs from its own is in its file, and it is read back the same as the game reads it; what no ship holds together
/// by is not saved; its own again, no file is left.
#[test]
fn a_ship_s_numbers_are_moved_then_saved() {
    let root = std::env::temp_dir().join(format!("ascended-ships-numbers-{}", std::process::id()));
    let of = Craft::Teltak;
    let bar = |key: &str| bars().find(|b| b.key == key).unwrap();
    let mut t = Tried::default();
    t.begins(&root);
    t.set(of, bar("flying ahead").figure(), 300.0);
    t.set(of, bar("outside far").figure(), 1.9);
    assert!(t.of(of).flight.open.forward == 300.0 && t.saved_of(of) == of.numbers());
    t.save(&root, of).unwrap();
    let file = ascended::saved::file(&root, desk::saved::SHIPS, "teltak");
    let text = std::fs::read_to_string(&file).unwrap();
    println!("{text}");
    assert!(text.contains("\"flying ahead\": 300") && text.contains("\"outside far\": 1.9") && text.lines().count() == 4, "only what differs: {text}");
    let mut again = Tried::default();
    again.begins(&root);
    assert!(again.refused.is_empty() && again.of(of) == t.of(of) && again.of(Craft::Jumper) == Craft::Jumper.numbers(), "{:?}", again.refused);
    t.set(of, bar("least").figure(), 900.0);
    assert!(t.save(&root, of).is_err() && again.saved_of(of) == t.saved_of(of), "a least speed over its fastest");
    t.set_all(of, of.numbers());
    t.save(&root, of).unwrap();
    assert!(!file.exists() && t.saved_of(of) == of.numbers());
    std::fs::remove_dir_all(&root).unwrap();
}
