//! What is on the bodies of a star system's map, each on its ball where that is drawn big enough, else beside the body's name: one's own marks; the gate, the ships and the sights
//! (`stands.rs`); a place of a ball marked by a key; those of the body picked listed on its card, and the card of the one picked.
use egui::{Pos2, Rect, Ui, pos2, vec2};
use rules::bodies::Role;
use rules::system::PlanetKind;
use sim::places::store::Mark;
use sim::places::{Key, Place, Spot, System, way};

use super::ground::kept_on;
use super::marked::{self, Marked, Own, Places, Placing};
use super::sights;
use super::stands::{self, Bright, Said, Sort, Stood, What};
use super::system::{Sys, Told};
use super::view::{Seen, V, add, cross, dot, scale};
use crate::look::{self, SECOND, UNIT};

/// A ball so many px round its middle, or more, has its marks on it; smaller, their count is beside its name.
const BIG: f32 = 30.0;
/// So many are looked at on a ball at the most, the nearest its middle; so many are listed.
const MOST: usize = 2000;
const LISTED: usize = 60;
/// The key that marks the place under the pointer.
pub const MARKS: &str = "KeyP";

/// Where a way from a ball's middle is on the window, its ball there with so many px round its middle; and how far on the side one sees: over 0 on it, under 0 on the far side.
pub(super) fn on_disc(seen: &Seen, (at, px): (Pos2, f32), way: V) -> (Pos2, f64) {
    let d = seen.turned(way);
    (at + vec2(d[0] as f32, -d[1] as f32) * px, d[2])
}

impl Sys {
    fn key(&self) -> Key {
        Key::Gate(self.seed)
    }
    /// What a body has, beside its name there, where its ball is too small to have it on it: the gate, ships, how many marks. The gate too where its place on its ball is not known yet. The room
    /// the name takes with them.
    pub(super) fn counted(&self, p: &egui::Painter, name: Rect, (i, px): (usize, f32), (t, places, stood): (&Told, &Places, &Stood)) -> Rect {
        let Some(body) = &self.called[i] else { return name };
        let small = px < BIG;
        let gate = i == self.gate() && (small || self.gate_spot(t).is_none()) && stood.shows(Sort::Gate);
        let ships = t.stands.on(self.seed, body).filter(|s| (small || s.at.is_none()) && stood.shows(Sort::Ships));
        let mut at = stands::worn(p, name.right_center() + vec2(6.0, 0.0), gate, ships);
        let many = places.marks.as_ref().filter(|_| small && stood.shows(Sort::Marks)).map_or(0, |m| m.many_on(self.key(), body));
        if many > 0 {
            at = marked::many(p, at, many);
        }
        Rect::from_min_max(name.min, pos2(at.x.max(name.right()), name.bottom()))
    }
    /// Where the gate is on its world's ball, latitude and longitude: as one's own chart has it, or as that world's ground does once the card keeps it.
    fn gate_spot(&self, t: &Told) -> Option<[f64; 2]> {
        let want = self.want(self.gate());
        t.chart.filter(|_| self.own).and_then(|c| c.gate).or_else(|| t.grounds.iter().find(|k| Some(k.want) == want)?.gate)
    }
    /// The gate and the ships whose place on a body's ball is known: what each is, its name, where.
    fn standing<'a>(&'a self, i: usize, t: &'a Told, stood: &Stood) -> Vec<(What, &'a str, [f64; 2])> {
        let gate = self.gate_spot(t).filter(|_| i == self.gate() && stood.shows(Sort::Gate)).map(|at| (What::Gate, "The Stargate", at));
        let body = self.called[i].as_deref().filter(|_| stood.shows(Sort::Ships));
        let ships = body.into_iter().flat_map(|b| t.stands.on(self.seed, b)).filter_map(|s| Some((What::Ship(s.id), &*s.name, s.at?)));
        gate.into_iter().chain(ships).collect()
    }
    /// The body one of them is on, and where on it.
    fn spot_of(&self, what: What, t: &Told) -> Option<(usize, Option<[f64; 2]>)> {
        match what {
            What::Gate => Some((self.gate(), self.gate_spot(t))),
            What::Ship(id) => {
                let s = t.stands.ship(id).filter(|s| s.seed == self.seed)?;
                Some((self.called.iter().position(|c| c.as_deref() == Some(&*s.body))?, s.at))
            }
            What::Sight(k) => Some((t.on.filter(|_| self.own)?, Some(t.stands.sights.get(k)?.at))),
        }
    }
    /// All that is drawn on the balls: the sights, one's own marks over them, the gate and the ships over all, their names kept clear of what is written already.
    pub(super) fn on_balls(&mut self, ui: &Ui, at: (&Seen, &[Option<(Pos2, f64, f32)>], f64), t: &Told, (own, marked): (&mut Own, &mut Marked), (pointer, clear): (Option<Pos2>, Vec<Rect>)) {
        self.sighted(ui, at, t, marked);
        self.marks(ui, at, t, (own, marked), pointer);
        self.brights(ui, at, t, (marked, Said { clear, ..Said::default() }));
    }
    /// The sights on the near side of the ball of the world one is on; one's own marks are drawn over them.
    fn sighted(&mut self, ui: &Ui, (seen, shown, now): (&Seen, &[Option<(Pos2, f64, f32)>], f64), t: &Told, marked: &mut Marked) {
        marked.over = false;
        let Some(i) = t.on.filter(|_| self.own && marked.stood.shows(Sort::Sights)) else { return };
        let Some((at, _, px)) = shown[i].filter(|s| s.2 >= BIG) else { return };
        let on = |(k, s)| {
            let s: &sights::Sight = s;
            let (q, near) = on_disc(seen, (at, px), self.on_map(i, t, s.at, now));
            (near > 0.05).then_some((k, s, q, (near / 0.3).min(1.0) as f32))
        };
        sights::on_map(ui, t.stands.sights.iter().enumerate().filter_map(on).collect(), marked);
    }
    /// The gate and the ships on the balls drawn big enough, over all else: one on the far side at its ball's edge, dimmed, the way it lies, one out of the view at the view's; clicked, its ball
    /// turns to it. The one asked for from a list too.
    fn brights(&mut self, ui: &Ui, (seen, shown, now): (&Seen, &[Option<(Pos2, f64, f32)>], f64), t: &Told, (marked, said): (&mut Marked, Said)) {
        let to = marked.stood.to.take();
        let mut faces = to.and_then(|w| self.spot_of(w, t)).and_then(|(i, at)| Some((i, self.on_map(i, t, at?, now))));
        let mut all: Vec<Bright> = Vec::new();
        let mut ways: Vec<(What, usize, V)> = Vec::new();
        for i in 0..shown.len() {
            let Some((at, _, px)) = shown[i].filter(|s| s.2 >= BIG) else { continue };
            for (what, name, spot) in self.standing(i, t, &marked.stood) {
                let way = self.on_map(i, t, spot, now);
                let (q, near) = on_disc(seen, (at, px), way);
                let d = q - at;
                let lies = if d.length() > 1e-3 * px { d.normalized() } else { vec2(0.0, -1.0) };
                let edge = if near > 0.0 { q } else { at + lies * (px + 3.0) };
                // (Of the body looked at alone, one out of the view is kept at its edge.)
                let (kept, out) = kept_on(edge, seen.r, 34.0);
                if out && self.picked != Some(i) {
                    continue;
                }
                let side = if out { (seen.r.center().x - kept.x).signum() } else if near > 0.0 { 1.0 } else { lies.x.signum() };
                ways.push((what, i, way));
                all.push(Bright { what, name, at: kept, off: if out { Some((edge - kept).normalized()) } else { (near <= 0.0).then_some(lies) }, side });
            }
        }
        if let Some(what) = stands::brights(ui, &all, &said, marked) {
            let away = all.iter().any(|b| b.what == what && b.off.is_some());
            faces = ways.iter().find(|w| away && w.0 == what).map(|w| (w.1, w.2)).or(faces);
            marked.picks((away || marked.stood.picked != Some(what)).then_some(what));
        }
        if let Some((i, way)) = faces {
            if self.picked != Some(i) {
                self.pick(i);
            }
            self.cam.to.facing(way);
        }
    }
    /// What stands on a body on its card, each kind put out or shown by its icon over the list: the gate, the ships, the sights, the nearest first; then one's own marks. One pressed is picked,
    /// its ball turned to it.
    pub(super) fn stands_listed(&self, ui: &mut Ui, i: usize, t: &Told, (own, marked): (&Own, &mut Marked)) {
        let Some(body) = &self.called[i] else { return };
        let here = t.chart.filter(|_| self.own && t.on == Some(i)).and_then(|c| Some((c.here?, c.radius * 1000.0)));
        let sights = if self.own && t.on == Some(i) { t.stands.sights.len() } else { 0 };
        let marks = own.told.marks.as_ref().is_some_and(|m| m.many_on(self.key(), body) > 0);
        let there = [i == self.gate(), t.stands.on(self.seed, body).next().is_some(), sights > 0, marks];
        if there == [false; 4] {
            return;
        }
        look::heading(ui, "What stands there");
        stands::kinds(ui, there, &mut marked.stood);
        let rows = stands::listed(t.stands, t.stands.on(self.seed, body), (there[0].then(|| self.gate_spot(t)), sights), here, &marked.stood);
        if !rows.is_empty() {
            look::list(ui, egui::ScrollArea::vertical().id_salt("what stands on a body").max_height(10.5 * UNIT).auto_shrink([false, true]), |ui| {
                if let Some(what) = stands::shown(ui, &rows, t.stands, |w| [marked.stood.picked, marked.goes.0].contains(&Some(w)), None) {
                    marked.picks(Some(what));
                    marked.stood.to = Some(what);
                }
            });
        }
        if marks && marked.stood.shows(Sort::Marks) {
            self.marks_listed(ui, i, t, (own, marked));
        }
    }
    /// A direction of the map as a way from a body's middle, on the axes a place is told by (`sim::places::way`), its ball turned by `zero`; `on_ball` the other way about.
    fn way_of(&self, i: usize, v: V, (zero, now): (f64, f64)) -> V {
        let x = &self.b.bodies[i];
        let (m, a) = (x.facing(now), x.axis);
        let (e, l) = (cross(a, m), zero.to_radians());
        let (east, ahead) = (dot(v, e), dot(v, m));
        [east * l.cos() + ahead * l.sin(), dot(v, a), ahead * l.cos() - east * l.sin()]
    }
    /// The body under a place of the window and where on its ball, latitude and longitude: one with a ground of its own, drawn big enough.
    fn under(&self, q: Pos2, (seen, shown, now): (&Seen, &[Option<(Pos2, f64, f32)>], f64), t: &Told) -> Option<(usize, [f64; 2])> {
        let over = |i: &usize| shown[*i].is_some_and(|(at, _, px)| (q - at).length() < px);
        let i = (0..shown.len()).filter(over).min_by(|a, b| shown[*a].map(|s| s.1).unwrap_or(0.0).total_cmp(&shown[*b].map(|s| s.1).unwrap_or(0.0)))?;
        let x = &self.b.bodies[i];
        let giant = x.role == Role::Star || x.planet.as_ref().is_some_and(|p| x.role == Role::Planet && matches!(p.kind, PlanetKind::GasGiant | PlanetKind::IceGiant));
        let (at, _, px) = shown[i].filter(|s| s.2 >= BIG && !giant)?;
        let d = (q - at) / px;
        let [right, up, back] = seen.axes();
        let near = f64::from((1.0 - d.length_sq()).max(0.0)).sqrt();
        let v = add(add(scale(right, d.x.into()), scale(up, -f64::from(d.y))), scale(back, near));
        let w = self.way_of(i, v, (self.zero(i, t), now));
        Some((i, [w[1].clamp(-1.0, 1.0).asin().to_degrees(), w[0].atan2(w[2]).to_degrees()]))
    }
    /// The marks on the balls drawn big enough; the place under the pointer marked, its key pressed; the ball turned to the one asked.
    fn marks(&mut self, ui: &Ui, (seen, shown, now): (&Seen, &[Option<(Pos2, f64, f32)>], f64), t: &Told, (own, marked): (&mut Own, &mut Marked), pointer: Option<Pos2>) {
        let Some(marks) = own.told.marks.clone() else { return };
        if let (true, Some(q)) = (t.keys.iter().any(|k| k == MARKS), pointer)
            && let Some((i, [lat, lon])) = self.under(q, (seen, shown, now), t)
        {
            let place = Place { system: System::Gate(self.seed), body: self.called[i].clone(), spot: None };
            own.asks.push(Placing::At(place.on(lat, lon, 0.0), self.name(i, t.world)));
        }
        let to = marked.to.take();
        if !marked.stood.shows(Sort::Marks) {
            return;
        }
        for i in 0..shown.len() {
            let (Some((at, _, px)), Some(body)) = (shown[i], &self.called[i]) else { continue };
            if px < BIG || marks.many_on(self.key(), body) == 0 {
                continue;
            }
            let zero = self.zero(i, t);
            let ahead = |m: &Mark| if let Some(Spot::On { lat, lon, .. }) = m.place.spot { Some(self.on_ball(i, [lat, lon - zero], now)) } else { None };
            let on = |m| {
                let (at, near) = on_disc(seen, (at, px), ahead(m)?);
                (near > 0.03).then_some((m, at))
            };
            let near = marks.nearest(self.key(), body, self.way_of(i, seen.axes()[2], (zero, now)), MOST);
            marked.on_map(ui, near.into_iter().filter_map(on).collect());
            if let Some(d) = to.filter(|_| self.picked == Some(i)).and_then(|id| ahead(marks.get(id)?)) {
                self.cam.to.facing(d);
            }
        }
    }
    /// Those of a body on its card, the nearest one first where one is on it: one pressed is picked, its ball turned to it.
    fn marks_listed(&self, ui: &mut Ui, i: usize, t: &Told, (own, marked): (&Own, &mut Marked)) {
        let (Some(marks), Some(body)) = (&own.told.marks, &self.called[i]) else { return };
        let many = marks.many_on(self.key(), body);
        look::heading(ui, "Your marks");
        let here = t.chart.filter(|_| self.own && t.on == Some(i)).and_then(|c| Some((c.here?, c.radius * 1000.0)));
        let all = marks.nearest(self.key(), body, way(here.map_or([0.0; 2], |h| h.0)), LISTED);
        look::list(ui, egui::ScrollArea::vertical().id_salt("marks of a body").max_height(9.0 * UNIT).auto_shrink([false, true]), |ui| {
            for m in all {
                let far = here.and_then(|(h, r)| marked::far(m, Some(h), r)).map_or_else(String::new, super::metres);
                if marked::row(ui, m, &far, marked.picked == Some(m.id)).clicked() {
                    marked.pick(Some(m.id));
                    marked.to = Some(m.id);
                }
            }
        });
        if many > LISTED {
            ui.label(egui::RichText::new(format!("and {} more", super::system::grouped((many - LISTED) as f64))).font(look::read(0.8)).color(SECOND));
        }
    }
    /// The card of the one picked, a mark or what else stands there, beside the body's.
    pub(super) fn pick_card(&self, ui: &mut Ui, r: Rect, t: &Told, (own, marked): (&mut Own, &mut Marked)) {
        let top = pos2(r.right() - if self.picked.is_some() { 21.5 } else { 1.0 } * UNIT, r.top() + 8.0 * UNIT);
        if let Some((what, (i, at))) = marked.stood.picked.and_then(|w| Some((w, self.spot_of(w, t)?))) {
            let here = t.chart.filter(|_| self.own && t.on == Some(i));
            let far = here.and_then(|c| Some(super::along(c.here?, at?, c.radius * 1000.0)));
            if let Some(about) = stands::about(what, t.stands, (&self.name(i, t.world), stands::body_of(self.seed, self.called[i].as_deref().unwrap_or(""))), at, far) {
                stands::card(ui, top, &about, (own, marked));
            }
            return;
        }
        let Some(marks) = own.told.marks.clone() else { return };
        let on = |m: &Mark| self.own && m.place.system == System::Gate(self.seed) && t.on.is_some_and(|i| self.called[i] == m.place.body);
        // (One of another world is no longer the one picked.)
        let shown = |m: &Mark| m.place.system == System::Gate(self.seed) && self.picked.is_none_or(|i| self.called[i] == m.place.body);
        if marked.picked.and_then(|id| marks.get(id)).is_some_and(|m| !shown(m)) {
            marked.pick(None);
        }
        let far = marked.picked.and_then(|id| marks.get(id)).filter(|m| on(m)).and_then(|m| marked::far(m, t.chart?.here, t.chart?.radius * 1000.0));
        marked.card(ui, top, &marks, (far, own.told.land), own);
    }
}
