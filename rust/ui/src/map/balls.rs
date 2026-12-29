//! One's own marks on the bodies of a star system's map: each on the near side of its ball where that is drawn big enough, else how many there are beside the body's name; a place
//! of a ball marked by a key; those of the body picked listed on its card, and the card of the one picked.
use egui::{Pos2, Rect, Ui, pos2, vec2};
use rules::bodies::Role;
use rules::system::PlanetKind;
use sim::places::store::Mark;
use sim::places::{Key, Place, Spot, System, way};

use super::marked::{self, Marked, Own, Places, Placing};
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
    /// How many a body has, beside its name there, where its ball is too small to have them on it.
    pub(super) fn counted(&self, p: &egui::Painter, name: Rect, (i, px): (usize, f32), places: &Places) {
        let (Some(marks), Some(body)) = (&places.marks, &self.called[i]) else { return };
        let many = marks.many_on(self.key(), body);
        if many > 0 && px < BIG {
            marked::many(p, name.right_center() + vec2(6.0, 0.0), many);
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
    pub(super) fn marks(&mut self, ui: &Ui, (seen, shown, now): (&Seen, &[Option<(Pos2, f64, f32)>], f64), t: &Told, (own, marked): (&mut Own, &mut Marked), pointer: Option<Pos2>) {
        marked.over = false;
        let Some(marks) = own.told.marks.clone() else { return };
        if let (true, Some(q)) = (t.keys.iter().any(|k| k == MARKS), pointer)
            && let Some((i, [lat, lon])) = self.under(q, (seen, shown, now), t)
        {
            let place = Place { system: System::Gate(self.seed), body: self.called[i].clone(), spot: None };
            own.asks.push(Placing::At(place.on(lat, lon, 0.0), self.name(i, t.world)));
        }
        let to = marked.to.take();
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
    pub(super) fn marks_listed(&self, ui: &mut Ui, i: usize, t: &Told, (own, marked): (&Own, &mut Marked)) {
        let (Some(marks), Some(body)) = (&own.told.marks, &self.called[i]) else { return };
        let many = marks.many_on(self.key(), body);
        if many == 0 {
            return;
        }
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
    /// The card of the mark picked, beside the body's.
    pub(super) fn mark_card(&self, ui: &mut Ui, r: Rect, t: &Told, (own, marked): (&mut Own, &mut Marked)) {
        let Some(marks) = own.told.marks.clone() else { return };
        let on = |m: &Mark| self.own && m.place.system == System::Gate(self.seed) && t.on.is_some_and(|i| self.called[i] == m.place.body);
        let far = marked.picked.and_then(|id| marks.get(id)).filter(|m| on(m)).and_then(|m| marked::far(m, t.chart?.here, t.chart?.radius * 1000.0));
        let beside = if self.picked.is_some() { 21.5 } else { 1.0 };
        marked.card(ui, pos2(r.right() - beside * UNIT, r.top() + 8.0 * UNIT), &marks, (far, own.told.land), own.asks);
    }
}
