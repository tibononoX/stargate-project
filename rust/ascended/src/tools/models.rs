//! The Model Viewer (docs/ascended-editor-plan/06-the-model-viewer.md; the owner, 2026-12-22: "Port the 3D viewer model into the new AE"): the game's
//! own gate, DHD, jumper, man, rocks and small plants, one at a time, turned round by hand in a view of their own, seen from named sides, before
//! nothing or by the gate, lit by a lamp or their world; each one's states. A viewer: nothing it does is saved, nothing of the game changed.
use sim::craft::Craft;
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, number, pick, ticks};
use crate::models::facts::{Counted, of};
use crate::models::shown::{BEFORE, LIGHTS, Shown};
use crate::models::{Model, kinds};
use world::moment::ship_aged::AGES;
use world::moment::ship_worn::SHOWN;
use crate::tab::{Group, Host, Tab};

#[derive(Default)]
pub struct Models {
    pub shown: Shown,
    counted: Counted,
}

/// How it is shown, as kept: its model, its view, its kind, what is before it, its light.
pub fn kept_of(s: &Shown) -> serde_json::Value {
    serde_json::json!({ "model": s.model.name(), "view": s.model.views()[s.view].name, "kind": forms::things::name(s.kind), "before": s.before,
        "spins": s.spins, "light": s.light, "lamp": s.lamp })
}
/// And shown so again: what is not there as at first.
pub fn shown_as(s: &mut Shown, k: &serde_json::Value) {
    let word = |name: &str| k.get(name).and_then(serde_json::Value::as_str);
    let place = |name: &str, or: usize, most: usize| k.get(name).and_then(serde_json::Value::as_u64).map_or(or, |v| (v as usize).min(most));
    let model = Model::ALL.into_iter().find(|m| word("model") == Some(m.name())).unwrap_or(s.model);
    s.kind = forms::things::KINDS.iter().position(|n| word("kind") == Some(n)).unwrap_or(s.kind);
    (s.before, s.light) = (place("before", s.before, BEFORE.len() - 1), place("light", s.light, LIGHTS.len() - 1));
    s.spins = k.get("spins").and_then(serde_json::Value::as_bool).unwrap_or(s.spins);
    if let Some(l) = k.get("lamp").and_then(|l| serde_json::from_value::<[f64; 2]>(l.clone()).ok()) {
        s.lamp = [l[0].clamp(-180.0, 180.0), l[1].clamp(5.0, 90.0)];
    }
    let view = model.views().iter().position(|v| word("view") == Some(v.name)).unwrap_or(0);
    s.look(model, view);
    s.arrived();
}

fn names<T: ToString>(all: &[T]) -> Vec<String> {
    all.iter().map(ToString::to_string).collect()
}

impl Tab for Models {
    const NAME: &'static str = "Model Viewer";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The game's own models, one at a time, turned round by hand and seen from any side, in a view of its own. Trees and cacti are in the Nature Viewer.",
        parts: &[
            Part {
                name: "Model",
                does: "The gate, its DHD, the puddle jumper, the Tel'tak, the man, or one of the rocks and small plants, as the game draws them by the gate of the world opened.",
            },
            Part { name: "Kind", does: "Which rock or small plant, of those the world opened has, by the name its number has in the rules of the land. Each is its world's own, at the middle of its sizes there. The Nature Viewer shows them by family, with their forms." },
            Part { name: "Seen", does: "Sides to see it from; some of the ships' put out the part they show. Back to it: the eye there again." },
            Part { name: "Before", does: "Nothing, dark or pale, or the world round its gate, where all of them stand." },
            Part {
                name: "Light",
                does: "A lamp in place of the sun's light: going along with the eye, a little to its left, or held where it is turned; or the world's own, at the day bar's hour.",
            },
            Part {
                name: "The jumper",
                does: "Each part goes out and in in its own time, as in the game. Its pods out, it flies. The game has no way yet to put its weapon bays out: only here. Its lamps give less by day, as in the game.",
            },
            Part {
                name: "The Tel'tak",
                does: "Its wings out, it flies; set down, they slide up into it, the fore half into the aft one. Its landing gear out, its skids come down, then the panels of both its sides slide aft; its hatch comes out to starboard once they are out of its way, then its leaves part, and it is in again before they slide back. Inside, its hold has a door. In the game it stands by the gate, on its skids.",
            },
            Part { name: "Worn by", does: "The marks a ship bears of a place it stood in, and how much of them. In the game they come with time where it stands, and go in twelve hours at the most." },
            Part { name: "Its age", does: "The marks a ship keeps for good: its paint faded, its edges rubbed, old stains, scratches. In the game each begins with a few of its own, and they grow as it flies, stands and strikes things." },
            Part { name: "Level", does: "The ship's level of detail: by its size on the screen, as in the game, or one of its four, whatever its size." },
            Part { name: "The gate", does: "Its chevrons lit, the ninth its top one; its ring turned; its top chevron's parts gear as it locks. The Rust game has no iris yet." },
        ],
        keys: &[
            Key { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns round it" },
            Key { key: "Right mouse", verb: Verb::Hold, does: "In its view: slides it, up and down too" },
            Key { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
            Key { key: "W A S D", verb: Verb::Press, does: "In its view: slides the spot looked at; the arrows turn" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Models {
        host.views.want_models();
        let mut m = Models::default();
        if let Some(k) = kept {
            shown_as(&mut m.shown, k);
        }
        m
    }

    fn kept(&self) -> Option<serde_json::Value> {
        Some(kept_of(&self.shown))
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "The model");
        if host.views.shown != crate::views::Shown::Models {
            if look::button(ui, "Show the models", true, false).clicked() {
                host.views.want_models();
            }
            return;
        }
        let s = &mut self.shown;
        let at = Model::ALL.iter().position(|m| *m == s.model).unwrap_or(0);
        if let Some(k) = pick(ui, ("models model", "Model"), &names(&Model::ALL.map(Model::name)), at, Models::HELP.part("Model")) {
            s.look(Model::ALL[k], 0);
        }
        if s.model == Model::Thing
            && let Some(view) = &host.views.models
        {
            let all = kinds(view);
            let words: Vec<String> = all.iter().map(|k| k.1.clone()).collect();
            let at = all.iter().position(|k| k.0 == s.kind);
            // (One this world has none of: its first in its place.)
            if let Some(first) = all.first().filter(|_| at.is_none()) {
                (s.kind, s.framing) = (first.0, true);
            }
            if let Some(k) = pick(ui, ("models kind", "Kind"), &words, at.unwrap_or(0), Models::HELP.part("Kind")) {
                (s.kind, s.framing) = (all[k].0, true);
            }
        }
        let views: Vec<String> = s.model.views().iter().map(|v| v.name.to_string()).collect();
        if let Some(k) = pick(ui, ("models seen", "Seen"), &views, s.view, Models::HELP.part("Seen")) {
            s.look(s.model, k);
        }
        if let Some(k) = pick(ui, ("models before", "Before"), &names(&BEFORE), s.before, Models::HELP.part("Before")) {
            s.before = k;
        }
        ticks(ui, "It turns", &mut [("By itself", Some(&mut s.spins))], "It goes round slowly till unticked.");
        buttons(ui, |ui| {
            if look::button(ui, "Back to it", true, false).clicked() {
                s.look(s.model, s.view);
            }
        });
        light(ui, s);
        match s.model {
            Model::Jumper => jumper(ui, s),
            Model::Gate => gate(ui, s),
            Model::Dhd => {
                look::heading(ui, "The DHD");
                ticks(ui, "Its lights", &mut [("Lit", Some(&mut s.dhd_lit))], "Its dome, and a key in six.");
            }
            Model::Teltak => teltak(ui, s),
            Model::Man | Model::Woman | Model::Thing => {}
        }
        if let Some(craft) = [(Model::Jumper, Craft::Jumper), (Model::Teltak, Craft::Teltak)].iter().find(|c| c.0 == s.model).map(|c| c.1) {
            self.counted.beat(craft, host.pool);
        }
        let Some(view) = host.views.round(crate::views::Shown::Models) else { return };
        s.beat(view);
        look::heading(ui, "What it is");
        for (name, words) in of(s.model, view, (&self.counted, s.kind)) {
            fact(ui, name, &words, look::TEXT);
        }
    }
}

fn light(ui: &mut egui::Ui, s: &mut Shown) {
    look::heading(ui, "Its light");
    if let Some(k) = pick(ui, ("models light", "Light"), &names(&LIGHTS), s.light, Models::HELP.part("Light")) {
        s.light = k;
    }
    let [turn, high] = s.lamp;
    if s.light == 1
        && let Some(to) = number(ui, "From", (&format!("{turn:.0}°"), "Round it, from its front", look::TEXT), (turn + 180.0) / 360.0)
    {
        s.lamp[0] = (to * 360.0 - 180.0).round();
    }
    if s.light < 2
        && let Some(to) = number(ui, "How high", (&format!("{high:.0}°"), "Over the ground", look::TEXT), (high - 5.0) / 85.0)
    {
        s.lamp[1] = (5.0 + to * 85.0).round();
    }
}

fn gate(ui: &mut egui::Ui, s: &mut Shown) {
    look::heading(ui, "The gate");
    let g = &mut s.gate;
    if let Some(to) = number(ui, "Chevrons lit", (&g.lit.to_string(), "Of nine", look::TEXT), g.lit as f64 / 9.0) {
        g.lit = (to * 9.0).round() as usize;
    }
    if let Some(to) = number(ui, "Ring turned", (&format!("{:.0}°", g.ring), "From where it rests", look::TEXT), (g.ring + 180.0) / 360.0) {
        g.ring = (to * 360.0 - 180.0).round();
    }
    ticks(ui, "Top chevron", &mut [("Locked", Some(&mut g.locked))], Models::HELP.part("The gate"));
}

fn jumper(ui: &mut egui::Ui, s: &mut Shown) {
    look::heading(ui, "The jumper");
    let j = &mut s.ship;
    let was = (j.pods, j.flying);
    let mut parts = [
        ("Ramp down", Some(&mut j.ramp)),
        ("Door open", Some(&mut j.door)),
        ("Pods out", Some(&mut j.pods)),
        ("Weapon bays out", Some(&mut j.weapons)),
        ("Flying", Some(&mut j.flying)),
    ];
    ticks(ui, "Its parts", &mut parts, Models::HELP.part("The jumper"));
    // (Its pods out, it flies; set down, they go in: as the web's page.)
    if j.pods && !was.0 {
        j.flying = true;
    } else if was.1 && !j.flying {
        j.pods = false;
    }
    let [aft, cockpit, sides, dash] = &mut j.lamps;
    let mut lamps = [("Headlight", Some(&mut j.head)), ("Aft cabin", Some(aft)), ("Cockpit", Some(cockpit)), ("Its sides", Some(sides)), ("Dashboard", Some(dash))];
    ticks(ui, "Its lamps", &mut lamps, Models::HELP.part("The jumper"));
    level(ui, s);
}

fn teltak(ui: &mut egui::Ui, s: &mut Shown) {
    look::heading(ui, "The Tel'tak");
    let j = &mut s.ship;
    let was = (j.pods, j.flying, j.gear, j.ramp);
    let mut parts = [
        ("Wings out", Some(&mut j.pods)),
        ("Landing gear out", Some(&mut j.gear)),
        ("Hatch open", Some(&mut j.ramp)),
        ("Hold's door open", Some(&mut j.weapons)),
        ("Hood open", Some(&mut j.hood)),
        ("Flying", Some(&mut j.flying)),
    ];
    ticks(ui, "Its parts", &mut parts, Models::HELP.part("The Tel'tak"));
    // (Its hatch comes out where a panel of its gear was.)
    if j.ramp && !was.3 {
        j.gear = true;
    } else if was.2 && !j.gear {
        j.ramp = false;
    }
    // (Its wings out, it flies; set down, they slide in.)
    if j.pods && !was.0 {
        j.flying = true;
    } else if was.1 && !j.flying {
        j.pods = false;
    }
    let [hold, cockpit, ..] = &mut j.lamps;
    ticks(ui, "Its lamps", &mut [("Hold", Some(hold)), ("Cockpit", Some(cockpit))], Models::HELP.part("The Tel'tak"));
    level(ui, s);
}

/// What a ship bears of a place, and its level of detail.
fn level(ui: &mut egui::Ui, s: &mut Shown) {
    let j = &mut s.ship;
    if let Some(k) = pick(ui, ("models worn", "Worn by"), &names(&SHOWN.map(|w| w.0)), j.worn, Models::HELP.part("Worn by")) {
        j.worn = k;
    }
    if j.worn > 0
        && let Some(to) = number(ui, "How much", (&format!("{:.0} %", 100.0 * j.much), "Of all it can bear", look::TEXT), j.much)
    {
        j.much = to;
    }
    if let Some(k) = pick(ui, ("models aged", "Its age"), &names(&AGES.map(|a| a.0)), j.aged, Models::HELP.part("Its age")) {
        j.aged = k;
    }
    let levels = ["By its size on the screen", "0, its finest", "1", "2", "3, its coarsest"];
    if let Some(k) = pick(ui, ("models level", "Level"), &names(&levels), j.level.map_or(0, |l| l + 1), Models::HELP.part("Level")) {
        j.level = k.checked_sub(1);
    }
}
