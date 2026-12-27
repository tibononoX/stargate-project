//! The world's seed in the view's top right corner (the owner, 2026-12-22: "Have the seed always displayed in the viewport (like top right corner),
//! discreet but editable with a "roll new" button, other tabs/windows should adapt and reset to that new seed too"): the world the view runs, as
//! `--world` takes it, typed over to open another in place (`Flown::open`, as the Worlds tab does), or a new one rolled; every tab follows the
//! world opened (`Views::follow`, and each tab's own as it is next shown).
use egui::{Align, Color32, Layout, Rect, RichText, UiBuilder, pos2, vec2};
use ui::look;
use world::worlds::{Facts, Which};

use crate::views::Views;

/// The corner's size, in units.
pub const WIDE: f32 = 19.5;
pub const HIGH: f32 = 1.8;

#[derive(Default)]
pub struct Seed {
    /// What is typed, while it is.
    typed: Option<String>,
    /// A seed refused, said till another is asked for.
    refused: Option<String>,
    /// So many rolled: the next roll's own.
    rolls: u64,
}

/// A gate's seed of a world one can open, the `n`th rolled from `salt`: drawn till its world has facts (a star, ground under its gate).
pub fn rolled(salt: u64, n: u64) -> u32 {
    let mut s = salt ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    loop {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let seed = (s >> 33) as u32;
        if seed > 0 && Facts::new(Which::gate(seed)).is_some() {
            return seed;
        }
    }
}

/// The corner's rectangle in a view's; under its compass, where one is shown and the view is too narrow for both side by side.
pub fn corner(r: Rect, compass: Option<Rect>) -> Rect {
    let size = vec2(WIDE, HIGH) * look::UNIT;
    let at = Rect::from_min_size(pos2(r.right() - size.x - 0.5 * look::UNIT, r.top() + 0.5 * look::UNIT), size);
    match compass.filter(|c| c.intersects(at)) {
        Some(c) => at.translate(vec2(0.0, c.bottom() - at.top())),
        None => at,
    }
}

impl Seed {
    /// Drawn over the view's top right corner (`at`, from `corner`): its seed, typed over (Enter opens it), and "Roll new". What it asks is opened in the world's view.
    /// Where its field and its button are drawn.
    pub fn ui(&mut self, ui: &mut egui::Ui, (views, pool): (&mut Views, &base::jobs::Pool), at: Rect) -> [Rect; 2] {
        ui.painter().rect_filled(at, 3.0, Color32::from_black_alpha(150));
        let flown = &views.world.flown;
        let (now, opening) = (desk::resume::named(flown.which()), flown.opening());
        let mut asked: Option<String> = None;
        let mut child = ui.new_child(UiBuilder::new().max_rect(at.shrink2(vec2(0.4 * look::UNIT, 0.15 * look::UNIT))).layout(Layout::right_to_left(Align::Center)));
        let ui = &mut child;
        let busy = opening.is_some();
        // (Neither while a world is being opened: another asked would let go of it, and none would come.)
        let roll = ui.add_enabled_ui(!busy, |ui| look::button(ui, "Roll new", true, false)).inner.on_hover_text("A new world, from a seed drawn at random");
        if roll.clicked() {
            self.rolls += 1;
            let salt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
            asked = Some(rolled(salt, self.rolls).to_string());
        }
        let mut text = self.typed.clone().unwrap_or_else(|| opening.map_or_else(|| now.clone(), desk::resume::named));
        let colour = if busy || self.refused.is_some() { look::AMBER } else { look::TEXT };
        let field = egui::TextEdit::singleline(&mut text)
            .font(look::read(0.85))
            .text_color(colour)
            .desired_width(8.5 * look::UNIT)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::symmetric(2, 0));
        let r = ui.add_enabled(!busy, field).on_hover_text(self.refused.as_deref().unwrap_or("Its seed, as --world takes it: 3000, 3000,2 for its third planet. Enter opens it"));
        if r.changed() {
            (self.typed, self.refused) = (Some(text.clone()), None);
        }
        if r.lost_focus() {
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) && text.trim() != now {
                asked = Some(text.trim().to_string());
            }
            self.typed = None;
        }
        ui.label(RichText::new(if busy { "OPENING" } else { "SEED" }).font(look::strong(0.7)).color(look::SECOND));
        let drawn = [r.rect, roll.rect];
        let Some(asked) = asked else { return drawn };
        match desk::told::which(&asked) {
            Some(which) if views.world.flown.open(which, None, pool) => self.refused = None,
            _ => self.refused = Some(format!("{asked}: no world opens by it here (busy, no such body, or no ground under its gate)")),
        }
        drawn
    }
}
