//! The Planet Viewer (docs/ascended-editor-plan/05-the-planet-viewer.md; the owner, 2026-12-22: "a modernized, up to date with Rust version planet
//! viewer (to see the different layers and map generating a planet, all the steps basically)"): the world opened, its map step by step as the Rust map
//! makes it, drawn in the View (`planet::viewed`), flat or a globe; its step's key, the numbers that made it, what is under the pointer. A viewer:
//! nothing it does is saved, nothing of the game changed.
use egui::{Color32, RichText, Sense, vec2};
use ui::help::{Key as HelpKey, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, pick, words};
use crate::planet::{Key, Step};
use crate::tab::{Group, Host, Tab};

pub struct Planet {
    open: [bool; 2],
    /// Its step and whether a globe, as last shown: kept for next time.
    step: Step,
    globe: bool,
}

impl Tab for Planet {
    const NAME: &'static str = "Planet Viewer";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The world opened, its map step by step as the Rust game makes it, from its cells and plates to its covers: flat or a globe, in the View. A viewer: nothing it does is saved.",
        parts: &[
            Part { name: "Step", does: "Which step of its making: each as the map the game made for the world keeps it, in the order it is made." },
            Part { name: "Shown", does: "Flat, its longitudes across, scrolled round by the mouse held; or a globe, turned by it. The wheel brings it nearer." },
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
            p.step = Step::ALL.into_iter().find(|s| k.get("step").and_then(|v| v.as_str()) == Some(s.name())).unwrap_or(p.step);
            p.look.globe = k.get("globe").and_then(serde_json::Value::as_bool).unwrap_or(true);
        }
        let (step, globe) = host.views.planet.as_ref().map_or((Step::Sea, true), |p| (p.step, p.look.globe));
        Planet { open: kept.and_then(|v| serde_json::from_value(v.get("open")?.clone()).ok()).unwrap_or([true; 2]), step, globe }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({ "open": self.open, "step": self.step.name(), "globe": self.globe }))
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
        let names: Vec<String> = Step::ALL.iter().map(|s| s.name().to_string()).collect();
        let at = Step::ALL.iter().position(|s| *s == planet.step).unwrap_or(0);
        if let Some(k) = pick(ui, ("planet step", "Step"), &names, at, planet.step.how()) {
            planet.step = Step::ALL[k];
        }
        let shown = ["Flat".to_string(), "A globe".to_string()];
        if let Some(k) = pick(ui, ("planet shown", "Shown"), &shown, usize::from(planet.look.globe), Planet::HELP.part("Shown")) {
            planet.look.globe = k == 1;
        }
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
        (self.step, self.globe) = (planet.step, planet.look.globe);
    }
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
    ];
    for (a, b) in rows {
        fact(ui, a, &b, look::TEXT);
    }
}
