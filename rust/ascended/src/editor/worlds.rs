//! The Worlds tab (docs/ascended-editor-plan/02-the-program.md §3, phase A3): what the world's view can open in place, as the gate's trip opens
//! a world (`Flown::open`): the 183 canon worlds, the bodies of the system one is in that have ground, a seed typed as `--world` takes it with a
//! place as `--at`, and the world where the game was last (`resume.txt`, read, never written). No frame waits: the world one is on is drawn
//! till the one asked is ready; "busy" while there is no room for one more.
use base::jobs::{Asked, Need, State};
use rules::canon::CANON;
use ui::help::{Key, Page, Part, Verb};
use ui::look;
use world::worlds::{Facts, Which};

use crate::tab::{Group, Host, Tab};

/// A world one may open: its name, which it is.
type Listed = Vec<(String, Which)>;

pub struct Worlds {
    /// This system's bodies that have ground, for the seed they were asked of, as they are counted on the pool.
    asked: Option<(u32, Asked<Listed>)>,
    bodies: Option<(u32, Listed)>,
    /// A seed typed ("3000", "3000,2", "3000,planet-3000-3-moon-1"), a place typed ("latitude, longitude"), the canon worlds' filter.
    seed: String,
    at: String,
    find: String,
    /// The last word said: what was asked, and whether it was refused.
    said: Option<(String, bool)>,
    /// Where the game was last, as `--world` names it.
    resumed: Option<String>,
}

/// The bodies of a seed's system that have ground: its gate's world, its planets, its moons, each by its name on the system's map.
pub fn bodies_of(seed: u32) -> Listed {
    let Some(f) = Facts::new(Which::gate(seed)) else { return Vec::new() };
    let map = f.bodies_of(&f.home);
    (0..map.bodies.len())
        .filter_map(|k| {
            let which = Which::of_map(seed, &map, k)?;
            Facts::new(which)?;
            let b = &map.bodies[k];
            let name = if which == Which::gate(seed) { format!("{} (its gate's)", b.name.unwrap_or(&b.id)) } else { b.name.unwrap_or(&b.id).to_string() };
            Some((name, which))
        })
        .collect()
}

impl Worlds {
    /// The world's view asked to open `which` (at `on`): said, refused or not.
    fn open(&mut self, host: &mut Host<'_>, (name, which): (&str, Which), on: Option<[f64; 2]>) {
        let done = host.views.world.flown.open(which, on, host.pool);
        self.said = Some(if done { (format!("Opening {name}…"), false) } else { (format!("{name}: busy, or no ground to stand on"), true) });
        host.views.shown = crate::views::Shown::World;
    }
}

impl Tab for Worlds {
    const NAME: &'static str = "Worlds";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "Any world opened in place in the view, as the gate's trip opens one: the canon worlds, this system's, a seed, where the game was.",
        parts: &[
            Part { name: "Now", does: "The world the view runs, and the one being opened: the old one drawn till the new one is ready, no frame waits." },
            Part { name: "This system", does: "The bodies of the system one is in that have ground: its gate's world, its planets, its moons." },
            Part {
                name: "A seed",
                does: "A world by its seed, as --world takes it: 3000, 3000,2 for its third planet, 3000,planet-3000-3-moon-1 for a moon; a place as --at, latitude and longitude.",
            },
            Part { name: "Canon worlds", does: "The show's 183 worlds, by name, filtered as one types." },
            Part { name: "Where the game was", does: "The world of rust/resume.txt, read, never written: the eye at its start." },
        ],
        keys: &[Key { key: "Open", verb: Verb::Press, does: "The world opened in place, the eye 60 m over its gate, flying" }],
    };

    fn opened(host: &mut Host<'_>, _: Option<&serde_json::Value>) -> Worlds {
        let resumed = std::fs::read_to_string(host.root.join(desk::resume::FILE)).ok().and_then(|t| desk::resume::Resume::read(&t)).map(|r| r.world);
        Worlds { asked: None, bodies: None, seed: String::new(), at: String::new(), find: String::new(), said: None, resumed }
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let flown = &host.views.world.flown;
        let (now, opening) = (flown.which(), flown.opening());
        // (This system's bodies, counted again on the pool for a new system.)
        if self.bodies.as_ref().is_none_or(|b| b.0 != now.seed) && self.asked.as_ref().is_none_or(|a| a.0 != now.seed) {
            let seed = now.seed;
            self.asked = Some((seed, host.pool.ask(Need::Ahead, move |_| bodies_of(seed))));
        }
        if let Some((seed, a)) = &mut self.asked
            && let State::Done(list) = a.take()
        {
            (self.bodies, self.asked) = (Some((*seed, list)), None);
        }
        if opening.is_some() || self.asked.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        look::heading(ui, "Now");
        row(ui, "World", &host.views.world.here().world, look::CYAN);
        match (opening, &self.said) {
            (Some(w), _) => row(ui, "Opening", &format!("seed {}, {:?}…", w.seed, w.body), look::AMBER),
            (None, Some((words, true))) => row(ui, "Refused", words, look::AMBER),
            _ => {}
        }
        self.system(ui, host);
        self.typed(ui, host);
        self.canon(ui, host);
    }
}

impl Worlds {
    fn system(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "This system");
        let Some((_, list)) = &self.bodies else {
            row(ui, "Counting its bodies…", "", look::SECOND);
            return;
        };
        let now = host.views.world.flown.which();
        let shown = list.iter().find(|(_, w)| *w == now).map_or("Another system's world", |(n, _)| n.as_str());
        let mut asked = None;
        let list_of = egui::ComboBox::from_id_salt("system").selected_text(shown).width(ui.available_width()).height(24.0 * look::UNIT);
        look::dropped(ui, list_of, |ui| {
            for (name, which) in list {
                if ui.selectable_label(*which == now, name).clicked() && *which != now {
                    asked = Some((name.clone(), *which));
                }
            }
        });
        if let Some((name, which)) = asked {
            self.open(host, (&name, which), None);
        }
        if let Some(r) = self.resumed.clone() {
            look::heading(ui, "Where the game was");
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&r).font(look::strong(0.95)).color(look::TEXT));
                if look::button(ui, "Open", true, false).clicked()
                    && let Some(which) = desk::told::which(&r)
                {
                    self.open(host, (&r, which), None);
                }
            });
        }
    }

    fn typed(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        ui.horizontal(|ui| {
            look::heading(ui, "A seed");
            look::help(ui, Worlds::HELP.part("A seed"));
        });
        let field =
            |ui: &mut egui::Ui, text: &mut String, hint: &str| ui.add(egui::TextEdit::singleline(text).hint_text(hint).font(look::read(0.95)).desired_width(9.0 * look::UNIT));
        let mut go = false;
        ui.horizontal(|ui| {
            go |= field(ui, &mut self.seed, "3000,2").lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            go |= field(ui, &mut self.at, "latitude, longitude").lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            go |= look::button(ui, "Open", true, false).clicked();
        });
        if !go {
            return;
        }
        let on = place_of(&self.at);
        match desk::told::which(self.seed.trim()) {
            Some(which) if on.is_some() || self.at.trim().is_empty() => {
                let name = self.seed.trim().to_string();
                self.open(host, (&name, which), on);
            }
            _ => self.said = Some((format!("{} {}: not a seed, or not a place", self.seed.trim(), self.at.trim()), true)),
        }
    }

    fn canon(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "Canon worlds");
        let now = host.views.world.flown.which();
        let find = self.find.to_lowercase();
        let found: Vec<_> = CANON.iter().filter(|c| find.is_empty() || c.name.to_lowercase().contains(&find)).collect();
        let shown = CANON.iter().find(|c| Which::gate(c.seed) == now).map_or_else(|| format!("{} worlds", found.len()), |c| c.name.to_string());
        let mut asked = None;
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.find).hint_text("Find").font(look::read(0.95)).desired_width(6.0 * look::UNIT));
            let list_of = egui::ComboBox::from_id_salt("canon").selected_text(shown).width(ui.available_width()).height(24.0 * look::UNIT);
            look::dropped(ui, list_of, |ui| {
                for c in &found {
                    let which = Which::gate(c.seed);
                    let r = ui.selectable_label(which == now, c.name);
                    if r.hovered() {
                        look::tell(ui, c.name, c.about.unwrap_or(c.address));
                    }
                    if r.clicked() && which != now {
                        asked = Some((c.name, which));
                    }
                }
            });
        });
        if let Some((name, which)) = asked {
            self.open(host, (name, which), None);
        }
    }
}

/// A place typed as `--at` takes it: latitude, then longitude, degrees. None: not one.
pub fn place_of(text: &str) -> Option<[f64; 2]> {
    let (a, b) = text.split_once(',')?;
    let (lat, lon): (f64, f64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)).then_some([lat, lon])
}

fn row(ui: &mut egui::Ui, name: &str, value: &str, colour: egui::Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(name).font(look::read(0.9)).color(look::SECOND));
        ui.label(egui::RichText::new(value).font(look::strong(0.95)).color(colour));
    });
}
