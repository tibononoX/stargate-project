//! The pause menu (Resume, Options, Quit), the options' frame with its four pages, and where one is, at the top right while a menu is open.
use egui::{Align2, Rect, Ui, UiBuilder, pos2, vec2};

use crate::look::{self, CYAN, SECOND, TEXT, UNIT};
use crate::pages;
use crate::pick::Pick;
use crate::settings::{Settings, Units};
use crate::{Asked, Here, Page, Shown};

/// A frame's words: drawn in `r` as far as the frame is open, as clear as `words`.
fn inside(ui: &mut Ui, r: Rect, words: f32, add: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        ui.set_clip_rect(r.expand(UNIT));
        ui.set_opacity(words);
        add(ui);
    });
}

pub fn paused(ui: &mut Ui, screen: Rect, open: f32, words: f32, asked: &mut Asked, shown: &mut Option<Shown>, page: &mut Page) {
    let r = Rect::from_center_size(screen.center(), vec2(18.0 * UNIT, 15.0 * UNIT));
    look::frame(ui, r, open);
    if words <= 0.0 {
        return;
    }
    inside(ui, r.shrink(2.0 * UNIT), words, |ui| {
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("PAUSED").font(look::titled(1.5)).color(CYAN));
            ui.add_space(1.5 * UNIT);
            for (name, does) in [("Resume", 0), ("Options", 1), ("Quit", 2)] {
                if look::button(ui, name, false, false).clicked() {
                    match does {
                        0 => *shown = None,
                        1 => *shown = Some(Shown::Options(*page)),
                        _ => asked.quit = true,
                    }
                }
                ui.add_space(0.6 * UNIT);
            }
        });
    });
}

/// What the options' pages change.
pub struct Options<'a> {
    pub settings: &'a mut Settings,
    pub page: &'a mut Page,
    pub pick: &'a mut Pick,
    pub shown: &'a mut Option<Shown>,
    /// The hour where one is; the one asked for.
    pub hour: (Option<f64>, &'a mut Option<f64>),
}

/// `(open, words, slide)`: how far the frame is switched on, its words come, the page's rows slid in, 0 to 1.
pub fn options(ui: &mut Ui, screen: Rect, (open, words, slide): (f32, f32, f32), o: &mut Options, asked: &mut Asked) {
    let width = (48.0 * UNIT).min(screen.width() * 0.6);
    let r = Rect::from_min_max(pos2(screen.left() + 2.5 * UNIT, screen.top() + 2.5 * UNIT), pos2(screen.left() + 2.5 * UNIT + width, screen.bottom() - 3.5 * UNIT));
    look::frame(ui, r, open);
    if words <= 0.0 {
        return;
    }
    inside(ui, r.shrink2(vec2(2.0 * UNIT, 1.6 * UNIT)), words, |ui| {
        ui.horizontal(|ui| {
            if look::button(ui, "< Back", true, false).clicked() {
                *o.shown = Some(Shown::Paused);
            }
            ui.add_space(UNIT);
            ui.label(egui::RichText::new("OPTIONS").font(look::titled(1.5)).color(CYAN));
        });
        ui.add_space(0.6 * UNIT);
        ui.horizontal(|ui| {
            for p in Page::ALL {
                if look::button(ui, p.name(), true, p == *o.page).clicked() && p != *o.page {
                    *o.shown = Some(Shown::Options(p));
                    *o.pick = Pick::default();
                }
            }
        });
        ui.add_space(0.4 * UNIT);
        let line = ui.cursor().top();
        ui.painter().line_segment([pos2(ui.max_rect().left(), line), pos2(ui.max_rect().right(), line)], egui::Stroke::new(1.0, look::faded(look::LINE, 0.5)));
        ui.add_space(0.8 * UNIT);
        // (A page changed: its rows slide in.)
        let mut page = ui.available_rect_before_wrap();
        page.min.x += (1.0 - slide) * 2.0 * UNIT;
        ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
            ui.multiply_opacity(slide.max(0.2));
            asked.changed |= pages::page(ui, *o.page, o.settings, o.pick, (o.hour.0, &mut *o.hour.1));
        });
    });
}

/// The world's name large, under it its hour, then where on it one is; off a planet, "In space" in their place.
pub fn where_one_is(ui: &mut Ui, screen: Rect, here: &Here, s: &Settings, words: f32) {
    let p = ui.painter().clone().with_layer_id(ui.layer_id());
    let right = pos2(screen.right() - 2.5 * UNIT, screen.top() + 2.5 * UNIT);
    let fade = |c: egui::Color32| look::faded(c, words);
    let Some([lat, lon, high]) = here.on else {
        p.text(right, Align2::RIGHT_TOP, "IN SPACE", look::titled(2.5), fade(CYAN));
        return;
    };
    let name = p.text(right, Align2::RIGHT_TOP, here.world.to_uppercase(), look::titled(2.5), fade(CYAN));
    let mut y = name.bottom() + 0.4 * UNIT;
    if let Some(h) = here.hour {
        let m = (h.rem_euclid(24.0) * 60.0).floor() as u32;
        let r = p.text(pos2(right.x, y), Align2::RIGHT_TOP, format!("{:02}:{:02}", m / 60, m % 60), look::titled(1.6), fade(TEXT));
        y = r.bottom() + 0.3 * UNIT;
    }
    let ns = if lat >= 0.0 { "N" } else { "S" };
    let ew = if lon >= 0.0 { "E" } else { "W" };
    let words = format!("{:.2}° {ns}  {:.2}° {ew}  {}", lat.abs(), lon.abs(), height(high, s.game.units));
    p.text(pos2(right.x, y), Align2::RIGHT_TOP, words, look::read(1.25), fade(SECOND));
}

/// A height as the player reads them.
pub fn height(m: f64, units: Units) -> String {
    match units {
        Units::Metres if m.abs() < 10_000.0 => format!("{m:.0} m"),
        Units::Metres => format!("{:.1} km", m / 1000.0),
        Units::Feet if m.abs() < 30_000.0 => format!("{:.0} ft", m / 0.3048),
        Units::Feet => format!("{:.1} mi", m / 1609.344),
    }
}
