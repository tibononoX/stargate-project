//! The Wormhole Viewer's tab (docs/ascended-editor-plan/11-the-wormhole-viewer.md): between which worlds, the way through the galaxy from above, how long the
//! world there takes, how fast it is played; the tunnel's numbers, each on its bar, drawn as they are moved.
use sim::trip::{WORMHOLE, WormholeParams};
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, headed, number, offered, pick, ticks};
use crate::tab::{Group, Host, Tab};
use crate::views::Shown;
use crate::wormhole::asked::years;
use crate::wormhole::clock::PACES;
use crate::wormhole::numbers::{GROUPS, with};
use crate::wormhole::{TAKES, Wormhole as Viewed, map};

pub struct Wormhole {
    /// How it was last shown: kept for next time.
    shown: serde_json::Value,
}

/// What is shown, as kept, by its words; and shown so again.
fn shown_of(w: &Viewed) -> serde_json::Value {
    let [from, to] = w.names();
    let tried: serde_json::Map<String, serde_json::Value> = {
        let (now, own) = (w.asked.numbers.values(), WORMHOLE.values());
        WormholeParams::KEYS.iter().enumerate().filter(|(k, _)| now[*k] != own[*k]).map(|(k, n)| (n.to_string(), now[k].into())).collect()
    };
    serde_json::json!({ "from": from, "to": to, "takes": w.asked.takes, "calm": w.asked.calm, "tried": tried, "at": w.clock.at, "plays": w.clock.plays, "pace": PACES[w.clock.pace].0 })
}
fn shown_as(w: &mut Viewed, k: &serde_json::Value) {
    let named = |n: &str| k.get(n).and_then(|v| v.as_str());
    let world = |n: &str| named(n).and_then(|n| w.worlds.iter().position(|w| w.0.name == n));
    let (from, to) = (world("from"), world("to"));
    let on = |n: &str, own: bool| k.get(n).and_then(serde_json::Value::as_bool).unwrap_or(own);
    let of = |n: &str, own: f64| k.get(n).and_then(serde_json::Value::as_f64).unwrap_or(own);
    let a = &mut w.asked;
    if let (Some(from), Some(to)) = (from, to)
        && from != to
    {
        (a.from, a.to) = (from, to);
    }
    (a.takes, a.calm) = (of("takes", a.takes).clamp(0.0, TAKES), on("calm", false));
    for r in GROUPS.iter().flat_map(|g| g.1) {
        if let Some(v) = k.get("tried").and_then(|t| t.get(WormholeParams::KEYS[r.at])).and_then(serde_json::Value::as_f64) {
            a.numbers = with(&a.numbers, r.at, r.at_share(r.share(v)));
        }
    }
    let c = &mut w.clock;
    (c.at, c.plays) = (of("at", 0.0).max(0.0), on("plays", true));
    c.pace = named("pace").and_then(|n| PACES.iter().position(|p| p.0 == n)).unwrap_or(0);
}

impl Tab for Wormhole {
    const NAME: &'static str = "Wormhole Viewer";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The way through the wormhole as the game draws it, from one world's gate to another's, in the View: played, held, slower, over and over, or taken to any moment by its bar.",
        parts: &[
            Part {
                name: "The bar",
                does: "Under the View: what comes when is marked on it. It begins on the World's view as it was left, drawn out into lines; in the game, on the pale place behind the water, \
                       that is not here yet, nor is coming out through the water. What one comes out on is the World's too.",
            },
            Part { name: "From, to", does: "Canon worlds, as their addresses place them in the galaxy. The same two make the same trip each time, in the game too." },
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
        trip(ui, w);
        numbers(ui, w);
        self.shown = shown_of(w);
    }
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

/// The tunnel's numbers: one tried is told in amber, the game's own as it is pointed at.
fn numbers(ui: &mut egui::Ui, w: &mut Viewed) {
    let own = WORMHOLE.values();
    for (name, rows) in GROUPS {
        headed(ui, name, Wormhole::HELP.part(name));
        for r in rows {
            let now = w.asked.numbers.values()[r.at];
            let (said, game) = (r.short(now), format!("{}; the game's: {}", r.said(now), r.said(own[r.at])));
            let ink = if now == own[r.at] { look::TEXT } else { look::AMBER };
            if let Some(to) = number(ui, r.name, (&said, &game, ink), r.share(now)) {
                w.asked.numbers = with(&w.asked.numbers, r.at, r.at_share(to));
            }
        }
        let tried = rows.iter().any(|r| w.asked.numbers.values()[r.at] != own[r.at]);
        if tried {
            buttons(ui, |ui| {
                if offered(ui, "Back to the game's", true).clicked() {
                    rows.iter().for_each(|r| w.asked.numbers = with(&w.asked.numbers, r.at, own[r.at]));
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, RawInput, Rect, vec2};

    use super::*;

    /// All of the tab stays in its column, however many groups come one under the other: past it, the figures of the bars were cut.
    #[test]
    fn it_is_no_wider_than_its_column() {
        let ctx = egui::Context::default();
        look::set(&ctx);
        let mut w = Viewed::default();
        // (One of each group tried: the way back to the game's shown too.)
        GROUPS.iter().for_each(|g| w.asked.numbers = with(&w.asked.numbers, g.1[0].at, g.1[0].ends[1]));
        for wide in [374.0, 460.0, 620.0] {
            let mut to = 0.0;
            for _ in 0..3 {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(wide, 2400.0))), ..Default::default() };
                ctx.run_ui(raw, |ui| {
                    ui.set_max_width(wide);
                    trip(ui, &mut w);
                    numbers(ui, &mut w);
                    to = ui.min_rect().width();
                })
                .textures_delta
                .clear();
            }
            assert!(to <= wide + 0.5, "{to} wide in a column of {wide}");
        }
    }
}
