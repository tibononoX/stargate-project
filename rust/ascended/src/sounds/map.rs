//! What the audio tuner draws: the place from above, one's ear in its middle looking up the picture, so what is heard at the left is at the left; each sound
//! at its place, those past the edge at the rim, the wide ones as arcs round it on the sides they come from; at the left each layer's level.
use base::glam::Vec3;
use egui::{Align2, Color32, Key, Mesh, PointerButton, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use sound::beds::{Land, Patch, Water};
use sound::hides::Thing;
use sound::layers::{Layer, Place, Told, Voice};
use ui::look;

use super::Sounds;
use super::look::{Figures, LAYERS, LINGERS, Look, Mark};
use super::places::{BROOK, EDGE, HALF, PACE, SEASONS, Small, TIMES, hour_of, names};
use super::stands;
use crate::families::rows::words;

/// The land drawn, so many rings out and ways round.
const RINGS: usize = 24;
const WAYS: usize = 96;
/// How far it may reach, m.
pub const REACH: [f64; 2] = [20.0, 4000.0];
/// Degrees the head turns for a pixel of the mouse.
pub const TURN: f64 = -0.3;
/// Half how wide a side of a wide sound is drawn, radians.
const SIDE: f32 = 0.72;
/// A side of less of a wide sound than this is not drawn.
const LEAST: f32 = 0.03;
/// Narrower than this, units, its levels lie under the map, not at its left (docked by the View).
pub const NARROW: f32 = 46.0;
/// A layer's level and one of the ear's figures: how high each is drawn, how wide at the least, units.
const LEVEL: f32 = 2.3;
const FIGURE: f32 = 1.35;
const COLUMN: f32 = 11.0;
/// So much of a wide sound comes from one way, for it to be said to.
pub const LEANS: f32 = 0.35;

/// The land under it, asked again once it is another's: the tuner's own, or the world's by where its ear is, m; how far it reaches.
#[derive(Default)]
pub struct Ground {
    of: Option<(Result<Small, (u32, [i64; 3])>, f64)>,
    colours: Vec<Color32>,
    /// What is drawn over the map and holds no name: the keys hinted, the seed.
    pub taken: Vec<Rect>,
}

/// Whose it is, three colours that stay apart for every eye: the wind's and the water's, the living things', one's own and the machines'.
pub fn colour(l: Layer) -> Color32 {
    match l {
        Layer::Wind | Layer::Leaves | Layer::Water | Layer::Weather => Color32::from_rgb(0x33, 0x8c, 0xed),
        Layer::Birds | Layer::Insects | Layer::Frogs | Layer::Beasts | Layer::Strange => Color32::from_rgb(0x00, 0xa8, 0x88),
        Layer::Steps | Layer::Gate | Layer::Jumper | Layer::Screens => Color32::from_rgb(0xe7, 0x66, 0x24),
    }
}
/// A row's name, as it is said.
pub fn said(name: &str) -> String {
    let mut all = name.chars();
    all.next().map_or(String::new(), |c| c.to_uppercase().chain(all).collect())
}
/// A sound's name: what calls, or its row's.
pub fn name(t: &Told) -> String {
    match t.voice {
        Voice::None => match t.row.name {
            "bank" => "Running water".into(),
            "wash" => "A wave".into(),
            row => said(row),
        },
        Voice::Song(k) => words(&format!("{k:?}")),
        Voice::Chorus(k) => words(&format!("{k:?}")),
        Voice::Blown(t) => said(t.name()),
        other => words(&format!("{other:?}")),
    }
}
/// How far, as it is said.
pub fn far(m: f32) -> String {
    if m < 10.0 {
        format!("{m:.1} m")
    } else if m < 1000.0 {
        format!("{m:.0} m")
    } else {
        format!("{:.1} km", m / 1000.0)
    }
}
/// A way from the ear (east, up, north) as the head has it, which looks `turned` degrees from north by east: to its right, up, ahead.
pub fn in_head(v: Vec3, turned: f64) -> Vec3 {
    let (sin, cos) = (turned.to_radians().sin() as f32, turned.to_radians().cos() as f32);
    Vec3::new(v.x * cos - v.z * sin, v.y, v.x * sin + v.z * cos)
}
/// Which side of the head a way is on, in words.
pub fn side(v: Vec3) -> &'static str {
    const SIDES: [&str; 8] = ["ahead", "ahead to the right", "at the right", "behind to the right", "behind", "behind to the left", "at the left", "ahead to the left"];
    if v.y.abs() > 2.5 * v.x.hypot(v.z) {
        return if v.y > 0.0 { "above" } else { "below" };
    }
    SIDES[(v.x.atan2(v.z).to_degrees() / 45.0).round().rem_euclid(8.0) as usize % 8]
}
/// Which way most of a wide sound comes from, the longer the more of it does: from every side alike, none.
pub fn lean(sides: &[(Vec3, f32)]) -> Vec3 {
    sides.iter().map(|s| s.0 * s.1).sum()
}
/// An hour, 6.2 as "06:12".
pub fn hour(h: f64) -> String {
    let m = (h * 60.0).round() as i64;
    format!("{:02}:{:02}", m.div_euclid(60).rem_euclid(24), m.rem_euclid(60))
}
/// What is heard, in a line: the cover, the hour, the wind; `lives`: the world itself, as one flies it.
pub fn title(l: &Look, f: &Figures, lives: bool) -> [String; 2] {
    let opened = if lives { "The world, where one is" } else { "The world opened, where its eye is" };
    let mut place = l.cover.map_or(opened.into(), |k| names().swap_remove(k));
    place.extend(l.beyond.filter(|_| l.cover.is_some()).map(|k| format!(" and {}", names().swap_remove(k).to_lowercase())));
    let (sun, wind) = (f.sun, f.wind);
    let when = if l.cover.is_some() { format!("{}, ", hour(l.hour)) } else { String::new() };
    let sun = format!("the sun {:.0}° {}, {}", sun.0.abs(), if sun.0 < 0.0 { "under the horizon" } else { "up" }, if sun.1 { "rising" } else { "going down" });
    [place, format!("{when}{sun}; wind {wind:.1} m/s at the ear")]
}

/// Where the map is and how much of the land it shows: from ways of the head to places of the window.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub middle: Pos2,
    pub radius: f32,
    pub reach: f32,
    pub turned: f64,
}
impl Seen {
    /// A place of the land, m from the ear (east, up, north), on the map; whether it lies past its edge (then at its rim, on its side).
    pub fn at(&self, v: Vec3) -> (Pos2, bool) {
        let h = in_head(v, self.turned);
        let (d, past) = (h.x.hypot(h.z), h.x.hypot(h.z) > self.reach);
        let by = if past { self.radius / d } else { self.radius / self.reach };
        (self.middle + vec2(h.x, -h.z) * by, past)
    }
    /// A way's angle on the map, clockwise from up it.
    pub fn angle(&self, v: Vec3) -> f32 {
        let h = in_head(v, self.turned);
        h.x.atan2(h.z)
    }
    fn on(&self, angle: f32, radius: f32) -> Pos2 {
        self.middle + vec2(angle.sin(), -angle.cos()) * radius
    }
}

fn mixed(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}
/// The land's colour, faint: its water, else its trees and its grass over bare ground.
fn land(p: &Patch) -> Color32 {
    let c = match p.water {
        Water::Sea => [9.0, 34.0, 62.0],
        Water::Lake | Water::River(_) => [12.0, 44.0, 70.0],
        Water::Dry => mixed(mixed([24.0, 22.0, 20.0], [30.0, 42.0, 22.0], p.grass), [12.0, 46.0, 28.0], p.trees),
    };
    let [r, g, b] = c.map(|v| v as u8);
    Color32::from_rgb(r, g, b)
}

impl Sounds {
    /// The land round the ear, in its own ways (north first), asked again once another is.
    fn grounded(&mut self, world: &desk::flown::Flown) {
        // (By the land heard now, not the one asked for: that one is heard from the next beat on.)
        let there = self.look.cover.is_none().then(|| desk::round::There::of(world));
        let whose = match (&there, self.land) {
            (Some(t), _) => Err((t.world.seed, t.listener.at.map(|v| v.round() as i64))),
            (None, Some(small)) => Ok(Small { from: self.look.stands, ..small }),
            _ => return,
        };
        let of = Some((whose, self.look.reach));
        if self.ground.of == of {
            return;
        }
        let reach = self.look.reach as f32;
        let all = |ask: &dyn Fn(f32, f32) -> Patch| {
            let ringed = (0..=RINGS).flat_map(|i| (0..WAYS).map(move |k| (i as f32 / RINGS as f32 * reach, k as f32 / WAYS as f32 * std::f32::consts::TAU)));
            ringed.map(|(d, a)| land(&ask(d * a.sin(), d * a.cos()))).collect()
        };
        self.ground.colours = match (&there, whose) {
            (Some(t), _) => all(&|e, n| t.land.at(e, n)),
            (_, Ok(small)) => all(&|e, n| small.drawn(e, n)),
            _ => return,
        };
        self.ground.of = of;
    }

    /// The map, each layer's level at its left, or under it where it is narrow; the mouse turns the head, the wheel says how far it reaches. `keyed`: the keys are
    /// its own.
    pub fn ui(&mut self, ui: &mut egui::Ui, r: Rect, (world, keyed): (&crate::view::View, bool)) {
        let (u, ppp) = (look::UNIT, ui.ctx().pixels_per_point());
        let px = |v: f32| (v * ppp).round().max(0.0) as u32;
        // (In a tab of its own, it is no view's rectangle.)
        self.rect = (!self.aside).then(|| [px(r.left()), px(r.top()), px(r.width()), px(r.height())]);
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, look::GROUND);
        let held = ui.interact(r, ui.scope_id().with("the place heard"), Sense::click_and_drag());
        self.used(ui, &held, ppp, keyed);
        let waits = self.lives() && world.focused && !world.runs();
        let Some(f) = self.figures.filter(|_| !waits) else {
            p.text(r.center(), Align2::CENTER_CENTER, if waits { "THE WORLD IS NOT SHOWN" } else { "LISTENING…" }, look::titled(0.9), look::SECOND);
            return;
        };
        if self.look.cover.is_some() || world.flown.loading().is_none() {
            self.grounded(&world.flown);
        }
        let strip = r.bottom() - self.over(r).bottom();
        let narrow = r.width() < NARROW * u;
        let across = if narrow { ((r.width() / u - 2.0) / COLUMN).floor().max(1.0) as usize } else { 1 };
        let (levels, map) = if narrow {
            let y = r.bottom() - strip - self.high(across);
            (Rect::from_min_max(pos2(r.left() + u, y), pos2(r.right() - u, r.bottom() - strip)), Rect::from_min_max(pos2(r.left(), r.top() + 4.6 * u), pos2(r.right(), y)))
        } else {
            let x = r.left() + 15.0 * u;
            (Rect::from_min_max(r.min + vec2(u, 5.0 * u), pos2(x, r.bottom() - u - strip)), Rect::from_min_max(pos2(x, r.top() + 3.0 * u), pos2(r.right(), r.bottom() - u - strip)))
        };
        // (Room for the names round it: at its sides, and less over and under it.)
        let radius = (0.5 * map.width() - 5.5 * u).min(0.5 * map.height() - if narrow { 3.0 } else { 5.5 } * u).max(3.0 * u);
        let seen = Seen { middle: map.center(), radius, reach: self.look.reach as f32, turned: self.look.turned };
        self.drawn = Some(seen.radius);
        self.drawn_land(&p, &seen);
        // (No name over the ear, over a sound, nor under what lies over the map.)
        let mut said = self.ground.taken.clone();
        said.push(Rect::from_center_size(seen.middle, vec2(1.4 * u, 1.8 * u)));
        let pointer = held.hover_pos();
        let over = Rect::from_min_max(r.min, pos2(r.right(), map.bottom()));
        let mut told = arcs(&p, (&seen, over), &self.marks, &mut said, pointer);
        told = points(&p, (&seen, over), &self.marks, &mut said, pointer).or(told);
        self.standing(&p, (&seen, over), &mut said);
        ear(&p, seen.middle);
        let [place, when] = title(&self.look, &f, self.lives());
        p.text(r.min + vec2(u, u), Align2::LEFT_TOP, place, look::titled(0.8), look::TEXT);
        p.text(r.min + vec2(u, 2.6 * u), Align2::LEFT_TOP, when, look::read(0.9), look::SECOND);
        self.layered(ui, levels, &f, across);
        if strip > 0.0 {
            self.strip(ui, Rect::from_min_max(pos2(r.left() + u, r.bottom() - strip), pos2(r.right() - u, r.bottom() - 0.6 * u)));
        }
        if !self.look.on {
            p.text(seen.middle + vec2(0.0, 2.2 * u), Align2::CENTER_TOP, "SILENCED", look::titled(0.8), look::AMBER);
        }
        if let Some(t) = told {
            held.on_hover_text_at_pointer(t);
        }
    }

    /// The mouse and the keys over it.
    fn used(&mut self, ui: &egui::Ui, held: &egui::Response, ppp: f32, keyed: bool) {
        if held.dragged_by(PointerButton::Secondary) && self.look.cover.is_some() && !self.look.walks {
            // (The land slid under one's head: what is drawn at the left comes nearer as it is drawn to the right.)
            let by = self.look.reach as f32 / self.radius(held.rect).max(1.0) * held.drag_delta();
            let to = in_head(Vec3::new(-by.x, 0.0, by.y), -self.look.turned);
            self.moved([to.x, to.z]);
        }
        // (The world's own is turned by one's eye.)
        let lives = self.lives();
        let l = &mut self.look;
        if held.dragged_by(PointerButton::Primary) && !lives {
            l.turned = (l.turned + TURN * f64::from(held.drag_delta().x * ppp)).rem_euclid(360.0);
        }
        if held.hovered() {
            let wheel = ui.input(|i| f64::from(i.smooth_scroll_delta.y));
            l.reach = (l.reach * (-0.002 * wheel).exp()).clamp(REACH[0], REACH[1]);
        }
        if !keyed || ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Space)) {
            l.on = !l.on;
        }
        // (Walked where one looks, at a walking pace.)
        let on = |k| f32::from(u8::from(ui.input(|i| i.key_down(k))));
        let (ahead, right) = (on(Key::W) - on(Key::S), on(Key::D) - on(Key::A));
        if (ahead, right) != (0.0, 0.0) && l.cover.is_some() && !l.walks {
            let by = PACE * ui.input(|i| i.stable_dt).min(0.1) / ahead.hypot(right);
            let to = in_head(Vec3::new(right * by, 0.0, ahead * by), -l.turned);
            self.moved([to.x, to.z]);
        }
        let l = &mut self.look;
        for (k, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().enumerate().take(TIMES.len()) {
            if l.cover.is_some() && ui.input(|i| i.key_pressed(key)) {
                l.hour = hour_of(k, SEASONS[l.season].1);
            }
        }
    }

    /// The map's part of the view, over its measures, where there is room for them.
    pub fn over(&self, r: Rect) -> Rect {
        let strip = super::strip::HIGH * look::UNIT;
        let least = if r.width() < NARROW * look::UNIT { 4.4 } else { 3.2 };
        let there = self.look.measured && r.height() > least * strip;
        Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - if there { strip } else { 0.0 }))
    }
    /// How large the map is drawn in the view, px of the interface: as `ui` has it.
    fn radius(&self, r: Rect) -> f32 {
        self.drawn.unwrap_or(0.4 * r.height().min(r.width()))
    }
    fn drawn_land(&self, p: &egui::Painter, seen: &Seen) {
        let u = look::UNIT;
        if self.ground.colours.len() == (RINGS + 1) * WAYS {
            let mut m = Mesh::default();
            for (n, c) in self.ground.colours.iter().enumerate() {
                let (i, k) = (n / WAYS, n % WAYS);
                let a = k as f32 / WAYS as f32 * std::f32::consts::TAU;
                m.colored_vertex(seen.on(seen.angle(Vec3::new(a.sin(), 0.0, a.cos())), i as f32 / RINGS as f32 * seen.radius), *c);
            }
            for i in 0..RINGS {
                for k in 0..WAYS {
                    let v = |i: usize, k: usize| (i * WAYS + k % WAYS) as u32;
                    m.add_triangle(v(i, k), v(i + 1, k), v(i + 1, k + 1));
                    m.add_triangle(v(i, k), v(i + 1, k + 1), v(i, k + 1));
                }
            }
            p.add(Shape::mesh(m));
        }
        // (The brook, narrower than between two of the land's own points.)
        let stands = self.look.stands;
        let (brook, edge) = (BROOK - stands[1], EDGE - stands[0]);
        if let Some(small) = self.land.filter(|s| self.look.cover.is_some() && s.brook && seen.reach > brook.abs()) {
            let half = (seen.reach * seen.reach - brook * brook).sqrt() * 0.999;
            let ends = [-half, half].map(|e| seen.at(Vec3::new(e, 0.0, brook)).0);
            p.line_segment(ends, Stroke::new((2.0 * HALF * seen.radius / seen.reach).max(1.5), land(&small.bed())));
        }
        let faint = Stroke::new(1.0, look::faded(look::LINE, 0.28));
        if let Some(k) = self.look.beyond.filter(|_| self.look.cover.is_some() && seen.reach > edge.abs()) {
            let half = (seen.reach * seen.reach - edge * edge).sqrt() * 0.999;
            p.line_segment([-half, half].map(|n| seen.at(Vec3::new(edge, 0.0, n)).0), Stroke::new(1.5, look::faded(look::TEXT, 0.4)));
            let (at, _) = seen.at(Vec3::new(edge - 0.12 * seen.reach, 0.0, -0.5 * half));
            p.text(at, Align2::CENTER_CENTER, names().swap_remove(k), look::read(0.85), look::faded(look::TEXT, 0.7));
        }
        for k in 1..=3 {
            let d = k as f32 / 3.0;
            p.circle_stroke(seen.middle, seen.radius * d, faint);
            let at = seen.middle + vec2(0.3 * u, seen.radius * d - 0.1 * u);
            p.text(at, Align2::LEFT_BOTTOM, far(seen.reach * d), look::read(0.75), look::faded(look::SECOND, 0.8));
        }
        let north = (self.north - seen.turned).to_radians() as f32;
        p.line_segment([seen.on(north, seen.radius - 0.5 * u), seen.on(north, seen.radius)], Stroke::new(2.0, look::SECOND));
        p.text(seen.on(north, seen.radius - 1.1 * u), Align2::CENTER_CENTER, "N", look::strong(0.8), look::SECOND);
    }

    /// What was put there that stands: its outline from above, its name.
    fn standing(&self, p: &egui::Painter, (seen, r): (&Seen, Rect), said: &mut Vec<Rect>) {
        // (What stands in the world itself, its sounds say.)
        if self.lives() {
            return;
        }
        let u = look::UNIT;
        let line = Stroke::new(1.5, look::SECOND);
        let own = self.look.cover.is_some();
        for (k, t) in stands::all(&self.look, !own).into_iter().enumerate().filter_map(|(k, t)| t.map(|t| (k, t))) {
            let t = t.moved(-Vec3::new(self.look.stands[0], 0.0, self.look.stands[1]));
            let (at, past) = seen.at(t.middle());
            if past {
                continue;
            }
            let px = seen.radius / seen.reach;
            match t {
                Thing::Ball(_, radius) => {
                    p.circle(at, (radius * px).max(3.0), look::faded(look::SECOND, 0.25), line);
                }
                Thing::Box(c, w, h) => {
                    let corner = |a: f32, b: f32| seen.at(c + w[0] * h.x * a + w[2] * h.z * b).0;
                    p.add(Shape::convex_polygon(vec![corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)], look::faded(look::SECOND, 0.25), line));
                }
                Thing::Hoop(c, n, radius, hole) => {
                    let along = n.cross(Vec3::Y) * radius;
                    // (Its ring from above is a line; thick, what fills it hides.)
                    p.line_segment([-1.0, 1.0].map(|s| seen.at(c + along * s).0), Stroke::new(if hole > 0.0 { 1.5 } else { 4.0 }, look::SECOND));
                }
            }
            let name = [self.look.between.map_or("", |k| stands::BETWEEN[k]), "The gate", "The jumper"][k];
            let wide = match t {
                Thing::Ball(_, radius) | Thing::Hoop(_, _, radius, _) => radius,
                Thing::Box(.., h) => h.x.max(h.z),
            };
            let by = (wide * px).max(4.0) + 0.4 * u;
            say(p, r, said, name, look::SECOND, [(vec2(by, 0.0), Align2::LEFT_CENTER), (vec2(-by, 0.0), Align2::RIGHT_CENTER), (vec2(0.0, by), Align2::CENTER_TOP)].map(|(d, a)| (at + d, a)));
        }
    }

    /// The layers that are there, or heard alone.
    fn there(&self) -> impl Iterator<Item = usize> + use<'_> {
        (0..LAYERS.len()).filter(move |k| self.levels[*k] > 0.0 || self.look.alone == Some(LAYERS[*k]))
    }
    /// How high `layered` is, so many across.
    fn high(&self, across: usize) -> f32 {
        (LEVEL * self.there().count().div_ceil(across) as f32 + FIGURE * 4usize.div_ceil(across) as f32 + 1.0) * look::UNIT
    }
    /// Each layer that is there, its level in segments; one clicked is heard alone, and again all of them. Under them the ear. So many `across`.
    fn layered(&mut self, ui: &mut egui::Ui, r: Rect, f: &Figures, across: usize) {
        let u = look::UNIT;
        let p = ui.painter_at(r.expand(2.0));
        let wide = (r.width() + 1.5 * u) / across as f32;
        let cell = |n: usize, top: f32, high: f32| Rect::from_min_size(pos2(r.left() + (n % across) as f32 * wide, top + (n / across) as f32 * high), vec2(wide - 1.5 * u, high));
        let there: Vec<usize> = self.there().collect();
        for (n, k) in there.iter().copied().enumerate() {
            let (l, level) = (LAYERS[k], self.levels[k]);
            let on = self.look.heard().has(l);
            let row = cell(n, r.top(), LEVEL * u);
            let response = ui.interact(row, ui.scope_id().with(("a layer heard", k)), Sense::click());
            if response.clicked() {
                self.look.alone = (self.look.alone != Some(l)).then_some(l);
            }
            let ink = if response.hovered() { look::CYAN } else if on { look::TEXT } else { look::faded(look::SECOND, 0.6) };
            let by = if on { 1.0 } else { 0.3 };
            p.text(row.left_top(), Align2::LEFT_TOP, words(&format!("{l:?}")), look::read(0.9), ink);
            p.text(row.right_top(), Align2::RIGHT_TOP, if level > 0.0 { format!("{level:.0} dB") } else { "–".into() }, look::strong(0.85), ink);
            bar(&p, Rect::from_min_size(row.min + vec2(0.0, 1.25 * u), vec2(row.width(), 0.5 * u)), level / 110.0, look::faded(colour(l), by));
            response.on_hover_text(if self.look.alone == Some(l) { "Heard alone: click for all of them" } else { "Click to hear it alone" });
        }
        let top = r.top() + (LEVEL * there.len().div_ceil(across) as f32 + 0.6) * u;
        let ear = if f.lasting > 0.0 { format!("{:.0} dB", f.lasting) } else { "nothing".into() };
        // (Narrow, what comes out in one figure: its others have no room under the map.)
        let out = self.measured.as_ref().and_then(|m| m.loud.as_ref()).filter(|_| across > 1).map(|l| ("Comes out", format!("{} LUFS", super::measured::figure(l.1))));
        let all = [("All that lasts", ear), ("The ear is used to", format!("{:.0} dB", f.used)), ("With no voice", f.unplayed.to_string())];
        for (n, (name, what)) in all.into_iter().chain(out).enumerate() {
            let row = cell(n, top, FIGURE * u);
            p.text(row.left_top(), Align2::LEFT_TOP, name, look::read(0.85), look::SECOND);
            p.text(row.right_top(), Align2::RIGHT_TOP, what, look::strong(0.85), look::TEXT);
        }
    }
}

/// A level, cut in segments.
fn bar(p: &egui::Painter, r: Rect, share: f32, c: Color32) {
    const CUTS: usize = 22;
    let w = r.width() / CUTS as f32;
    for k in 0..CUTS {
        let lit = (k as f32 + 0.5) / (CUTS as f32) < share;
        p.rect_filled(Rect::from_min_size(pos2(r.left() + k as f32 * w, r.top()), vec2(w - 2.0, r.height())), 0.0, if lit { c } else { look::faded(look::LINE, 0.12) });
    }
}
/// One's head from above, looking up the map.
fn ear(p: &egui::Painter, at: Pos2) {
    let u = look::UNIT;
    p.circle(at, 0.5 * u, look::GROUND, Stroke::new(1.5, look::WHITE));
    p.add(Shape::convex_polygon(vec![at + vec2(-0.2 * u, -0.45 * u), at + vec2(0.0, -0.85 * u), at + vec2(0.2 * u, -0.45 * u)], look::WHITE, Stroke::NONE));
}

/// Words put where none are yet, one of the places offered; none if they all are taken (what is pointed at says it).
fn say(p: &egui::Painter, r: Rect, said: &mut Vec<Rect>, words: &str, ink: Color32, places: impl IntoIterator<Item = (Pos2, Align2)>) -> Option<Pos2> {
    let galley = p.layout_no_wrap(words.into(), look::read(0.85), ink);
    for (at, align) in places {
        let there = align.anchor_size(at, galley.size());
        if r.shrink(4.0).contains_rect(there) && !said.iter().any(|s| s.intersects(there.expand(1.0))) {
            said.push(there);
            // (Its own shade behind it: it may lie over a mark or the land.)
            p.galley(there.min + vec2(1.0, 1.0), p.layout_no_wrap(words.into(), look::read(0.85), look::GROUND), look::GROUND);
            p.galley(there.min, galley, ink);
            return Some(at);
        }
    }
    None
}
fn inked(t: &Told) -> Color32 {
    if t.played { look::TEXT } else { look::faded(look::SECOND, 0.6) }
}
/// What is pointed at, in words.
fn told(t: &Told) -> String {
    let mut all = format!("{}, {} dB at the ear", name(t), t.spl.round());
    match t.place {
        Place::Here => all += "; one's own",
        Place::At(at) => all += &format!("; {} away", far(at.length())),
        Place::Round(.., m) => all += &format!("; from all round, some {} away in the mean", far(m)),
    }
    if t.open - t.spl > 0.5 {
        all += &format!("; {:.0} dB more were nothing between", t.open - t.spl);
    }
    if !t.played {
        all += "; not played now";
    }
    all
}

/// The wide sounds, a ring each round the map, each of its sides as bright and as wide as its share of it; what comes from above, round the ear.
fn arcs(p: &egui::Painter, (seen, r): (&Seen, Rect), marks: &[Mark], said: &mut Vec<Rect>, pointer: Option<Pos2>) -> Option<String> {
    let u = look::UNIT;
    let wide: Vec<&Told> = marks.iter().map(|m| &m.told).filter(|t| matches!(t.place, Place::Round(..))).collect();
    let outer = seen.radius + (0.6 + 0.5 * wide.len() as f32) * u;
    let mut pointed = None;
    for (n, t) in wide.iter().enumerate() {
        let Place::Round(sides, ..) = t.place else { continue };
        let (radius, c) = (seen.radius + (0.6 + 0.5 * n as f32) * u, look::faded(colour(t.layer), if t.played { 1.0 } else { 0.3 }));
        let near = pointer.is_some_and(|q| ((q - seen.middle).length() - radius).abs() < 0.25 * u);
        for (dir, share) in sides.into_iter().filter(|s| s.1 > LEAST) {
            let level = (share / sides[0].1).clamp(0.0, 1.0);
            let stroke = Stroke::new(1.5 + 3.0 * level, look::faded(c, 0.35 + 0.65 * level));
            if dir.y > 0.7 {
                p.circle_stroke(seen.middle, (1.4 + 0.35 * n as f32) * u, stroke);
                continue;
            }
            let a = seen.angle(dir);
            p.line((0..=24).map(|k| seen.on(a + SIDE * (k as f32 / 12.0 - 1.0), radius)).collect(), stroke);
        }
        if near {
            pointed = Some(told(t));
        }
        // (Its name beside its strongest side; all round alike, wherever there is room.)
        let way = lean(&sides);
        let from = if way.x.hypot(way.z) > LEANS { seen.angle(way) } else { 0.9 + 0.5 * n as f32 };
        let places = (0..52).map(|k| from + 0.12 * ((k + 1) / 2) as f32 * if k % 2 == 0 { 1.0 } else { -1.0 }).map(|a| {
            let side = if a.sin() >= 0.0 { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER };
            (seen.on(a, outer + 0.5 * u), side)
        });
        if let Some(at) = say(p, r, said, &format!("{} {:.0} dB", name(t), t.spl), inked(t), places) {
            let way = (at - seen.middle).normalized();
            p.line_segment([seen.middle + way * (radius + 2.0), at - way * 3.0], Stroke::new(1.0, look::faded(c, 0.5)));
        }
    }
    pointed
}

/// How large a sound at a place is drawn, half its width: by its level at the ear.
fn sized(t: &Told) -> f32 {
    4.0 + (t.spl - 20.0).clamp(0.0, 80.0) * 0.11
}
/// The sounds at a place: the louder the larger; a ring alone, one with no voice; at the rim, past what is drawn.
fn points(p: &egui::Painter, (seen, r): (&Seen, Rect), marks: &[Mark], said: &mut Vec<Rect>, pointer: Option<Pos2>) -> Option<String> {
    let u = look::UNIT;
    let mut all: Vec<(&Mark, Vec3)> = marks.iter().filter_map(|m| if let Place::At(at) = m.told.place { Some((m, at)) } else { None }).collect();
    all.sort_by(|a, b| b.0.told.spl.total_cmp(&a.0.told.spl));
    said.extend(all.iter().map(|(m, v)| Rect::from_center_size(seen.at(*v).0, vec2(2.0, 2.0) * sized(&m.told))));
    let mut pointed: Option<(f32, String)> = None;
    for (m, v) in all {
        let t = &m.told;
        let left = (1.0 - m.since / LINGERS).clamp(0.0, 1.0) as f32;
        let (at, past) = seen.at(v);
        let c = look::faded(colour(t.layer), left * if t.played { 1.0 } else { 0.4 });
        let size = sized(t);
        if past {
            let (out, across) = ((at - seen.middle).normalized(), (at - seen.middle).normalized().rot90());
            p.add(Shape::convex_polygon(vec![at + out * size, at - out * size * 0.6 + across * size, at - out * size * 0.6 - across * size], c, Stroke::new(2.0, look::GROUND)));
        } else if t.played {
            p.circle(at, size, c, Stroke::new(2.0, look::GROUND));
        } else {
            p.circle_stroke(at, size, Stroke::new(1.5, c));
        }
        let by = size + 0.3 * u;
        let slant = 0.8 * by;
        let places = [
            (vec2(by, 0.0), Align2::LEFT_CENTER),
            (vec2(-by, 0.0), Align2::RIGHT_CENTER),
            (vec2(0.0, -by), Align2::CENTER_BOTTOM),
            (vec2(0.0, by), Align2::CENTER_TOP),
            (vec2(slant, -slant), Align2::LEFT_BOTTOM),
            (vec2(slant, slant), Align2::LEFT_TOP),
            (vec2(-slant, -slant), Align2::RIGHT_BOTTOM),
            (vec2(-slant, slant), Align2::RIGHT_TOP),
        ];
        say(p, r, said, &format!("{}, {}", name(t), far(v.length())), look::faded(inked(t), left), places.map(|(d, a)| (at + d, a)));
        let d = pointer.map_or(f32::MAX, |q| (q - at).length());
        if d < size + 6.0 && pointed.as_ref().is_none_or(|b| d < b.0) {
            pointed = Some((d, told(t)));
        }
    }
    pointed.map(|b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_at_the_left_is_drawn_at_the_left() {
        let seen = |turned: f64| Seen { middle: pos2(100.0, 100.0), radius: 50.0, reach: 200.0, turned };
        let west = Vec3::new(-40.0, 2.0, 0.0);
        // (Looking north, the west is at the left; looking south, at the right; looking west, ahead: up the map.)
        assert_eq!(seen(0.0).at(west), (pos2(90.0, 100.0), false));
        assert!((seen(180.0).at(west).0 - pos2(110.0, 100.0)).length() < 1e-3);
        assert!((seen(270.0).at(west).0 - pos2(100.0, 90.0)).length() < 1e-3);
        assert_eq!([0.0, 180.0, 270.0, 90.0].map(|t| side(in_head(west, t))), ["at the left", "at the right", "ahead", "behind"]);
        // (Past its edge: at its rim, on its own side.)
        let (at, past) = seen(0.0).at(Vec3::new(3000.0, 1.0, 0.0));
        assert!(past && (at - pos2(150.0, 100.0)).length() < 1e-3);
        assert_eq!(side(Vec3::new(0.0, 5.0, 1.0)), "above");
    }

    #[test]
    fn hours_and_distances_are_said_plainly() {
        assert_eq!(["06:12", "00:00", "23:59"].map(String::from), [hour(6.2), hour(24.0), hour(23.99)]);
        assert_eq!([far(3.21), far(123.4), far(1432.0)], ["3.2 m", "123 m", "1.4 km"].map(String::from));
    }
}
