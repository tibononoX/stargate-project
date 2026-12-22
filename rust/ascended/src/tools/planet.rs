//! The Planet Viewer (docs/ascended-editor-plan/05-the-planet-viewer.md; the owner, 2026-12-22: "a modernized, up to date with Rust version planet
//! viewer (to see the different layers and map generating a planet, all the steps basically)"): the world opened, its map step by step as the Rust map
//! makes it, drawn in the View (`planet::viewed`), flat or a globe; its step's key, the numbers that made it, what is under the pointer. A viewer:
//! nothing it does is saved, nothing of the game changed.
use egui::{Color32, RichText, Sense, vec2};
use ui::help::{Key as HelpKey, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, number, pick, ticks, words};
use crate::planet::{Key, Step};
use crate::tab::{Group, Host, Tab};

pub struct Planet {
    open: [bool; 2],
    /// How it was last shown (`shown_of`): kept for next time.
    shown: serde_json::Value,
}

/// How the planet is shown, as kept: its step, flat or a globe, how near, its rivers' lines, its moment of the year.
pub fn shown_of(p: &crate::planet::viewed::Viewed) -> serde_json::Value {
    serde_json::json!({ "step": p.step.name(), "globe": p.look.globe, "near": p.look.near, "rivers": p.rivers, "when": p.when })
}
/// And shown so again, within its bounds.
pub fn shown_as(p: &mut crate::planet::viewed::Viewed, k: &serde_json::Value) {
    p.step = Step::ALL.into_iter().find(|s| k.get("step").and_then(|v| v.as_str()) == Some(s.name())).unwrap_or(p.step);
    p.look.globe = k.get("globe").and_then(serde_json::Value::as_bool).unwrap_or(true);
    p.look.near = k.get("near").and_then(serde_json::Value::as_f64).unwrap_or(1.0).clamp(crate::planet::drawn::NEAR[0], crate::planet::drawn::NEAR[1]);
    p.rivers = k.get("rivers").and_then(serde_json::Value::as_bool).unwrap_or(false);
    p.when = k.get("when").and_then(serde_json::Value::as_f64).map(|w| w.clamp(0.0, 0.999));
}

impl Tab for Planet {
    const NAME: &'static str = "Planet Viewer";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The world opened, its map step by step as the Rust game makes it, from its cells and plates to its covers: flat or a globe, in the View. A viewer: nothing it does is saved.",
        parts: &[
            Part { name: "Step", does: "Which step of its making: each as the map the game made for the world keeps it, in the order it is made." },
            Part { name: "Shown", does: "Flat, its longitudes across, scrolled round by the mouse held; or a globe, turned by it. The wheel brings it nearer." },
            Part {
                name: "Drawn over it",
                does: "Its rivers as lines over every step, from each cell to the next one down, where 100 m³/s or more flow: wider and brighter as more do.",
            },
            Part {
                name: "Time of year",
                does: "For its warmth and rain: its year's, or a moment of its year by its bar, from its north's spring; its south's half a year later, as the game's own year of a place has it.",
            },
            Part {
                name: "Shown at",
                does: "Nearer, once it rests, it is drawn again from its map's own finer tiles (four levels, down to some half a km a cell) or its plates worked out again at each pixel: the level shown.",
            },
            Part { name: "Its key", does: "What the step's colours mean." },
            Part {
                name: "Under the pointer",
                does: "The place under the pointer, its latitude and longitude as --at reads them, its cell, and what each step left there: the step's own first.",
            },
            Part {
                name: "Its numbers",
                does: "The world's numbers its map is made from: its share of sea, its highest ranges, its inner heat, its gravity, its tropics, its winds' belts.",
            },
        ],
        keys: &[
            HelpKey { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns the globe, or scrolls the flat map round" },
            HelpKey { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Planet {
        host.views.want_planet();
        if let (Some(p), Some(k)) = (&mut host.views.planet, kept) {
            shown_as(p, k);
        }
        let shown = host.views.planet.as_ref().map_or(serde_json::Value::Null, shown_of);
        Planet { open: kept.and_then(|v| serde_json::from_value(v.get("open")?.clone()).ok()).unwrap_or([true; 2]), shown }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        let mut kept = self.shown.clone();
        if let Some(k) = kept.as_object_mut() {
            k.insert("open".into(), serde_json::json!(self.open));
        }
        Some(kept)
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        if host.views.planet.is_none() || host.views.shown != crate::views::Shown::Planet {
            look::heading(ui, "The planet");
            if look::button(ui, "Show the planet", true, false).clicked() {
                host.views.want_planet();
            }
            return;
        }
        let crate::views::Views { planet, world, .. } = &mut *host.views;
        let Some(planet) = planet else { return };
        planet.beat(ui.ctx(), host.pool, world);
        let Some(mapped) = planet.mapped.clone() else { return };
        look::heading(ui, "The planet");
        fact(ui, "World", &world_named(mapped.facts.which), look::TEXT);
        let names: Vec<String> = Step::ALL.iter().enumerate().map(|(k, s)| format!("{} · {}", k + 1, s.name())).collect();
        let at = Step::ALL.iter().position(|s| *s == planet.step).unwrap_or(0);
        if let Some(k) = pick(ui, ("planet step", "Step"), &names, at, planet.step.how()) {
            planet.step = Step::ALL[k];
        }
        let shown = ["Flat".to_string(), "A globe".to_string()];
        if let Some(k) = pick(ui, ("planet shown", "Shown"), &shown, usize::from(planet.look.globe), Planet::HELP.part("Shown")) {
            planet.look.globe = k == 1;
        }
        let _ = ticks(ui, "Drawn over it", &mut [("Rivers as lines", Some(&mut planet.rivers))], Planet::HELP.part("Drawn over it"));
        if planet.step.seasonal() {
            moment(ui, planet);
        }
        let level = planet.level();
        let km = world::tiles::cell_km(level, mapped.map.radius_km);
        let finer = if level == 0 { format!("its map's cells, {km:.0} km") } else { format!("its level {level}'s cells, {km:.1} km") };
        fact(ui, "Shown at", &finer, if level == 0 { look::TEXT } else { look::CYAN });
        buttons(ui, |ui| {
            if look::button(ui, "Back to its gate", true, false).clicked() {
                planet.home();
            }
            if look::button(ui, "Whole", true, false).clicked() {
                planet.look.near = 1.0;
            }
        });
        if planet.painting() {
            ui.label(RichText::new("painting…").font(look::read(0.85)).color(look::AMBER));
        }
        keyed(ui, planet.step.key());
        look::heading(ui, "Under the pointer");
        match planet.told() {
            Some(lines) => lines.iter().for_each(|(a, b)| fact(ui, a, b, look::TEXT)),
            None => drop(ui.label(RichText::new("nothing: the pointer is off the planet").font(look::read(0.85)).color(look::SECOND))),
        }
        if look::section(ui, "Its numbers", &mut self.open[1]) {
            numbers(ui, &mapped);
        }
        self.shown = shown_of(planet);
    }
}

/// Its time of year, for warmth and rain: its year's, or a moment of it by a bar, the north's season and the south's then.
fn moment(ui: &mut egui::Ui, planet: &mut crate::planet::viewed::Viewed) {
    let kinds = ["Its year's".to_string(), "A moment of it".to_string()];
    if let Some(k) = pick(ui, ("planet moment", "Time of year"), &kinds, usize::from(planet.when.is_some()), Planet::HELP.part("Time of year")) {
        planet.when = (k == 1).then_some(planet.when.unwrap_or(0.25));
    }
    let Some(phase) = planet.when else { return };
    let season = |p: f64| ["spring", "summer", "autumn", "winter"][((p.rem_euclid(1.0) * 4.0).floor() as usize) % 4];
    let said = format!("the north's {}, the south's {}", season(phase), season(phase + 0.5));
    if let Some(to) = number(ui, "Its moment", (&format!("{:.0} %", 100.0 * phase), &said, look::TEXT), phase) {
        planet.when = Some(to.clamp(0.0, 0.999));
    }
    ui.label(RichText::new(said).font(look::read(0.8)).color(look::SECOND));
}

/// A step's key: its scale as a bar from its lowest to its highest, or its kinds each with its colour.
fn keyed(ui: &mut egui::Ui, key: Key) {
    look::heading(ui, "Its key");
    let rgb = |c: [u8; 3]| Color32::from_rgb(c[0], c[1], c[2]);
    match key {
        Key::Scale(stops, unit) => {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 0.9 * look::UNIT), Sense::hover());
            let (lo, hi) = (stops[0].0, stops[stops.len() - 1].0);
            let p = ui.painter();
            let n = 64;
            for k in 0..n {
                let v = lo + (hi - lo) * (k as f64 + 0.5) / n as f64;
                let x0 = r.left() + r.width() * k as f32 / n as f32;
                let x1 = r.left() + r.width() * (k + 1) as f32 / n as f32;
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(x0, r.top()), egui::pos2(x1 + 0.5, r.bottom())), 0.0, rgb(crate::planet::scaled(stops, v)));
            }
            let ends = format!("{} to {} {unit}", short(lo), short(hi));
            ui.label(RichText::new(ends).font(look::read(0.8)).color(look::SECOND));
        }
        Key::Kinds(kinds) => {
            for (c, words) in kinds {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(0.9 * look::UNIT, 0.9 * look::UNIT), Sense::hover());
                    ui.painter().rect_filled(r, 2.0, rgb(*c));
                    ui.label(RichText::new(*words).font(look::read(0.85)).color(look::TEXT));
                });
            }
        }
    }
}
fn short(v: f64) -> String {
    if v.abs() >= 1000.0 {
        format!("{:.0}", v)
    } else if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
    }
}

/// A world's name, as the editor's strip says it: its gate's world, or one of its system's planets or moons.
fn world_named(which: world::other_world::Which) -> String {
    use world::other_world::Body;
    match which.body {
        Body::Gate => format!("World {}", which.seed),
        Body::Planet(n) => format!("World {}, its planet {n}", which.seed),
        Body::Moon(_) => format!("World {}, a moon of its system", which.seed),
    }
}

/// The world's numbers its map is made from.
fn numbers(ui: &mut egui::Ui, mapped: &world::worlds::Mapped) {
    let (plan, map) = (&mapped.plan, &mapped.map);
    let land = &plan.ground.land;
    let rows = [
        ("Radius", format!("{:.0} km", map.radius_km)),
        ("Plates", if plan.ground.plates.is_empty() { "one crust".to_string() } else { format!("{}", plan.ground.plates.len()) }),
        ("Regime", words(&format!("{:?}", land.regime))),
        ("Sea", format!("{:.0} % of it", 100.0 * land.sea)),
        ("Highest ranges", format!("{:.0} m · its shields {:.0} m", land.peak, land.shield)),
        ("Colder a km up", format!("{:.1} °C", land.lapse)),
        ("Inner heat", format!("{:.2} the Earth's", plan.heat)),
        ("Gravity", format!("{:.2} g", plan.gravity)),
        ("Tropics", format!("{:.1}°", plan.tropics)),
        ("Winds' belts", format!("{}{}", plan.jets, if plan.retrograde { ", turning backwards" } else { "" })),
        ("Locked to its sun", if plan.sunward.is_some() { "yes".to_string() } else { "no".to_string() }),
        ("Its last ice age", format!("ice {:.0}° nearer the equator · its sea {:.0} m lower", plan.history.ice_reach, plan.history.sea_fall)),
        ("Its sea long stood", format!("{:.0} m over its mean", plan.history.long_sea)),
    ];
    for (a, b) in rows {
        fact(ui, a, &b, look::TEXT);
    }
}
