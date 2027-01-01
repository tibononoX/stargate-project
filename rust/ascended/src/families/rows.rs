//! The Nature Viewer's rows, one look for its trees' page and its grass's (the owner, 2026-12-22: "make use of drop down, spread the space
//! better, improve readability"; UI_STYLE, "Panel": a heading, then rows parted by faint lines): a row's name in a column of its own at the
//! left, what it is beside it; a choice among many a dropdown; a number its name, its bar and its figure on one line; the game's names in
//! plain words.
use egui::{Align, Layout, RichText, Ui, vec2};
use ui::look;

/// The share of a row its name takes; narrower than so many units, its name over what it is.
const NAME: f32 = 0.36;
const NARROW: f32 = 22.0;
/// A number's figure, at the right of its bar, units.
const FIGURE: f32 = 4.6;

/// How wide the viewer's patch is across (`View::reach`, its half): the world's trees in it alone, its land a little wider (`bounded::ground`),
/// past it a plain backdrop. The owner, 2026-12-22: "make the patch larger too, at least 2/3 times larger" (than 250 m across, all cut there).
/// The levels a viewer's trees are drawn at (`View::level`): each by how far it is, as the game draws them; all in full; all at their middle level; all at
/// their far one, the last before their pictures.
pub const LEVELS: [(&str, Option<u8>); 4] =
    [("By how far each is, as in the game", None), ("All in full", Some(0)), ("All at their middle level", Some(1)), ("All at their far level", Some(2))];
pub const REACHES: [(&str, Option<f64>); 7] = [
    ("80 m across", Some(40.0)),
    ("160 m across", Some(80.0)),
    ("250 m across", Some(125.0)),
    ("500 m across", Some(250.0)),
    ("750 m across", Some(375.0)),
    ("1 km across", Some(500.0)),
    ("The whole world, to its horizon", None),
];

/// A name of the game's (`OldLava`, `OneSided`) in plain words: "Old lava", "One sided".
pub fn words(name: &str) -> String {
    let mut out = String::new();
    for (k, c) in name.chars().enumerate() {
        if k > 0 && c.is_uppercase() && !out.ends_with(' ') {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// A part's heading, its "?" at the far end of it: no wider than where it stands (one after the other, the heading takes all of it, and the "?" goes past,
/// the figures of every bar under it out of sight).
pub fn headed(ui: &mut Ui, name: &str, help: &str) {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 1.4 * look::UNIT), Layout::right_to_left(Align::Center), |ui| {
        look::help(ui, help);
        look::heading(ui, name);
    });
}

/// A row: its name at the left, `inside` beside it (under it, in a narrow column), a faint line under it.
fn row(ui: &mut Ui, name: &str, top: bool, inside: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    ui.add_space(0.15 * look::UNIT);
    if w < NARROW * look::UNIT {
        ui.add(egui::Label::new(RichText::new(name).font(look::read(0.85)).color(look::SECOND)).wrap());
        ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w);
            inside(ui);
        });
    } else {
        laid(ui, (name, w, top), inside);
    }
    ui.add_space(0.15 * look::UNIT);
    let (left, y) = (ui.min_rect().left(), ui.cursor().top() - 0.5 * ui.spacing().item_spacing.y);
    ui.painter().hline(left..=left + w, y, egui::Stroke::new(1.0, look::faded(look::LINE, 0.22)));
}

/// A row's name in its column, what it is in the next.
fn laid(ui: &mut Ui, (name, w, top): (&str, f32, bool), inside: impl FnOnce(&mut Ui)) {
    let layout = Layout::left_to_right(if top { Align::Min } else { Align::Center });
    ui.allocate_ui_with_layout(vec2(w, 1.7 * look::UNIT), layout, |ui| {
        ui.allocate_ui_with_layout(vec2(w * NAME, 1.7 * look::UNIT), Layout::left_to_right(Align::Center), |ui| {
            ui.set_width(w * NAME - 0.4 * look::UNIT);
            ui.add(egui::Label::new(RichText::new(name).font(look::read(0.9)).color(look::SECOND)).wrap());
        });
        // (One line of it is level with its name: as high, its middle on the same line; more of them begin at the top.)
        let (high, beside) = if top { (0.0, Layout::top_down(Align::Min)) } else { (1.7 * look::UNIT, Layout::left_to_right(Align::Center)) };
        ui.allocate_ui_with_layout(vec2(ui.available_width(), high), beside, |ui| {
            ui.set_width(ui.available_width());
            inside(ui);
        });
    });
}

/// What is known, in a row: its name, its words (one line each, wrapped if long), in `colour`.
pub fn fact(ui: &mut Ui, name: &str, value: &str, colour: egui::Color32) {
    row(ui, name, true, |ui| {
        ui.add_space(0.2 * look::UNIT);
        ui.add(egui::Label::new(RichText::new(value).font(look::strong(0.95)).color(colour)).wrap());
    });
}

/// The same, short, its "?" at the row's end.
pub fn fact_helped(ui: &mut Ui, name: &str, (value, colour): (&str, egui::Color32), help: &str) {
    row(ui, name, true, |ui| {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            look::help(ui, help);
            // (As low in its row as `fact`'s.)
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.add_space(0.2 * look::UNIT);
                ui.add(egui::Label::new(RichText::new(value).font(look::strong(0.95)).color(colour)).truncate());
            });
        });
    });
}

/// Two figures of one thing in a row, side by side, under what `heads` calls them; its "?" at the row's end, if it has one.
pub fn pair(ui: &mut Ui, name: &str, two: [&str; 2], help: &str) {
    row(ui, name, true, |ui| {
        two_of(ui, two, (look::strong(0.95), look::TEXT), help);
    });
}
/// What the two of the rows under it are.
pub fn heads(ui: &mut Ui, two: [&str; 2]) {
    row(ui, "", true, |ui| two_of(ui, two, (look::read(0.8), look::SECOND), ""));
}
fn two_of(ui: &mut Ui, two: [&str; 2], (font, colour): (egui::FontId, egui::Color32), help: &str) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        if help.is_empty() {
            ui.add_space(1.6 * look::UNIT);
        } else {
            look::help(ui, help);
        }
        let wide = 0.5 * (ui.available_width() - ui.spacing().item_spacing.x);
        for words in two.into_iter().rev() {
            ui.allocate_ui_with_layout(vec2(wide, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(wide);
                ui.add_space(0.2 * look::UNIT);
                ui.add(egui::Label::new(RichText::new(words).font(font.clone()).color(colour)).wrap());
            });
        }
    });
}

/// One of many, by a dropdown, in a row: its name, the dropdown, its "?". Gives the one picked if it is another.
pub fn pick(ui: &mut Ui, (id, name): (&str, &str), options: &[String], chosen: usize, help: &str) -> Option<usize> {
    let mut to = None;
    row(ui, name, false, |ui| {
        // (Its "?" first, at the right; the dropdown as wide as is left, its words cut short if they are longer.)
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            look::help(ui, help);
            let shown = options.get(chosen).map_or("–", String::as_str);
            let combo = egui::ComboBox::from_id_salt(id).selected_text(shown).truncate().width(ui.available_width()).height(24.0 * look::UNIT);
            look::dropped(ui, combo, |ui| {
                for (k, o) in options.iter().enumerate() {
                    if ui.selectable_label(k == chosen, o).clicked() && k != chosen {
                        to = Some(k);
                    }
                }
            });
        });
    });
    to
}

/// A row with ‹ ›: its name, what it shows, its "?". Gives -1 or 1 when stepped.
pub fn stepped(ui: &mut Ui, name: &str, shown: &str, help: &str) -> Option<isize> {
    let mut by = None;
    row(ui, name, false, |ui| {
        ui.horizontal(|ui| {
            if look::button(ui, "‹", true, false).clicked() {
                by = Some(-1);
            }
            ui.label(RichText::new(shown).font(look::strong(0.95)).color(look::CYAN));
            if look::button(ui, "›", true, false).clicked() {
                by = Some(1);
            }
            look::help(ui, help);
        });
    });
    by
}

/// A number tried by its bar, in a row: its name, the bar (`share` of it), its figure in `colour` (its own told as the figure is pointed at).
/// Gives the share it is moved to.
pub fn number(ui: &mut Ui, name: &str, told: (&str, &str, egui::Color32), share: f64) -> Option<f64> {
    moved(ui, name, told, share, false).and_then(|m| if let Moves::To(share) = m { Some(share) } else { None })
}
/// What a number's row was asked: another share of its bar; back to what it was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves {
    To(f64),
    Back,
}
/// The same; its figure clicked puts it back, where it has something to go `back` to.
pub fn moved(ui: &mut Ui, name: &str, (figure, own, colour): (&str, &str, egui::Color32), share: f64, back: bool) -> Option<Moves> {
    let mut to = None;
    row(ui, name, false, |ui| {
        ui.horizontal(|ui| {
            let wide = (ui.available_width() - FIGURE * look::UNIT).max(look::UNIT);
            ui.allocate_ui_with_layout(vec2(wide, 1.2 * look::UNIT), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(wide);
                to = crate::editor::light::bar(ui, Some(share)).map(Moves::To);
            });
            let figure = egui::Label::new(RichText::new(figure).font(look::strong(0.9)).color(colour));
            if ui.add(if back { figure.sense(egui::Sense::click()) } else { figure }).on_hover_text(own).clicked() {
                to = Some(Moves::Back);
            }
        });
    });
    to
}

/// A colour tried, in a row: its name, itself (a click opens its hue, strength and light, a bar each), its figures in `ink` (its own told as they are pointed at).
/// Gives the one picked.
pub fn coloured(ui: &mut Ui, name: &str, now: [u8; 3], (figure, own, ink): (&str, &str, egui::Color32)) -> Option<[u8; 3]> {
    let mut to = None;
    row(ui, name, false, |ui| {
        ui.horizontal(|ui| {
            let wide = (ui.available_width() - (FIGURE + 1.0) * look::UNIT).max(look::UNIT);
            let (r, itself) = ui.allocate_exact_size(vec2(wide, 1.2 * look::UNIT), egui::Sense::click());
            itself.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, true, name));
            ui.painter().rect_filled(r, 0.0, egui::Color32::from_rgb(now[0], now[1], now[2]));
            ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, if itself.hovered() { look::CYAN } else { look::LINE }), egui::StrokeKind::Inside);
            egui::Popup::menu(&itself).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                // (Its names beside its bars.)
                ui.set_width((NARROW + 1.0) * look::UNIT);
                to = hued(ui, itself.id, now);
            });
            ui.label(RichText::new(figure).font(look::strong(0.9)).color(ink)).on_hover_text(own);
        });
    });
    to
}
/// Its three bars. (Kept beside it: grey or black, a colour's hue and strength cannot be told from it.)
fn hued(ui: &mut Ui, id: egui::Id, now: [u8; 3]) -> Option<[u8; 3]> {
    use egui::ecolor::{Hsva, HsvaGamma};
    let kept = ui.data(|d| d.get_temp::<([u8; 3], [f32; 3])>(id)).filter(|k| k.0 == now).map(|k| k.1);
    let mut all = kept.unwrap_or_else(|| {
        let c = HsvaGamma::from(Hsva::from_srgb(now));
        [c.h, c.s, c.v]
    });
    let mut moved = false;
    for (v, (name, most, unit)) in all.iter_mut().zip([("Hue", 360.0, "°"), ("Strength", 100.0, " %"), ("Light", 100.0, " %")]) {
        let figure = format!("{:.0}{unit}", *v * most);
        if let Some(share) = number(ui, name, (&figure, &figure, look::TEXT), f64::from(*v)) {
            (*v, moved) = (share as f32, true);
        }
    }
    let to = moved.then(|| Hsva::from(HsvaGamma { h: all[0], s: all[1], v: all[2], a: 1.0 }).to_srgb());
    ui.data_mut(|d| d.insert_temp(id, (to.unwrap_or(now), all)));
    to
}

/// What is in it stays the same thing whatever rows come and go over it: a bar held is still held as its first move brings another row. Its name once in a
/// tab at most.
pub fn lasting<R>(ui: &mut Ui, name: &str, inside: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.scope_id().with(name);
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), inside).inner
}

/// Boxes to tick in a row: each its words and whether it is ticked; with none, what it stands for is not made yet (shown faint, never
/// ticked). Gives whether one was ticked or unticked.
pub fn ticks(ui: &mut Ui, name: &str, boxes: &mut [(&str, Option<&mut bool>)], help: &str) -> bool {
    let mut changed = false;
    row(ui, name, true, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (words, on) in boxes.iter_mut() {
                changed |= tick(ui, words, on.as_deref_mut());
            }
            look::help(ui, help);
        });
    });
    changed
}

/// A box to tick and its words: filled cyan when ticked; faint while what it stands for is not made yet.
fn tick(ui: &mut Ui, words: &str, on: Option<&mut bool>) -> bool {
    let u = look::UNIT;
    let made = on.is_some();
    let galley = ui.painter().layout_no_wrap(words.to_string(), look::read(0.9), look::TEXT);
    let (r, response) = ui.allocate_exact_size(vec2(1.5 * u + galley.size().x + 0.5 * u, 1.6 * u), if made { egui::Sense::click() } else { egui::Sense::hover() });
    let b = egui::Rect::from_center_size(egui::pos2(r.left() + 0.5 * u, r.center().y), egui::Vec2::splat(0.85 * u));
    let (p, lit, ticked) = (ui.painter(), made && response.hovered(), on.as_deref().copied().unwrap_or(false));
    response.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::CheckBox, made, ticked, words));
    let edge = if lit {
        look::CYAN
    } else if made {
        look::LINE
    } else {
        look::faded(look::LINE, 0.4)
    };
    p.rect_stroke(b, 0.0, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    if ticked {
        p.rect_filled(b.shrink(0.2 * u), 0.0, look::CYAN);
    }
    let colour = if !made {
        look::faded(look::SECOND, 0.55)
    } else if lit {
        look::CYAN
    } else {
        look::TEXT
    };
    p.text(egui::pos2(b.right() + 0.4 * u, r.center().y), egui::Align2::LEFT_CENTER, words, look::read(0.9), colour);
    if !made {
        response.on_hover_text("Not made yet: its slice of the plant maker's plan brings it.");
        return false;
    }
    match on {
        Some(on) if response.clicked() => {
            *on = !*on;
            true
        }
        _ => false,
    }
}

/// Buttons in a row of their own, under a section's heading.
pub fn buttons(ui: &mut Ui, inside: impl FnOnce(&mut Ui)) {
    ui.add_space(0.2 * look::UNIT);
    ui.horizontal_wrapped(inside);
    ui.add_space(0.1 * look::UNIT);
}
/// One of them, faint and not to be pressed where it `can` not be.
pub fn offered(ui: &mut Ui, text: &str, can: bool) -> egui::Response {
    ui.add_enabled_ui(can, |ui| look::button(ui, text, true, false)).inner
}
