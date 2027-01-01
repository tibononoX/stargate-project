//! The player's own marks in the star map (docs/rust-plan/31-the-maps/05-marks.md): each by its icon, in thin lines as the interface's others, at its place at every level; how many
//! a system or a body has, where they are too far to be told apart; the card of the one picked, where it is named, given its icon and taken off. What is done to them is asked of
//! the game (`Placing`), which keeps them.
use std::collections::HashMap;
use std::sync::Arc;

use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use sim::places::store::{Icon, LETTERS, Mark, Marks};
use sim::places::{Key, Place, Spot, System, between, way};
use sim::way::{self, To};

use super::stands::{Stands, Stood, What};
use crate::look::{self, AMBER, CYAN, SECOND, TEXT, UNIT};

/// What is asked of the player's places.
#[derive(Clone, Debug, PartialEq)]
pub enum Placing {
    /// A system bookmarked, or not any more: its gate's seed, its name.
    Star(u32, String, bool),
    /// A mark made at a place of a map; the name of the body it is on.
    At(Place, String),
    /// One made on the ground under that place of the window, px.
    Under([f32; 2]),
    /// One changed: its name, its icon.
    Put(Mark),
    Gone(u64),
    /// Where one goes from now on; none, nowhere any more.
    Go(Option<To>),
}

/// What the screens are told of the player's places: the store (none, no game to keep one), the land's rules now, the last mark made in this run.
#[derive(Clone, Debug, Default)]
pub struct Places {
    pub marks: Option<Arc<Marks>>,
    pub land: u32,
    pub made: Option<u64>,
    /// The way to where one goes (the store's `to`), as it is now.
    pub going: Option<super::going::Going>,
    /// The last mark made by looking, on foot (none: nothing was there to mark), and for how long it has been told, s.
    pub said: Option<(Option<u64>, f64)>,
}
impl Places {
    /// Whether a system is bookmarked, by its gate's seed.
    pub fn starred(&self, seed: u32) -> bool {
        self.marks.as_ref().is_some_and(|m| m.star(Key::Gate(seed)).is_some())
    }
}
/// The same, and what is asked of them this frame.
pub struct Own<'a> {
    pub told: &'a Places,
    pub asks: &'a mut Vec<Placing>,
}
impl Own<'_> {
    /// The star of a system pressed: bookmarked, or not any more.
    pub fn star(&mut self, seed: u32, name: &str) {
        self.asks.push(Placing::Star(seed, name.into(), !self.told.starred(seed)));
    }
}

/// An icon's lines, in a box from -1 to 1, x to the right and y down: open lines, then rings (their middle and radius).
pub type Lines = (&'static [&'static [[f32; 2]]], &'static [[f32; 3]]);
fn lines(i: Icon) -> Lines {
    match i {
        Icon::Pin => (&[&[[-0.42, -0.1], [0.0, 0.95], [0.42, -0.1]]], &[[0.0, -0.38, 0.5]]),
        Icon::Water => (
            &[
                &[[-0.9, -0.35], [-0.6, -0.55], [-0.3, -0.35], [0.0, -0.15], [0.3, -0.35], [0.6, -0.55], [0.9, -0.35]],
                &[[-0.9, 0.35], [-0.6, 0.15], [-0.3, 0.35], [0.0, 0.55], [0.3, 0.35], [0.6, 0.15], [0.9, 0.35]],
            ],
            &[],
        ),
        Icon::Height => (&[&[[-0.95, 0.7], [-0.25, -0.7], [0.15, 0.1], [0.4, -0.25], [0.95, 0.7], [-0.95, 0.7]]], &[]),
        Icon::Wood => (&[&[[0.0, 0.95], [0.0, 0.45]], &[[0.0, -0.95], [0.62, 0.45], [-0.62, 0.45], [0.0, -0.95]]], &[]),
        Icon::Ruin => (&[&[[-0.85, 0.8], [0.85, 0.8]], &[[-0.55, 0.8], [-0.55, -0.75]], &[[0.0, 0.8], [0.0, -0.75]], &[[-0.8, -0.75], [0.25, -0.75]], &[[0.55, 0.8], [0.55, 0.1], [0.4, -0.1]]], &[]),
        Icon::Danger => (&[&[[0.0, -0.85], [0.92, 0.75], [-0.92, 0.75], [0.0, -0.85]], &[[0.0, -0.25], [0.0, 0.25]], &[[0.0, 0.45], [0.0, 0.52]]], &[]),
        Icon::Ship => (&[&[[0.0, -0.9], [0.3, -0.2], [0.9, 0.5], [0.3, 0.4], [0.0, 0.75], [-0.3, 0.4], [-0.9, 0.5], [-0.3, -0.2], [0.0, -0.9]]], &[]),
        Icon::Camp => (&[&[[-0.95, 0.7], [0.12, -0.75]], &[[0.95, 0.7], [-0.12, -0.75]], &[[-0.95, 0.7], [0.95, 0.7]], &[[-0.25, 0.7], [0.0, 0.1], [0.25, 0.7]]], &[]),
        Icon::View => (&[&[[-0.95, 0.0], [-0.5, -0.45], [0.0, -0.6], [0.5, -0.45], [0.95, 0.0], [0.5, 0.45], [0.0, 0.6], [-0.5, 0.45], [-0.95, 0.0]]], &[[0.0, 0.0, 0.24]]),
        Icon::Find => (&[&[[0.0, -0.9], [0.75, -0.2], [0.0, 0.9], [-0.75, -0.2], [0.0, -0.9]], &[[-0.75, -0.2], [0.75, -0.2]]], &[]),
        Icon::Question => (&[&[[-0.42, -0.42], [-0.25, -0.75], [0.15, -0.8], [0.42, -0.5], [0.35, -0.15], [0.0, 0.1], [0.0, 0.4]], &[[0.0, 0.72], [0.0, 0.8]]], &[]),
        Icon::Star => (&[&[[0.0, -0.95], [0.25, -0.3], [0.9, -0.29], [0.38, 0.12], [0.56, 0.77], [0.0, 0.38], [-0.56, 0.77], [-0.38, 0.12], [-0.9, -0.29], [-0.25, -0.3], [0.0, -0.95]]], &[]),
    }
}
/// It drawn `size` points across.
pub fn icon(p: &egui::Painter, at: Pos2, size: f32, i: Icon, colour: Color32) {
    lined(p, at, size, lines(i), colour);
}
/// An icon of such lines, `size` points across.
pub fn lined(p: &egui::Painter, at: Pos2, size: f32, (open, rings): Lines, colour: Color32) {
    let (k, s) = (size * 0.5, Stroke::new((size / 13.0).max(1.1), colour));
    for l in open {
        p.add(Shape::line(l.iter().map(|[x, y]| at + vec2(*x, *y) * k).collect(), s));
    }
    for [x, y, r] in rings {
        p.circle_stroke(at + vec2(*x, *y) * k, r * k, s);
    }
}

/// How large one is on a map, points.
const SIZE: f32 = 17.0;
/// What stands somewhere on a map: one's own mark, as whatever else is shown there by an icon. Its name; its icon, `size` points across, drawn by `draws` at a place in a colour (the
/// first as it is, the second pointed at or picked); its name always beside it, or only once it is pointed at or picked; how clear it is.
pub struct Pin<'a> {
    pub id: egui::Id,
    pub name: &'a str,
    pub size: f32,
    pub draws: &'a dyn Fn(&egui::Painter, Pos2, f32, Color32),
    pub colours: [Color32; 2],
    pub named: bool,
    pub alpha: f32,
}
impl Pin<'_> {
    /// At its place, over a faint dark for it to read on a bright land, ringed once picked.
    pub fn at(&self, ui: &Ui, at: Pos2, picked: bool) -> egui::Response {
        let hit = ui.interact(Rect::from_center_size(at, vec2(self.size + 6.0, self.size + 6.0)), self.id, Sense::click());
        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, self.name));
        let lit = picked || hit.hovered();
        let p = ui.painter();
        p.circle_filled(at, self.size * 0.72, look::faded(Color32::BLACK, 0.42 * self.alpha));
        (self.draws)(p, at, self.size, look::faded(self.colours[usize::from(lit)], self.alpha));
        if picked {
            p.circle_stroke(at, self.size * 0.8, Stroke::new(1.6, AMBER));
        }
        if lit || self.named {
            let galley = p.layout_no_wrap(self.name.to_string(), look::read(0.85), TEXT);
            let r = beside(at, self.size * 0.95, galley.size(), ui.ctx().content_rect().right());
            p.rect_filled(r.expand2(vec2(4.0, 1.0)), 0.0, look::faded(Color32::BLACK, 0.45));
            p.galley(r.min, galley, TEXT);
        }
        if hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        hit
    }
}
/// Where a name so large is written beside an icon, so far from its middle: on its right, on its left where it would run off the view's right edge.
fn beside(at: Pos2, off: f32, size: Vec2, edge: f32) -> Rect {
    let x = if at.x + off + size.x + 4.0 > edge { at.x - off - size.x } else { at.x + off };
    Rect::from_min_size(pos2(x, at.y - size.y * 0.5), size)
}
/// The star that bookmarks a system: a button, filled once it is.
pub fn star(ui: &mut Ui, on: bool) -> egui::Response {
    let (r, hit) = ui.allocate_exact_size(vec2(1.8 * look::UNIT, 1.8 * look::UNIT), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, "Bookmark"));
    let c = if on || hit.hovered() { AMBER } else { look::SECOND };
    if hit.hovered() || on {
        ui.painter().rect_filled(r, 0.0, look::faded(c, 0.15));
    }
    icon(ui.painter(), r.center(), 16.0, Icon::Star, c);
    hit
}
/// How many a body or a system has, small, its left edge there: a pin and the count. Where it ends.
pub fn many(p: &egui::Painter, left: Pos2, n: usize) -> Pos2 {
    icon(p, left + vec2(5.0, 0.0), 10.0, Icon::Pin, CYAN);
    p.text(left + vec2(12.0, 0.0), Align2::LEFT_CENTER, n.to_string(), look::read(0.75), CYAN).right_center()
}
/// Those of a map that lie over one another, in squares so many points a side, shown as one: which of these places is shown, the first come first, and how many more are under it.
pub(super) fn apart(at: impl Iterator<Item = Pos2>, side: f32) -> Vec<(usize, usize)> {
    let mut cells: HashMap<[i32; 2], usize> = HashMap::new();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (k, p) in at.enumerate() {
        let cell = [p.x, p.y].map(|v| (v / side).floor() as i32);
        match cells.get(&cell).and_then(|i| out.get_mut(*i)) {
            Some(first) => first.1 += 1,
            None => {
                cells.insert(cell, out.len());
                out.push((k, 0));
            }
        }
    }
    out
}
/// How many more are under one shown so large, small, at its corner.
pub(super) fn more(p: &egui::Painter, at: Pos2, n: usize, size: f32) {
    if n > 0 {
        p.text(at + vec2(size * 0.55, -size * 0.35), Align2::LEFT_BOTTOM, format!("+{n}"), look::read(0.7), TEXT);
    }
}
/// A row of a list: its icon, its name, how far. Clicked, it is picked.
pub fn row(ui: &mut Ui, m: &Mark, far: &str, picked: bool) -> egui::Response {
    rowed(ui, &|p, at| icon(p, at, 13.0, m.icon, CYAN), &m.name, far, picked)
}
/// The same of whatever has an icon, drawn by `draws` at its place, and a name.
pub(super) fn rowed(ui: &mut Ui, draws: &dyn Fn(&egui::Painter, Pos2), name: &str, far: &str, picked: bool) -> egui::Response {
    let (line, response) = ui.allocate_exact_size(vec2(ui.available_width(), 1.5 * UNIT), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let p = ui.painter();
    if picked || response.hovered() {
        p.rect_filled(line, 0.0, if picked { look::CHOSEN } else { look::DEEP });
    }
    draws(p, pos2(line.left() + 0.6 * UNIT, line.center().y));
    p.text(pos2(line.left() + 1.4 * UNIT, line.center().y), Align2::LEFT_CENTER, name, look::read(0.9), TEXT);
    p.text(pos2(line.right(), line.center().y), Align2::RIGHT_CENTER, far, look::read(0.85), SECOND);
    response
}

/// What the map keeps of them while it is open: the one picked, its name being written, whether it is about to be taken off; the last one made that was picked for its card.
#[derive(Clone, Debug, Default)]
pub struct Marked {
    pub picked: Option<u64>,
    /// One is pointed at: the wheel is the map's still. The one its ball is to turn to.
    pub over: bool,
    pub to: Option<u64>,
    /// What stands on the world besides: which kinds are shown, the one picked. One thing of a map is picked at a time, a mark or one of these.
    pub stood: Stood,
    /// What one goes to, or by: of what stands there, of the marks.
    pub goes: (Option<What>, Option<u64>),
    named: Option<(u64, String)>,
    taking: bool,
    made: Option<u64>,
}
impl Marked {
    /// What is gone to, of what this map shows: a system (`seed`), where one is in `own`. While one goes by it, the gate here.
    pub fn follows(&mut self, told: &Places, stands: &Stands, seed: u32, own: u32) {
        self.goes = (None, None);
        let Some(to) = told.to() else { return };
        self.goes = match to.what {
            way::What::Mark(id) => (None, Some(id)),
            way::What::Ship(id) => (Some(What::Ship(id)), None),
            way::What::Gate if to.place.system == System::Gate(seed) => (Some(What::Gate), None),
            way::What::Sight(k) if to.place.system == System::Gate(own) => {
                let Some(Spot::On { lat, lon, .. }) = to.place.spot else { return };
                let same = |s: &super::sights::Sight| s.kind as u8 == k && (s.at[0] - lat).abs() + (s.at[1] - lon).abs() < 1e-4;
                (stands.sights.iter().position(same).map(What::Sight), None)
            }
            _ => (None, None),
        };
        if seed == own && told.by_gate() {
            self.goes.0 = Some(What::Gate);
        }
    }
    /// These on a map, each where it is (the first of those over one another, with how many more are under it); one clicked is picked.
    pub fn on_map(&mut self, ui: &Ui, mut all: Vec<(&Mark, Pos2)>) {
        // (The one picked is never the one hidden.)
        all.sort_by_key(|(m, _)| self.picked != Some(m.id) && self.goes.1 != Some(m.id));
        for (k, under) in apart(all.iter().map(|(_, at)| *at), SIZE * 0.9) {
            let (m, at) = all[k];
            let draws = |p: &egui::Painter, at: Pos2, size: f32, c: Color32| icon(p, at, size, m.icon, c);
            let pin = Pin { id: egui::Id::NULL.with(("own mark", m.id)), name: &m.name, size: SIZE, draws: &draws, colours: [CYAN, look::WHITE], named: false, alpha: 1.0 };
            let hit = pin.at(ui, at, self.picked == Some(m.id) || self.goes.1 == Some(m.id));
            more(ui.painter(), at, under, SIZE);
            self.over |= hit.hovered();
            if hit.clicked() {
                self.pick(if self.picked == Some(m.id) { None } else { Some(m.id) });
            }
        }
    }
    pub fn pick(&mut self, id: Option<u64>) {
        (self.picked, self.named, self.taking, self.stood.picked) = (id, None, false, None);
    }
    /// What else stands there picked in its place; none: nothing is.
    pub fn picks(&mut self, what: Option<What>) {
        self.pick(None);
        self.stood.picked = what;
    }
    /// The last one made, told by the game: its card comes, to be named. One made before the map opened is let be.
    pub fn told(&mut self, made: Option<u64>, opens: bool) {
        if self.made != made {
            self.made = made;
            if !opens {
                self.pick(made);
            }
        }
    }
    /// The card of the one picked, from the top right corner of its place down. `far`: how far it is from one, along the ground, m; `land`: the land's rules now.
    pub fn card(&mut self, ui: &mut Ui, top: Pos2, marks: &Marks, (far, land): (Option<f64>, u32), own: &mut Own) -> Option<Rect> {
        let m = self.picked.and_then(|id| marks.get(id))?;
        let room = Rect::from_min_size(pos2(top.x - 20.0 * UNIT, top.y), vec2(20.0 * UNIT, 14.0 * UNIT));
        let behind = ui.painter().add(Shape::Noop);
        let mut shut = false;
        let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(UNIT)), |ui| {
            ui.spacing_mut().item_spacing.y = 0.45 * UNIT;
            ui.horizontal(|ui| {
                let (_, name) = self.named.get_or_insert_with(|| (m.id, m.name.to_string()));
                let edit = egui::TextEdit::singleline(name).font(look::read(1.05)).char_limit(LETTERS).desired_width(12.0 * UNIT).hint_text("Its name");
                let written = ui.add(edit).on_hover_text("Its name");
                if written.lost_focus() && !name.trim().is_empty() && name.trim() != &*m.name {
                    own.asks.push(Placing::Put(m.clone().named(name)));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| shut = look::button(ui, "×", true, false).on_hover_text("Shut").clicked());
            });
            let mut to = m.icon;
            let icons = egui::ComboBox::from_id_salt("mark's icon").selected_text(m.icon.name()).width(12.0 * UNIT).height(16.0 * UNIT);
            look::dropped(ui, icons, |ui| {
                for i in Icon::ALL {
                    let chosen = ui.selectable_value(&mut to, i, format!("      {}", i.name()));
                    icon(ui.painter(), chosen.rect.left_center() + vec2(14.0, 0.0), 13.0, i, if i == m.icon { look::WHITE } else { CYAN });
                }
            });
            if to != m.icon {
                own.asks.push(Placing::Put(m.clone().iconed(to)));
            }
            let row = |ui: &mut Ui, a: &str, b: String| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(a).font(look::read(0.85)).color(SECOND));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(egui::RichText::new(b).font(look::read(0.85)).color(TEXT)));
                });
            };
            if !m.fact.is_empty() {
                row(ui, "There", m.fact.to_string());
            }
            if let Some(Spot::On { lat, lon, .. }) = m.place.spot {
                row(ui, "Place", super::latitude_longitude([lat, lon]));
            }
            if let Some(far) = far {
                row(ui, "From you", super::metres(far));
            }
            if m.moved(land) {
                ui.label(egui::RichText::new("The land has changed here").font(look::read(0.85)).color(AMBER));
            }
            super::going::on_card(ui, own, To::new(m.place.clone(), way::What::Mark(m.id), &m.name));
            let tip = if m.shown { "On the compass, on foot: press to take it off" } else { "Put on the compass, on foot" };
            if look::button(ui, "On the compass", true, m.shown).on_hover_text(tip).clicked() {
                own.asks.push(Placing::Put(m.clone().showing(!m.shown)));
            }
            let word = if self.taking { "Take it off for good" } else { "Take off" };
            if look::button(ui, word, true, self.taking).clicked() {
                if self.taking {
                    own.asks.push(Placing::Gone(m.id));
                    shut = true;
                }
                self.taking = true;
            }
        });
        let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + UNIT));
        ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
        if shut {
            self.pick(None);
        }
        Some(around)
    }
}

/// The mark just made by looking, in the corner over the hints: its icon and its name; or that nothing was there.
pub fn in_corner(p: &egui::Painter, right: Pos2, told: &Places) {
    let Some((id, since)) = told.said else { return };
    // (As the leg in hand is told, and gone as it is.)
    let alpha = (super::going::TOLD - since).clamp(0.0, 1.0) as f32;
    let mark = id.and_then(|id| told.marks.as_ref()?.get(id));
    let (words, i, c) = mark.map_or(("Nothing to mark there", Icon::Question, SECOND), |m| (&*m.name, m.icon, TEXT));
    let r = p.text(right, Align2::RIGHT_CENTER, words, look::read(1.0), look::faded(c, alpha));
    icon(p, pos2(r.left() - 1.1 * UNIT, right.y), 16.0, i, look::faded(if mark.is_some() { CYAN } else { SECOND }, alpha));
}
/// How far a mark is along the ground from a place of the same ball (degrees), its radius in m; none, it is no spot of it.
pub fn far(m: &Mark, here: Option<[f64; 2]>, radius: f64) -> Option<f64> {
    let Some(Spot::On { lat, lon, .. }) = m.place.spot else { return None };
    Some(between(way([lat, lon]), way(here?), radius))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those a step apart stand alone; those over one another are one, with how many are under it.
    #[test]
    fn those_over_one_another_are_shown_as_one() {
        let at = [[100.0, 100.0], [101.0, 101.0], [300.0, 40.0], [100.5, 100.2]].map(|[x, y]| pos2(x, y));
        assert_eq!(apart(at.into_iter(), SIZE * 0.9), [(0, 2), (2, 0)]);
    }
    /// A name is on its icon's right, on its left at the view's edge.
    #[test]
    fn a_name_never_runs_off_the_view() {
        let at = |x: f32| beside(pos2(x, 50.0), 16.0, vec2(60.0, 12.0), 800.0).x_range();
        assert_eq!([at(400.0), at(772.0)].map(|r| [r.min, r.max]), [[416.0, 476.0], [696.0, 756.0]]);
    }
    /// Every icon is drawn, inside its box, each its own.
    #[test]
    fn twelve_icons_each_its_own() {
        let all = Icon::ALL.map(|i| format!("{:?}", lines(i)));
        for (k, i) in Icon::ALL.into_iter().enumerate() {
            let (open, rings) = lines(i);
            assert!(open.iter().flat_map(|l| l.iter()).flatten().all(|v| v.abs() <= 1.0) && rings.iter().all(|[x, y, r]| x.abs().max(y.abs()) + r <= 1.0), "{i:?}");
            assert!(!all[..k].contains(&all[k]), "{i:?}");
        }
    }
}
