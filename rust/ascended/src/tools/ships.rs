//! The Spaceship editor (docs/ascended-editor-plan/12-the-spaceship-editor.md; the owner, 2026-12-27: "Have @[Tool - Ascended Editor] make us a Spaceship editor in the AE"): one ship at a
//! time, turned round by hand in the Model Viewer's own view, by pages. Its first page is its sheet (2026-12-29). Every ship there is (`sim::craft::ALL`) is in it.
use sim::craft::{ALL, Craft};
use ui::help::{Key, Page as Help, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, fact_helped, heads, pair, pick};
use crate::models::Model;
use crate::models::facts::Counted;
use crate::models::shown::Shown;
use crate::ships::flown::Flying;
use crate::ships::over::Drawn;
use crate::ships::sheet::{Row, Told, sheet, speeds_up};
use crate::ships::{Page, bars, from_its_eye, title};
use crate::tab::{Group, Host, Tab};
use crate::views::Shown as View;

mod numbers;
mod sound;

pub struct Ships {
    pub of: Craft,
    pub page: Page,
    pub shown: Shown,
    counted: Counted,
    flying: Flying,
    sound: sound::Page,
    numbers: numbers::Page,
}
impl Default for Ships {
    fn default() -> Ships {
        let mut s = Ships { of: Craft::Jumper, page: Page::default(), shown: Shown::default(), counted: Counted::default(), flying: Flying::default(), sound: Default::default(), numbers: Default::default() };
        s.look(Craft::Jumper, Page::default());
        s
    }
}
impl Ships {
    /// Another ship or another page: seen from where that page tells most, unless it is the view it had.
    pub fn look(&mut self, of: Craft, page: Page) {
        let same = self.shown.model == Model::of(of) && self.shown.view == page.view(of) && self.shown.from.is_none();
        (self.of, self.page) = (of, page);
        if !same {
            self.shown.look(Model::of(of), page.view(of));
        }
    }
}

/// A row of its sheet.
fn row(ui: &mut egui::Ui, r: &Row) {
    match (&r.told, r.help) {
        (Told::Two([a, b]), help) => pair(ui, r.name, [a, b], help),
        (Told::One(words), "") => fact(ui, r.name, words, look::TEXT),
        (Told::One(words), help) => fact_helped(ui, r.name, (words, look::TEXT), help),
        (Told::Show(words), help) => {
            let only = "In the show: the game's has none yet.";
            fact_helped(ui, r.name, (words, look::SECOND), &if help.is_empty() { only.to_string() } else { format!("{only} {help}") });
        }
    }
}
fn part(ui: &mut egui::Ui, name: &str, rows: &[Row]) {
    look::heading(ui, name);
    if rows.iter().any(|r| matches!(r.told, Told::Two(_))) {
        heads(ui, ["hovering", "flying"]);
    }
    rows.iter().for_each(|r| row(ui, r));
}

impl Tab for Ships {
    const NAME: &'static str = "Spaceship editor";
    const GROUP: Group = Group::Tools;
    const HELP: Help = Help {
        about: "The ships one flies, one at a time: what each is, how it sounds, how it flies, its seats, how it is seen from outside.",
        parts: &[
            Part { name: "Ship", does: "Every ship of the game, each by its own numbers." },
            Part {
                name: "Page",
                does: "What of it is told: its specs; its sound; how it flies; its seats and its pilot's eye; how it is seen from outside. What a page tells of is drawn over the ship.",
            },
            Part {
                name: "Specs",
                does: "Its sheet, by the game's own figures: how fast it goes, speeds up, slows and turns is flown by the game's own rules near flat ground. What is dim is the show's: the game's ship has none of it yet.",
            },
            Part {
                name: "Sound",
                does: "The ship heard alone, from inside or from outside, doing what you pick; the world is silent meanwhile. Each bar changes one thing you hear, once it is let go of. Saved, it is the game's once that is built again.",
            },
            Part {
                name: "Flight, From outside",
                does: "A bar for each thing that may be moved. Fly it: you are in its pilot's seat in the World's view, and it goes by the bars at once. An amber figure is not what is saved: click it to have that back. Saved for the game, both pages at once.",
            },
        ],
        keys: &[
            Key { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns round it" },
            Key { key: "Right mouse", verb: Verb::Hold, does: "In its view: slides it, up and down too" },
            Key { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Ships {
        host.views.want_ship();
        let mut s = Ships::default();
        let word = |name: &str| kept.and_then(|k| k.get(name)).and_then(serde_json::Value::as_str);
        let of = word("ship").and_then(Craft::keyed).unwrap_or(s.of);
        let page = Page::ALL.into_iter().find(|p| word("page") == Some(p.name())).unwrap_or(s.page);
        s.look(of, page);
        s.shown.arrived();
        s
    }
    fn kept(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({ "ship": self.of.spec().key, "page": self.page.name() }))
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "The ship");
        host.views.ship_tried.begins(host.root);
        // (Its figures are moved beside the World's view too, where it is flown by them.)
        let there = host.views.shown == View::Ship;
        if !there {
            if look::button(ui, "Show the ship", true, false).clicked() {
                host.views.want_ship();
            }
            if host.views.shown != View::World || !self.page.moves() {
                return;
            }
        }
        let ships = ALL.map(title);
        if let Some(k) = pick(ui, ("ships ship", "Ship"), &ships, self.of.number(), Ships::HELP.part("Ship")) {
            self.look(ALL[k], self.page);
        }
        let pages = Page::ALL.map(|p| p.name().to_string());
        if let Some(k) = pick(ui, ("ships page", "Page"), &pages, Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0), Ships::HELP.part("Page")) {
            self.look(self.of, Page::ALL[k]);
            if !there && !self.page.moves() {
                host.views.want_ship();
            }
        }
        self.counted.beat(self.of, host.pool);
        let tried = &host.views.ship_tried;
        if !tried.held {
            self.flying.beat(self.of, &tried.of(self.of).flight, host.pool);
        }
        self.page(ui, host);
        if let Some(view) = host.views.round(View::Ship) {
            self.shown.beat(view);
            let stands = self.shown.stands(view);
            // (From its own eye nothing is drawn over it: it would be before that eye.)
            let drawn = stands.filter(|_| self.shown.from.is_none()).map(|s| Drawn::of(self.page, self.of, s, self.counted.holds));
            host.views.over_ship = drawn.unwrap_or_default();
        }
    }
}
impl Ships {
    fn page(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        match self.page {
            Page::Specs => {
                let by = host.views.ship_tried.of(self.of);
                sheet(self.of, by, self.counted.flying(), self.flying.goes.as_ref()).iter().for_each(|(name, rows)| part(ui, name, rows));
            }
            Page::Sound => {
                host.views.ship_page = true;
                self.sound.ui(ui, &mut host.views.ship_heard, self.of, host.root);
            }
            Page::Flight => {
                numbers::Page::flies(ui, host, self.of, false);
                let tried = &mut host.views.ship_tried;
                part(ui, "So it goes", &speeds_up(&tried.of(self.of).flight, self.flying.goes.as_ref()));
                self.numbers.ui(ui, tried, self.of, (&bars::FLIGHT, host.root));
            }
            Page::Seats => {
                look::heading(ui, "Its seats");
                for (k, p) in self.of.seats().iter().enumerate() {
                    let side = if p.hips[0].abs() < 0.1 {
                        "in the middle"
                    } else if p.hips[0] > 0.0 {
                        "to port"
                    } else {
                        "to starboard"
                    };
                    let name = p.name.trim_start_matches("Sit in the ").trim_start_matches("Sit on the ").trim_end_matches(" seat").trim_end_matches("\u{2019}s");
                    fact(ui, &format!("{}", k + 1), &format!("{}, {side}", name[..1].to_uppercase() + &name[1..]), look::TEXT);
                }
                buttons(ui, |ui| {
                    if look::button(ui, "From the pilot's eye", true, self.shown.from.is_some()).clicked() {
                        match self.shown.from {
                            None => self.shown.look_from(from_its_eye(self.of)),
                            Some(_) => self.shown.look(Model::of(self.of), self.page.view(self.of)),
                        }
                    }
                });
            }
            Page::Outside => {
                numbers::Page::flies(ui, host, self.of, true);
                self.numbers.ui(ui, &mut host.views.ship_tried, self.of, (&bars::OUTSIDE, host.root));
            }
        }
    }
}
