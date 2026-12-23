//! The Light and layers tab (docs/ascended-editor-plan/02-the-program.md §6, phase A4): which of the frame's layers are drawn, the northern lights, the
//! shadows of what stands, the hills' shadow and the weather held clear, and a lamp over the world's light, from any way, with or without its
//! shadows (`editor::lit`, told to every view each frame). Its hour and its day were here till the owner, 2026-12-22, had them on the view ("a
//! draggable day length timebar ... instead of using light & layers tab"): `editor::day`.
use egui::{Align2, Sense, Stroke, pos2, vec2};
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::editor::lit::{COLOURS, Lit, STRENGTH};
use crate::families::rows::{buttons, number, pick, ticks};
use crate::tab::{Group, Host, Tab};

/// What it last told the views, kept for the next start.
pub struct Light {
    lit: Lit,
}

impl Tab for Light {
    const NAME: &'static str = "Light and layers";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "Which of the frame's layers are drawn, and a lamp over the world's light, in every view: nothing of the world changes. Its hour and day: the view's day bar.",
        parts: &[
            Part {
                name: "Drawn",
                does: "Each family of what the frame draws, shown or hidden: a hidden one draws nothing, and what was behind it shows. A hidden layer still casts its shadow while shadows are on.",
            },
            Part {
                name: "By the frame's numbers",
                does: "The northern lights, the shadows of what stands (the sun's maps drawn and read), the hills' shadow, and the weather held clear: each on or off, as the frame is told.",
            },
            Part {
                name: "The lamp",
                does: "A development light laid over the world's on its land, strength 1 its star's light above its air: the eye opens to it as to a lamp round it, so that at night it lights as by day. The sky, its sun and the air's light stay the world's.",
            },
            Part {
                name: "Its way",
                does: "From the eye, as the web's tree maker had its light: 35° to the eye's left of the way back to it, turned with the view (best without shadows, else the maps are drawn again at each turn); or turned by hand round the chart.",
            },
            Part { name: "Its sky's light", does: "What lights the land's shade: the world's own sky (at night, little), or the lamp's, a quarter of its light." },
            Part {
                name: "Its shadows",
                does: "Cast by its way: the hills' shadow and the sun's maps (the woods', the gate's, the jumper's); without them none is read, the land lit whole.",
            },
        ],
        keys: &[Key { key: "PageUp", verb: Verb::Press, does: "An hour later, in the view; PageDown sooner" }],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Light {
        host.views.lit = Lit::of(kept);
        Light { lit: host.views.lit }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        Some(self.lit.kept())
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let mut lit = host.views.lit;
        layers(ui, &mut lit, host.views.world.flown.held_clear());
        lamp(ui, &mut lit);
        (host.views.lit, self.lit) = (lit, lit);
    }
}

/// Its layers and its switches.
fn layers(ui: &mut egui::Ui, lit: &mut Lit, held: bool) {
    let help = |name: &str| Light::HELP.part(name);
    look::heading(ui, "Layers");
    let mut shown: Vec<bool> = draw::layers::LAYERS.iter().map(|l| !lit.layers().hidden(l.0)).collect();
    let mut boxes: Vec<(&str, Option<&mut bool>)> = draw::layers::LAYERS.iter().zip(shown.iter_mut()).map(|(l, on)| (l.1, Some(on))).collect();
    if ticks(ui, "Drawn", &mut boxes, help("Drawn")) {
        lit.hidden = draw::layers::LAYERS.iter().zip(&shown).fold(draw::layers::Layers::ALL, |h, (l, on)| h.with(l.0, !on)).0;
    }
    let mut clear = lit.clear.unwrap_or(held);
    let was = clear;
    let mut boxes = [
        ("Northern lights", Some(&mut lit.northern)),
        ("Shadows of what stands", Some(&mut lit.shadows)),
        ("The hills' shadow", Some(&mut lit.hills)),
        ("Weather held clear", Some(&mut clear)),
    ];
    ticks(ui, "By the frame's numbers", &mut boxes, help("By the frame's numbers"));
    if clear != was {
        lit.clear = Some(clear);
    }
    // (Shown only while some layer or switch is not as the game has it.)
    let game = Lit { lamp: lit.lamp, clear: lit.clear, ..Lit::default() };
    if *lit != game {
        buttons(ui, |ui| {
            if look::button(ui, "All as the game", true, false).clicked() {
                *lit = game;
            }
        });
    }
}

/// Its lamp.
fn lamp(ui: &mut egui::Ui, lit: &mut Lit) {
    let help = |name: &str| Light::HELP.part(name);
    let l = &mut lit.lamp;
    look::heading(ui, "The lamp");
    ticks(ui, "The lamp", &mut [("Lit by it", Some(&mut l.on)), ("Its shadows", Some(&mut l.shadows))], help("The lamp"));
    if !l.on {
        return;
    }
    let ways = ["From the eye, turned with the view", "Turned by hand"].map(String::from);
    if let Some(k) = pick(ui, ("lamp way", "Its way"), &ways, usize::from(!l.from_eye), help("Its way")) {
        l.from_eye = k == 0;
    }
    if let Some(s) = number(ui, "Its height", (&format!("{:.0}°", l.high), "5° to 90°", look::TEXT), (l.high - 5.0) / 85.0) {
        l.high = 5.0 + 85.0 * s;
    }
    if !l.from_eye
        && let Some(s) = number(ui, "Its turn", (&format!("{:.0}°", l.turn), "round the chart, from its +z", look::TEXT), l.turn / 360.0)
    {
        l.turn = 360.0 * s;
    }
    let colours: Vec<String> = COLOURS.iter().map(|c| c.0.to_string()).collect();
    if let Some(k) = pick(ui, ("lamp colour", "Its colour"), &colours, l.colour, help("The lamp")) {
        l.colour = k;
    }
    let span = (STRENGTH[1] / STRENGTH[0]).ln();
    if let Some(s) = number(ui, "Its strength", (&format!("{:.2}", l.strength), "1: its star's light above its air", look::TEXT), (l.strength / STRENGTH[0]).ln() / span) {
        l.strength = STRENGTH[0] * (s * span).exp();
    }
    let skies = ["The world's", "Its own"].map(String::from);
    if let Some(k) = pick(ui, ("lamp sky", "Its sky's light"), &skies, usize::from(l.sky), help("Its sky's light")) {
        l.sky = k == 1;
    }
}

/// A bar of the gate room's look, 0 to 1: its share filled cyan, dragged or clicked to a new one; none while unknown.
pub fn bar(ui: &mut egui::Ui, share: Option<f64>) -> Option<f64> {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 1.2 * look::UNIT), Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::slider(share.is_some(), share.unwrap_or(0.0), ""));
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::DEEP);
    p.rect_stroke(r, 0.0, Stroke::new(1.0, if response.hovered() { look::CYAN } else { look::LINE }), egui::StrokeKind::Inside);
    match share {
        Some(s) => {
            let x = r.left() + r.width() * s.clamp(0.0, 1.0) as f32;
            p.rect_filled(egui::Rect::from_min_max(r.min, pos2(x, r.bottom())), 0.0, look::faded(look::CYAN, 0.55));
            p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(2.0, look::WHITE));
        }
        None => {
            p.text(r.center(), Align2::CENTER_CENTER, "–", look::read(0.9), look::SECOND);
        }
    }
    let to = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked())?;
    share.map(|_| f64::from(((to.x - r.left()) / r.width()).clamp(0.0, 0.999)))
}
