//! The developer's panel (F3, in a development build, and in a page, the site's admins' alone): what is tuned or tried while the game is made, out of the players' menus. Small,
//! at the bottom left; its figures come from the game live, in groups that follow what one does (as today's figures in the view's corner); its
//! buttons are the keys of `desk` that try things.
use egui::{Rect, Sense, Ui, UiBuilder, pos2, vec2};
use sim::clock::{PACES, Pace};

use crate::Asked;
use crate::look::{self, SECOND, TEXT, UNIT};

/// What its buttons ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    /// On foot, or flying again (F6).
    Walk,
    /// An hour later, or sooner (PageUp, PageDown).
    Later,
    Sooner,
    /// Edges smoothed the next way (F7).
    Edges,
    /// The glow round what is bright, the next way (F2).
    Glow,
    /// Waiting for the screen, or not (F10).
    Waits,
    /// What the last frames took, printed (F8).
    Times,
    /// The graphics card lost on purpose (F9).
    Lose,
    /// The far land coloured by its map's levels and baked pages, or not (F4).
    Levels,
    /// The jumper's HUD hidden, or not (F5).
    Hud,
    /// A numbered mark left in the run's log, with where one is (F12).
    Mark,
}

/// A line of the panel: a group's heading; a figure, its name and its value; the same with its last values beside it, oldest first, as a small graph from 0 with a line across at a value worth
/// seeing (a frame's 16.7 ms), or with none (0) from their own least to their own most; a button that is on, lit.
#[derive(Clone, Debug, PartialEq)]
pub enum DevLine {
    Head(&'static str),
    Row(&'static str, String),
    Graph(&'static str, String, Vec<f32>, f32),
    On(Do),
}

/// Its buttons, short, with their keys.
const BUTTONS: [(Do, &str); 11] = [
    (Do::Mark, "F12 mark"),
    (Do::Walk, "F6 foot/fly"),
    (Do::Later, "PgUp +1 h"),
    (Do::Sooner, "PgDn -1 h"),
    (Do::Edges, "F7 edges"),
    (Do::Glow, "F2 glow"),
    (Do::Waits, "F10 wait"),
    (Do::Times, "F8 times"),
    (Do::Lose, "F9 lose card"),
    (Do::Levels, "F4 levels"),
    (Do::Hud, "F5 no HUD"),
];

/// Its width and its words' size.
const WIDE: f32 = 27.5 * UNIT;
const NAME: f32 = 6.5 * UNIT;
/// What a value with a graph beside it has.
const VALUE: f32 = 11.0 * UNIT;
/// What is under its lines and over them: its name, its clock, its buttons, units; a line, a heading.
const REST: f32 = 9.0;
const LINE: f32 = 1.05;
const HEAD: f32 = 1.3;
/// How far down it may begin at the highest, in units.
pub const HIGHEST: f32 = 6.0;

/// Those of its lines there is room for, `room` units of them: what a frame is made of goes first, then what is told of the world, each from its last; what just happened, what one does and
/// how to come back last of all. Its buttons are always there.
fn fitted(lines: &[DevLine], room: f32) -> Vec<&DevLine> {
    let mut all: Vec<&DevLine> = lines.iter().filter(|l| !matches!(l, DevLine::On(_))).collect();
    let high = |l: &&DevLine| match l {
        DevLine::Head(_) => HEAD,
        // (A long one goes on under itself.)
        DevLine::Row(_, v) => LINE * (1 + v.chars().count() / 52) as f32,
        _ => LINE,
    };
    while !all.is_empty() && all.iter().map(high).sum::<f32>() > room {
        let last = |group: &str| {
            let from = all.iter().position(|l| matches!(l, DevLine::Head(h) if *h == group))?;
            Some(from + all[from + 1..].iter().position(|l| matches!(l, DevLine::Head(_))).unwrap_or(all.len() - from - 1))
        };
        all.remove(last("FRAMES").or_else(|| last("WORLD")).unwrap_or(all.len() - 1));
    }
    all
}

/// The panel at the bottom left, small and see-through: its figures in groups as the game gives them (what one does decides which), then the worlds'
/// clock's pace and hour, then its buttons, a row of small ones.
/// Its left side at `left`, never higher than `most` units down (under the options' box that says what a setting does): `fitted`. `tried`: whether the address book lists the gates to test on, its last button's. Gives where it is drawn.
pub fn panel(ui: &mut Ui, (left, most): (f32, f32), lines: &[DevLine], (pace, hour): (Option<Pace>, Option<f64>), (asked, tried): (&mut Asked, &mut bool)) -> Rect {
    let screen = ui.max_rect();
    let room = Rect::from_min_max(pos2(left, screen.top() + most * UNIT), pos2(left + WIDE, screen.bottom() - 1.2 * UNIT));
    let behind = ui.painter().add(egui::Shape::Noop);
    // (Laid out once to know its height, then where it ends at the bottom.)
    let id = egui::Id::NULL.with("dev high");
    let high = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(room.height());
    // (On a whole pixel: else its rows snap to one pixel, then the next, frame after frame, and are seen to jump.)
    let top = (room.bottom() - high).max(room.top()).round();
    let inner = Rect::from_min_max(pos2(room.left() + 0.7 * UNIT, top + 0.5 * UNIT), pos2(room.right() - 0.6 * UNIT, room.bottom() - 0.5 * UNIT));
    let held = ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.spacing_mut().item_spacing.y = 0.1 * UNIT;
        ui.label(egui::RichText::new("DEV  ·  F3").font(look::titled(0.6)).color(SECOND));
        for l in fitted(lines, room.height() / UNIT - REST) {
            match l {
                DevLine::Head(h) => {
                    ui.add_space(0.25 * UNIT);
                    ui.label(egui::RichText::new(*h).font(look::titled(0.58)).color(look::HEADING));
                }
                DevLine::Row(name, value) => row(ui, name, value, None),
                DevLine::Graph(name, value, values, mark) => row(ui, name, value, Some((values, *mark))),
                DevLine::On(_) => {}
            }
        }
        if let Some(pace) = pace {
            clock(ui, pace, hour, asked);
        }
        ui.add_space(0.35 * UNIT);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.25 * UNIT, 0.25 * UNIT);
            // (What a page has: a browser always waits for the screen, and a card lost there is not asked for again.)
            for (does, name) in BUTTONS.into_iter().filter(|b| !cfg!(target_arch = "wasm32") || !matches!(b.0, Do::Waits | Do::Lose)) {
                if chip(ui, name, lines.contains(&DevLine::On(does))).clicked() {
                    asked.dev.push(does);
                }
            }
            // (Kept over runs, with the book's own.)
            if chip(ui, "test gates", *tried).clicked() {
                *tried = !*tried;
                asked.changed = true;
            }
        });
    });
    // (Its height kept in whole pixels, and changed only when it has: a line more or less, not a fraction a frame.)
    let used = (held.response.rect.bottom() - top + 0.5 * UNIT).ceil();
    if (used - high).abs() >= 2.0 {
        ui.ctx().data_mut(|d| d.insert_temp(id, used));
    }
    let used = if (used - high).abs() >= 2.0 { used } else { high };
    let r = Rect::from_min_max(pos2(room.left(), top), pos2(room.right(), (top + used).min(room.bottom())));
    let shapes = vec![
        egui::Shape::rect_filled(r, 0.0, egui::Color32::from_black_alpha(195)),
        egui::Shape::line_segment([r.left_top(), r.left_bottom()], egui::Stroke::new(2.0, look::faded(look::LINE, 0.6))),
    ];
    ui.painter().set(behind, egui::Shape::Vec(shapes));
    r
}

/// A figure: its name in their column (a longer one has the room it needs, its value after it), its value, its graph if it has one.
fn row(ui: &mut Ui, name: &str, value: &str, drawn: Option<(&[f32], f32)>) {
    ui.horizontal_top(|ui| {
        let named = ui.painter().layout_no_wrap(name.into(), look::read(0.72), SECOND);
        let (r, _) = ui.allocate_exact_size(vec2(NAME.max(named.size().x), 0.95 * UNIT), Sense::hover());
        ui.painter().galley(r.left_top(), named, SECOND);
        let Some((values, mark)) = drawn else {
            ui.add(egui::Label::new(egui::RichText::new(value).font(look::read(0.72)).color(TEXT)).wrap());
            return;
        };
        let (r, _) = ui.allocate_exact_size(vec2(VALUE, 0.95 * UNIT), Sense::hover());
        ui.painter().text(r.left_top(), egui::Align2::LEFT_TOP, value, look::read(0.72), TEXT);
        graph(ui, values, mark);
    });
}

/// The worlds' clock, for who works on the game alone (the owner, 2026-12-22: "Speeding or holding the clock will be only a debug option"): how it goes
/// on, one of many; the hour where one is, from which it then goes on as life does.
fn clock(ui: &mut Ui, pace: Pace, hour: Option<f64>, asked: &mut Asked) {
    let named = |ui: &mut Ui, name: &str| {
        let (r, named) = ui.allocate_exact_size(vec2(NAME, 1.1 * UNIT), Sense::hover());
        named.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name));
        ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, name, look::read(0.72), SECOND);
    };
    ui.add_space(0.25 * UNIT);
    ui.horizontal(|ui| {
        named(ui, "Its pace");
        let said = |p: Pace| egui::RichText::new(p.name()).font(look::read(0.72));
        egui::ComboBox::from_id_salt("its pace").selected_text(said(pace)).width(ui.available_width()).show_ui(ui, |ui| {
            for p in PACES {
                if ui.selectable_label(p == pace, said(p)).clicked() && p != pace {
                    asked.pace = Some(p);
                }
            }
        });
    });
    let Some(h) = hour else { return };
    ui.horizontal(|ui| {
        named(ui, "The hour here");
        let mut v = h.rem_euclid(24.0) as f32;
        let told = |v: f32| {
            let m = (v * 60.0) as u32;
            format!("{:02}:{:02}", m / 60, m % 60)
        };
        if crate::pages::bar_sized(ui, &mut v, [0.0, 23.75, 0.25], (vec2(9.5 * UNIT, 0.9 * UNIT), look::read(0.72)), told) {
            asked.hour = Some(f64::from(v));
        }
    });
}

/// A figure's last values as a line beside it: from 0 to a little over the highest (or the mark), the mark a faint line across; with no mark, from their least to their most, a fiftieth of it at
/// the least (what hardly changes is a flat line in the middle, not one on an edge).
fn graph(ui: &mut Ui, values: &[f32], mark: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 0.95 * UNIT), Sense::hover());
    let p = ui.painter();
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.0, look::faded(look::LINE, 0.25)), egui::StrokeKind::Inside);
    let [least, most] = values.iter().fold([f32::MAX, mark], |[a, b], v| [a.min(*v), b.max(*v)]);
    let (from, over) = if mark > 0.0 {
        (0.0, most * 1.15)
    } else {
        let wide = ((most - least) * 1.3).max(most * 0.02).max(1e-6);
        ((most + least - wide) / 2.0, wide)
    };
    let y = |v: f32| r.bottom() - ((v - from) / over).clamp(0.0, 1.0) * r.height();
    if mark > 0.0 {
        p.line_segment([pos2(r.left(), y(mark)), pos2(r.right(), y(mark))], egui::Stroke::new(1.0, look::faded(look::HEADING, 0.5)));
    }
    if values.len() > 1 {
        let step = r.width() / (values.len() - 1) as f32;
        let points = values.iter().enumerate().map(|(i, v)| pos2(r.left() + i as f32 * step, y(*v))).collect();
        p.add(egui::Shape::line(points, egui::Stroke::new(1.5, look::faded(look::CYAN, 0.85))));
    }
}

/// A small button: its words faint in a thin box, cyan when pointed at or `on`.
fn chip(ui: &mut Ui, text: &str, on: bool) -> egui::Response {
    let g = ui.painter().layout_no_wrap(text.into(), look::read(0.66), SECOND);
    let (r, response) = ui.allocate_exact_size(vec2(g.size().x + 0.7 * UNIT, 1.15 * UNIT), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let hot = on || response.hovered();
    ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, look::faded(if hot { look::CYAN } else { look::LINE }, if hot { 0.9 } else { 0.35 })), egui::StrokeKind::Inside);
    ui.painter().galley(r.center() - g.size() / 2.0, g, if hot { look::CYAN } else { SECOND });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use DevLine::{Graph, Head, On, Row};

    #[test]
    fn what_has_no_room_is_left_out_by_what_it_is_worth() {
        let figure = |n: &'static str| Row(n, "1".into());
        let all = [Head("ON FOOT"), figure("Speed"), Head("WORLD"), figure("Clock"), Head("FRAMES"), Graph("Frames", "60".into(), vec![1.0], 16.7), figure("sky"), Head("TO COME BACK"), figure("Spot"), On(Do::Glow)];
        let names = |room: f32| {
            let name = |l: &&DevLine| match l {
                Head(n) | Row(n, _) | Graph(n, ..) => *n,
                On(_) => "on",
            };
            fitted(&all, room).iter().map(name).collect::<Vec<_>>()
        };
        assert_eq!(names(50.0), ["ON FOOT", "Speed", "WORLD", "Clock", "FRAMES", "Frames", "sky", "TO COME BACK", "Spot"]);
        assert_eq!(names(9.5), ["ON FOOT", "Speed", "WORLD", "Clock", "FRAMES", "Frames", "TO COME BACK", "Spot"]);
        assert_eq!(names(7.5), ["ON FOOT", "Speed", "WORLD", "Clock", "TO COME BACK", "Spot"]);
        assert_eq!(names(5.0), ["ON FOOT", "Speed", "TO COME BACK", "Spot"]);
        assert!(names(0.5).is_empty());
    }
}
