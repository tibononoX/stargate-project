//! The Planet Viewer (docs/ascended-editor-plan/05-the-planet-viewer.md; the owner, 2026-12-22: "a modernized, up to date with Rust version planet
//! viewer (to see the different layers and map generating a planet, all the steps basically)"): the world opened, its map step by step as the Rust map
//! makes it, drawn in the View (`planet::viewed`), flat or a globe; its step's key, the numbers that made it, what is under the pointer. A viewer:
//! nothing it does is saved, nothing of the game changed.
use egui::{Color32, RichText, Sense, vec2};
use ui::help::{Key as HelpKey, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, number, pick, stepped, ticks, words};
use crate::planet::lit::{HEIGHTS, STAR};
use crate::planet::tried::{AGE, DAY, ECCENTRICITY, RADIUS, REGIMES, Tried};
use crate::planet::underfoot::{ACROSS, Seen};
use crate::planet::viewed::Viewed;
use crate::planet::{Key, Step};
use crate::tab::{Group, Host, Tab};

pub struct Planet {
    open: [bool; 2],
    /// The numbers set by hand, of which world (`tried`).
    hand: Option<(world::worlds::Which, Tried)>,
    /// How it was last shown (`shown_of`): kept for next time.
    shown: serde_json::Value,
}

/// How the planet is shown, as kept: its step, flat or a globe, how near, its rivers' lines, its moment of the year.
pub fn shown_of(p: &Viewed) -> serde_json::Value {
    serde_json::json!({ "step": p.step.name(), "globe": p.look.globe, "near": p.look.near, "rivers": p.rivers, "when": p.when, "level": p.held, "star": p.star })
}
/// And shown so again, within its bounds.
pub fn shown_as(p: &mut Viewed, k: &serde_json::Value) {
    p.step = Step::ALL.into_iter().find(|s| k.get("step").and_then(|v| v.as_str()) == Some(s.name())).unwrap_or(p.step);
    p.look.globe = k.get("globe").and_then(serde_json::Value::as_bool).unwrap_or(true);
    p.look.near = k.get("near").and_then(serde_json::Value::as_f64).unwrap_or(1.0).clamp(crate::planet::drawn::NEAR[0], crate::planet::drawn::NEAR[1]);
    p.rivers = k.get("rivers").and_then(serde_json::Value::as_bool).unwrap_or(false);
    p.held = k.get("level").and_then(serde_json::Value::as_u64).map(|l| l.clamp(1, 4) as u32);
    p.when = k.get("when").and_then(serde_json::Value::as_f64).map(|w| w.clamp(0.0, 0.999));
    let star = |n: usize| k.get("star").and_then(|v| v.get(n)).and_then(serde_json::Value::as_f64);
    p.star = [star(0).unwrap_or(STAR[0]).clamp(HEIGHTS[0], HEIGHTS[1]), star(1).unwrap_or(STAR[1]).rem_euclid(360.0)];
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
                name: "Its star",
                does: "For its relief by a low star: how high that star stands over the ground, 2 to 60°, and on which side, from its north by its east. It is set by hand, the same all over: not its own star's place now.",
            },
            Part {
                name: "Shown at",
                does: "Nearer, once it rests, it is drawn again from its map's own finer tiles (four levels, down to some half a km a cell) or its plates worked out again at each pixel: the level shown.",
            },
            Part {
                name: "Its level",
                does: "Which of its map's levels is drawn nearer: as fine as its pixels show, or one of the four held, the same view at each (more than 96 squares in view: a coarser one).",
            },
            Part {
                name: "In view by level",
                does: "For its coast by level: how much of the view is land, its sea under 25 m deep, its shelves to 200 m and deeper, at each level to the one shown, side by side.",
            },
            Part {
                name: "Pages made",
                does: "For its land from afar: how many of its pages the world's view has made, by size from the coarsest (six along a face of its cube) to the finest (96). They are made as that view sees them from high up, 512 at most at once.",
            },
            Part { name: "Its key", does: "What the step's colours mean." },
            Part {
                name: "Its numbers by hand",
                does: "Its seed, its star's age, its size (at its density: its gravity with it), its turn, its orbit's eccentricity and its crust's regime set by hand: its map made again from them, as the game makes a world's, shown in place of its own till The world's own. Nothing of the game changes.",
            },
            Part {
                name: "Under the pointer",
                does: "The place under the pointer, its latitude and longitude as --at reads them, its cell, and what each step left there: the step's own first.",
            },
            Part {
                name: "Its ground underfoot",
                does: "The ground one walks on round the place clicked on the planet, a square 0.5 to 5 km wide, read point by point by the game's own rule: its gullies, ledges and fans by a low star (set as for its relief); what made it: soil, loose stones where it is too steep for soil, a hard layer's cliff and what fell from it; or how wet its water keeps it. Of the world's own map, not of one made by hand.",
            },
            Part {
                name: "Its numbers",
                does: "The world's numbers its map is made from: its share of sea, its highest ranges, its inner heat, its gravity, its tropics, its winds' belts.",
            },
        ],
        keys: &[
            HelpKey { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns the globe, or scrolls the flat map round" },
            HelpKey { key: "Left mouse", verb: Verb::Press, does: "In its view: reads the ground underfoot there" },
            HelpKey { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Planet {
        host.views.want_planet();
        if let (Some(p), Some(k)) = (&mut host.views.planet, kept) {
            shown_as(p, k);
        }
        let shown = host.views.planet.as_ref().map_or(serde_json::Value::Null, shown_of);
        Planet { open: kept.and_then(|v| serde_json::from_value(v.get("open")?.clone()).ok()).unwrap_or([true; 2]), shown, hand: None }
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
        match planet.tried {
            Some(_) => fact(ui, "World", &format!("{} · its map made by hand", world_named(mapped.facts.which)), look::AMBER),
            None => fact(ui, "World", &world_named(mapped.facts.which), look::TEXT),
        }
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
        if planet.step == Step::Lit {
            starred(ui, planet);
        }
        if planet.step.finer() && !planet.step.paged() {
            levelled(ui, planet, mapped.map.radius_km);
        }
        let level = planet.level();
        let km = world::tiles::cell_km(level, mapped.map.radius_km);
        let finer = if level == 0 { format!("its map's cells, {km:.0} km") } else { format!("its level {level}'s cells, {km:.1} km") };
        match planet.pages.as_ref().filter(|_| planet.step.paged()) {
            Some(pages) => {
                let each = pages.many().iter().zip(world::pieces::afar::ACROSS).map(|(n, across)| format!("{n} of {}", 6 * across * across)).collect::<Vec<_>>();
                fact(ui, "Pages made", &each.join(" · "), if pages.many().iter().all(|n| *n == 0) { look::AMBER } else { look::TEXT });
            }
            None => fact(ui, "Shown at", &finer, if level == 0 { look::TEXT } else { look::CYAN }),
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
        shared(ui, planet);
        look::heading(ui, "Under the pointer");
        match planet.told() {
            Some(lines) => lines.iter().for_each(|(a, b)| fact(ui, a, b, look::TEXT)),
            None => drop(ui.label(RichText::new("nothing: the pointer is off the planet").font(look::read(0.85)).color(look::SECOND))),
        }
        if planet.tried.is_none() {
            underfoot(ui, planet, host.pool, world.flown.over.place());
        }
        if look::section(ui, "Its numbers", &mut self.open[1]) {
            numbers(ui, &mapped);
        }
        if look::section(ui, "Its numbers by hand", &mut self.open[0]) {
            self.by_hand(ui, planet, host.pool);
        }
        self.shown = shown_of(planet);
    }
}

impl Planet {
    /// Its numbers set by hand: its map made again from them on the pool (`planet::tried`), shown in place of the world's own till "The world's
    /// own"; amber where they are not the world's.
    fn by_hand(&mut self, ui: &mut egui::Ui, planet: &mut Viewed, pool: &base::jobs::Pool) {
        let Some(own) = planet.own_facts() else { return };
        let (which, world) = (own.which, Tried::of(own));
        let mut t = self.hand.filter(|(w, _)| *w == which).map_or_else(|| planet.tried.unwrap_or(world), |(_, t)| t);
        let colour = |differs: bool| if differs { look::AMBER } else { look::TEXT };
        let help = |name: &str| Planet::HELP.part(name).to_string();
        if let Some(by) = stepped(ui, "Its seed", &t.seed.to_string(), &help("Its numbers by hand")) {
            t.seed = t.seed.wrapping_add_signed(by as i32);
        }
        let share = |v: f64, [lo, hi]: [f64; 2]| (v - lo) / (hi - lo);
        let from = |s: f64, [lo, hi]: [f64; 2]| lo + s * (hi - lo);
        if let Some(s) = number(ui, "Its star's age", (&format!("{:.1} Gyr", t.age), "its world's own", colour(t.age != world.age)), share(t.age, AGE)) {
            t.age = from(s, AGE);
        }
        let km = own.body.radius_km / own.body.radius.max(1e-6) * t.radius;
        if let Some(s) =
            number(ui, "Its size", (&format!("{:.2}", t.radius), &format!("{km:.0} km; the Earth's radius 1"), colour(t.radius != world.radius)), share(t.radius, RADIUS))
        {
            t.radius = from(s, RADIUS);
        }
        let log = |v: f64| (v / DAY[0]).ln() / (DAY[1] / DAY[0]).ln();
        if let Some(s) = number(ui, "Its turn", (&format!("{:.0} h", t.day_hours), "its own turn, not the game's day", colour(t.day_hours != world.day_hours)), log(t.day_hours)) {
            t.day_hours = DAY[0] * (DAY[1] / DAY[0]).powf(s);
        }
        let figure = format!("{:.2}", t.eccentricity);
        let e = (figure.as_str(), "how oval its orbit is", colour(t.eccentricity != world.eccentricity));
        if let Some(s) = number(ui, "Its orbit", e, share(t.eccentricity, ECCENTRICITY)) {
            t.eccentricity = from(s, ECCENTRICITY);
        }
        let names: Vec<String> = REGIMES.iter().map(|(_, n)| n.to_string()).collect();
        let at = REGIMES.iter().position(|(r, _)| *r == t.regime).unwrap_or(0);
        if let Some(k) = pick(ui, ("planet regime", "Its crust"), &names, at, "How its crust moves: in plates, as one lid, by heat pipes; an icy shell; none, its heat gone.") {
            t.regime = REGIMES[k].0;
        }
        let making = planet.making();
        buttons(ui, |ui| {
            if look::button(ui, "Make its map", making.is_none() && Some(t) != planet.tried, false).clicked() {
                planet.try_numbers(pool, t);
            }
            if look::button(ui, "Another seed", making.is_none(), false).clicked() {
                t.seed = crate::editor::seed::rolled(u64::from(t.seed), 1);
                planet.try_numbers(pool, t);
            }
            if look::button(ui, "The world's own", planet.tried.is_some() || making.is_some(), false).clicked() {
                (t, self.hand) = (world, None);
                planet.own_map();
            }
        });
        if making.is_some() {
            ui.label(RichText::new("making its map…").font(look::read(0.85)).color(look::AMBER));
        }
        self.hand = Some((which, t.bounded()));
    }
}

/// The ground underfoot round the place clicked: its picture, what of it is seen, how wide it is, its figures.
fn underfoot(ui: &mut egui::Ui, planet: &mut Viewed, pool: &base::jobs::Pool, placed: &std::sync::Arc<world::worlds::Placed>) {
    look::heading(ui, "Its ground underfoot");
    if planet.under.at.is_none() {
        ui.label(RichText::new("click a place on the planet").font(look::read(0.85)).color(look::SECOND));
        return;
    }
    let help = Planet::HELP.part("Its ground underfoot");
    let seen: Vec<String> = Seen::ALL.iter().map(|s| s.name().to_string()).collect();
    if let Some(k) = pick(ui, ("planet ground seen", "Seen"), &seen, planet.under.seen, help) {
        planet.under.seen = k;
    }
    let wide: Vec<String> = ACROSS.iter().map(|km| format!("{km} km")).collect();
    if let Some(k) = pick(ui, ("planet ground wide", "How wide"), &wide, planet.under.across, help) {
        planet.under.across = k;
    }
    if planet.step != Step::Lit {
        starred(ui, planet);
    }
    if let Some(t) = planet.under.beat(ui.ctx(), pool, placed, planet.star) {
        let side = ui.available_width().min(26.0 * look::UNIT);
        let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
        ui.painter().image(t, r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
    if planet.under.reading() {
        ui.label(RichText::new("reading its ground…").font(look::read(0.85)).color(look::AMBER));
    }
    if let Some(square) = &planet.under.square {
        square.told().iter().for_each(|(a, b)| fact(ui, a, b, look::TEXT));
        keyed(ui, Key::Kinds(Seen::ALL[planet.under.seen].key()));
    }
}
/// Which of its map's levels is drawn nearer.
fn levelled(ui: &mut egui::Ui, planet: &mut Viewed, radius_km: f64) {
    let km = |l: u32| world::tiles::cell_km(l, radius_km);
    let mut names = vec!["As near as it is".to_string()];
    names.extend((1..=world::tiles::finest(radius_km)).map(|l| format!("Level {l} · {:.1} km", km(l))));
    let at = planet.held.map_or(0, |l| l as usize).min(names.len() - 1);
    if let Some(k) = pick(ui, ("planet level", "Its level"), &names, at, Planet::HELP.part("Its level")) {
        planet.held = (k > 0).then_some(k as u32);
    }
}
/// How much of the view is land, shallows and shelves at each level, side by side.
fn shared(ui: &mut egui::Ui, planet: &Viewed) {
    if planet.step != Step::Coast || planet.shares.is_empty() || planet.level() == 0 {
        return;
    }
    look::heading(ui, "In view by level");
    let kinds = ["Land", "Under 25 m", "To 200 m", "Deeper"];
    for (k, name) in kinds.into_iter().enumerate() {
        let each: Vec<String> = planet.shares.iter().map(|s| format!("{:.1}", 100.0 * s[k])).collect();
        fact(ui, name, &format!("{} %", each.join(" · ")), look::TEXT);
    }
}

/// Where its star stands, for its relief lit: how high, on which side.
fn starred(ui: &mut egui::Ui, planet: &mut Viewed) {
    let [up, side] = planet.star;
    let sides = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"].map(|s| format!("In its {s}"));
    if let Some(k) = pick(ui, ("planet star", "Its star"), &sides, (side / 45.0).round() as usize % 8, Planet::HELP.part("Its star")) {
        planet.star[1] = 45.0 * k as f64;
    }
    let figure = format!("{up:.0}°");
    if let Some(s) = number(ui, "How high", (&figure, "over the ground", look::TEXT), (up - HEIGHTS[0]) / (HEIGHTS[1] - HEIGHTS[0])) {
        planet.star[0] = (HEIGHTS[0] + s.clamp(0.0, 1.0) * (HEIGHTS[1] - HEIGHTS[0])).round();
    }
}
/// Its time of year, for warmth and rain: its year's, or a moment of it by a bar, the north's season and the south's then.
fn moment(ui: &mut egui::Ui, planet: &mut Viewed) {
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
