//! The Controls page's finer parts (today's ControlsPage.tsx `Tune` and `Devices`, CameraTrial.tsx `Curve`): an axis's tuning, its curve drawn
//! with where the axis is now; a stick's curve for looking round; the controllers as they are held, their sticks and the buttons down.
use egui::{Sense, Stroke, Ui, pos2, vec2};
use sim::binds::{Source, Tuning, tuned};

use crate::PadShown;
use crate::look::{self, AMBER, CYAN, LINE, SECOND, TEXT, UNIT};
use crate::pages::{bar, choices, row};

/// A curve drawn in a square `side` wide: from -1 to 1 each way (`both`), else from 0 to 1; a dot where the axis is now.
pub fn curve(ui: &mut Ui, side: f32, f: impl Fn(f64) -> f64, both: bool, dot: Option<(f64, f64)>) {
    let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let p = ui.painter();
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(LINE, 0.5)), egui::StrokeKind::Inside);
    let at = |x: f64, y: f64| {
        let (x, y) = if both { ((x + 1.0) / 2.0, (y + 1.0) / 2.0) } else { (x, y) };
        pos2(r.left() + x as f32 * r.width(), r.bottom() - y as f32 * r.height())
    };
    if both {
        let faint = Stroke::new(1.0, look::faded(LINE, 0.35));
        p.line_segment([at(-1.0, 0.0), at(1.0, 0.0)], faint);
        p.line_segment([at(0.0, -1.0), at(0.0, 1.0)], faint);
    }
    let points = (0..=40).map(|i| f64::from(i) / 40.0).map(|t| if both { 2.0 * t - 1.0 } else { t }).map(|x| at(x, f(x).clamp(-1.0, 1.0))).collect();
    p.add(egui::Shape::line(points, Stroke::new(1.5, CYAN)));
    if let Some((x, y)) = dot {
        p.circle_filled(at(x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0)), 0.18 * UNIT, AMBER);
    }
}

/// Where an axis is now (-1 to 1), as the controllers held give it: the furthest of those it may be; none for the mouse.
pub fn now_of(source: &Source, pads: &[PadShown]) -> Option<f64> {
    let Source::Axis(device, index) = source else { return None };
    let theirs = pads.iter().filter(|p| device.as_deref().map_or(p.standard, |d| p.name == d));
    Some(theirs.filter_map(|p| p.axes.get(*index).copied().flatten()).map(f64::from).fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a }))
}

/// An axis's tuning (today's `Tune`): its curve and where it is; turned the other way; its whole way one way, a throttle's; its dead zone, its
/// saturations, its curve. Says if it changed.
pub fn tune(ui: &mut Ui, t: &mut Tuning, throttle: bool, now: Option<f64>) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        curve(ui, 6.0 * UNIT, |v| tuned(v, &Tuning { invert: false, ..*t }), true, now.map(|raw| (raw, tuned(raw, t))));
        ui.add_space(UNIT);
        ui.vertical(|ui| {
            changed |= row(ui, "Invert", "The axis the other way round.", |ui| choices(ui, &mut t.invert, &[(false, "Off"), (true, "On")]));
            if throttle {
                changed |= row(
                    ui,
                    "Full range",
                    "A throttle's lever with its whole way one way: none at its bottom, all at its top (its dead zone at the bottom), ahead; Reverse (below, once this is on) turns it to back, in hover. In flight mode it sets the throttle where the lever stands.",
                    |ui| choices(ui, &mut t.full, &[(false, "Off"), (true, "On")]),
                );
            }
            let dead = if t.full { "Nothing near the bottom of its way, as a share of it: a lever pulled right back gives none." } else { "Nothing round the axis's middle, as a share of its way to its end: a stick's rest is never quite its middle." };
            let rows: [(&str, &str, &mut f64, [f32; 3]); 4] = [
                ("Dead zone", dead, &mut t.dead, [0.0, 0.5, 0.01]),
                ("Saturation X", "How far along the axis it gives the most it gives: under 100 the end of its way is reached before the stick's.", &mut t.sat_x, [0.05, 1.0, 0.01]),
                ("Saturation Y", "The most it gives, at the end of its way: under 100 never all of it.", &mut t.sat_y, [0.0, 1.0, 0.01]),
                ("Curve", "Straight at 0; over it soft round the middle for fine control and steep at the ends; under it the other way.", &mut t.curve, [-1.0, 1.0, 0.01]),
            ];
            for (name, help, v, bounds) in rows {
                let mut f = *v as f32;
                if row(ui, name, help, |ui| bar(ui, &mut f, bounds, |v| format!("{:.0}", v * 100.0))) {
                    (*v, changed) = (f64::from(f), true);
                }
            }
        });
    });
    changed
}

/// A standard pad's buttons, short, for its grid.
const SHORT: [&str; 17] = ["A", "B", "X", "Y", "LB", "RB", "LT", "RT", "View", "Menu", "LS", "RS", "Up", "Down", "Left", "Right", "Guide"];

/// The controllers plugged in (today's `Devices`), each a heading that opens (`open`, their names; shut at first): its name, what it has,
/// a dot lit while anything of it is pressed; opened, its axes by name, each where it is, then its buttons, a grid lit as they are pressed,
/// and those pressed named.
pub fn devices(ui: &mut Ui, pads: &[PadShown], open: &mut Vec<String>) {
    if pads.is_empty() {
        // (A browser tells of a device once something of it is pressed.)
        let none = if cfg!(target_arch = "wasm32") { "None yet: plug one in, then press one of its buttons." } else { "None yet: plug one in." };
        ui.label(egui::RichText::new(none).font(look::read(0.9)).color(SECOND));
    }
    for p in pads {
        let shut = !open.contains(&p.name);
        let pressed: Vec<usize> = p.buttons.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect();
        let seen = p.axes.iter().flatten().count();
        let has = if p.standard { "standard pad".to_string() } else { format!("{} buttons, {seen} axes so far", p.buttons.len()) };
        // (Its heading: a chevron, its name, what it has; the dot.)
        let (r, click) = ui.allocate_exact_size(vec2(ui.available_width(), 2.2 * UNIT), Sense::click());
        let painter = ui.painter();
        let hot = click.hovered();
        if hot {
            painter.rect_filled(r, 0.0, look::faded(LINE, 0.08));
        }
        let mid = r.center().y;
        // (A chevron, pointing right shut, down open.)
        let (x, w) = (r.left() + 0.6 * UNIT, 0.25 * UNIT);
        let stroke = Stroke::new(1.5, if hot { CYAN } else { SECOND });
        let tip = if shut { [pos2(x - w / 2.0, mid - w), pos2(x + w / 2.0, mid), pos2(x - w / 2.0, mid + w)] } else { [pos2(x - w, mid - w / 2.0), pos2(x, mid + w / 2.0), pos2(x + w, mid - w / 2.0)] };
        painter.line_segment([tip[0], tip[1]], stroke);
        painter.line_segment([tip[1], tip[2]], stroke);
        painter.text(pos2(r.left() + 1.5 * UNIT, mid), egui::Align2::LEFT_CENTER, &p.name, look::strong(1.0), if hot { CYAN } else { TEXT });
        painter.text(pos2(r.right() - 1.6 * UNIT, mid), egui::Align2::RIGHT_CENTER, has, look::read(0.85), SECOND);
        painter.circle_filled(pos2(r.right() - 0.6 * UNIT, mid), 0.3 * UNIT, if pressed.is_empty() { look::faded(LINE, 0.3) } else { CYAN });
        if click.clicked() {
            if shut {
                open.push(p.name.clone());
            } else {
                open.retain(|n| *n != p.name);
            }
        }
        ui.painter().line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], egui::Stroke::new(1.0, look::faded(LINE, 0.25)));
        if shut {
            continue;
        }
        ui.add_space(0.4 * UNIT);
        ui.indent(&p.name, |ui| device(ui, p, &pressed));
        ui.add_space(0.6 * UNIT);
    }
}

/// An opened device: its axes, its buttons.
fn device(ui: &mut Ui, p: &PadShown, pressed: &[usize]) {
    let small = |ui: &mut Ui, t: &str| {
        ui.label(egui::RichText::new(t).font(look::titled(0.7)).color(look::HEADING));
    };
    small(ui, "AXES");
    let name = 10.0 * UNIT;
    let bar = (ui.available_width() - name - 4.0 * UNIT).clamp(4.0 * UNIT, 14.0 * UNIT);
    for (i, v) in p.axes.iter().enumerate() {
        let Some(v) = v else { continue };
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(name, 1.3 * UNIT), Sense::hover());
            ui.painter().text(pos2(r.left(), r.center().y), egui::Align2::LEFT_CENTER, crate::controls::axis_name(p.standard, i), look::read(0.9), SECOND);
            let (r, _) = ui.allocate_exact_size(vec2(bar, 0.7 * UNIT), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(r, 0.0, look::faded(LINE, 0.2));
            painter.line_segment([pos2(r.center().x, r.top() - 2.0), pos2(r.center().x, r.bottom() + 2.0)], egui::Stroke::new(1.0, look::faded(LINE, 0.6)));
            let x = r.center().x + v.clamp(-1.0, 1.0) * r.width() / 2.0;
            painter.rect_filled(egui::Rect::from_two_pos(pos2(r.center().x, r.top()), pos2(x, r.bottom())), 0.0, look::faded(CYAN, 0.85));
            ui.label(egui::RichText::new(format!("{v:+.2}")).font(look::read(0.85)).color(TEXT));
        });
    }
    if !p.standard && p.axes.iter().all(Option::is_none) {
        ui.label(egui::RichText::new("Move one to see it.").font(look::read(0.85)).color(SECOND));
    }
    ui.add_space(0.5 * UNIT);
    small(ui, "BUTTONS");
    // (Each one a cell, its name or its number, lit while it is held; a device that is no standard pad to the next eight past those heard of.)
    let count = if p.standard { p.buttons.len() } else { p.buttons.len().div_ceil(8).max(1) * 8 };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.25 * UNIT, 0.25 * UNIT);
        for i in 0..count {
            let label = if p.standard { SHORT.get(i).map_or_else(|| (i + 1).to_string(), |s| (*s).to_string()) } else { (i + 1).to_string() };
            let held = p.buttons.get(i).copied().unwrap_or(false);
            let g = ui.painter().layout_no_wrap(label, look::read(0.75), if held { look::ON_CYAN } else { SECOND });
            let (r, _) = ui.allocate_exact_size(vec2((g.size().x + 0.8 * UNIT).max(1.9 * UNIT), 1.4 * UNIT), Sense::hover());
            let painter = ui.painter();
            if held {
                painter.rect_filled(r, 0.0, CYAN);
            } else {
                painter.rect_stroke(r, 0.0, egui::Stroke::new(1.0, look::faded(LINE, 0.35)), egui::StrokeKind::Inside);
            }
            painter.galley(r.center() - g.size() / 2.0, g, TEXT);
        }
    });
    let said = if pressed.is_empty() { "none".to_string() } else { pressed.iter().map(|i| if p.standard { crate::controls::button_name(true, *i) } else { (i + 1).to_string() }).collect::<Vec<_>>().join(", ") };
    ui.add_space(0.3 * UNIT);
    ui.label(egui::RichText::new(format!("Pressed: {said}")).font(look::read(0.85)).color(if pressed.is_empty() { SECOND } else { TEXT }));
}
