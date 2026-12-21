//! The Galaxy level (today's, docs/webgl-features/01-maps.md): the address book's star systems only, each where its address puts it in the galaxy
//! (`rules::galaxy::Galaxy::place_of`, light years), drawn in 3D over the galaxy's disc and arms. Routes from one's own system to the destination
//! and to the one picked, names placed without overlap, a scale bar; the Systems list with its search and the address book's own filters; a
//! system's card: its address, how far, its route, its star and planets, Set destination, Star system, To the DHD.
use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};
use rules::bodies::Role;

use super::laid;
use super::system::line;
use super::view::{self, Camera, Eased, Seen, V};
use crate::book::{self, Route};
use crate::look::{self, AMBER, CYAN, GREEN, LINE, SECOND, TEXT, UNIT};

/// The galaxy's radius, light years, as the rules place it.
const RADIUS: f64 = 52_000.0;
/// Zoomed in under so many light years of a system pointed at or picked: down into it.
const INTO: f64 = 700.0;

/// What the map is asked from the galaxy: down into a system, an address lit on the DHD (or cleared), the map shut with it lit, the map shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    Into(u32),
    Pick(u32),
    Dhd(u32),
    Shut,
}
/// What it is told each frame.
pub struct Told<'a> {
    pub book: Option<&'a book::Book>,
    /// Where the rules place each address.
    pub galaxy: &'a rules::galaxy::Galaxy,
    /// The seed of one's own system.
    pub here: u32,
    pub keys: &'a [String],
    pub shift: bool,
    pub ctrl: bool,
    pub dt: f64,
    pub still: bool,
}

/// A system of the book as the galaxy shows it.
#[derive(Clone, Debug)]
struct Point {
    id: u32,
    name: String,
    address: String,
    poo: char,
    route: Route,
    here: bool,
    at: V,
    colour: Color32,
    star: String,
    stars: usize,
    planets: usize,
    moons: usize,
}

/// Its place, light years: across the disc, along it, and up out of it.
fn place_of(g: &rules::galaxy::Galaxy, e: &book::Entry) -> V {
    let p = g.place_of(&e.address).or_else(|| g.place_of_seed(e.id)).unwrap_or([0.0; 3]);
    [p[0], p[2], p[1]]
}
fn point_of(g: &rules::galaxy::Galaxy, e: &book::Entry, here: bool) -> Point {
    let env = rules::environment::seeded_planet(e.id);
    let b = rules::bodies::system_bodies(&rules::system::star_system(&env, e.id), &env, e.id);
    let stars: Vec<&rules::bodies::SystemBody> = b.bodies.iter().filter(|x| x.role == Role::Star).collect();
    let c = stars.first().map_or([1.0; 3], |s| laid::colour(s));
    Point {
        id: e.id,
        name: e.name.clone(),
        address: e.address.clone(),
        poo: e.poo,
        route: e.route,
        here,
        at: place_of(g, e),
        colour: Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8),
        star: stars.first().map_or_else(String::new, |s| laid::kind(s)),
        stars: stars.len(),
        planets: b.bodies.iter().filter(|x| x.role == Role::Planet && x.parent.as_ref().is_none_or(|p| b.by_id(p).is_some_and(|q| q.role == Role::Star))).count(),
        moons: b.bodies.iter().filter(|x| x.role == Role::Moon).count(),
    }
}

/// What it keeps while the map is open: its view, what was picked, the list and its search.
pub struct Gal {
    cam: Eased,
    pub picked: Option<u32>,
    hovered: Option<u32>,
    list: bool,
    query: String,
    points: Vec<Point>,
    begun: bool,
}
impl Default for Gal {
    fn default() -> Gal {
        let whole = Camera { at: [0.0; 3], far: RADIUS * 3.2, yaw: -1.2, pitch: 0.9 };
        Gal { cam: Eased { now: whole, to: whole }, picked: None, hovered: None, list: true, query: String::new(), points: Vec::new(), begun: false }
    }
}
impl Gal {
    /// Esc: its search emptied, else the one picked let go. False: neither was.
    pub fn back(&mut self) -> bool {
        if !self.query.is_empty() {
            self.query.clear();
            return true;
        }
        self.picked.take().is_some()
    }
    fn point(&self, id: u32) -> Option<&Point> {
        self.points.iter().find(|p| p.id == id)
    }
    fn whole(&mut self) {
        self.cam.to = Camera { at: [0.0; 3], far: RADIUS * 3.2, ..self.cam.to };
    }
    fn fly_to(&mut self, id: u32) {
        if let Some(p) = self.point(id) {
            self.cam.to.at = p.at;
            self.cam.to.far = self.cam.to.far.min(9000.0);
        }
    }
    /// The book's systems, made again when it lists others.
    fn made(&mut self, g: &rules::galaxy::Galaxy, b: &book::Book, here: u32) {
        let ids: Vec<u32> = std::iter::once(b.here.id).chain(b.others.iter().map(|e| e.id)).collect();
        if self.points.iter().map(|p| p.id).collect::<Vec<_>>() != ids {
            self.points = std::iter::once((&b.here, true)).chain(b.others.iter().map(|e| (e, false))).map(|(e, h)| point_of(g, e, h || e.id == here)).collect();
        }
        if !self.begun {
            self.begun = true;
            if let Some(h) = self.points.iter().find(|p| p.here) {
                self.cam.to.at = h.at;
                self.cam.now.at = h.at;
            }
        }
    }

    pub fn drawn(&mut self, ui: &mut Ui, r: Rect, t: &Told, shown: &mut book::Shown, changed: &mut bool) -> Option<Went> {
        let Some(b) = t.book else {
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "No address book here: no gate to dial.", look::read(1.2), SECOND);
            return None;
        };
        self.made(t.galaxy, b, t.here);
        let mut went = None;
        let typing = ui.ctx().egui_wants_keyboard_input();
        // (The mouse.)
        let response = ui.interact(r, egui::Id::NULL.with("galaxy map"), Sense::click_and_drag());
        let by = response.drag_delta();
        if response.dragged_by(egui::PointerButton::Secondary) || (response.dragged_by(egui::PointerButton::Primary) && t.shift) {
            let before = self.cam.to.at;
            self.cam.to.slid(by, r.height());
            self.cam.now.at = view::add(self.cam.now.at, view::sub(self.cam.to.at, before));
        } else if response.dragged_by(egui::PointerButton::Primary) {
            self.cam.to.turned(by);
            (self.cam.now.yaw, self.cam.now.pitch) = (self.cam.to.yaw, self.cam.to.pitch);
        }
        self.cam.step(t.dt, t.still);
        let seen = Seen::of(&self.cam.now, r);
        let shown_at: Vec<Option<(Pos2, f64)>> = self.points.iter().map(|p| seen.point(p.at)).collect();
        self.hovered = response.hover_pos().and_then(|q| {
            self.points.iter().zip(&shown_at).filter_map(|(p, s)| s.filter(|(a, _)| (*a - q).length() < 9.0).map(|(a, _)| (p.id, (a - q).length()))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
        });
        let wheel = super::wheel(ui);
        if wheel != 0.0 && response.hovered() {
            let k = 1.25f64.powf(f64::from(wheel) * if t.ctrl { 3.0 } else { 1.0 });
            // (What is under the pointer stays there.)
            if let Some(p) = self.hovered.and_then(|h| self.point(h)) {
                let at = p.at;
                self.cam.to.at = view::lerp(at, self.cam.to.at, 1.0 / k);
            }
            self.cam.to.far /= k;
            self.cam.to.far = self.cam.to.far.clamp(80.0, RADIUS * 6.0);
            if wheel > 0.0
                && self.cam.to.far < INTO
                && let Some(id) = self.hovered.or(self.picked)
            {
                went = Some(Went::Into(id));
            }
        }
        if response.double_clicked() {
            if let Some(h) = self.hovered {
                went = Some(Went::Into(h));
            }
        } else if response.clicked() {
            self.picked = self.hovered;
        }
        if response.hovered() && self.hovered.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if !typing {
            went = self.keyed(t, &seen, &shown_at).or(went);
        }
        let p = ui.painter_at(r);
        self.paint(&p, &seen, &shown_at, b.lit, shown);
        went = self.tools(ui, r).or(went);
        if self.list {
            went = self.listed(ui, r, b, shown, changed).or(went);
        }
        if let Some(id) = self.picked {
            went = self.card(ui, r, id, b, shown, changed).or(went);
        }
        went
    }

    fn keyed(&mut self, t: &Told, seen: &Seen, shown_at: &[Option<(Pos2, f64)>]) -> Option<Went> {
        for k in t.keys {
            match k.as_str() {
                "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" => {
                    let way = match k.as_str() {
                        "ArrowLeft" => vec2(-1.0, 0.0),
                        "ArrowRight" => vec2(1.0, 0.0),
                        "ArrowUp" => vec2(0.0, -1.0),
                        _ => vec2(0.0, 1.0),
                    };
                    let from = self.picked.and_then(|id| self.points.iter().position(|p| p.id == id)).and_then(|i| shown_at[i]).map_or(seen.r.center(), |s| s.0);
                    // (The nearest that way on the screen, within some 60 degrees of it.)
                    let next = self
                        .points
                        .iter()
                        .zip(shown_at)
                        .filter(|(p, _)| Some(p.id) != self.picked)
                        .filter_map(|(p, s)| s.map(|(a, _)| (p.id, a - from)))
                        .filter(|(_, d)| d.length() > 1.0 && d.normalized().dot(way) > 0.5)
                        .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
                    if let Some((id, _)) = next {
                        self.picked = Some(id);
                    }
                }
                "Enter" | "NumpadEnter" => {
                    if let Some(id) = self.picked {
                        return Some(Went::Into(id));
                    }
                }
                "Home" => self.whole(),
                "Equal" | "NumpadAdd" => self.cam.to.far /= 1.25,
                "Minus" | "NumpadSubtract" => self.cam.to.far *= 1.25,
                _ => {}
            }
        }
        None
    }

    fn paint(&self, p: &egui::Painter, seen: &Seen, shown_at: &[Option<(Pos2, f64)>], lit: Option<u32>, shown: &book::Shown) {
        // (The galaxy: its middle, its disc's edge, its four arms, as the rules have them: a spiral opening at 12.5 degrees from 4,000 light years out.)
        if let Some((mid, ahead)) = seen.point([0.0; 3]) {
            let k = seen.size(4000.0, ahead);
            for (s, a) in [(2.5, 0.05), (1.4, 0.1), (0.7, 0.18)] {
                p.circle_filled(mid, k * s, look::faded(AMBER, a));
            }
        }
        let rim: Vec<V> = (0..=128).map(|k| f64::from(k) / 128.0 * std::f64::consts::TAU).map(|a| [RADIUS * a.cos(), RADIUS * a.sin(), 0.0]).collect();
        line(p, seen, &rim, look::faded(LINE, 0.18), 1.0);
        let pitch = 12.5f64.to_radians().tan();
        for arm in 0..4 {
            let points: Vec<V> = (0..=80)
                .map(|i| {
                    let d = 4000.0 + f64::from(i) / 80.0 * (RADIUS - 4000.0);
                    let a = (d / 4000.0).ln() / pitch + f64::from(arm) * std::f64::consts::FRAC_PI_2;
                    [d * a.cos(), d * a.sin(), 0.0]
                })
                .collect();
            line(p, seen, &points, look::faded(look::BLUE, 0.22), 6.0);
        }
        // (The routes: an arc from one's own system to the destination, glowing, and to the one picked, pale; a stem from each to the plane.)
        let here = self.points.iter().find(|q| q.here);
        let arc = |a: V, b: V| -> Vec<V> {
            let h = view::length(view::sub(b, a)) * 0.25;
            (0..=48).map(|k| f64::from(k) / 48.0).map(|t| view::add(view::lerp(a, b, t), [0.0, 0.0, 4.0 * t * (1.0 - t) * h])).collect()
        };
        if let Some(h) = here {
            if let Some(d) = lit.and_then(|id| self.point(id)).filter(|d| !d.here) {
                let way = arc(h.at, d.at);
                line(p, seen, &way, look::faded(AMBER, 0.25), 5.0);
                line(p, seen, &way, AMBER, 1.6);
            }
            if let Some(k) = self.picked.and_then(|id| self.point(id)).filter(|k| !k.here && Some(k.id) != lit) {
                let pale = if k.route == Route::Unreachable { 0.25 } else { 0.6 };
                line(p, seen, &arc(h.at, k.at), look::faded(TEXT, pale), 1.2);
            }
        }
        for q in self.points.iter().filter(|q| q.here || Some(q.id) == lit || Some(q.id) == self.picked) {
            let foot = [q.at[0], q.at[1], 0.0];
            line(p, seen, &[q.at, foot], look::faded(SECOND, 0.5), 1.0);
            if let Some((f, _)) = seen.point(foot) {
                p.line_segment([f - vec2(3.0, 0.0), f + vec2(3.0, 0.0)], Stroke::new(1.0, SECOND));
                p.line_segment([f - vec2(0.0, 3.0), f + vec2(0.0, 3.0)], Stroke::new(1.0, SECOND));
            }
        }
        // (The systems, each a point in its star's colour, marked as what they are to one.)
        for (q, s) in self.points.iter().zip(shown_at) {
            let Some((at, _)) = *s else { continue };
            p.circle_filled(at, 5.0, look::faded(q.colour, 0.25));
            p.circle_filled(at, 2.6, q.colour);
            if q.here {
                p.circle_stroke(at, 7.0, Stroke::new(2.0, look::BLUE));
                for k in 0..9 {
                    let a = k as f32 / 9.0 * std::f32::consts::TAU;
                    p.circle_filled(at + vec2(a.cos(), a.sin()) * 7.0, 1.3, AMBER);
                }
            }
            if Some(q.id) == lit {
                p.circle_stroke(at, 9.0, Stroke::new(1.5, AMBER));
                p.circle_stroke(at, 12.5, Stroke::new(1.0, AMBER));
            }
            if Some(q.id) == self.picked {
                p.circle_stroke(at, 10.5, Stroke::new(1.5, CYAN));
            } else if Some(q.id) == self.hovered {
                p.circle_stroke(at, 10.5, Stroke::new(1.0, look::faded(CYAN, 0.5)));
            }
        }
        self.named(p, seen, shown_at, lit, shown);
    }

    /// Their names, and the scale bar.
    fn named(&self, p: &egui::Painter, seen: &Seen, shown_at: &[Option<(Pos2, f64)>], lit: Option<u32>, shown: &book::Shown) {
        // (Names without overlap: under the pointer, picked, destination, one's own, the bookmarked, then the rest; those that cannot be dialled grey.)
        let rank = |q: &Point| {
            if Some(q.id) == self.hovered {
                0
            } else if Some(q.id) == self.picked {
                1
            } else if Some(q.id) == lit {
                2
            } else if q.here {
                3
            } else if shown.stars.contains(&q.id) {
                4
            } else {
                5
            }
        };
        let mut order: Vec<usize> = (0..self.points.len()).collect();
        order.sort_by_key(|i| rank(&self.points[*i]));
        let mut taken: Vec<Rect> = vec![Rect::from_min_size(seen.r.min, vec2(seen.r.width() * 0.45, 7.5 * UNIT))];
        for i in order {
            let (q, Some((at, _))) = (&self.points[i], shown_at[i]) else { continue };
            let colour = match () {
                _ if q.route == Route::Unreachable => look::faded(SECOND, 0.6),
                _ if q.here => GREEN,
                _ if Some(q.id) == self.picked => CYAN,
                _ if Some(q.id) == lit => AMBER,
                _ => TEXT,
            };
            let galley = p.layout_no_wrap(q.name.clone(), look::read(0.85), colour);
            let place = Rect::from_min_size(at + vec2(12.0, -galley.size().y * 0.5), galley.size());
            if taken.iter().any(|t| t.expand(2.0).intersects(place)) || !seen.r.intersects(place) {
                continue;
            }
            taken.push(place);
            p.galley(place.min, galley, colour);
        }
        // (A scale bar, light years: a round length some fifth of the view across, at what it looks at.)
        let per_px = 2.0 * 0.364 * self.cam.now.far / f64::from(seen.r.height().max(1.0));
        let want = per_px * f64::from(seen.r.width()) * 0.15;
        let ten = 10f64.powf(want.log10().floor());
        let ly = [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).rfind(|v| *v <= want).unwrap_or(ten);
        let w = (ly / per_px) as f32;
        let base = pos2(seen.r.left() + 2.0 * UNIT, seen.r.bottom() - 2.0 * UNIT);
        p.line_segment([base, base + vec2(w, 0.0)], Stroke::new(1.5, SECOND));
        for x in [0.0, w] {
            p.line_segment([base + vec2(x, -4.0), base + vec2(x, 4.0)], Stroke::new(1.5, SECOND));
        }
        p.text(base + vec2(w * 0.5, -6.0), Align2::CENTER_BOTTOM, format!("{} ly", super::system::grouped(ly)), look::read(0.8), SECOND);
    }

    /// Its tools: Systems, Here, Whole galaxy, Close.
    fn tools(&mut self, ui: &mut Ui, r: Rect) -> Option<Went> {
        let mut went = None;
        ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(r.min + vec2(UNIT, 4.5 * UNIT), vec2(r.width() * 0.45, 2.5 * UNIT))), |ui| {
            ui.horizontal(|ui| {
                if look::button(ui, "Systems", true, self.list).clicked() {
                    self.list = !self.list;
                }
                if look::button(ui, "Here", true, false).on_hover_text("Fly to your system").clicked()
                    && let Some(id) = self.points.iter().find(|p| p.here).map(|p| p.id)
                {
                    self.fly_to(id);
                }
                if look::button(ui, "Whole galaxy", true, false).clicked() {
                    self.whole();
                }
                if look::button(ui, "Close", true, false).clicked() {
                    went = Some(Went::Shut);
                }
            });
        });
        went
    }

    /// The Systems list: its search, the address book's filters (changing one changes both), each system with its distance.
    fn listed(&mut self, ui: &mut Ui, r: Rect, b: &book::Book, shown: &mut book::Shown, changed: &mut bool) -> Option<Went> {
        let room = Rect::from_min_size(r.min + vec2(UNIT, 7.5 * UNIT), vec2(19.0 * UNIT, (r.height() - 13.0 * UNIT).max(8.0 * UNIT)));
        let behind = ui.painter().add(Shape::Noop);
        let here = self.points.iter().find(|p| p.here).map(|p| p.at);
        let mut picked = None;
        let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(0.8 * UNIT)), |ui| {
            ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.4 * UNIT);
            let search = egui::TextEdit::singleline(&mut self.query).hint_text("Search a system or an address").font(look::read(0.95)).desired_width(f32::INFINITY).char_limit(60);
            let typed = ui.add_sized(vec2(ui.available_width(), 1.8 * UNIT), search);
            let (found_here, others, _) = book::listed(b, shown, &self.query);
            let found: Vec<&book::Entry> = found_here.into_iter().chain(others).collect();
            if typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                picked = found.first().map(|e| e.id);
            }
            ui.horizontal_wrapped(|ui| {
                for (word, on) in [("One-way", &mut shown.one_way), ("Unreachable", &mut shown.unreachable), ("Favourites only", &mut shown.favourites)] {
                    if look::button(ui, word, true, *on).clicked() {
                        *on = !*on;
                        *changed = true;
                    }
                }
            });
            egui::ScrollArea::vertical().max_height(room.height() - 7.0 * UNIT).show(ui, |ui| {
                for e in &found {
                    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 1.7 * UNIT), Sense::click());
                    let p = ui.painter();
                    if response.hovered() || self.picked == Some(e.id) {
                        p.rect_filled(row, 0.0, if self.picked == Some(e.id) { look::CHOSEN } else { look::DEEP });
                    }
                    let q = self.point(e.id);
                    p.circle_filled(pos2(row.left() + 0.6 * UNIT, row.center().y), 0.28 * UNIT, q.map_or(TEXT, |q| q.colour));
                    let grey = e.route == Route::Unreachable;
                    p.text(pos2(row.left() + 1.3 * UNIT, row.center().y), Align2::LEFT_CENTER, &e.name, look::read(0.85), if grey { SECOND } else { TEXT });
                    let tag = if q.is_some_and(|q| q.here) {
                        "here".to_string()
                    } else if b.lit == Some(e.id) {
                        "destination".to_string()
                    } else {
                        q.zip(here).map_or_else(String::new, |(q, h)| format!("{} ly", super::system::grouped(view::length(view::sub(q.at, h)))))
                    };
                    p.text(pos2(row.right() - 0.4 * UNIT, row.center().y), Align2::RIGHT_CENTER, tag, look::read(0.75), SECOND);
                    if response.clicked() {
                        picked = Some(e.id);
                    }
                }
                if found.is_empty() {
                    ui.label(egui::RichText::new("No system matches.").font(look::read(0.9)).color(SECOND));
                }
            });
        });
        if let Some(id) = picked {
            self.picked = Some(id);
            self.fly_to(id);
        }
        let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + 0.8 * UNIT));
        ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
        None
    }

    /// A system's card: its name and kind, its star to bookmark it, a close; Set destination, Star system, To the DHD; its figures.
    fn card(&mut self, ui: &mut Ui, r: Rect, id: u32, b: &book::Book, shown: &mut book::Shown, changed: &mut bool) -> Option<Went> {
        let q = self.point(id)?.clone();
        let mut went = None;
        let room = Rect::from_min_size(pos2(r.right() - 21.0 * UNIT, r.top() + 8.0 * UNIT), vec2(20.0 * UNIT, r.height() - 15.0 * UNIT));
        let behind = ui.painter().add(Shape::Noop);
        let here = self.points.iter().find(|p| p.here).map(|p| p.at);
        let mut shut = false;
        let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(UNIT)), |ui| {
            ui.spacing_mut().item_spacing.y = 0.35 * UNIT;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&q.name).font(look::titled(1.1)).color(look::HEADING));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if look::button(ui, "×", true, false).on_hover_text("Back to every system").clicked() {
                        shut = true;
                    }
                    let starred = shown.stars.contains(&id);
                    let tip = if starred { "Bookmarked: click to remove it from your favourites" } else { "Bookmark this address" };
                    if look::button(ui, if starred { "★" } else { "☆" }, true, starred).on_hover_text(tip).clicked() {
                        if starred {
                            shown.stars.retain(|s| *s != id);
                        } else {
                            shown.stars.push(id);
                        }
                        *changed = true;
                    }
                });
            });
            let kind = if q.here { "You are here" } else { "A world of the address book" };
            ui.label(egui::RichText::new(kind).font(look::read(0.9)).color(SECOND));
            if !q.here {
                let set = b.lit == Some(id);
                let can = q.route != Route::Unreachable;
                ui.horizontal_wrapped(|ui| {
                    let tip = if can { "Lights its address on the DHD" } else { "Your point of origin is in its address: it cannot be dialled from here" };
                    let button = ui.add_enabled_ui(can || set, |ui| look::button(ui, if set { "Destination set" } else { "Set destination" }, true, set)).inner.on_hover_text(tip);
                    if button.clicked() {
                        went = Some(Went::Pick(id));
                    }
                    if look::button(ui, "Star system", true, false).clicked() {
                        went = Some(Went::Into(id));
                    }
                    if set && look::button(ui, "To the DHD", true, false).on_hover_text("Shuts the map, its symbols lit on the DHD").clicked() {
                        went = Some(Went::Dhd(id));
                    }
                });
            } else if look::button(ui, "Star system", true, false).clicked() {
                went = Some(Went::Into(id));
            }
            look::heading(ui, "Address");
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&q.address).font(look::glyphs(1.8)).color(CYAN));
                let (square, _) = ui.allocate_exact_size(vec2(1.55 * UNIT, 1.55 * UNIT), Sense::hover());
                book::sign(ui.painter(), square, q.poo, &q.address, CYAN);
            });
            let mut row = |a: &str, v: String| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(a).font(look::read(0.85)).color(SECOND));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(egui::RichText::new(v).font(look::read(0.85)).color(TEXT)));
                });
            };
            if let (Some(h), false) = (here, q.here) {
                row("Distance", format!("{} ly", super::system::grouped(view::length(view::sub(q.at, h)))));
                row(
                    "Route",
                    match q.route {
                        Route::TwoWay => "Two-way".into(),
                        Route::OneWay => "One-way: no way back from there".into(),
                        Route::Unreachable => "None from here".into(),
                    },
                );
            }
            row(if q.stars > 1 { "Stars" } else { "Star" }, if q.stars > 1 { format!("{}, and {} more", q.star, q.stars - 1) } else { q.star.clone() });
            row("Planets", if q.moons > 0 { format!("{}, with {} big moons", q.planets, q.moons) } else { q.planets.to_string() });
        });
        let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + UNIT));
        ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
        if shut {
            self.picked = None;
        }
        went
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_is_where_its_address_puts_it_and_the_galaxy_keeps_them_in() {
        let e = |id: u32| {
            let address = rules::address::seeded_address(id, |_| false).map(|a| a.0).unwrap_or_default();
            book::Entry { id, name: format!("World {id}"), address, poo: 'a', route: Route::TwoWay, gone: None, about: None }
        };
        for id in [3000, 41, 107] {
            let galaxy = rules::galaxy::Galaxy::new();
            let at = place_of(&galaxy, &e(id));
            let across = (at[0] * at[0] + at[1] * at[1]).sqrt();
            assert!(across < RADIUS * 1.2 && at[2].abs() < 10_000.0, "{id}: {at:?}");
            let g = galaxy.place_of_seed(id).expect("placed");
            assert_eq!(at, [g[0], g[2], g[1]], "the rules' own place, up out of the disc as the map's third axis");
        }
    }
}
