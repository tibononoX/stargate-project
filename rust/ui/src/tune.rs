//! The Controls page's finer parts (today's ControlsPage.tsx `Tune` and `Devices`, CameraTrial.tsx `Curve`): an axis's tuning, its curve drawn
//! with where the axis is now; a stick's curve for looking round; the controllers as they are held, their sticks and the buttons down.
use egui::{Sense, Stroke, Ui, pos2, vec2};
use sim::binds::{Source, Tuning, tuned};

use crate::PadShown;
use crate::controls::{PAD_AXES, PAD_BUTTONS};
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
    Some(theirs.filter_map(|p| p.axes.get(*index)).map(|v| f64::from(*v)).fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a }))
}

/// An axis's tuning (today's `Tune`): its curve and where it is; turned the other way; its whole way one way, a throttle's; its dead zone, its
/// saturations, its curve. Says if it changed.
pub fn tune(ui: &mut Ui, t: &mut Tuning, throttle: bool, now: Option<f64>) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_space(2.0 * UNIT);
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

/// The controllers plugged in (today's `Devices`): each one's name, its sticks and the buttons held, live.
pub fn devices(ui: &mut Ui, pads: &[PadShown]) {
    if pads.is_empty() {
        ui.label(egui::RichText::new("None yet: plug one in.").font(look::read(0.9)).color(SECOND));
    }
    for p in pads {
        let name = if p.standard { format!("{} (standard)", p.name) } else { p.name.clone() };
        ui.label(egui::RichText::new(name).font(look::strong(0.95)).color(TEXT));
        for (i, v) in p.axes.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized(vec2(13.0 * UNIT, 1.2 * UNIT), egui::Label::new(egui::RichText::new(PAD_AXES.get(i).copied().unwrap_or("Axis")).color(SECOND)));
                let (r, _) = ui.allocate_exact_size(vec2(14.0 * UNIT, 0.7 * UNIT), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(r, 0.0, look::faded(LINE, 0.25));
                let x = r.center().x + v.clamp(-1.0, 1.0) * r.width() / 2.0;
                painter.rect_filled(egui::Rect::from_two_pos(pos2(r.center().x, r.top()), pos2(x, r.bottom())), 0.0, look::faded(CYAN, 0.85));
                ui.label(egui::RichText::new(format!("{v:+.2}")).font(look::read(0.9)).color(TEXT));
            });
        }
        let held: Vec<&str> = p.buttons.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| PAD_BUTTONS.get(i).copied().unwrap_or("?")).collect();
        let said = if held.is_empty() { "none".to_string() } else { held.join(", ") };
        ui.label(egui::RichText::new(format!("Buttons held: {said}")).font(look::read(0.9)).color(SECOND));
    }
}
