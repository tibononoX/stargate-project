//! The View tab: the world's picture as the game draws it, the game's overlays over it, its key hints in its bottom right corner.
use egui::{Align2, Color32, Rect, Sense, pos2, vec2};
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::tab::{Group, Host, Tab};
use crate::view::{OVER, WORLD};

pub struct Seen;

/// The keys hinted in the view's corner: flying, on foot.
pub const HINTED: [&[Key]; 2] = [FLYING, ON_FOOT];

const FLYING: &[Key] = &[
    Key { key: "Right mouse", verb: Verb::Hold, does: "Look round" },
    Key { key: "W A S D", verb: Verb::Press, does: "Fly; Space up, Ctrl down, Shift faster" },
    Key { key: "Wheel", verb: Verb::Turn, does: "Speed" },
    Key { key: "F6", verb: Verb::Press, does: "On foot" },
];
const ON_FOOT: &[Key] = &[
    Key { key: "Click", verb: Verb::Press, does: "Catch the mouse" },
    Key { key: "Esc", verb: Verb::Press, does: "Free it" },
    Key { key: "F", verb: Verb::Press, does: "Use what is looked at" },
    Key { key: "F6", verb: Verb::Press, does: "Fly again" },
];

impl Tab for Seen {
    const NAME: &'static str = "View";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "The world as the game draws, lights and hears it, its overlays on it. Flying first; F6 puts the character down.",
        parts: &[
            Part { name: "The picture", does: "The game's own scene, drawn by its passes into a picture of the view's size, settled 0.3 s after a resize." },
            Part { name: "The overlays", does: "The game's own: the address book over the dial, the aim and the compass on foot, the seated hints." },
        ],
        keys: &[
            Key { key: "Right mouse", verb: Verb::Hold, does: "Look round" },
            Key { key: "W A S D", verb: Verb::Press, does: "Fly; Space up, Ctrl down, Shift faster" },
            Key { key: "Wheel", verb: Verb::Turn, does: "Speed" },
            Key { key: "F6", verb: Verb::Press, does: "On foot, or flying again" },
            Key { key: "Click", verb: Verb::Press, does: "On foot: catch the mouse" },
            Key { key: "Esc", verb: Verb::Press, does: "Free the mouse; the address book's search cleared, then shut" },
            Key { key: "F", verb: Verb::Press, does: "On foot: use what is looked at (the DHD, the jumper's door, its seat)" },
            Key { key: "PageUp", verb: Verb::Press, does: "An hour later; PageDown sooner" },
        ],
    };

    fn opened(_: &mut Host<'_>, _: Option<&serde_json::Value>) -> Seen {
        Seen
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let r = ui.max_rect();
        let ppp = ui.ctx().pixels_per_point();
        ui.allocate_rect(r, Sense::hover());
        let px = |v: f32| (v * ppp).round().max(0.0) as u32;
        host.view.rect = Some([px(r.left()), px(r.top()), px(r.width()), px(r.height())]);
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, look::GROUND);
        match host.view.lent {
            // (Its first row the lowest: drawn upside down.)
            Some(_) => {
                let flipped = Rect::from_min_max(pos2(0.0, 1.0), pos2(1.0, 0.0));
                p.image(egui::TextureId::User(WORLD), r, flipped, Color32::WHITE);
                p.image(egui::TextureId::User(OVER), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                p.text(r.center(), Align2::CENTER_CENTER, "MAKING THE WORLD…", look::titled(0.9), look::SECOND);
            }
        }
        let keys = if host.view.flown.walks || host.view.flown.seated { ON_FOOT } else { FLYING };
        // (Seated, the game's own hints are drawn by its overlays.)
        if !host.view.flown.seated {
            hints(&p, r, keys);
        }
    }
}

/// Keys hinted in a rectangle's bottom right corner, flat, one above the other.
pub fn hints(p: &egui::Painter, r: Rect, keys: &[Key]) {
    let mut at = pos2(r.right() - 1.2 * look::UNIT, r.bottom() - 1.4 * look::UNIT);
    for k in keys.iter().rev() {
        look::hinted(p, at, (k.verb.word(), k.key), k.does, 0.85);
        at -= vec2(0.0, 1.7 * look::UNIT);
    }
}
