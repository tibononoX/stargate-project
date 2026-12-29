//! The Spaceship editor (docs/ascended-editor-plan/12-the-spaceship-editor.md): each ship's sheet read off its own file, how it goes as the game flies it, and where each page
//! sees it from.
#![allow(clippy::unwrap_used)]
use ascended::models::Model;
use ascended::ships::flown::goes;
use ascended::ships::sheet::{Told, plain, sheet};
use ascended::ships::{Page, title};
use ascended::tools::ships::Ships;
use sim::craft::{ALL, Craft};

fn told(of: Craft, part: &str, name: &str) -> Told {
    let all = sheet(of, None, Some(&goes(of, of.flight())));
    let (_, rows) = all.iter().find(|p| p.0 == part).unwrap();
    rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no {name}")).told.clone()
}

/// Every ship has a sheet whole, nothing in it empty; what is the ship's own number is its number.
#[test]
fn a_ship_s_sheet_is_its_own_numbers() {
    for of in ALL {
        for (part, rows) in sheet(of, None, Some(&goes(of, of.flight()))) {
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
        assert_eq!(told(of, "How fast", "Ahead"), Told::Two([&f.closed, &f.open].map(|l| format!("{} m/s", plain(l.forward)))));
        assert_eq!(told(of, "Aboard", "Seats"), Told::One(of.seats().len().to_string()));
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
