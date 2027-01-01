//! The address book (today's `AddressBook.tsx`, as Play in 3D has it beside the DHD): the planet one is on at the top with its point of origin,
//! then the others, the bookmarked ones first, each by name; a search (names without case or accents, addresses glyph for glyph, Esc clears
//! it); one-way and unreachable addresses shown or not, or the bookmarked ones alone (kept in the settings, as today's in its browser); a star
//! on each address bookmarks it; each kind of route in its colour and said in words. A click lights its sequence on the DHD, again clears it.
//! Not today's: the players' planets, the canon worlds and the found ones apart (this program's book is its own few worlds). And the dot in
//! the middle of the view.
use std::sync::Arc;

use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};
use serde::{Deserialize, Serialize};

use crate::look::{self, AMBER, CHOSEN, CYAN, DEEP, GREEN, LINE, SECOND, TEXT, UNIT};
use crate::map::marked::{Own, Places};

/// The route to a planet from where one is (`rules::address::route_kind`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    TwoWay,
    /// One can go there and not come back.
    OneWay,
    /// One cannot go there.
    Unreachable,
}
/// A planet in it: its number (kept over runs: its stars), name, address (six letters of the glyph font), point of origin, the route to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: u32,
    pub name: String,
    pub address: String,
    pub poo: char,
    pub route: Route,
    /// Its gate is gone, and why: dialling it fails.
    pub gone: Option<String>,
    /// What the game says of it.
    pub about: Option<String>,
    /// In a group of its own, after the others.
    pub apart: Option<Apart>,
}
/// The gates to test on, for who works on the game: one for each biome, one for each kind of ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Apart {
    Biomes,
    Grounds,
}
/// The book as the game has it: where one is, the others, the one lit on the DHD.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub here: Entry,
    pub others: Vec<Entry>,
    pub lit: Option<u32>,
}
/// What is asked of the game: an address picked (the one lit picked again: cleared); shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    Pick(u32),
    Shut,
}
/// What it shows, kept: today's filters (the players' and the canon worlds' aside). Its stars are the player's own places' (`Places`); those the settings had, from before there was
/// a store of them, are moved into it (the game's `Screened::placed`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shown {
    pub one_way: bool,
    pub unreachable: bool,
    pub favourites: bool,
    /// The gates to test on too: the developer's panel alone turns it.
    pub tried: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stars: Vec<u32>,
}
impl Default for Shown {
    fn default() -> Shown {
        Shown { one_way: true, unreachable: false, favourites: false, tried: false, stars: Vec::new() }
    }
}

/// Text compared without case or accents.
fn fold(t: &str) -> String {
    let plain = |c: char| match c {
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c => c,
    };
    t.trim().to_lowercase().chars().map(plain).collect()
}

/// What it lists (today's `addressBook` and `addressBookView`): where one is if the search keeps it; the others, by its filters and the search,
/// the bookmarked first, the gates to test on last, each by name; the count ("4 addresses", "2 of 4" while searching).
pub fn listed<'a>(book: &'a Book, (shown, places): (&Shown, &Places), query: &str) -> (Option<&'a Entry>, Vec<&'a Entry>, String) {
    let starred = |e: &Entry| places.starred(e.id);
    let mut all: Vec<&Entry> = book
        .others
        .iter()
        .filter(|e| (e.route != Route::Unreachable || shown.unreachable) && (e.route != Route::OneWay || shown.one_way))
        .filter(|e| !shown.favourites || starred(e))
        .collect();
    all.sort_by(|a, b| starred(b).cmp(&starred(a)).then(a.apart.cmp(&b.apart)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let total = all.len() + 1;
    let (q, typed) = (fold(query), query.trim());
    let found = |e: &Entry| q.is_empty() || fold(&e.name).contains(&q) || e.address.contains(typed);
    let here = found(&book.here).then_some(&book.here);
    let others: Vec<&Entry> = all.into_iter().filter(|e| found(e)).collect();
    let addresses = if total == 1 { "1 address".to_string() } else { format!("{total} addresses") };
    let count = if q.is_empty() { addresses } else { format!("{} of {addresses}", others.len() + usize::from(here.is_some())) };
    (here, others, count)
}

/// So wide, units, on the view's left; its rows so tall.
const WIDE: f32 = 27.0;
/// Its right side, units from the view's left.
pub const RIGHT: f32 = 2.0 + WIDE;
const ROW: f32 = 3.6;

/// A route's colour and its word.
fn route_of(r: Route) -> (Color32, Option<&'static str>) {
    match r {
        Route::TwoWay => (GREEN, None),
        Route::OneWay => (AMBER, Some("One-way")),
        Route::Unreachable => (SECOND, Some("Unreachable")),
    }
}

/// A star, five points: filled, bookmarked; drawn round, not.
fn star(p: &egui::Painter, c: Pos2, r: f32, on: bool, lit: bool) {
    let points: Vec<Pos2> = (0..10)
        .map(|k| {
            let a = std::f32::consts::PI * (k as f32 / 5.0 - 0.5);
            let d = if k % 2 == 0 { r } else { r * 0.45 };
            pos2(c.x + d * a.cos(), c.y + d * a.sin())
        })
        .collect();
    let colour = if on {
        AMBER
    } else if lit {
        CYAN
    } else {
        SECOND
    };
    if on {
        // (A star is not convex: its middle, then a point at a time.)
        let mut m = egui::Mesh::default();
        m.colored_vertex(c, colour);
        for q in &points {
            m.colored_vertex(*q, colour);
        }
        for k in 0..10u32 {
            m.add_triangle(0, 1 + k, 1 + (k + 1) % 10);
        }
        p.add(Shape::mesh(m));
    } else {
        p.add(Shape::closed_line(points, Stroke::new(1.2, colour)));
    }
}

/// The book drawn down the view's left side: what was asked of the game, and whether its settings changed.
pub fn shown(ui: &mut Ui, screen: Rect, book: &Book, (shown, own): (&mut Shown, &mut Own), query: &mut String, asked: &mut Option<Asks>) -> bool {
    let mut changed = false;
    let room = Rect::from_min_max(pos2(screen.left() + 2.0 * UNIT, screen.top() + 4.0 * UNIT), pos2(screen.left() + RIGHT * UNIT, screen.bottom() - 6.0 * UNIT));
    let behind = ui.painter().add(Shape::Noop);
    let (here, others, count) = listed(book, (&*shown, own.told), query);
    let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(1.2 * UNIT)), |ui| {
        ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.5 * UNIT);
        // (Its title, its count, its close.)
        let (top, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.6 * UNIT), Sense::hover());
        let p = ui.painter().clone();
        p.text(top.left_center(), Align2::LEFT_CENTER, "ADDRESS BOOK", look::titled(0.95), look::HEADING);
        let close = Rect::from_center_size(pos2(top.right() - 0.6 * UNIT, top.center().y), vec2(1.4 * UNIT, 1.4 * UNIT));
        let shut = ui.interact(close, egui::Id::NULL.with("book shut"), Sense::click());
        let c = if shut.hovered() { CYAN } else { SECOND };
        let d = 0.35 * UNIT;
        p.line_segment([close.center() - vec2(d, d), close.center() + vec2(d, d)], Stroke::new(1.5, c));
        p.line_segment([close.center() + vec2(-d, d), close.center() + vec2(d, -d)], Stroke::new(1.5, c));
        if shut.clicked() {
            *asked = Some(Asks::Shut);
        }
        p.text(pos2(close.left() - 0.4 * UNIT, top.center().y), Align2::RIGHT_CENTER, &count, look::read(0.85), SECOND);
        // (The search: a planet's name or its address's symbols, typed as their letters.)
        let search = egui::TextEdit::singleline(query).hint_text("Planet or address").font(look::read(1.0)).desired_width(f32::INFINITY).char_limit(60);
        ui.add_sized(vec2(ui.available_width(), 1.9 * UNIT), search);
        // (What it shows.)
        ui.horizontal(|ui| {
            for (word, on) in [("One-way", &mut shown.one_way), ("Unreachable", &mut shown.unreachable), ("Favourites only", &mut shown.favourites)] {
                if look::button(ui, word, true, *on).clicked() {
                    *on = !*on;
                    changed = true;
                }
            }
        });
        // (Where one is.)
        if let Some(h) = here {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 5.6 * UNIT), Sense::hover());
            p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(LINE, 0.5)), egui::StrokeKind::Inside);
            p.text(r.left_top() + vec2(0.6 * UNIT, 0.4 * UNIT), Align2::LEFT_TOP, "You are here", look::read(0.8), look::LIME);
            p.text(r.left_top() + vec2(0.6 * UNIT, 1.5 * UNIT), Align2::LEFT_TOP, &h.name, look::strong(1.05), TEXT);
            p.text(r.left_bottom() + vec2(0.6 * UNIT, -0.4 * UNIT), Align2::LEFT_BOTTOM, &h.address, look::glyphs(1.5), SECOND);
            p.text(r.right_top() + vec2(-2.4 * UNIT, 0.4 * UNIT), Align2::RIGHT_TOP, "Point of origin", look::read(0.8), SECOND);
            let size = 1.8 * UNIT * 0.86;
            sign(&p, Rect::from_min_size(r.right_bottom() + vec2(-2.4 * UNIT - size, -0.55 * UNIT - size), vec2(size, size)), h.poo, (&h.address, h.id), CYAN);
            starred(ui, &p, r, h, own);
        }
        // (All of them, scrolled within the book: ticket 107, the 183 of them ran off the bottom of the screen.)
        ui.spacing_mut().scroll.floating_allocated_width = 0.7 * UNIT;
        look::list(ui, egui::ScrollArea::vertical().id_salt("book").auto_shrink([false, true]), |ui| {
            let p = ui.painter().clone();
            let any_starred = others.iter().any(|e| own.told.starred(e.id));
            let mut under = None;
            for e in &others {
                let heading = headed(e, (own.told.starred(e.id), any_starred), shown.favourites);
                if let Some(h) = heading.filter(|_| heading != under) {
                    look::heading(ui, h);
                }
                under = heading;
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW * UNIT), Sense::hover());
                // (Unreachable ones faded, and picked too, as today's.)
                let can = e.route != Route::Unreachable;
                let row = Rect::from_min_max(r.min, pos2(r.right() - 2.0 * UNIT, r.bottom()));
                let lit = book.lit == Some(e.id);
                let tip = pressed_does(lit, e.route);
                // (As today's: its name, what a click does, a gone gate said and why, what the game says of it.)
                let gone = e.gone.as_ref().map(|why| format!("Its gate is gone: dialling it fails. {tip}\n{why}"));
                let said: Vec<&str> = [Some(e.name.as_str()), Some(if lit { tip } else { gone.as_deref().unwrap_or(tip) }), e.about.as_deref()].into_iter().flatten().collect();
                let response = ui.interact(row, egui::Id::NULL.with(("book", e.id)), Sense::click()).on_hover_text(said.join("\n"));
                let pointed = response.hovered();
                let fill = if lit {
                    CHOSEN
                } else if pointed {
                    DEEP
                } else {
                    look::faded(DEEP, 0.55)
                };
                p.rect_filled(r, 0.0, fill);
                p.rect_stroke(r, 0.0, Stroke::new(1.0, if lit || pointed { CYAN } else { look::faded(LINE, 0.6) }), egui::StrokeKind::Inside);
                let (colour, word) = route_of(e.route);
                p.rect_filled(Rect::from_min_size(r.min, vec2(0.25 * UNIT, r.height())), 0.0, colour);
                named(&p, r, e, word.map(|w| (w, colour)));
                p.text(
                    r.left_bottom() + vec2(0.7 * UNIT, -0.3 * UNIT),
                    Align2::LEFT_BOTTOM,
                    &e.address,
                    look::glyphs(1.45),
                    if lit {
                        look::WHITE
                    } else if can {
                        CYAN
                    } else {
                        SECOND
                    },
                );
                if response.clicked() {
                    *asked = Some(Asks::Pick(e.id));
                }
                starred(ui, &p, r, e, own);
            }
        });
        if others.is_empty() {
            let why = if !query.trim().is_empty() {
                format!("No planet or address matches \u{201c}{}\u{201d}.", query.trim())
            } else if shown.favourites {
                "No bookmarked address: click the star of an address to bookmark it.".to_string()
            } else {
                "No other address.".to_string()
            };
            ui.label(egui::RichText::new(why).font(look::read(0.95)).color(SECOND));
        }
    });
    let r = Rect::from_min_max(room.min, pos2(room.right().max(held.response.rect.right() + 1.2 * UNIT), held.response.rect.bottom() + 1.2 * UNIT));
    ui.painter().set(behind, Shape::Vec(look::framed(r, 1.0, look::glassed(ui))));
    changed
}

/// What a press on a row does, in words.
fn pressed_does(lit: bool, route: Route) -> &'static str {
    match (lit, route) {
        (true, _) => "Lit on the DHD: click again to clear it",
        (_, Route::TwoWay) => "Click to light its sequence on the DHD",
        (_, Route::OneWay) => "One-way: you can travel there, but not come back. Click to light its sequence on the DHD.",
        (_, Route::Unreachable) => "Unreachable: your point of origin is in its address. Click to light its sequence on the DHD.",
    }
}
/// The heading a row goes under: the bookmarked first, under their own when there are some (`starred`: whether it is, whether any is); the gates to test on under theirs.
fn headed(e: &Entry, (starred, any): (bool, bool), favourites: bool) -> Option<&'static str> {
    match e.apart {
        _ if favourites => None,
        _ if starred => Some("Favourites"),
        Some(Apart::Biomes) => Some("Test gates: biomes"),
        Some(Apart::Grounds) => Some("Test gates: grounds"),
        None => any.then_some("All the others"),
    }
}

/// A row's name, its route's word, and a gone gate's name struck through and said.
fn named(p: &egui::Painter, r: Rect, e: &Entry, word: Option<(&str, Color32)>) {
    let ink = if e.route == Route::Unreachable { SECOND } else { TEXT };
    let name = p.text(r.left_top() + vec2(0.7 * UNIT, 0.35 * UNIT), Align2::LEFT_TOP, &e.name, look::strong(1.0), ink);
    let mut after = name.right();
    if let Some((w, colour)) = word {
        after = p.text(pos2(after + 0.6 * UNIT, name.center().y), Align2::LEFT_CENTER, w.to_uppercase(), look::read(0.7), colour).right();
    }
    if e.gone.is_some() {
        p.line_segment([pos2(name.left(), name.center().y), pos2(name.right(), name.center().y)], Stroke::new(1.0, ink));
        p.text(pos2(after + 0.6 * UNIT, name.center().y), Align2::LEFT_CENTER, "GATE GONE", look::read(0.7), AMBER);
    }
}

/// A point of origin in this square: a glyph of the font, or a gate's own, the gate at `address` on the world of that seed, drawn as the font draws the others, in outline
/// (rules `origin`: made once, then kept).
pub fn sign(p: &egui::Painter, square: Rect, poo: char, (address, world): (&str, u32), colour: Color32) {
    if poo != rules::glyphs::OWN.letter {
        p.text(square.center_bottom(), Align2::CENTER_BOTTOM, poo.to_string(), look::glyphs(square.height() / UNIT / 0.86), colour);
        return;
    }
    let key = egui::Id::new(("point of origin", address));
    let kept: Option<Arc<Vec<Vec<[f64; 2]>>>> = p.ctx().data(|d| d.get_temp(key));
    let lines = kept.unwrap_or_else(|| {
        let made = Arc::new(rules::origin::outline_of(&rules::origin::origin_of(address, world)));
        p.ctx().data_mut(|d| d.insert_temp(key, made.clone()));
        made
    });
    let at = |[u, v]: &[f64; 2]| square.min + vec2(*u as f32, *v as f32) * (square.width() / 100.0);
    let stroke = Stroke::new((square.width() * 0.05).max(1.0), colour);
    for line in lines.iter() {
        let whole = line.first() == line.last();
        let mut at: Vec<Pos2> = line.iter().map(at).collect();
        if whole {
            at.pop();
        }
        p.add(if whole { Shape::closed_line(at, stroke) } else { Shape::line(at, stroke) });
    }
}

/// The star at a row's right: a click bookmarks it, or no more.
fn starred(ui: &Ui, p: &egui::Painter, r: Rect, e: &Entry, own: &mut Own) {
    let at = Rect::from_center_size(pos2(r.right() - 1.0 * UNIT, r.center().y), vec2(1.8 * UNIT, 1.8 * UNIT));
    let on = own.told.starred(e.id);
    let response = ui.interact(at, egui::Id::NULL.with(("star", e.id)), Sense::click()).on_hover_text(if on {
        "Bookmarked: click to remove it from your favourites"
    } else {
        "Bookmark this address"
    });
    star(p, at.center(), 0.6 * UNIT, on, response.hovered());
    if response.clicked() {
        own.star(e.id, &e.name);
    }
}

/// The dot in the middle of the view: what the use key acts on through one's eyes. Small, light, a dark ring round it to be seen on snow;
/// as clear as `clear` (the Interface page's, 0 to 1; 0 none).
pub fn reticle(p: &egui::Painter, screen: Rect, clear: f32) {
    if clear <= 0.0 {
        return;
    }
    let c = screen.center();
    p.circle_filled(c, 2.6, Color32::from_black_alpha((90.0 * clear) as u8));
    p.circle_filled(c, 1.7, look::faded(TEXT, 0.85 * clear));
}

#[cfg(test)]
mod tests {
    use sim::places::store::{Change, Icon, Mark, Marks};
    use sim::places::{Place, System};

    use super::*;

    fn entry(id: u32, name: &str, address: &str, route: Route) -> Entry {
        Entry { id, name: name.into(), address: address.into(), poo: 'z', route, gone: None, about: None, apart: None }
    }
    fn book() -> Book {
        Book {
            here: entry(1, "World 3000", "ABCDEF", Route::TwoWay),
            others: vec![entry(2, "World 41", "abcdef", Route::TwoWay), entry(3, "Éden", "GHIJKL", Route::OneWay), entry(4, "Abydos", "MNOPQR", Route::Unreachable)],
            lit: None,
        }
    }

    #[test]
    fn as_todays_the_bookmarked_first_each_by_name_by_its_filters() {
        let b = book();
        let mut s = Shown::default();
        let mut places = Places::default();
        let names = |s: &Shown, p: &Places, q: &str| listed(&b, (s, p), q).1.iter().map(|e| e.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&s, &places, ""), ["World 41", "Éden"], "one-way shown, unreachable not, by name");
        s.unreachable = true;
        let mut marks = Marks::default();
        marks.does(Change::Put(Mark::new(7, Place::system(System::Gate(3)), "Éden").iconed(Icon::Star)));
        places.marks = Some(marks.into());
        assert_eq!(names(&s, &places, ""), ["Éden", "Abydos", "World 41"], "the bookmarked first");
        s.favourites = true;
        assert_eq!(names(&s, &places, ""), ["Éden"]);
        assert_eq!(listed(&b, (&s, &places), "").2, "2 addresses");
    }

    #[test]
    fn the_gates_to_test_on_come_last_in_their_groups_and_are_found_as_the_rest() {
        let (mut b, s, none) = (book(), Shown::default(), Places::default());
        b.others.insert(0, Entry { apart: Some(Apart::Grounds), ..entry(5, "Ground: bog", "aaaaaa", Route::TwoWay) });
        b.others.insert(0, Entry { apart: Some(Apart::Biomes), ..entry(6, "Biome: tundra", "bbbbbb", Route::TwoWay) });
        let found = |q: &str| listed(&b, (&s, &none), q).1.iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(found(""), [2, 3, 6, 5]);
        assert_eq!(found("bog"), [5]);
    }

    #[test]
    fn its_search_finds_names_without_case_or_accents_and_addresses_glyph_for_glyph() {
        let (b, s, none) = (book(), Shown { unreachable: true, ..Shown::default() }, Places::default());
        let found = |q: &str| listed(&b, (&s, &none), q).1.iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(found("eden"), [3]);
        assert_eq!(found("ABYD"), [4]);
        assert_eq!(found("bcd"), [2], "glyph letters keep their case");
        assert_eq!(listed(&b, (&s, &none), "world").2, "2 of 4 addresses", "where one is counted, as today's");
        assert!(listed(&b, (&s, &none), "eden").0.is_none(), "where one is, only if it matches");
    }
}
