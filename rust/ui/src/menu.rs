//! The pause menu (Resume, Respawn, Options, Quit), the options' frame with its four pages, and where one is, at the top right while a menu is open.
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

/// How far from the left the paused menu is, and how wide, in units; how wide the options are.
pub(crate) const PAUSED: [f32; 2] = [5.0, 27.0];
/// Where the box saying what a setting does begins and ends, down from the top, in units.
pub(crate) const SAID: [f32; 2] = [12.0, 26.0];
pub(crate) fn options_wide(screen: Rect) -> f32 {
    (82.0 * UNIT).min(screen.width() * 0.66)
}

fn paused_in(screen: Rect, tunnel: bool) -> Rect {
    // (At the left, halfway down, as the mockup the owner saw.)
    // (Four buttons: as high again as three needed, by one button and its gap. Between two gates (`tunnel`), three: there is nowhere to go back to.)
    let high = if tunnel { 20.0 } else { 24.0 };
    Rect::from_min_size(pos2(screen.left() + PAUSED[0] * UNIT, screen.center().y - 0.5 * high * UNIT), vec2(PAUSED[1] * UNIT, high * UNIT))
}
/// The game's version, small, under the paused menu.
pub fn version(ui: &Ui, screen: Rect, (words, tunnel): (f32, bool), version: &str) {
    let r = paused_in(screen, tunnel);
    if !version.is_empty() {
        ui.painter().text(pos2(r.left() + 2.0 * UNIT, r.bottom() + 1.4 * UNIT), Align2::LEFT_CENTER, format!("Version {version}"), look::read(0.95), look::faded(SECOND, words));
    }
}
pub fn paused(ui: &mut Ui, screen: Rect, (open, words, tunnel): (f32, f32, bool), asked: &mut Asked, shown: &mut Option<Shown>, page: &mut Page) {
    let r = paused_in(screen, tunnel);
    look::frame(ui, r, open);
    if words <= 0.0 {
        return;
    }
    inside(ui, r.shrink2(vec2(2.0 * UNIT, 2.2 * UNIT)), words, |ui| {
        ui.label(egui::RichText::new("PAUSED").font(look::titled(1.9)).color(look::WHITE));
        ui.add_space(1.4 * UNIT);
        for (name, does) in [("Resume", 0), ("Respawn", 3), ("Options", 1), ("Quit", 2)].into_iter().filter(|b| !(tunnel && b.1 == 3)) {
            if look::big(ui, name, does == 0).clicked() {
                match does {
                    0 => *shown = None,
                    // (Back where the run began, and back to play.)
                    3 => (asked.respawn, *shown) = (true, None),
                    1 => *shown = Some(Shown::Options(*page)),
                    _ => asked.quit = true,
                }
            }
            ui.add_space(0.5 * UNIT);
        }
    });
}

/// What the options' pages change.
pub struct Options<'a> {
    pub settings: &'a mut Settings,
    pub page: &'a mut Page,
    pub pick: &'a mut Pick,
    pub shown: &'a mut Option<Shown>,
}

/// `(open, words, slide)`: how far the frame is switched on, its words come, the page's rows slid in, 0 to 1. The frame at the left, the
/// screen's height; its head (Back, the title, the page back to its defaults) over the tabs down its left and the page at their right.
pub fn options(ui: &mut Ui, screen: Rect, (open, words, slide): (f32, f32, f32), o: &mut Options, asked: &mut Asked) {
    let width = options_wide(screen);
    let r = Rect::from_min_max(pos2(screen.left() + 2.0 * UNIT, screen.top() + 2.0 * UNIT), pos2(screen.left() + 2.0 * UNIT + width, screen.bottom() - 2.0 * UNIT));
    look::frame(ui, r, open);
    if words <= 0.0 {
        return;
    }
    let inner = r.shrink2(vec2(2.0 * UNIT, 1.5 * UNIT));
    inside(ui, inner, words, |ui| {
        ui.horizontal(|ui| {
            if look::button(ui, "\u{2039} Back", false, false).clicked() {
                *o.shown = Some(Shown::Paused);
            }
            ui.add_space(1.2 * UNIT);
            ui.label(egui::RichText::new("OPTIONS").font(look::titled(1.25)).color(CYAN));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if look::faint(ui, &format!("{} back to the defaults", o.page.name())).clicked() {
                    pages::reset(*o.page, o.settings);
                    *o.pick = Pick::default();
                    asked.changed = true;
                }
            });
        });
        ui.add_space(0.7 * UNIT);
        let line = ui.cursor().top();
        ui.painter().line_segment([pos2(inner.left(), line), pos2(inner.right(), line)], egui::Stroke::new(2.0, look::LINE));
        ui.add_space(1.1 * UNIT);
        let below = ui.available_rect_before_wrap();
        let tabs = Rect::from_min_max(below.min, pos2(below.left() + 15.0 * UNIT, below.bottom()));
        ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_max(tabs.min, pos2(tabs.right() - 1.2 * UNIT, tabs.bottom()))), |ui| {
            ui.spacing_mut().item_spacing.y = 0.5 * UNIT;
            for p in Page::ALL {
                if look::tab(ui, p.name(), p == *o.page).clicked() && p != *o.page {
                    *o.shown = Some(Shown::Options(p));
                    *o.pick = Pick::default();
                    look::untold(ui);
                }
            }
        });
        ui.painter().line_segment([pos2(tabs.right(), tabs.top()), pos2(tabs.right(), tabs.bottom())], egui::Stroke::new(3.0, look::LINE));
        // (A page changed: its rows slide in.)
        let mut page = Rect::from_min_max(pos2(tabs.right() + 1.8 * UNIT, below.top()), below.max);
        page.min.x += (1.0 - slide) * 0.8 * UNIT;
        ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
            ui.multiply_opacity(slide.max(0.2));
            let mut changed = false;
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                changed = pages::page(ui, *o.page, o.settings, o.pick);
            });
            asked.changed |= changed;
        });
    });
    beside(ui, screen, r, (open, words), o, asked);
}

/// What picking a device does, in a page.
const ADDS: &str = "Pick your stick or throttle once, in the list the browser opens. From then on the game has it as soon as the page opens, with all of its buttons and hats: left to itself, a browser shows it only once one of its buttons is pressed, and 32 of them at most. What you bound to it stays.";

/// The boxes at the right of the options, under where one is: what the setting pointed at does; on the Controls page, under it the devices.
fn beside(ui: &mut Ui, screen: Rect, panel: Rect, (open, words): (f32, f32), o: &mut Options, asked: &mut Asked) {
    let (left, right) = (panel.right() + 3.0 * UNIT, screen.right() - 2.5 * UNIT);
    if right - left < 14.0 * UNIT {
        return;
    }
    let said = Rect::from_min_max(pos2(left, screen.top() + SAID[0] * UNIT), pos2(right, screen.top() + SAID[1] * UNIT));
    look::frame(ui, said, open);
    let told = look::told(ui);
    inside(ui, said.shrink2(vec2(1.6 * UNIT, 1.4 * UNIT)), words, |ui| {
        match &told {
            Some((name, does)) => {
                ui.label(egui::RichText::new(name.to_uppercase()).font(look::titled(0.9)).color(look::HEADING));
                ui.add_space(0.6 * UNIT);
                ui.label(egui::RichText::new(does).font(look::read(1.05)).color(TEXT));
            }
            None => {
                ui.label(egui::RichText::new("Point at a setting to see what it does.").font(look::read(1.0)).color(SECOND));
            }
        }
    });
    if *o.page != Page::Controls {
        return;
    }
    let devices = Rect::from_min_max(pos2(left, said.bottom() + 2.0 * UNIT), pos2(right, screen.bottom() - 5.0 * UNIT));
    if devices.height() < 8.0 * UNIT {
        return;
    }
    look::frame(ui, devices, open);
    inside(ui, devices.shrink2(vec2(1.6 * UNIT, 1.4 * UNIT)), words, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("DEVICES").font(look::titled(0.9)).color(look::HEADING));
            if o.pick.may_ask {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    look::help(ui, ADDS);
                    asked.device |= look::button(ui, "Add a device\u{2026}", true, false).clicked();
                });
            }
        });
        ui.add_space(0.6 * UNIT);
        egui::ScrollArea::vertical().id_salt("devices").auto_shrink([false, false]).show(ui, |ui| {
            let pick = &mut *o.pick;
            crate::tune::devices(ui, (&pick.pads, pick.may_ask), &mut pick.devices);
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
