//! The Wormhole Viewer's tab (docs/ascended-editor-plan/11-the-wormhole-viewer.md): between which worlds, the way through the galaxy from above, how long the
//! world there takes, how fast it is played; how one is seen at the gate's water; the numbers of the lines, of the place behind the water and of the tunnel, each on
//! its bar, drawn as they are moved.
use desk::saved::OF_THE_WAY;
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, coloured, fact, headed, number, offered, pick, ticks};
use crate::editor::day;
use crate::tab::{Group, Host, Tab};
use crate::views::Shown;
use crate::wormhole::asked::{hex, years};
use crate::wormhole::clock::PACES;
use crate::wormhole::numbers::{COLOURS, GROUPS, INTO, PLACE, Row, colour_of, colour_with, lines_of, lines_with, place_of, place_with, with, within};
use crate::wormhole::water::{PUT, SEEN, Seen, Water};
use crate::wormhole::{TAKES, Wormhole as Viewed, map};

/// Its button, and its part of the help.
const SAVES: &str = "Save it for the game";

pub struct Wormhole {
    /// How it was last shown: kept for next time.
    shown: serde_json::Value,
}

/// What is shown, as kept, by its words; and shown so again.
fn shown_of(w: &Viewed) -> serde_json::Value {
    let [from, to] = w.names();
    // (What of the numbers is another than the game's, by its thing: what the owner saves since is then seen here too.)
    let (now, own) = (w.tries(), w.game);
    let tried: serde_json::Map<String, serde_json::Value> = OF_THE_WAY.iter().filter_map(|t| {
        let own = own.of(t)?;
        let all: serde_json::Map<_, _> = now.of(t)?.into_iter().filter(|n| !own.contains(n)).map(|(n, v)| (n.to_string(), v.into())).collect();
        (!all.is_empty()).then(|| (t.to_string(), all.into()))
    }).collect();
    serde_json::json!({ "from": from, "to": to, "takes": w.asked.takes, "calm": w.asked.calm, "tried": tried, "at": w.clock.at, "plays": w.clock.plays, "pace": PACES[w.clock.pace].0, "water": water_of(&w.water) })
}
/// The water's, the same way.
fn water_of(w: &Water) -> serde_json::Value {
    let seen = SEEN.iter().find(|s| s.1 == w.seen).map(|s| s.0);
    let e = w.eye;
    serde_json::json!({ "seen": seen, "turned": w.turned, "eye": [e.at[0], e.at[1], e.at[2], e.yaw, e.pitch] })
}
fn water_as(w: &mut Water, k: &serde_json::Value) {
    fn of<const N: usize>(k: &serde_json::Value, n: &str) -> Option<[f64; N]> {
        serde_json::from_value::<Vec<f64>>(k.get(n)?.clone()).ok()?.try_into().ok()
    }
    w.seen = k.get("seen").and_then(|s| s.as_str()).and_then(|n| SEEN.iter().find(|s| s.0 == n)).map_or(w.seen, |s| s.1);
    w.turned = of(k, "turned").unwrap_or(w.turned);
    if let Some([x, y, z, yaw, pitch]) = of::<5>(k, "eye") {
        let mut at = [x, y, z];
        at.iter_mut().zip(PUT).for_each(|(v, (_, [from, to]))| *v = v.clamp(from, to));
        w.eye = desk::wading::Stood { at, yaw, pitch };
    }
}
fn shown_as(w: &mut Viewed, k: &serde_json::Value) {
    let named = |n: &str| k.get(n).and_then(|v| v.as_str());
    let world = |n: &str| named(n).and_then(|n| w.worlds.iter().position(|w| w.0.name == n));
    let (from, to) = (world("from"), world("to"));
    let on = |n: &str, own: bool| k.get(n).and_then(serde_json::Value::as_bool).unwrap_or(own);
    let of = |n: &str, own: f64| k.get(n).and_then(serde_json::Value::as_f64).unwrap_or(own);
    let mut tried = w.tries();
    for (t, numbers) in OF_THE_WAY.iter().filter_map(|t| Some((t, desk::saved::numbers_in(k.get("tried")?.get(t)?).ok()?))) {
        tried.lay(t, &numbers);
    }
    w.goes_by(within(tried));
    let a = &mut w.asked;
    if let (Some(from), Some(to)) = (from, to)
        && from != to
    {
        (a.from, a.to) = (from, to);
    }
    (a.takes, a.calm) = (of("takes", a.takes).clamp(0.0, TAKES), on("calm", false));
    let c = &mut w.clock;
    (c.at, c.plays) = (of("at", 0.0), on("plays", true));
    c.pace = named("pace").and_then(|n| PACES.iter().position(|p| p.0 == n)).unwrap_or(0);
    if let Some(k) = k.get("water") {
        water_as(&mut w.water, k);
    }
}

impl Tab for Wormhole {
    const NAME: &'static str = "Wormhole Viewer";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The way through the wormhole as the game draws it, from one world's gate to another's, in the View: played, held, slower, over and over, or taken to any moment by its bar.",
        parts: &[
            Part {
                name: "The bar",
                does: "Under the View: what comes when is marked on it, in seconds since the wormhole took one. One runs in through the water at the gate of the world the View shows, and walks out of \
                       it there too, whichever two worlds the trip is between.",
            },
            Part { name: "From, to", does: "Canon worlds, as their addresses place them in the galaxy. The same two make the same trip each time, in the game too." },
            Part {
                name: "At the water",
                does: "How you see yourself go in and come out. Your own eyes and the view from behind are the game's. An eye put anywhere stays where you put it: seen from past the water, \
                       what is before the gate shows through it, and all of the place behind it once you are in there.",
            },
            Part { name: "The hour", does: "Of the day at the gate the View shows: the water lights what stands round it once it is dark." },
            Part {
                name: SAVES,
                does: "Writes this group of numbers to rust/saved/, for the game to be built with: every trip goes by them once it is built and opened again. \
                       What is heard as one is drawn out into lines keeps its own times.",
            },
            Part {
                name: "Drawn out into lines",
                does: "Once the wormhole takes you, the place behind the water breaks up into lines: from when, till when all of it is lines, when they thin out and are gone. In seconds since you were taken.",
            },
            Part { name: "The place behind the water", does: "Its colours and how much each shows, as the screen shows them. Two of them show only on what is in the water: you, and the water seen edge on." },
            Part {
                name: "The map",
                does: "The galaxy from above, Earth at its top. White: the way the address draws. Blue: the tube, every turn of it made, its corners eased. The dot: where one is.",
            },
            Part { name: "The world takes", does: "How long after one stepped in the world there is ready. The tunnel goes on till then, and ends some seconds after." },
            Part { name: "Less motion", does: "As for a player who asks for less motion: slower, no band of light passing, no stars closing in, no sway, no leaning, no specks." },
            Part {
                name: "The tube",
                does: "Lengths are in the tube's own radii. The more the way winds, the longer the trip; past the longest it may last, its smallest zigzags are eased first.",
            },
            Part {
                name: "The bands of light",
                does: "Light running through the wall, some of it overtaking you, some coming at you. One passing lights the whole view: never more often than one and a half times a second, for players \
                       sensitive to flashes.",
            },
            Part {
                name: "The stars and the blue bands",
                does: "The tunnel opens on the dark, stars close in round a hole that is squeezed flat into a slit, then a band of blue cloud comes above you and one below. They come back after a while, if \
                       the world there is not ready.",
            },
            Part { name: "The wall", does: "How it is at rest, how much the speed draws it out, and what goes by outside it." },
        ],
        keys: &[
            Key { key: "Left mouse", verb: Verb::Hold, does: "On its bar: to any moment, held there" },
            Key { key: "Right mouse", verb: Verb::Hold, does: "On its bar: that piece over and over; a click, all of it" },
            Key { key: "Space", verb: Verb::Press, does: "Played, or held" },
            Key { key: "Left, Right", verb: Verb::Press, does: "A frame of the game's back, or on" },
            Key { key: "Home", verb: Verb::Press, does: "From its start, or the piece's" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Wormhole {
        let fresh = host.views.wormhole.is_none();
        let w = host.views.want_wormhole();
        if let Some(k) = kept.filter(|_| fresh) {
            shown_as(w, k);
        }
        Wormhole { shown: shown_of(w) }
    }
    fn kept(&self) -> Option<serde_json::Value> {
        Some(self.shown.clone())
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "The trip");
        if host.views.wormhole.is_none() || host.views.shown != Shown::Wormhole {
            if look::button(ui, "Show the wormhole", true, false).clicked() {
                host.views.want_wormhole();
            }
            return;
        }
        let Some(w) = &mut host.views.wormhole else { return };
        let saves = laid(ui, w);
        self.shown = shown_of(w);
        if let Some(thing) = saves {
            w.saves(host.root, thing);
        }
    }
}

/// All of it, once the wormhole is what the View shows.
/// All of it; which of its groups is asked to be saved for the game.
pub fn laid(ui: &mut egui::Ui, w: &mut Viewed) -> Option<&'static str> {
    w.refused.iter().for_each(|r| fact(ui, "Not read", r, look::AMBER));
    trip(ui, w);
    water(ui, w);
    place(ui, w).or(numbers(ui, w))
}

fn trip(ui: &mut egui::Ui, w: &mut Viewed) {
    let help = |name: &str| Wormhole::HELP.part(name);
    let names: Vec<String> = w.worlds.iter().map(|w| w.0.name.to_string()).collect();
    // (To the world it is from: the way back.)
    if let Some(k) = pick(ui, ("wormhole from", "From"), &names, w.asked.from, help("From, to")) {
        w.asked = crate::wormhole::Asked { from: k, to: if k == w.asked.to { w.asked.from } else { w.asked.to }, ..w.asked };
    }
    if let Some(k) = pick(ui, ("wormhole to", "To"), &names, w.asked.to, help("From, to")) {
        w.asked = crate::wormhole::Asked { to: k, from: if k == w.asked.from { w.asked.to } else { w.asked.from }, ..w.asked };
    }
    buttons(ui, |ui| {
        if look::button(ui, "The way back", true, false).clicked() {
            (w.asked.from, w.asked.to) = (w.asked.to, w.asked.from);
        }
    });
    map::ui(ui, w);
    let way = w.way();
    let (apart, long) = (years(way.apart), years(way.long));
    fact(ui, "Light years", &format!("{apart} apart, {long} by its way"), look::TEXT);
    let paces = PACES.map(|p| p.0.to_string());
    if let Some(k) = pick(ui, ("wormhole pace", "Played"), &paces, w.clock.pace, help("The bar")) {
        w.clock.pace = k;
    }
    let takes = format!("{:.1} s", w.asked.takes);
    if let Some(to) = number(ui, "The world takes", (&takes, help("The world takes"), look::TEXT), w.asked.takes / TAKES) {
        w.asked.takes = (to * TAKES * 2.0).round() / 2.0;
    }
    ticks(ui, "Less motion", &mut [("As who asks for it", Some(&mut w.asked.calm))], help("Less motion"));
}

/// At the gate's water, where the world shown has one: how one is seen; where one and the eye are; an eye put anywhere, by its bars.
fn water(ui: &mut egui::Ui, w: &mut Viewed) {
    if !w.gate {
        return;
    }
    let name = "At the water";
    headed(ui, name, Wormhole::HELP.part(name));
    let chosen = SEEN.iter().position(|s| s.1 == w.water.seen).unwrap_or(0);
    if let Some(k) = pick(ui, ("wormhole seen", "Seen by"), &SEEN.map(|s| s.0.to_string()), chosen, Wormhole::HELP.part(name)) {
        // (Put where the eye was, it is moved on from there.)
        if let (Seen::Put, Some(stood)) = (SEEN[k].1, w.stood) {
            w.water.eye = stood.eye;
        }
        w.water.seen = SEEN[k].1;
    }
    if let Some(h) = w.to_hour.or(w.hour)
        && let Some(to) = number(ui, "The hour", (&day::told(h), Wormhole::HELP.part("The hour"), look::TEXT), h / 24.0)
    {
        w.to_hour = Some((to * 24.0).min(23.99));
    }
    let far = |z: f64| format!("{:.2} m {}", z.abs(), if z < 0.0 { "past it" } else { "before it" });
    let [you, eye] = w.stood.map_or(["–".into(), "–".into()], |s| [far(s.body), far(s.eye.at[2])]);
    fact(ui, "You", &you, look::TEXT);
    fact(ui, "The eye", &eye, look::TEXT);
    if w.water.seen == Seen::Put {
        for (k, (name, [from, to])) in PUT.iter().enumerate() {
            let at = w.water.eye.at[k];
            if let Some(share) = number(ui, name, (&format!("{at:.2} m"), "W A S D, E and Q over the View fly it", look::TEXT), (at - from) / (to - from)) {
                w.water.eye.at[k] = ((from + share * (to - from)) * 20.0).round() / 20.0;
            }
        }
    } else if w.water.turned != [0.0; 2] {
        buttons(ui, |ui| {
            if offered(ui, "Look straight ahead", true).clicked() {
                w.water.turned = [0.0; 2];
            }
        });
    }
}

/// The lines one is drawn out into, then the place behind the water, that they are made of.
fn place(ui: &mut egui::Ui, w: &mut Viewed) -> Option<&'static str> {
    if !w.gate {
        return None;
    }
    let game = w.game;
    let own = lines_of(&game.lines);
    bars(ui, INTO, |at| (lines_of(&w.water.lines)[at], own[at])).into_iter().for_each(|(at, v)| w.water.lines = lines_with(&w.water.lines, at, v));
    let lines = kept(ui, w, INTO.0);
    let own = place_of(&game.look);
    bars(ui, PLACE, |at| (place_of(&w.water.look)[at], own[at])).into_iter().for_each(|(at, v)| w.water.look = place_with(&w.water.look, at, v));
    for (k, name) in COLOURS.iter().enumerate() {
        let [now, own] = [&w.water.look, &game.look].map(|l| colour_of(l, k));
        let ink = if now == own { look::TEXT } else { look::AMBER };
        if let Some(to) = coloured(ui, name, now, (&hex(now), &format!("The game's: {}", hex(own)), ink)) {
            w.water.look = colour_with(&w.water.look, k, to);
        }
    }
    lines.or(kept(ui, w, PLACE.0))
}

/// A group of numbers, each by its bar (`of`: what it is, the game's own): one tried is told in amber, the game's own as it is pointed at. Those moved, to what.
fn bars(ui: &mut egui::Ui, (name, rows): (&str, &[Row]), of: impl Fn(usize) -> (f64, f64)) -> Vec<(usize, f64)> {
    headed(ui, name, Wormhole::HELP.part(name));
    let mut moved = Vec::new();
    for r in rows {
        let (now, own) = of(r.at);
        let (said, game) = (r.short(now), format!("{}; the game's: {}", r.said(now), r.said(own)));
        let ink = if (now - own).abs() < 1e-6 { look::TEXT } else { look::AMBER };
        if let Some(to) = number(ui, r.name, (&said, &game, ink), r.share(now)) {
            moved.push((r.at, r.at_share(to)));
        }
    }
    moved
}
/// Under a group of which one is tried: saved for the game (told, to be done), or back to the game's; what its last Saved did.
fn kept(ui: &mut egui::Ui, w: &mut Viewed, group: &str) -> Option<&'static str> {
    let thing = OF_THE_WAY.into_iter().find(|t| t.eq_ignore_ascii_case(group))?;
    let (tried, game) = (w.tries(), w.game);
    let mut saves = None;
    if tried.of(thing) != game.of(thing) {
        w.note = w.note.take().filter(|n| n.0 != thing || !n.1);
        buttons(ui, |ui| {
            if offered(ui, SAVES, true).on_hover_text(Wormhole::HELP.part(SAVES)).clicked() {
                saves = Some(thing);
            }
            if offered(ui, "Back to the game's", true).clicked() {
                w.goes_by(tried.with(thing, &game));
                w.note = None;
            }
        });
    }
    if let Some((_, well, said)) = w.note.as_ref().filter(|n| n.0 == thing) {
        fact(ui, if *well { "Saved" } else { "Not saved" }, said, if *well { look::GREEN } else { look::AMBER });
    }
    saves
}

/// The tunnel's numbers, in their four groups.
fn numbers(ui: &mut egui::Ui, w: &mut Viewed) -> Option<&'static str> {
    let (own, mut saves) = (w.game.numbers.values(), None);
    for (name, rows) in GROUPS {
        let now = w.asked.numbers.values();
        for (at, v) in bars(ui, (name, rows), |at| (now[at], own[at])) {
            w.asked.numbers = with(&w.asked.numbers, at, v);
        }
        saves = saves.or(kept(ui, w, name));
    }
    saves
}
