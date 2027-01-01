//! The encyclopedia (docs/rust-plan/35-the-first-loop/08-the-encyclopedia.md): the lore's entries to read, to search and to wander in, its timeline and its net
//! map, as the site's page has them (`lore/page/`), from the pause menu. Its words come from the docs (`all`).
mod all;
mod drawn;
mod entry;
mod find;
mod listed;
mod net;
mod times;

use egui::{Align2, Rect, RichText, Stroke, Ui, UiBuilder, pos2, vec2};

pub use all::Lore;
use find::Sought;

use crate::look::{self, CYAN, LINE, SECOND, UNIT};

/// What is open at the left: one of the volumes, or what is made of them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Times,
    Net,
    All,
    Volume(usize),
}
/// Where one is: that, and the entry read, or on the net map the one chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    side: Side,
    read: Option<usize>,
}
/// Where a press leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goes {
    /// An entry's page.
    Entry(usize),
    To(Side, Option<usize>),
    /// A world of the address book, on the star map, by its gate's seed.
    Map(u32),
}
/// What the pages ask of the screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    Back,
    Map(u32),
}

/// What it keeps while the game runs: one comes back to where one was.
pub struct State {
    all: Option<(Lore, Sought)>,
    at: Place,
    /// Where one was before, and where one came back from.
    before: Vec<Place>,
    after: Vec<Place>,
    pub query: String,
    /// What the list shows, for what it was made, and the lines with the words searched for.
    listed: Vec<usize>,
    made: Option<(Side, String)>,
    places: Vec<Option<[String; 3]>>,
    /// The world it was last opened on.
    world: String,
    opens: bool,
    /// One has just come to another entry: the list is to show it.
    fresh: bool,
    /// When the page last changed, s.
    turned: f64,
    times: times::Kept,
    net: net::Kept,
}
impl Default for State {
    fn default() -> State {
        State {
            all: None,
            at: Place { side: Side::Volume(0), read: None },
            before: Vec::new(),
            after: Vec::new(),
            query: String::new(),
            listed: Vec::new(),
            made: None,
            places: Vec::new(),
            world: String::new(),
            opens: false,
            fresh: false,
            turned: 0.0,
            times: times::Kept::default(),
            net: net::Kept::default(),
        }
    }
}
/// How many steps back are kept.
const STEPS: usize = 200;

/// The entry of that very name, or also called so.
fn named(l: &Lore, name: &str) -> Option<usize> {
    let name = find::bare(name);
    let by = |is: &dyn Fn(&all::Entry) -> bool| l.entries.iter().position(|e| e.marks.is_empty() && is(e));
    (!name.is_empty()).then(|| by(&|e| find::bare(&e.name) == name).or_else(|| by(&|e| e.also.iter().any(|a| find::bare(a) == name)))).flatten()
}

impl State {
    /// Opened from the menu.
    pub fn opened(&mut self) {
        self.opens = true;
    }
    /// With this lore in the place of the game's own: what it shows is what that holds.
    pub fn with(l: Lore) -> State {
        let sought = Sought::of(&l);
        State { all: Some((l, sought)), ..State::default() }
    }
    /// The name of the entry read, for the tests and for whoever drives the game.
    pub fn read(&self) -> Option<&str> {
        let (l, _) = self.all.as_ref()?;
        self.at.read.map(|i| l.entries[i].name.as_str())
    }
    /// To the one read before, or after again; false: there is none.
    pub fn step(&mut self, back: bool) -> bool {
        let (from, to) = if back { (&mut self.before, &mut self.after) } else { (&mut self.after, &mut self.before) };
        let Some(next) = from.pop() else { return false };
        to.push(std::mem::replace(&mut self.at, next));
        self.query.clear();
        (self.fresh, self.turned) = (true, f64::NAN);
        true
    }
    fn goes(&mut self, to: Place) {
        if to == self.at {
            return;
        }
        self.before.push(std::mem::replace(&mut self.at, to));
        if self.before.len() > STEPS {
            self.before.remove(0);
        }
        self.after.clear();
        (self.fresh, self.turned) = (true, f64::NAN);
    }
    /// A link followed: where its list is open already it stays, else its own volume's is opened beside it; a search is over, unless it is one of those found.
    fn reads(&mut self, l: &Lore, i: usize) {
        if !self.query.trim().is_empty() && !self.listed.contains(&i) {
            self.query.clear();
        }
        let side = match self.at.side {
            Side::All if !l.is_episode(i) => Side::All,
            _ => Side::Volume(l.entries[i].volume),
        };
        self.goes(Place { side, read: Some(i) });
    }
    /// The list as it is to be: made again where another side, or other words, are asked for.
    fn lists(&mut self, l: &Lore, sought: &Sought) {
        let now = (self.at.side, self.query.trim().to_string());
        if self.made.as_ref() == Some(&now) {
            return;
        }
        let searched = !now.1.is_empty();
        self.listed = if searched { sought.found(l, &now.1) } else { listed::of(l, now.0) };
        self.places = if searched { self.listed.iter().take(listed::MOST).map(|i| find::place(l, *i, &now.1)).collect() } else { Vec::new() };
        self.made = Some(now);
    }
}

/// How wide the volumes and their lists are, units.
const VOLUMES: f32 = 16.5;
const LIST: f32 = 22.5;

/// What is told of it each frame: how far it is switched on and its words come, the seconds since the game began, whether nothing is to move by itself;
/// the world one is on; the address book, if there is one here.
pub struct Told<'a> {
    pub open: f32,
    pub words: f32,
    pub time: f64,
    pub still: bool,
    pub world: &'a str,
    pub book: Option<&'a crate::book::Book>,
}

/// The whole of it over the view.
pub fn shown(ui: &mut Ui, screen: Rect, t: &Told, s: &mut State) -> Option<Went> {
    let r = Rect::from_min_max(screen.min + vec2(2.0, 2.0) * UNIT, screen.max - vec2(2.0, 3.6) * UNIT);
    look::frame(ui, r, t.open);
    if t.words <= 0.0 {
        return None;
    }
    let (l, sought) = s.all.take().unwrap_or_else(|| {
        let l = Lore::ours();
        let sought = Sought::of(&l);
        (l, sought)
    });
    let mut went = None;
    if !l.entries.is_empty() {
        if std::mem::take(&mut s.opens) {
            begins(&l, s, t.world);
        }
        let inner = r.shrink2(vec2(2.0, 1.5) * UNIT);
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner.expand(0.5 * UNIT));
            ui.set_opacity(t.words);
            went = pages(ui, (&l, &sought), t, s);
        });
    }
    s.all = Some((l, sought));
    went
}
/// Opened: on the world one is on, where it has an entry, the first time it is opened there; else where one left it.
fn begins(l: &Lore, s: &mut State, world: &str) {
    if s.world != world {
        s.world = world.to_string();
        if let Some(i) = named(l, world) {
            s.query.clear();
            s.goes(Place { side: Side::Volume(l.entries[i].volume), read: Some(i) });
        }
    }
    if s.at.read.is_none_or(|i| i >= l.entries.len()) && matches!(s.at.side, Side::All | Side::Volume(_)) {
        s.at.read = listed::of(l, s.at.side).first().copied().or(Some(0));
    }
}

fn pages(ui: &mut Ui, (l, sought): (&Lore, &Sought), t: &Told, s: &mut State) -> Option<Went> {
    let all = ui.max_rect();
    let mut went = None;
    if head(ui, s) {
        went = Some(Went::Back);
    }
    if s.turned.is_nan() {
        s.turned = t.time;
    }
    let slide = if t.still { 1.0 } else { ((t.time - s.turned) / crate::SLIDES).clamp(0.0, 1.0) as f32 };
    s.lists(l, sought);
    let top = ui.cursor().top();
    let column = |from: f32, to: f32| UiBuilder::new().max_rect(Rect::from_min_max(pos2(from, top), pos2(to, all.bottom())));
    let line = |ui: &Ui, x: f32, w: f32| {
        ui.painter().line_segment([pos2(x, top), pos2(x, all.bottom())], Stroke::new(w, if w > 2.0 { LINE } else { look::faded(LINE, 0.25) }));
    };
    let searched = !s.query.trim().is_empty();
    let volumes = all.left() + VOLUMES * UNIT;
    let pressed = ui.scope_builder(column(all.left(), volumes), |ui| listed::volumes(ui, l, (!searched).then_some(s.at.side))).inner;
    line(ui, volumes + 0.8 * UNIT, 1.0);
    let begins = volumes + 1.6 * UNIT;
    let mut goes = pressed.map(|side| Goes::To(side, if matches!(side, Side::Times | Side::Net) { None } else { listed::of(l, side).first().copied() }));
    if pressed.is_some() {
        s.query.clear();
    }
    // (While one searches, what is found is listed, whatever is open.)
    let drawn_whole = matches!(s.at.side, Side::Times | Side::Net) && !searched;
    let from = if drawn_whole {
        begins
    } else {
        let to = begins + LIST * UNIT;
        goes = goes.or(ui.scope_builder(column(begins, to), |ui| listed::entries(ui, l, s, if searched { 1.0 } else { slide })).inner.map(Goes::Entry));
        line(ui, to + 0.9 * UNIT, 3.0);
        to + 2.2 * UNIT
    };
    s.fresh = false;
    let asked = ui
        .scope_builder(column(from, all.right()), |ui| match (s.at.side, s.at.read) {
            (Side::Times, _) if drawn_whole => times::shown(ui, l, &mut s.times, slide),
            (Side::Net, chosen) if drawn_whole => net::shown(ui, l, &mut s.net, (chosen, t.still)),
            (_, Some(i)) => entry::shown(ui, l, i, t.book.and_then(|b| world_of(b, &l.entries[i])), slide),
            _ => None,
        })
        .inner;
    match goes.or(asked) {
        Some(Goes::Entry(i)) => s.reads(l, i),
        // (A search is over: it would stay in the place of what is asked for.)
        Some(Goes::To(side, read)) => {
            s.query.clear();
            s.goes(Place { side, read });
        }
        Some(Goes::Map(seed)) => went = went.or(Some(Went::Map(seed))),
        None => {}
    }
    went
}
/// A world's own number in the address book, by its name.
fn world_of(b: &crate::book::Book, e: &all::Entry) -> Option<u32> {
    let name = find::bare(&e.name);
    std::iter::once(&b.here).chain(&b.others).find(|w| find::bare(&w.name) == name).map(|w| w.id)
}
/// Its head: back to the menu, its title, the search, the step back and the step on. True: back to the menu.
fn head(ui: &mut Ui, s: &mut State) -> bool {
    let all = ui.max_rect();
    let mut back = false;
    ui.horizontal(|ui| {
        back = look::button(ui, "\u{2039} Back", false, false).clicked();
        ui.add_space(0.8 * UNIT);
        ui.label(RichText::new("ENCYCLOPEDIA").font(look::titled(1.25)).color(CYAN));
        ui.add_space((all.left() + (VOLUMES + 1.6) * UNIT - ui.cursor().left()).max(UNIT));
        let search = egui::TextEdit::singleline(&mut s.query).hint_text("Search").font(look::read(1.05)).align(egui::Align2::LEFT_CENTER).char_limit(60);
        let typed = ui.add_sized(vec2(LIST * UNIT, 1.9 * UNIT), search);
        // (By its name, for whoever reads the screen as text.)
        ui.ctx().accesskit_node_builder(typed.id, |n| n.set_label("Search"));
        if !s.query.is_empty() && look::button(ui, "Clear", true, false).clicked() {
            s.query.clear();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (name, there, back) in [("\u{203a}", !s.after.is_empty(), false), ("\u{2039}", !s.before.is_empty(), true)] {
                // (Only where there is one to go to; its place is kept.)
                let (r, response) = ui.allocate_exact_size(vec2(1.9, 1.9) * UNIT, if there { egui::Sense::click() } else { egui::Sense::hover() });
                if !there {
                    continue;
                }
                let tip = if back { "The one before" } else { "The one after" };
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
                let lit = response.hovered() || response.has_focus();
                ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, if lit { CYAN } else { LINE }), egui::StrokeKind::Inside);
                ui.painter().text(r.center(), Align2::CENTER_CENTER, name, look::strong(1.4), if lit { CYAN } else { SECOND });
                if response.on_hover_text(tip).clicked() {
                    s.step(back);
                }
            }
        });
    });
    ui.add_space(0.5 * UNIT);
    let y = ui.cursor().top();
    ui.painter().line_segment([pos2(all.left(), y), pos2(all.right(), y)], Stroke::new(2.0, LINE));
    ui.add_space(0.9 * UNIT);
    back
}
/// Whether a press on that did nothing (the net map's empty sea).
pub(crate) fn empty(id: egui::Id) -> bool {
    net::is_empty(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_on_the_world_one_is_on_and_goes_back_step_by_step() {
        let l = Lore::ours();
        let mut s = State::default();
        begins(&l, &mut s, "P3X-nothing");
        let first = s.at.read.expect("an entry from the start");
        assert_eq!((s.at.side, l.entries[first].volume), (Side::Volume(0), 0));
        s.opens = false;
        begins(&l, &mut s, "Abydos");
        assert_eq!(l.entries[s.at.read.expect("Abydos")].name, "Abydos");
        let to = l.entries[s.at.read.expect("Abydos")].near[0];
        s.reads(&l, to);
        // (Opened again on the same world: where one left it.)
        begins(&l, &mut s, "Abydos");
        assert_eq!((s.at.read, s.at.side), (Some(to), Side::Volume(l.entries[to].volume)));
        assert!(s.step(true) && s.step(true) && !s.step(true));
        assert_eq!(s.at.read, Some(first));
        assert!(s.step(false) && l.entries[s.at.read.expect("Abydos")].name == "Abydos");
    }
    #[test]
    fn a_search_is_over_where_a_link_leads_out_of_what_it_found() {
        let l = Lore::ours();
        let sought = Sought::of(&l);
        let mut s = State { query: "thor".into(), ..State::default() };
        s.lists(&l, &sought);
        let thor = s.listed[0];
        s.reads(&l, thor);
        assert_eq!((l.entries[thor].name.as_str(), s.query.as_str()), ("Thor", "thor"));
        let out = (0..l.entries.len()).find(|i| !s.listed.contains(i)).expect("one that is not found");
        s.reads(&l, out);
        assert_eq!(s.query, "");
    }
}
