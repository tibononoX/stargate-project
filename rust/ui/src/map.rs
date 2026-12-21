//! The star map (M): its levels as tabs at its top, the one shown drawn in its middle, what is known of it beside. The planet, a globe turned to
//! where one is, its gate and oneself marked on it; the star system, seen from above, each body on its orbit where it is now; the galaxy, its four
//! arms and its middle, this system's place marked. All from figures the game gives (`Map`), none made up.
use egui::epaint::{PathShape, PathStroke};
use egui::{Align2, Color32, Pos2, Rect, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::look::{self, AMBER, BLUE, CYAN, GREEN, LIME, SECOND, TEXT, UNIT};
use crate::settings::Settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Planet,
    System,
    Galaxy,
}
impl Level {
    const ALL: [Level; 3] = [Level::Planet, Level::System, Level::Galaxy];
    fn name(self) -> &'static str {
        ["Planet", "Star system", "Galaxy"][self as usize]
    }
}

/// A body of the system: where it is now in its orbit's plane and how far its orbit is, astronomical units; one's own world, the gate's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub name: String,
    pub at: [f64; 2],
    pub orbit: f64,
    pub here: bool,
    pub gate: bool,
    pub giant: bool,
    pub moons: u32,
}
/// The planet one is on: its radius, km; its day, hours; its pull, Earth's 1; its gate's latitude and longitude, and one's own, degrees.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chart {
    pub radius: f64,
    pub day: f64,
    pub gravity: f64,
    pub gate: Option<[f64; 2]>,
    pub here: Option<[f64; 2]>,
}
/// This system's place in the galaxy, light years from its middle (across and along its disc); the galaxy's radius.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Galaxy {
    pub here: [f64; 2],
    pub radius: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    pub world: String,
    pub chart: Option<Chart>,
    pub system: Vec<Body>,
    /// The star's kind, its light beside the Sun's.
    pub star: String,
    pub galaxy: Option<Galaxy>,
}

pub fn shown(ui: &mut Ui, screen: Rect, (open, words): (f32, f32), map: Option<&Map>, level: &mut Level, s: &Settings) {
    let r = screen.shrink2(vec2(2.5 * UNIT, 2.5 * UNIT));
    let r = Rect::from_min_max(r.min, pos2(r.max.x, r.max.y - UNIT));
    look::frame(ui, r, open);
    if words <= 0.0 {
        return;
    }
    let inner = r.shrink(1.8 * UNIT);
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_opacity(words);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("STAR MAP").font(look::titled(1.5)).color(CYAN));
            ui.add_space(UNIT);
            for l in Level::ALL {
                if look::button(ui, l.name(), true, l == *level).clicked() {
                    *level = l;
                }
            }
        });
        let Some(m) = map else {
            ui.label(egui::RichText::new("No map here").color(SECOND));
            return;
        };
        let top = ui.cursor().top() + UNIT;
        let side = 18.0 * UNIT;
        let picture = Rect::from_min_max(pos2(inner.left(), top), pos2(inner.right() - side - UNIT, inner.bottom() - 3.0 * UNIT));
        let facts = Rect::from_min_max(pos2(inner.right() - side, top + 5.0 * UNIT), pos2(inner.right(), inner.bottom()));
        let lines = match *level {
            Level::Planet => planet(ui, picture, m, s),
            Level::System => system(ui, picture, m),
            Level::Galaxy => galaxy(ui, picture, m),
        };
        ui.scope_builder(UiBuilder::new().max_rect(facts), |ui| {
            look::heading(ui, level.name());
            for (name, v) in lines {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(name).color(SECOND));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(egui::RichText::new(v).color(TEXT)));
                });
            }
        });
    });
}

/// A point of the globe at `lat`, `lon` (radians) seen from over `lat0`, `lon0`: where on the disc of radius 1 (x right, y down), and whether
/// it is on the near side.
fn on_globe([lat, lon]: [f64; 2], [lat0, lon0]: [f64; 2]) -> ([f32; 2], bool) {
    let (x, y, z) = (lat.cos() * (lon - lon0).sin(), lat.sin(), lat.cos() * (lon - lon0).cos());
    let (yy, zz) = (y * lat0.cos() - z * lat0.sin(), y * lat0.sin() + z * lat0.cos());
    ([x as f32, -yy as f32], zz > 0.0)
}

fn planet(ui: &Ui, r: Rect, m: &Map, s: &Settings) -> Vec<(&'static str, String)> {
    let Some(c) = &m.chart else { return vec![("", "In space".into())] };
    let p = ui.painter();
    let (mid, radius) = (r.center(), 0.45 * r.width().min(r.height()));
    let from = c.here.or(c.gate).unwrap_or([0.0, 0.0]).map(f64::to_radians);
    p.circle_filled(mid, radius, look::faded(BLUE, 0.18));
    p.circle_stroke(mid, radius, Stroke::new(1.5, CYAN));
    let at = |ll: [f64; 2]| on_globe(ll.map(f64::to_radians), from);
    let line = |points: Vec<([f32; 2], bool)>| {
        let mut run: Vec<Pos2> = Vec::new();
        for ([x, y], near) in points {
            if near {
                run.push(mid + vec2(x, y) * radius);
            } else if run.len() > 1 {
                p.add(PathShape::line(std::mem::take(&mut run), Stroke::new(1.0, look::faded(CYAN, 0.25))));
            } else {
                run.clear();
            }
        }
        if run.len() > 1 {
            p.add(PathShape::line(run, Stroke::new(1.0, look::faded(CYAN, 0.25))));
        }
    };
    for k in -5..=5 {
        line((0..=72).map(|i| at([f64::from(k) * 15.0, f64::from(i) * 5.0 - 180.0])).collect());
    }
    for k in 0..12 {
        line((0..=36).map(|i| at([f64::from(i) * 5.0 - 90.0, f64::from(k) * 30.0])).collect());
    }
    let mark = |ll: [f64; 2], c: Color32, name: &str| {
        let ([x, y], near) = at(ll);
        if near {
            let q = mid + vec2(x, y) * radius;
            p.circle_filled(q, 0.35 * UNIT, c);
            p.text(q + vec2(0.7 * UNIT, 0.0), Align2::LEFT_CENTER, name, look::read(0.9), c);
        }
    };
    if let Some(g) = c.gate {
        mark(g, GREEN, "Stargate");
    }
    if let Some(h) = c.here {
        mark(h, AMBER, "You");
    }
    let ll =
        |v: Option<[f64; 2]>| v.map_or("-".into(), |[a, b]| format!("{:.1}° {}, {:.1}° {}", a.abs(), if a >= 0.0 { "N" } else { "S" }, b.abs(), if b >= 0.0 { "E" } else { "W" }));
    vec![
        ("Radius", crate::pages::height(c.radius * 1000.0, s)),
        ("Its day", format!("{:.1} h", c.day)),
        ("Gravity", format!("{:.2} g", c.gravity)),
        ("The gate", ll(c.gate)),
        ("You", ll(c.here)),
    ]
}

fn system(ui: &Ui, r: Rect, m: &Map) -> Vec<(&'static str, String)> {
    let p = ui.painter();
    let mid = r.center();
    let far = m.system.iter().map(|b| b.orbit).fold(0.0f64, f64::max).max(1e-3);
    // (Orbits by the square root of their size, so the inner ones are not lost.)
    let scale = |d: f64| (d / far).sqrt() as f32 * 0.46 * r.width().min(r.height());
    p.circle_filled(mid, 0.6 * UNIT, LIME);
    for b in &m.system {
        p.circle_stroke(mid, scale(b.orbit), Stroke::new(1.0, look::faded(CYAN, if b.here { 0.6 } else { 0.25 })));
        let d = (b.at[0] * b.at[0] + b.at[1] * b.at[1]).sqrt().max(1e-9);
        let q = mid + vec2((b.at[0] / d) as f32, (b.at[1] / d) as f32) * scale(d);
        let c = if b.here {
            AMBER
        } else if b.gate {
            GREEN
        } else {
            TEXT
        };
        p.circle_filled(q, if b.giant { 0.5 } else { 0.3 } * UNIT, c);
        p.text(q + vec2(0.7 * UNIT, -0.5 * UNIT), Align2::LEFT_CENTER, &b.name, look::read(0.85), c);
    }
    let mut lines = vec![("The star", m.star.clone()), ("Planets", m.system.len().to_string())];
    if let Some(h) = m.system.iter().find(|b| b.here) {
        lines.push(("Your world", h.name.clone()));
        lines.push(("Its orbit", format!("{:.2} AU", h.orbit)));
        lines.push(("Its moons", h.moons.to_string()));
    }
    lines
}

fn galaxy(ui: &Ui, r: Rect, m: &Map) -> Vec<(&'static str, String)> {
    let Some(g) = &m.galaxy else { return Vec::new() };
    let p = ui.painter();
    let (mid, size) = (r.center(), 0.47 * r.width().min(r.height()));
    let to = |x: f64, y: f64| mid + vec2((x / g.radius) as f32, (y / g.radius) as f32) * size;
    p.circle_filled(mid, 0.12 * size, look::faded(AMBER, 0.35));
    p.circle_filled(mid, 0.05 * size, look::faded(AMBER, 0.6));
    // (Its four arms, as the rules have them: a spiral opening at 12.5 degrees from 4,000 light years out.)
    let pitch = 12.5f64.to_radians().tan();
    for arm in 0..4 {
        let points: Vec<Pos2> = (0..=60)
            .map(|i| {
                let d = 4000.0 + f64::from(i) / 60.0 * (g.radius - 4000.0);
                let a = (d / 4000.0).ln() / pitch + f64::from(arm) * std::f64::consts::FRAC_PI_2;
                to(d * a.cos(), d * a.sin())
            })
            .collect();
        p.add(PathShape { points, closed: false, fill: Color32::TRANSPARENT, stroke: PathStroke::new(0.08 * size, look::faded(BLUE, 0.22)) });
    }
    let q = to(g.here[0], g.here[1]);
    p.circle_stroke(q, 0.6 * UNIT, Stroke::new(1.5, GREEN));
    p.text(q + vec2(0.9 * UNIT, 0.0), Align2::LEFT_CENTER, &m.world, look::read(0.9), GREEN);
    let from = (g.here[0] * g.here[0] + g.here[1] * g.here[1]).sqrt();
    vec![("From its middle", format!("{:.0} light years", from)), ("Its radius", format!("{:.0} light years", g.radius))]
}
