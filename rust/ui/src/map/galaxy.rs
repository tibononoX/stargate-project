//! The Galaxy level (today's, docs/webgl-features/01-maps.md): the address book's star systems only, each where its address puts it in the galaxy
//! (`rules::galaxy::Galaxy::place_of`, light years), drawn in 3D over the galaxy's disc and arms. Routes from one's own system to the destination
//! and to the one picked, names placed without overlap, a scale bar; the Systems list with its search and the address book's own filters; a
//! system's card: its address, how far, its route, its star and planets, Set destination, Star system, To the DHD.
use std::sync::Arc;

use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};
use packet::map::{Draw, Meets};
use rules::bodies::Role;
use sim::places::Key;

use super::laid;
use super::marked::{self, Own, Places};
use super::painted::{self, C3, LinePoint, Mark, ORANGE, PICKED, Ribbons, Spot};
use super::view::{self, Camera, Eased, Seen, V};
use crate::book::{self, Route};
use crate::look::{self, AMBER, CYAN, GREEN, SECOND, TEXT, UNIT};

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
    /// The ships, wherever each is.
    pub ships: &'a [super::stands::Ship],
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
    gone: bool,
    at: V,
    /// How far from one's own system, light years.
    far: f64,
    colour: Color32,
    colour3: C3,
    star: String,
    stars: usize,
    planets: usize,
    moons: usize,
}

/// Its place, light years: across the disc, along it, and up out of it, as its address puts it (lib/galaxy/places.ts `addressPlace`): none for an
/// address that is not six glyphs of the dial, each once.
fn place_of(g: &rules::galaxy::Galaxy, e: &book::Entry) -> Option<V> {
    g.place_of(&e.address)
}
fn point_of(g: &rules::galaxy::Galaxy, e: &book::Entry, (here, from): (bool, Option<V>)) -> Option<Point> {
    let at = place_of(g, e)?;
    let (env, system) = super::system_of(e.id, here);
    let b = rules::bodies::system_bodies(&system, &env, e.id);
    let stars: Vec<&rules::bodies::SystemBody> = b.bodies.iter().filter(|x| x.role == Role::Star).collect();
    // (Its suns' own light, as its system's map has them.)
    let c = super::looks::light_of_all(&system.stars);
    Some(Point {
        id: e.id,
        name: e.name.clone(),
        address: e.address.clone(),
        poo: e.poo,
        route: e.route,
        here,
        gone: e.gone.is_some(),
        at,
        far: from.map_or(0.0, |f| view::length(view::sub(at, f))),
        colour: Color32::from_rgb((c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8),
        colour3: c,
        star: stars.first().map_or_else(String::new, |s| laid::kind(s)),
        stars: stars.len(),
        planets: b.bodies.iter().filter(|x| x.role == Role::Planet && x.parent.as_ref().is_none_or(|p| b.by_id(p).is_some_and(|q| q.role == Role::Star))).count(),
        moons: b.bodies.iter().filter(|x| x.role == Role::Moon).count(),
    })
}
/// The search's own test of a system: its name or its glyphs (as the Systems list has it).
fn matched(q: &Point, query: &str) -> bool {
    let k = query.trim().to_lowercase();
    q.name.to_lowercase().contains(&k) || q.address.contains(query.trim())
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// A route to a system picked (GalaxyMap.tsx `PALE`).
const PALE: C3 = [0.72, 0.8, 1.0];

/// What it keeps while the map is open: its view, what was picked, the list and its search.
pub struct Gal {
    cam: Eased,
    /// Where its panels last were: no name is put under them.
    held: Vec<Rect>,
    pub picked: Option<u32>,
    /// One to be shown as it opens.
    asked: Option<u32>,
    hovered: Option<u32>,
    list: bool,
    query: String,
    points: Vec<Point>,
    /// The book's ids the points were made from.
    made: Vec<u32>,
    begun: bool,
    /// The galaxy's stars and the next ones, made once.
    stars: Option<(Arc<Vec<f32>>, Arc<Vec<f32>>)>,
}
impl Default for Gal {
    fn default() -> Gal {
        let whole = Camera { at: [0.0; 3], far: RADIUS * 3.2, yaw: -1.2, pitch: 0.9 };
        Gal { cam: Eased { now: whole, to: whole }, held: Vec::new(), picked: None, asked: None, hovered: None, list: true, query: String::new(), points: Vec::new(), made: Vec::new(), begun: false, stars: None }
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
        if self.made != ids {
            let from = place_of(g, &b.here);
            self.points = std::iter::once((&b.here, true)).chain(b.others.iter().map(|e| (e, false))).filter_map(|(e, h)| point_of(g, e, (h || e.id == here, from))).collect();
            // (The nearest first, one's own before all.)
            self.points.sort_by(|a, b| b.here.cmp(&a.here).then(a.far.total_cmp(&b.far)));
            self.made = ids;
        }
        if !self.begun {
            self.begun = true;
            if let Some(h) = self.points.iter().find(|p| p.here) {
                self.cam.to.at = h.at;
                self.cam.now.at = h.at;
            }
        }
        if let Some(id) = self.asked.take_if(|id| self.points.iter().any(|p| p.id == *id)) {
            self.picked = Some(id);
            self.fly_to(id);
        }
    }

    /// A system shown as it opens, by its gate's seed: picked, the eye on its way there.
    pub fn asks(&mut self, id: u32) {
        self.asked = Some(id);
    }
    /// How far its eye is on its way to.
    pub fn far(&self) -> f64 {
        self.cam.to.far
    }
    pub fn drawn(&mut self, ui: &mut Ui, (whole, r): (Rect, Rect), t: &Told, (shown, changed, own): (&mut book::Shown, &mut bool, &mut Own), out: &mut Vec<Draw>) -> Option<Went> {
        let Some(b) = t.book else {
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "No address book here: no gate to dial.", look::read(1.2), SECOND);
            return None;
        };
        self.made(t.galaxy, b, t.here);
        let mut went = None;
        let typing = ui.ctx().text_edit_focused();
        // (The mouse.)
        let response = ui.interact(whole, egui::Id::NULL.with("galaxy map"), Sense::click_and_drag());
        super::covered(ui, &self.held);
        let by = response.drag_delta();
        if response.dragged_by(egui::PointerButton::Secondary) || (response.dragged_by(egui::PointerButton::Primary) && t.shift) {
            let before = self.cam.to.at;
            self.cam.to.slid(by, whole.height());
            self.cam.now.at = view::add(self.cam.now.at, view::sub(self.cam.to.at, before));
        } else if response.dragged_by(egui::PointerButton::Primary) {
            self.cam.to.turned(by);
            (self.cam.now.yaw, self.cam.now.pitch) = (self.cam.to.yaw, self.cam.to.pitch);
        }
        self.cam.step(t.dt, t.still);
        let seen = Seen::of(&self.cam.now, whole);
        let shown_at: Vec<Option<(Pos2, f64)>> = self.points.iter().map(|p| seen.point(p.at)).collect();
        self.hovered = response.hover_pos().and_then(|q| {
            self.points.iter().zip(&shown_at).filter_map(|(p, s)| s.filter(|(a, _)| (*a - q).length() < 9.0).map(|(a, _)| (p.id, (a - q).length()))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
        });
        let wheel = super::wheel(ui);
        if wheel != 0.0 && response.hovered() && !super::over_cards(ui, &self.held) {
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
        self.paint(&seen, &shown_at, b.lit, (ui.ctx().pixels_per_point(), out));
        let p = ui.painter_at(whole);
        self.named(&p, &seen, &shown_at, b.lit, (own.told, t.ships));
        self.held.clear();
        went = self.tools(ui, r).or(went);
        if self.list {
            went = self.listed(ui, r, b, (shown, changed, own.told)).or(went);
        }
        if let Some(id) = self.picked {
            went = self.card(ui, r, id, b, own).or(went);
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

    /// Drawn as today's (GalaxyMap.tsx, glGalaxy.ts): the galaxy over the space behind, the ways from here, then each system known, farthest first.
    fn paint(&mut self, seen: &Seen, shown_at: &[Option<(Pos2, f64)>], lit: Option<u32>, (scale, out): (f32, &mut Vec<Draw>)) {
        let (cloud, boxed) = self.stars.get_or_insert_with(|| (Arc::new(painted::star_cloud()), Arc::new(painted::box_stars()))).clone();
        let distance = self.cam.now.far;
        out.extend(painted::space(seen, 0, 0.0, None, scale));
        let corner = seen.r.min;
        let near = 1.0 - smooth(1200.0, 40_000.0, distance);
        let main = |q: &Point| q.here || Some(q.id) == self.picked || Some(q.id) == lit;
        // (Each as it shows: its radius; none nearer than the camera sees, faint when the search leaves it out.)
        let found: Option<Vec<u32>> = (!self.query.trim().is_empty()).then(|| self.points.iter().filter(|q| matched(q, &self.query)).map(|q| q.id).collect());
        let spots: Vec<Option<(Spot, f64, f64)>> = self
            .points
            .iter()
            .zip(shown_at)
            .map(|(q, s)| {
                let (at, depth) = (*s)?;
                let r = 2.2 + 1.8 * near + if main(q) { 0.9 } else { 0.0 };
                let show = if depth < distance * 0.02 {
                    0.0
                } else if found.as_ref().is_some_and(|f| !f.contains(&q.id)) && !main(q) {
                    0.3
                } else {
                    1.0
                };
                Some((Spot { x: f64::from(at.x - corner.x), y: f64::from(at.y - corner.y), r }, depth, show))
            })
            .collect();
        let (w, h) = (f64::from(seen.r.width()), f64::from(seen.r.height()));
        let mut marks: Vec<(Mark, f64)> = self
            .points
            .iter()
            .zip(&spots)
            .filter_map(|(q, s)| {
                let (at, depth, show) = (*s)?;
                (show > 0.0 && at.x > -40.0 && at.y > -40.0 && at.x < w + 40.0 && at.y < h + 40.0).then(|| {
                    let shut = q.route == Route::Unreachable || q.gone;
                    let alpha = if show < 1.0 { 0.22 } else if shut { 0.6 } else { 1.0 };
                    (Mark { x: at.x, y: at.y, r: at.r, halo: at.r * 5.0, colour: q.colour3, alpha, hollow: shut }, depth)
                })
            })
            .collect();
        marks.sort_by(|a, b| b.1.total_cmp(&a.1));
        let marks: Vec<Mark> = marks.into_iter().map(|m| m.0).collect();
        let (ways, rings) = self.ways(seen, &spots, lit);
        let layer = painted::Galaxy { seen, target: self.cam.now.at, distance, show: 1.0, scale, cloud: &cloud, boxed: &boxed };
        out.extend(layer.drawn(ways.drawn(seen, Meets::Over, scale, 1.0), &marks));
        out.extend(rings.drawn(seen, Meets::Over, scale, 1.0));
    }

    /// The ways: from here to what is picked, to the destination, an arc over the galaxy as high as it is far; each one's stem down to the
    /// galaxy's plane; the marks of here, the destination, what is picked and pointed at (GalaxyMap.tsx `drawWays`).
    fn ways(&self, seen: &Seen, spots: &[Option<(Spot, f64, f64)>], lit: Option<u32>) -> (Ribbons, Ribbons) {
        let (mut ways, mut marks) = (Ribbons::default(), Ribbons::default());
        let distance = self.cam.now.far;
        let least = distance * 0.02;
        let corner = seen.r.min;
        let point = |p: V, colour: C3, alpha: f64, half: f64| match seen.point(p) {
            Some((at, depth)) => {
                let (x, y) = (f64::from(at.x - corner.x), f64::from(at.y - corner.y));
                LinePoint { x, y, z: -1.0, colour, alpha, half, ok: depth > least && x.abs() < 30_000.0 && y.abs() < 30_000.0 }
            }
            None => LinePoint { x: 0.0, y: 0.0, z: -1.0, colour, alpha, half, ok: false },
        };
        let index = |id: Option<u32>| id.and_then(|id| self.points.iter().position(|q| q.id == id));
        let from = self.points.iter().position(|q| q.here);
        let (hover, chosen, goal) = (index(self.hovered), index(self.picked), index(lit));
        let stem = |ways: &mut Ribbons, s: Option<usize>, colour: C3| {
            let Some(q) = s.map(|i| &self.points[i]) else { return };
            if q.at[2].abs() / distance < 0.004 {
                return;
            }
            ways.line(&[0.0, 0.5, 1.0].map(|t| point([q.at[0], q.at[1], q.at[2] * (1.0 - t)], colour, 0.5 - 0.3 * t, 0.45)), false);
            let foot = distance * 0.006;
            ways.line(&[-1.0, 1.0].map(|k| point([q.at[0] + k * foot, q.at[1], 0.0], colour, 0.45, 0.45)), false);
            ways.line(&[-1.0, 1.0].map(|k| point([q.at[0], q.at[1] + k * foot, 0.0], colour, 0.45, 0.45)), false);
        };
        let way = |ways: &mut Ribbons, to: Option<usize>, colour: C3, alpha: f64, half: f64, glow: f64| {
            let (Some(a), Some(b)) = (from, to) else { return };
            if a == b {
                return;
            }
            let (a, b) = (&self.points[a], &self.points[b]);
            let high = 0.13 * b.far;
            let line: Vec<LinePoint> = (0..65)
                .map(|k| {
                    let t = f64::from(k) / 64.0;
                    let mut p = view::lerp(a.at, b.at, t);
                    p[2] += 4.0 * t * (1.0 - t) * high;
                    point(p, colour, alpha, half)
                })
                .collect();
            if glow > 0.0 {
                ways.line(&line.iter().map(|p| LinePoint { alpha: glow, half: 5.0, ..*p }).collect::<Vec<_>>(), true);
            }
            ways.line(&line, false);
        };
        if chosen != goal {
            let shut = chosen.is_some_and(|i| self.points[i].route == Route::Unreachable || self.points[i].gone);
            way(&mut ways, chosen, PALE, if shut { 0.22 } else { 0.5 }, 0.5, 0.0);
        }
        way(&mut ways, goal, ORANGE, 0.95, 0.8, 0.3);
        let mut stems: Vec<Option<usize>> = Vec::new();
        for s in [from, hover, chosen, goal] {
            if s.is_some() && !stems.contains(&s) {
                stems.push(s);
            }
        }
        for s in stems {
            stem(&mut ways, s, if s == goal || s == from { ORANGE } else { PALE });
        }
        let spot = |s: Option<usize>| s.and_then(|i| spots[i]).filter(|x| x.2 > 0.0).map(|x| x.0);
        if let Some(a) = spot(from) {
            painted::gate_mark(&mut marks, a, false, 1.0);
        }
        if let Some(b) = spot(goal) {
            painted::ring_mark(&mut marks, b, 4.4, ORANGE, 0.95, 0.8);
            painted::ring_mark(&mut marks, b, 7.6, ORANGE, 0.5, 0.5);
        }
        if let Some(c) = spot(chosen).filter(|_| chosen != goal && chosen != from) {
            painted::ring_mark(&mut marks, c, 4.5, PICKED, 0.9, 0.6);
        }
        if let Some(d) = spot(hover).filter(|_| hover != chosen && hover != goal && hover != from) {
            painted::ring_mark(&mut marks, d, 4.5, PICKED, 0.5, 0.6);
        }
        (ways, marks)
    }

    /// Their names, and the scale bar.
    fn named(&self, p: &egui::Painter, seen: &Seen, shown_at: &[Option<(Pos2, f64)>], lit: Option<u32>, (places, ships): (&Places, &[super::stands::Ship])) {
        // (The ships left there: not those that stand where they are parked, by their own gate.)
        let left = |id: u32| ships.iter().filter(move |s| s.moved && s.seed == id);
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
            } else if places.starred(q.id) || left(q.id).next().is_some() {
                4
            } else {
                5
            }
        };
        let mut order: Vec<usize> = (0..self.points.len()).collect();
        order.sort_by_key(|i| rank(&self.points[*i]));
        let mut taken: Vec<Rect> = super::named::written(seen.r).to_vec();
        // (Nor under the panels, as they last were.)
        taken.extend(&self.held);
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
            p.galley(place.min, galley, colour);
            // (The ships left there; how many of one's own marks its bodies have.)
            let mut at = super::stands::worn(p, place.right_center() + vec2(6.0, 0.0), false, left(q.id));
            let marks = places.marks.as_ref().map_or(0, |m| m.many(Key::Gate(q.id)));
            if marks > 0 {
                at = marked::many(p, at, marks);
            }
            taken.push(Rect::from_min_max(place.min, pos2(at.x.max(place.right()), place.bottom())));
        }
        // (A scale bar, light years: a round length some fifth of the view across, at what it looks at.)
        let per_px = self.cam.now.far / seen.f();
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
    fn listed(&mut self, ui: &mut Ui, r: Rect, b: &book::Book, (shown, changed, places): (&mut book::Shown, &mut bool, &Places)) -> Option<Went> {
        let room = Rect::from_min_size(r.min + vec2(UNIT, 7.5 * UNIT), vec2(19.0 * UNIT, (r.height() - 13.0 * UNIT).max(8.0 * UNIT)));
        let behind = ui.painter().add(Shape::Noop);
        let here = self.points.iter().find(|p| p.here).map(|p| p.at);
        let mut picked = None;
        let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(0.8 * UNIT)), |ui| {
            ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.4 * UNIT);
            let search = egui::TextEdit::singleline(&mut self.query).hint_text("Search a system or an address").font(look::read(0.95)).desired_width(f32::INFINITY).char_limit(60);
            let typed = ui.add_sized(vec2(ui.available_width(), 1.8 * UNIT), search);
            let (found_here, others, _) = book::listed(b, (&*shown, places), &self.query);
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
        self.held.push(around);
        ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
        None
    }

    /// A system's card: its name and kind, its star to bookmark it, a close; Set destination, Star system, To the DHD; its figures.
    fn card(&mut self, ui: &mut Ui, r: Rect, id: u32, b: &book::Book, own: &mut Own) -> Option<Went> {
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
                    let starred = own.told.starred(id);
                    let tip = if starred { "Bookmarked: click to remove it from your favourites" } else { "Bookmark this address" };
                    if marked::star(ui, starred).on_hover_text(tip).clicked() {
                        own.star(id, &q.name);
                    }
                });
            });
            let kind = if q.here { "You are here" } else { "A world of the address book" };
            ui.label(egui::RichText::new(kind).font(look::read(0.9)).color(SECOND));
            if !q.here {
                let set = b.lit == Some(id);
                let can = q.route != Route::Unreachable;
                ui.horizontal_wrapped(|ui| {
                    let tip = if can { "Where you go: its address lit on the DHD, the compass on the gate" } else { "Your point of origin is in its address: it cannot be dialled from here" };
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
                if set {
                    super::going::way(ui, own.told);
                }
            } else if look::button(ui, "Star system", true, false).clicked() {
                went = Some(Went::Into(id));
            }
            look::heading(ui, "Address");
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&q.address).font(look::glyphs(1.8)).color(CYAN));
                let (square, _) = ui.allocate_exact_size(vec2(1.55 * UNIT, 1.55 * UNIT), Sense::hover());
                book::sign(ui.painter(), square, q.poo, (&q.address, id), CYAN);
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
        self.held.push(around);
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
            book::Entry { id, name: format!("World {id}"), address, poo: 'a', route: Route::TwoWay, gone: None, about: None, apart: None }
        };
        for id in [3000, 41, 107] {
            let galaxy = rules::galaxy::Galaxy::new();
            let at = place_of(&galaxy, &e(id)).expect("six glyphs of the dial");
            let across = (at[0] * at[0] + at[1] * at[1]).sqrt();
            assert!(across < RADIUS * 1.2 && at[2].abs() < 10_000.0, "{id}: {at:?}");
            // (The rules' own place, its height third, as today's map has it: not swapped.)
            assert_eq!(Some(at), galaxy.place_of_seed(id));
        }
    }
}
