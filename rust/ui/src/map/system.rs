//! The Planet and Star system levels: one map drawn in 3D, the star system as `laid` has it, each body lit by its star. The Planet level is the
//! same map framed close on the body picked; the Star system level the whole of it. Its tools over it (Bodies, Whole system, Habitable zone,
//! True scale; Set destination in another world's system), its clock below, a body's card at its right.
use std::sync::Arc;

use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};
use packet::map::Draw;
use rules::bodies::{Role, SystemBodies};
use rules::moons::AU_KM;
use rules::sky::SUN_RADIUS_AU;
use rules::stars::StellarKind;
use sim::places::Key;
use sim::way::{To, What};

use super::clock::{self, Clock};
use super::bodies::{Look, Scene};
use super::laid::{self, Laid};
use super::looks;
use super::marked::{Marked, Own, Places};
use super::stands::Stood;
use super::painted;
use super::view::{self, Eased, Seen, V};
use crate::look::{self, AMBER, CYAN, GREEN, SECOND, TEXT, UNIT};

const LS_KM: f64 = 299_792.458;
pub const LY_KM: f64 = 9.460_730_472_580_8e12;

/// A distance across a system: km up to 5 light-seconds, then light-seconds, then light-years from a tenth of one; no AU.
pub fn distance(km: f64) -> String {
    if km < 5.0 * LS_KM {
        format!("{} km", grouped(km))
    } else if km < 0.1 * LY_KM {
        format!("{} ls", grouped(km / LS_KM))
    } else {
        format!("{:.2} ly", km / LY_KM)
    }
}
/// A whole number with its thousands apart.
pub fn grouped(v: f64) -> String {
    let s = format!("{:.0}", v.abs());
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0.0 { format!("-{out}") } else { out }
}
fn colour32(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
}

/// What the map is asked from here: up to the galaxy, down to the ground, an address lit on the DHD (or cleared).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    Galaxy,
    Ground,
    Pick(u32),
}

/// What the map is told each frame.
pub struct Told<'a> {
    /// The gate's world's name.
    pub world: &'a str,
    /// The scene's moment, ms.
    pub now: f64,
    /// The body whose pull holds the player, in their own system.
    pub on: Option<usize>,
    pub chart: Option<&'a super::Chart>,
    pub keys: &'a [String],
    pub shift: bool,
    pub ctrl: bool,
    pub dt: f64,
    pub still: bool,
    /// The address lit on the DHD.
    pub lit: Option<u32>,
    /// The other worlds' grounds the card keeps.
    pub grounds: &'a [super::Kept],
    /// The ships, and the sights of the world one is on.
    pub stands: &'a super::Stands,
}

/// A system as the map has it, kept while it is shown.
pub struct Sys {
    pub seed: u32,
    /// Its far stars, made once.
    stars: Option<Arc<Vec<f32>>>,
    pub b: Arc<SystemBodies>,
    /// Its star's name, which its bodies' are made from (`rules::names`).
    star: String,
    /// The galaxy's sector it is in.
    sector: String,
    pub up: Vec<Option<usize>>,
    /// The one the player is in.
    pub own: bool,
    /// Each body as a place names it (`sim::places::body_in`).
    pub(super) called: Vec<Option<Box<str>>>,
    pub picked: Option<usize>,
    pub hovered: Option<usize>,
    pub cam: Eased,
    /// Where its panels last were: no name is put under them.
    held: Vec<Rect>,
    /// True scale asked, and how far it has eased to it.
    pub truth: (bool, f64),
    pub zone: bool,
    pub list: bool,
    pub clock: Clock,
    /// Slid aside from the body picked.
    aside: V,
    laid: Laid,
    /// Framed on the gate's world: turned to where one is, once.
    faced: bool,
    /// Each body's look, its marks' colour, the lights of its worlds (looks.rs), made once; the seconds it has been shown (a pulsar's beams).
    looked: Option<Looked>,
    pub(super) seconds: f64,
    /// The worlds whose grounds it asks for this frame, the one shown biggest last.
    pub wanted: Vec<super::Want>,
    /// Each body's ground: when it came (s, as `seconds`); when it was last drawn without it.
    pub(super) came: Vec<Option<f64>>,
    pub(super) without: Vec<f64>,
}
struct Looked {
    looks: Vec<Look>,
    colours: Vec<painted::C3>,
    lights: Vec<(usize, painted::C3)>,
}

impl Sys {
    pub fn new(seed: u32, b: Arc<SystemBodies>, own: bool) -> Sys {
        let up = laid::parents(&b);
        let laid = laid::laid(&b, &up, 0.0, 0.0);
        let mut s = Sys {
            seed,
            stars: None,
            star: rules::names::star_of(seed),
            sector: rules::names::sector_of(seed),
            called: (0..b.bodies.len()).map(|i| sim::places::body_in(&b, i)).collect(),
            b,
            up,
            own,
            picked: None,
            hovered: None,
            cam: Eased::default(),
            held: Vec::new(),
            truth: (false, 0.0),
            zone: false,
            list: false,
            clock: Clock::default(),
            aside: [0.0; 3],
            laid,
            faced: false,
            looked: None,
            seconds: 0.0,
            wanted: Vec::new(),
            came: Vec::new(),
            without: Vec::new(),
        };
        s.whole();
        s.cam.now = s.cam.to;
        s
    }
    pub fn gate(&self) -> usize {
        self.b.bodies.iter().position(|x| x.gate).unwrap_or(0)
    }
    /// Round a star, or round the middle.
    fn of_a_star(&self, i: usize) -> bool {
        self.up[i].is_none_or(|p| self.b.bodies[p].role == Role::Star)
    }
    /// How far out its planets go, on the map.
    fn extent(&self) -> f64 {
        (0..self.b.bodies.len()).filter(|i| self.of_a_star(*i)).map(|i| view::length(self.laid.at[i])).fold(0.05, f64::max)
    }
    /// The whole system.
    pub fn whole(&mut self) {
        (self.picked, self.aside, self.faced) = (None, [0.0; 3], false);
        self.cam.to.at = [0.0; 3];
        self.cam.to.far = self.extent() * 2.3;
        self.cam.to.pitch = self.cam.to.pitch.max(0.35);
    }
    /// A body picked: the camera flies to it.
    pub fn pick(&mut self, i: usize) {
        (self.picked, self.aside, self.faced) = (Some(i), [0.0; 3], false);
        self.cam.to.far = self.laid.size[i] * 7.0;
    }
    /// Up a step: to what it goes round (a planet, not a star), else the whole system. False: there was none to go up from.
    pub fn up_a_step(&mut self) -> bool {
        let Some(i) = self.picked else { return false };
        match self.up[i].filter(|p| self.b.bodies[*p].role != Role::Star) {
            Some(p) => self.pick(p),
            None => self.whole(),
        }
        true
    }
    fn siblings(&self, i: usize) -> Vec<usize> {
        (0..self.b.bodies.len()).filter(|k| self.up[*k] == self.up[i] && self.b.bodies[*k].role == self.b.bodies[i].role).collect()
    }
    fn children(&self, i: usize) -> Vec<usize> {
        let mut kids: Vec<usize> = (0..self.b.bodies.len()).filter(|k| self.up[*k] == Some(i)).collect();
        kids.sort_by_key(|k| self.b.bodies[*k].order);
        kids
    }
    fn moons(&self, i: usize) -> Vec<usize> {
        self.children(i).into_iter().filter(|k| self.b.bodies[*k].role == Role::Moon).collect()
    }
    /// The slowest of its bodies to go round, s.
    fn slowest(&self) -> f64 {
        self.b.bodies.iter().filter_map(|x| x.orbit.as_ref()).map(|o| o.hours * 3600.0 / sim::clock::REAL).filter(|h| h.is_finite()).fold(0.0, f64::max)
    }
    pub fn name(&self, i: usize, world: &str) -> String {
        rules::names::body(&self.b, &self.star, i, world)
    }
    /// The body picked, as the level it makes: framed on one, or the whole system.
    pub fn framed(&self) -> bool {
        self.picked.is_some()
    }
    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    fn keyed(&mut self, t: &Told) {
        let top = clock::top(self.slowest());
        for k in t.keys {
            match k.as_str() {
                "ArrowLeft" | "ArrowRight" => match self.picked {
                    Some(i) => {
                        let s = self.siblings(i);
                        let at = s.iter().position(|k| *k == i).unwrap_or(0) as i32;
                        let to = (at + if k == "ArrowLeft" { -1 } else { 1 }).rem_euclid(s.len() as i32);
                        self.pick(s[to as usize]);
                    }
                    None => self.pick(self.gate()),
                },
                "ArrowUp" => {
                    self.up_a_step();
                }
                "ArrowDown" => match self.picked {
                    Some(i) => {
                        if let Some(m) = self.moons(i).first() {
                            self.pick(*m);
                        }
                    }
                    None => self.pick(self.gate()),
                },
                "Home" => self.whole(),
                "Equal" | "NumpadAdd" => self.cam.to.far /= 1.25,
                "Minus" | "NumpadSubtract" => self.cam.to.far *= 1.25,
                "Space" => self.clock.stop_or_run(t.now),
                "KeyN" => self.clock.back_to_now(),
                "BracketRight" => self.clock.faster(t.now, top),
                "BracketLeft" => self.clock.slower(t.now, top),
                _ => {}
            }
        }
    }

    /// The map drawn in `r`, its tools over it. What is asked of the map.
    pub fn drawn(&mut self, ui: &mut Ui, (whole, r): (Rect, Rect), t: &Told, (own, marked): (&mut Own, &mut Marked), out: &mut Vec<Draw>) -> Option<Went> {
        let mut went = None;
        self.keyed(t);
        let moment = self.clock.step(t.now, t.dt);
        let goal = if self.truth.0 { 1.0 } else { 0.0 };
        self.truth.1 = if t.still { goal } else { self.truth.1 + (goal - self.truth.1).clamp(-t.dt, t.dt) };
        let truth = smooth(self.truth.1);
        self.laid = laid::laid(&self.b, &self.up, moment, truth);
        if let Some(i) = self.picked {
            self.cam.to.at = view::add(self.laid.at[i], self.aside);
            self.cam.to.far = self.cam.to.far.max(self.laid.size[i] * 1.6);
            // (Framed on the gate's world, it turns to face where one is, once.)
            if !self.faced && self.own && Some(i) == t.on {
                if let Some(d) = t.chart.and_then(|c| Some(self.on_map(i, t, c.here.or(c.gate)?, moment))) {
                    self.cam.to.facing(d);
                }
                self.faced = true;
            }
        }
        // (The mouse.)
        let response = ui.interact(whole, egui::Id::NULL.with("system map"), Sense::click_and_drag());
        let by = response.drag_delta();
        if response.dragged_by(egui::PointerButton::Secondary) || (response.dragged_by(egui::PointerButton::Primary) && t.shift) {
            let before = self.cam.to.at;
            self.cam.to.slid(by, whole.height());
            let moved = view::sub(self.cam.to.at, before);
            self.aside = view::add(self.aside, moved);
            self.cam.now.at = view::add(self.cam.now.at, moved);
        } else if response.dragged_by(egui::PointerButton::Primary) {
            self.cam.to.turned(by);
            (self.cam.now.yaw, self.cam.now.pitch) = (self.cam.to.yaw, self.cam.to.pitch);
        }
        let wheel = super::wheel(ui);
        self.cam.step(t.dt, t.still);
        let seen = Seen::of(&self.cam.now, whole);
        let n = self.b.bodies.len();
        let shown: Vec<Option<(Pos2, f64, f32)>> = (0..n)
            .map(|i| {
                let (p, ahead) = seen.point(self.laid.at[i])?;
                let least = if self.b.bodies[i].role == Role::Star { 3.0 } else { 2.0 };
                Some((p, ahead, seen.size(self.laid.size[i], ahead).max(least)))
            })
            .collect();
        let pointer = response.hover_pos();
        self.hovered = pointer.and_then(|q| {
            (0..n)
                .filter_map(|i| shown[i].filter(|(p, _, px)| (*p - q).length() <= px.max(7.0)).map(|(_, a, _)| (i, a)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        });
        if wheel != 0.0 && (response.hovered() || marked.over) {
            let notches = f64::from(wheel) * if t.ctrl { 3.0 } else { 1.0 };
            self.cam.to.far /= 1.25f64.powf(notches);
            if wheel > 0.0
                && self.picked.is_none()
                && let Some(h) = self.hovered
            {
                self.pick(h);
            }
            match self.picked {
                Some(i) if wheel < 0.0 && self.cam.to.far > self.laid.size[i] * 80.0 => {
                    let far = self.cam.to.far;
                    self.up_a_step();
                    self.cam.to.far = self.cam.to.far.max(far);
                }
                None if wheel < 0.0 && self.cam.to.far > self.extent() * 9.0 => went = Some(Went::Galaxy),
                _ => {}
            }
        }
        if response.clicked() {
            match self.hovered {
                Some(h) => self.pick(h),
                None if self.picked.is_some() => self.whole(),
                None => {}
            }
        }
        if response.hovered() && self.hovered.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        // (Space behind, its band of far light and its far stars, as the system's own sky: glMap.ts `backdrop`.)
        let stars = self.stars.get_or_insert_with(|| Arc::new(painted::far_stars(self.seed, painted::band_of(self.seed)))).clone();
        out.extend(painted::space(&seen, self.seed, 1.0, Some(&stars), ui.ctx().pixels_per_point()));
        self.bodies(&seen, &shown, (moment, t, ui.ctx().pixels_per_point()), out);
        let p = ui.painter_at(whole);
        self.bound(&p, &shown, t, own.told);
        let clear = self.names(&p, &seen, &shown, (t, own.told, &marked.stood));
        self.on_balls(ui, (&seen, &shown, moment), t, (&mut *own, &mut *marked), (response.hover_pos(), clear));
        went = self.you(ui, &p, &seen, &shown, moment, t).or(went);
        self.held.clear();
        went = self.tools(ui, r, t).or(went);
        if self.list {
            self.listed(ui, r, t);
        }
        if let Some(i) = self.picked {
            self.card(ui, r, i, t, (&mut *own, &mut *marked));
        }
        self.pick_card(ui, r, t, (own, marked));
        self.clocked(ui, r, t);
        went
    }

    /// The way from the world one is on to the one gone to now, in this system: a faint arc.
    fn bound(&self, p: &egui::Painter, shown: &[Option<(Pos2, f64, f32)>], t: &Told, told: &Places) {
        let (Some(a), Some(to)) = (t.on.filter(|_| self.own), told.to()) else { return };
        let there = if to.place.system.key() == Key::Gate(self.seed) { to.place.body.as_deref() } else { told.by_gate().then_some("") };
        let b = there.and_then(|body| self.called.iter().position(|c| c.as_deref() == Some(body)));
        if let (Some((a, ..)), Some((b, ..))) = (shown[a], b.filter(|b| *b != a).and_then(|b| shown[b])) {
            super::going::arc(p, a, b);
        }
    }

    /// A place of its map on a body's ball: its longitude from the meridian the ball is turned by, its gate's on a gate's world (today's onBall, on heavens.ts gateBasis).
    pub(super) fn on_map(&self, i: usize, t: &Told, [lat, lon]: [f64; 2], now: f64) -> V {
        self.on_ball(i, [lat, lon - self.zero(i, t)], now)
    }
    /// A point of a body's ball at latitude and longitude (degrees), from its middle, unit: its pole and its zero meridian as the rules turn them.
    pub(super) fn on_ball(&self, i: usize, [lat, lon]: [f64; 2], now: f64) -> V {
        let x = &self.b.bodies[i];
        let (m, a) = (x.facing(now), x.axis);
        let e = view::cross(a, m);
        let (la, lo) = (lat.to_radians(), lon.to_radians());
        view::add(view::scale(view::add(view::scale(m, lo.cos()), view::scale(e, lo.sin())), la.cos()), view::scale(a, la.sin()))
    }

    /// The bodies and their lines as today's map draws them (`bodies.rs`): each body by today's program, the orbits, the habitable zone, the
    /// marks.
    fn bodies(&mut self, seen: &Seen, shown: &[Option<(Pos2, f64, f32)>], (now, t, scale): (f64, &Told, f32), out: &mut Vec<Draw>) {
        self.seconds += t.dt;
        let grounds = self.grounds(shown, t);
        let (b, gate) = (self.b.clone(), self.gate());
        let looked = self.looked.get_or_insert_with(|| Looked {
            looks: b.bodies.iter().map(|x| x.star.as_ref().map_or_else(|| looks::world_look(&b, x, t.now).map_or(Look::Bare, Look::World), |s| Look::Star(looks::star_look(s, rules::oval::oval_of(&b.system, s, b.seed), b.seed, t.now)))).collect(),
            colours: b.bodies.iter().map(|x| looks::mark_colour(&b, x)).collect(),
            lights: looks::lights(&b),
        });
        // (A moon fades into its planet as they come together on the screen; one whose planet is behind the eye does not.)
        let show: Vec<f64> = (0..b.bodies.len())
            .map(|i| match self.up[i].filter(|_| b.bodies[i].role != Role::Star) {
                Some(p) => shown[p].map_or(1.0, |(_, ahead, _)| ((f64::from(seen.size(view::length(view::sub(self.laid.at[i], self.laid.at[p])), ahead)) - 8.0) / 8.0).clamp(0.0, 1.0)),
                None => 1.0,
            })
            .collect();
        let truth = smooth(self.truth.1);
        // (Where water could be liquid round its star: from the square root of its light over 1.1 to over 0.53, AU.)
        let zone = b.bodies.iter().find_map(|x| x.star.as_ref()).filter(|_| self.zone).map(|s| {
            let mid = b.bodies.iter().position(|x| x.role == Role::Star).map_or([0.0; 3], |i| self.laid.at[i]);
            let read = |d: f64| d.sqrt() + (d - d.sqrt()) * truth;
            (mid, [read((s.luminosity / 1.1).sqrt()), read((s.luminosity / 0.53).sqrt())])
        });
        let scene = Scene {
            b: &b,
            up: &self.up,
            laid: &self.laid,
            truth,
            now,
            seen,
            shown,
            show: &show,
            looks: &looked.looks,
            colours: &looked.colours,
            lights: &looked.lights,
            gate,
            picked: self.picked,
            hovered: self.hovered,
            zone,
            far: self.cam.now.far,
            target: self.cam.now.at,
            seconds: self.seconds,
            grounds: &grounds,
            scale,
        };
        out.extend(scene.drawn());
    }

    fn names(&self, p: &egui::Painter, seen: &Seen, shown: &[Option<(Pos2, f64, f32)>], (t, places, stood): (&Told, &Places, &Stood)) -> Vec<Rect> {
        let g = self.gate();
        // (Their names, never over one another: the one picked, the one pointed at, the gate's world, those a ship is on, the stars; then, on a map big enough, the
        // planets, and the moons of a body drawn big or picked.)
        let mut names: Vec<usize> = [self.picked, self.hovered, Some(g)].into_iter().flatten().collect();
        names.extend((0..self.b.bodies.len()).filter(|i| self.called[*i].as_deref().is_some_and(|b| t.stands.on(self.seed, b).next().is_some())));
        let big = seen.r.width() > 700.0;
        for i in 0..self.b.bodies.len() {
            let x = &self.b.bodies[i];
            let planet = big && self.of_a_star(i) && x.role != Role::Star;
            let moon = self.up[i].is_some_and(|q| self.b.bodies[q].role != Role::Star && (self.picked == Some(q) || shown[q].is_some_and(|s| s.2 > 24.0)));
            if planet || moon || x.role == Role::Star {
                names.push(i);
            }
        }
        // (Not under the tools, nor the panels as they last were.)
        let mut taken: Vec<Rect> = vec![Rect::from_min_size(seen.r.min, vec2(seen.r.width() * 0.55, 7.5 * UNIT))];
        taken.extend(&self.held);
        let mut named = vec![false; self.b.bodies.len()];
        for i in names {
            if core::mem::replace(&mut named[i], true) {
                continue;
            }
            let Some((at, _, px)) = shown[i] else { continue };
            let x = &self.b.bodies[i];
            let colour = if self.picked == Some(i) {
                CYAN
            } else if x.gate {
                GREEN
            } else if self.hovered == Some(i) {
                TEXT
            } else {
                SECOND
            };
            let galley = p.layout_no_wrap(self.name(i, t.world), look::read(if x.gate { 0.95 } else { 0.85 }), colour);
            let place = Rect::from_min_size(at + vec2(px + 5.0, -galley.size().y * 0.5), galley.size());
            if taken.iter().any(|t| t.expand(2.0).intersects(place)) || !seen.r.intersects(place) {
                continue;
            }
            p.galley(place.min, galley, colour);
            taken.push(self.counted(p, place, (i, px), (t, places, stood)));
        }
        taken
    }

    /// The player's dot where they are, on their world's ball when it is drawn big enough, else by it; kept in at the view's edge with an arrow
    /// the way it lies. A click on it: down to the ground.
    fn you(&self, ui: &Ui, p: &egui::Painter, seen: &Seen, shown: &[Option<(Pos2, f64, f32)>], now: f64, t: &Told) -> Option<Went> {
        let i = t.on.filter(|_| self.own)?;
        let r = seen.r;
        let mut at = match (shown[i], t.chart.and_then(|c| c.here)) {
            (Some((at, _, px)), Some(ll)) if px >= 7.0 => {
                let d = seen.turned(self.on_map(i, t, ll, now));
                if d[2] <= 0.0 {
                    return None;
                }
                at + vec2(d[0] as f32, -d[1] as f32) * px
            }
            (Some((at, _, px)), _) => at + vec2(0.0, -px - 6.0),
            (None, _) => {
                let d = seen.turned(view::sub(self.laid.at[i], seen.eye()));
                r.center() + vec2(d[0] as f32, -d[1] as f32).normalized() * r.width()
            }
        };
        let inner = r.shrink(16.0);
        if !inner.contains(at) {
            let from = r.center();
            let d = at - from;
            let k = (inner.width() * 0.5 / d.x.abs().max(1e-3)).min(inner.height() * 0.5 / d.y.abs().max(1e-3));
            at = from + d * k.min(1.0);
            let dir = d.normalized();
            p.add(Shape::convex_polygon(vec![at + dir * 10.0, at + dir.rot90() * 4.0, at - dir.rot90() * 4.0], AMBER, Stroke::NONE));
        }
        p.circle_filled(at, 4.5, Color32::WHITE);
        p.circle_filled(at, 3.4, AMBER);
        let name = self.name(i, t.world);
        let hit = ui.interact(Rect::from_center_size(at, vec2(14.0, 14.0)), egui::Id::NULL.with("map you"), Sense::click()).on_hover_text(format!("You: in the pull of {name}"));
        hit.clicked().then_some(Went::Ground)
    }

    /// The tools over the map, and the line naming the body whose pull holds the player.
    fn tools(&mut self, ui: &mut Ui, r: Rect, t: &Told) -> Option<Went> {
        let mut went = None;
        ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(r.min + vec2(UNIT, 4.5 * UNIT), vec2(r.width() * 0.6, 5.0 * UNIT))), |ui| {
            ui.horizontal(|ui| {
                if look::button(ui, "Bodies", true, self.list).clicked() {
                    self.list = !self.list;
                }
                if self.picked.is_some() && look::button(ui, "Whole system", true, false).clicked() {
                    self.whole();
                }
                if look::button(ui, "Habitable zone", true, self.zone).on_hover_text("Where water could be liquid, round its star").clicked() {
                    self.zone = !self.zone;
                }
                let tip = "Distances and sizes as they really are; a body never smaller than a dot";
                if look::button(ui, "True scale", true, self.truth.0).on_hover_text(tip).clicked() {
                    self.truth.0 = !self.truth.0;
                }
                if !self.own {
                    let set = t.lit == Some(self.seed);
                    if look::button(ui, if set { "Destination set" } else { "Set destination" }, true, set).clicked() {
                        went = Some(Went::Pick(self.seed));
                    }
                }
            });
            if let Some(i) = t.on.filter(|_| self.own) {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("In the pull of {}", self.name(i, t.world))).font(look::read(0.9)).color(SECOND));
                    look::help(ui, "The body whose pull holds you: the one you stand on or fly round. The orange dot is you; a click on it takes you down to the ground. The gate and your ships are the bright icons, dimmed at the edge of a world while they are on its far side: a click turns it to them. The small ones are its sights; each kind is put out or shown by its icon on the world's card. P marks the place under the pointer as your own.");
                });
            }
        });
        went
    }

    /// Every body, nested under what it goes round: the stars, the planets from the star out; the moons of the one picked and of the gate's world.
    fn listed(&mut self, ui: &mut Ui, r: Rect, t: &Told) {
        let room = Rect::from_min_size(r.min + vec2(UNIT, 9.0 * UNIT), vec2(17.0 * UNIT, (r.height() - 15.0 * UNIT).max(8.0 * UNIT)));
        let behind = ui.painter().add(Shape::Noop);
        let mut rows: Vec<(usize, usize)> = Vec::new();
        let mut stack: Vec<(usize, usize)> = (0..self.b.bodies.len()).filter(|i| self.up[*i].is_none()).rev().map(|i| (i, 0)).collect();
        while let Some((i, depth)) = stack.pop() {
            rows.push((i, depth));
            let x = &self.b.bodies[i];
            let open = x.role == Role::Star || x.gate || self.picked == Some(i) || self.picked.is_some_and(|k| self.up[k] == Some(i));
            if open {
                stack.extend(self.children(i).into_iter().rev().map(|k| (k, depth + 1)));
            }
        }
        let mut picked = None;
        let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(0.8 * UNIT)), |ui| {
            egui::ScrollArea::vertical().max_height(room.height() - 1.6 * UNIT).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.2 * UNIT;
                for (i, depth) in rows {
                    let x = &self.b.bodies[i];
                    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 1.7 * UNIT), Sense::click());
                    let p = ui.painter();
                    if response.hovered() || self.picked == Some(i) {
                        p.rect_filled(row, 0.0, if self.picked == Some(i) { look::CHOSEN } else { look::DEEP });
                    }
                    let left = row.left() + (0.6 + depth as f32 * 0.9) * UNIT;
                    p.circle_filled(pos2(left, row.center().y), 0.28 * UNIT, colour32(laid::colour(x)));
                    let name = p.text(pos2(left + 0.6 * UNIT, row.center().y), Align2::LEFT_CENTER, self.name(i, t.world), look::read(0.85), if x.gate { GREEN } else { TEXT });
                    let tag = match (x.gate, self.own) {
                        (true, true) => "here".to_string(),
                        (true, false) => "the gate".to_string(),
                        _ => laid::kind(x),
                    };
                    p.text(pos2(name.right() + 0.5 * UNIT, row.center().y), Align2::LEFT_CENTER, tag, look::read(0.7), SECOND);
                    if response.clicked() {
                        picked = Some(i);
                    }
                }
            });
        });
        if let Some(i) = picked {
            self.pick(i);
        }
        let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + 0.8 * UNIT));
        self.held.push(around);
        ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
    }

    /// Its figures, as they apply.
    fn figures(&self, i: usize, t: &Told) -> Vec<(String, String)> {
        let x = &self.b.bodies[i];
        let real = &self.laid.real;
        let km = |a: usize, b: usize| view::length(view::sub(real[a], real[b])) * AU_KM;
        let mut rows: Vec<(String, String)> = Vec::new();
        let mut row = |a: &str, b: String| rows.push((a.to_string(), b));
        if let Some(s) = &x.star {
            row("Class", laid::kind(x));
            row("Sector", self.sector.clone());
            // (A black hole has no surface: its disc's, where it has one.)
            match (s.kind, s.disc) {
                (StellarKind::BlackHole, Some(true)) => row("Its disc", format!("{} K", grouped(s.temperature))),
                (StellarKind::BlackHole, _) => {}
                _ => row("Its surface", format!("{} K", grouped(s.temperature))),
            }
            // (The dead ones are towns beside it.)
            row("Size", if s.radius < 0.001 { format!("{:.0} km across", 2.0 * s.radius * SUN_RADIUS_AU * AU_KM) } else { format!("{:.2} times the Sun's", s.radius) });
            row("Mass", format!("{:.2} times the Sun's", s.mass));
            row("Light", format!("{:.3} times the Sun's", s.luminosity));
            row("Age", format!("{:.1} billion years", s.age));
            if let Some(spin) = s.spin {
                row("Turns in", if spin < 120.0 { format!("{spin:.2} s") } else { format!("{:.1} days", spin / 86_400.0) });
            }
            return rows;
        }
        if let Some(p) = self.up[i] {
            let from = if self.b.bodies[p].role == Role::Star { "From its star".to_string() } else { format!("From {}", self.name(p, t.world)) };
            row(&from, distance(km(i, p)));
        }
        if let Some(o) = &x.orbit {
            let round = if o.days < 730.0 { format!("{:.1} days", o.days) } else { format!("{:.1} years", o.days / 365.25) };
            row(if self.of_a_star(i) { "Its year" } else { "Goes round in" }, round);
        }
        // (The gate's world's day is its own.)
        if x.gate {
            row("Its day", format!("{:.1} h", sim::clock::day_hours(self.b.env.day.minutes)));
        } else if let Some(w) = x.world() {
            row("Its day", w.day.map_or_else(|| "One face always to what it goes round".into(), |h| format!("{h:.1} h")));
        }
        row("Size", format!("{} km across", grouped(2.0 * laid::radius_km(x))));
        if let Some(w) = x.world() {
            row("Mass", format!("{:.3} times the Earth's", w.mass));
            row("Gravity", format!("{:.*} g", laid::decimals(w.gravity), w.gravity));
            let giant = x.planet.as_ref().is_some_and(|p| p.kind.giant());
            row(if giant { "At its cloud tops" } else { "Warmth" }, format!("{:.0} °C", w.temperature));
            row("Air", format!("{:?}", w.air).to_lowercase());
            if w.rings.is_some() {
                row("Rings", "Yes".into());
            }
            match &w.people {
                Some(why) if why.is_empty() => row("People", "Could live there".into()),
                Some(why) => row("People", format!("Not without help ({})", why.len())),
                None => {}
            }
        }
        let moons = self.moons(i).len() + x.small as usize;
        if moons > 0 {
            row("Moons", moons.to_string());
        }
        if !x.gate {
            row("From the gate", format!("{} now", distance(km(i, self.gate()))));
        }
        rows
    }

    /// A body's card, at the map's right: its name and kind, a way back, its figures, its moons.
    fn card(&mut self, ui: &mut Ui, r: Rect, i: usize, t: &Told, (own, marked): (&mut Own, &mut Marked)) {
        let x = &self.b.bodies[i];
        let room = Rect::from_min_size(pos2(r.right() - 21.0 * UNIT, r.top() + 8.0 * UNIT), vec2(20.0 * UNIT, r.height() - 15.0 * UNIT));
        let behind = ui.painter().add(Shape::Noop);
        let mut to: Option<Option<usize>> = None;
        let rows = self.figures(i, t);
        let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(UNIT)), |ui| {
            ui.spacing_mut().item_spacing.y = 0.3 * UNIT;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(self.name(i, t.world)).font(look::titled(1.1)).color(look::HEADING));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let back = self.up[i].filter(|p| self.b.bodies[*p].role != Role::Star);
                    let word = back.map_or_else(|| "×".to_string(), |_| "‹".to_string());
                    let tip = back.map_or_else(|| "Back to the whole system".into(), |p| format!("Back to {}", self.name(p, t.world)));
                    if look::button(ui, &word, true, false).on_hover_text(tip).clicked() {
                        to = Some(back);
                    }
                });
            });
            let kind = laid::kind(x);
            let kind = format!("{} {kind}", if kind.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'F', 'M', 'O']) { "An" } else { "A" });
            let said = match (x.gate, self.own && t.on == Some(i)) {
                (_, true) => format!("You are here. {kind}."),
                (true, _) => format!("The gate is here. {kind}."),
                _ => format!("{kind}."),
            };
            ui.label(egui::RichText::new(said).font(look::read(0.9)).color(SECOND));
            for (name, v) in rows {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(name).font(look::read(0.85)).color(SECOND));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(egui::RichText::new(v).font(look::read(0.85)).color(TEXT)));
                });
            }
            let moons = self.moons(i);
            if !moons.is_empty() {
                look::heading(ui, "Its moons");
                ui.horizontal_wrapped(|ui| {
                    for m in moons {
                        if look::button(ui, &self.name(m, t.world), true, false).clicked() {
                            to = Some(Some(m));
                        }
                    }
                });
            }
            // (A star is nowhere to stand; the body one is on, one is there.)
            let here = self.own && t.on == Some(i);
            if let Some(body) = self.called[i].as_deref().filter(|_| x.role != Role::Star && !here) {
                super::going::on_card(ui, own, To::new(super::stands::body_of(self.seed, body), What::Spot, &self.name(i, t.world)));
            }
            self.stands_listed(ui, i, t, (&*own, marked));
        });
        let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + UNIT));
        self.held.push(around);
        ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
        match to {
            Some(Some(k)) => self.pick(k),
            Some(None) => self.whole(),
            None => {}
        }
    }

    /// The map's clock, under it.
    fn clocked(&mut self, ui: &mut Ui, r: Rect, t: &Told) {
        let top = clock::top(self.slowest());
        let room = Rect::from_center_size(pos2(r.center().x, r.bottom() - 2.6 * UNIT), vec2(34.0 * UNIT, 3.2 * UNIT));
        let behind = ui.painter().add(Shape::Noop);
        ui.scope_builder(UiBuilder::new().max_rect(room.shrink2(vec2(UNIT, 0.6 * UNIT))), |ui| {
            ui.horizontal_centered(|ui| {
                let (when, pace) = self.clock.said(t.now);
                if look::button(ui, "‹‹", true, false).on_hover_text("Slower, then backwards ([)").clicked() {
                    self.clock.slower(t.now, top);
                }
                let stopped = self.clock.stopped && !self.clock.follow;
                if look::button(ui, if stopped { "Run" } else { "Stop" }, true, stopped).on_hover_text("Space").clicked() {
                    self.clock.stop_or_run(t.now);
                }
                if look::button(ui, "››", true, false).on_hover_text("Faster (])").clicked() {
                    self.clock.faster(t.now, top);
                }
                if look::button(ui, "Now", true, self.clock.follow).on_hover_text("N").clicked() {
                    self.clock.back_to_now();
                }
                ui.label(egui::RichText::new(when).font(look::read(0.9)).color(TEXT));
                ui.label(egui::RichText::new(pace).font(look::read(0.85)).color(SECOND));
            });
        });
        ui.painter().set(behind, Shape::Vec(look::framed(room, 1.0, look::glassed(ui))));
    }
}

fn smooth(k: f64) -> f64 {
    k * k * (3.0 - 2.0 * k)
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Earth seen from elsewhere is the real one, in the Solar System, its ball drawn from its own land's picture by today's meridian (glMap.ts
    /// `u_mapped`); the other worlds of its system by their looks; another seed's Earth (one's own world) its seed's.
    #[test]
    fn earth_from_elsewhere_shows_its_own_land() {
        assert_eq!(super::super::system_of(super::super::EARTH, false).1.id, rules::solar::SOLAR_ID);
        assert!(super::super::system_of(super::super::EARTH, true).1.id != rules::solar::SOLAR_ID);
        let map = super::super::framed(super::super::EARTH, false, [1280.0, 720.0], 1.765e12);
        let mapped: Vec<f32> = map
            .draws
            .iter()
            .filter_map(|d| match d {
                Draw::Quad { program: packet::map::Program::World, told, .. } => told.iter().find(|(n, _)| *n == "u_mapped").and_then(|(_, v)| match v {
                    packet::map::Value::F(f) => f.first().copied(),
                    packet::map::Value::I(_) => None,
                }),
                _ => None,
            })
            .collect();
        // (Each world is drawn twice, solid then its air; Earth's by its picture, the Moon's by its look.)
        let earth = |m: &f32| (m - (-104.85 / 360.0) as f32).abs() < 1e-6;
        assert!(mapped.iter().any(earth) && mapped.iter().all(|m| earth(m) || *m == -10.0), "Earth alone by its picture: {mapped:?}");
        assert!(mapped.iter().any(|m| *m == -10.0), "the Moon by its look: {mapped:?}");
    }

    #[test]
    fn distances_go_from_km_to_light_seconds_to_light_years() {
        assert_eq!(distance(384_400.0), "384,400 km");
        assert_eq!(distance(195.0 * LS_KM), "195 ls");
        assert_eq!(distance(4.24 * LY_KM), "4.24 ly");
    }
}
