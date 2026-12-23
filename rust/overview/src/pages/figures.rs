//! The figures measured: each beside what it was, beside what is aimed at; what jobs at the computer take; its disks and what is open on it.
use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use crate::parts::{Shape, bar, columns, heading, laid, lit, none, row, say, scrolled, under};
use crate::read::docs::Budget;
use crate::read::told::Figure;
use crate::view::View;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, _: &mut Shown) {
    let [left, middle, right] = columns(r, [40.0, 44.0, 32.0], 2.2);
    let place = heading(ui, left, "Measured: before, and now in Rust");
    scrolled(ui, place, "measured", |ui| {
        if v.figures.is_empty() {
            none(ui, "None told yet.");
        }
        for f in &v.figures {
            figure(ui, f);
        }
    });
    let place = heading(ui, middle, "What is aimed at");
    scrolled(ui, place, "budgets", |ui| {
        if v.budgets.is_empty() {
            none(ui, "The table could not be read.");
        }
        for b in &v.budgets {
            budget(ui, b);
        }
    });
    let (top, below) = under(right, right.height() / UNIT * 0.42);
    computer(ui, top, v);
    let place = heading(ui, below, "What a job at the computer takes");
    scrolled(ui, place, "jobs", |ui| {
        if v.jobs.is_empty() {
            none(ui, "None done yet.");
        }
        for j in &v.jobs {
            row(ui, j, Shape { when: 3.6, end: 5.6, rows: 2 }, false);
        }
    });
}

fn number(v: f64, unit: &str) -> String {
    let n = if v >= 1000.0 {
        let whole = format!("{v:.0}");
        let cut = whole.len() - 3;
        format!("{},{}", &whole[..cut], &whole[cut..])
    } else if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v}")
    };
    format!("{n} {unit}")
}

fn figure(ui: &mut Ui, f: &Figure) {
    let width = ui.available_width() - 0.8 * UNIT;
    let name = laid(ui.painter(), &f.name, look::strong(1.0), look::WHITE, width, 2);
    let bars = if f.was.is_some() { 2.7 } else { 1.4 };
    let (r, seen) = ui.allocate_exact_size(vec2(width, name.size().y + (bars + 0.8) * UNIT), Sense::hover());
    let p = ui.painter();
    let mut y = r.top() + 0.35 * UNIT;
    y += say(p, pos2(r.left(), y), name) + 0.1 * UNIT;
    let most = f.is.max(f.was.unwrap_or(0.0)).max(1e-9);
    let mut one = |v: f64, colour| {
        bar(p, Rect::from_min_size(pos2(r.left(), y + 0.35 * UNIT), vec2(width - 9.0 * UNIT, 0.6 * UNIT)), lit((v / most) as f32), colour);
        p.text(pos2(r.right(), y + 0.65 * UNIT), Align2::RIGHT_CENTER, number(v, &f.unit), look::strong(1.0), colour);
        y += 1.3 * UNIT;
    };
    if let Some(was) = f.was {
        one(was, look::BLUE);
    }
    one(f.is, look::GREEN);
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    if !f.note.is_empty() {
        seen.on_hover_text(&f.note);
    }
}

fn budget(ui: &mut Ui, b: &Budget) {
    let width = ui.available_width() - 0.8 * UNIT;
    let p = ui.painter();
    let half = (width - 2.0 * UNIT) * 0.58;
    let name = laid(p, &b.name, look::strong(1.0), look::WHITE, width, 1);
    let measured = laid(p, &b.measured, look::read(0.95), look::TEXT, half, 4);
    let aim = laid(p, &b.aim, look::read(0.95), look::GREEN, width - half - 1.2 * UNIT, 4);
    let high = name.size().y + measured.size().y.max(aim.size().y) + 0.8 * UNIT;
    let (r, seen) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
    let p = ui.painter();
    let y = r.top() + 0.35 * UNIT;
    let below = y + say(p, pos2(r.left(), y), name);
    say(p, pos2(r.left(), below), measured);
    say(p, pos2(r.left() + half + 1.2 * UNIT, below), aim);
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    seen.on_hover_ui(|ui| crate::parts::tip(ui, &format!("{}\n\nMeasured: {}\n\nAimed at: {}", b.name, b.measured, b.aim)));
}

fn computer(ui: &mut Ui, r: Rect, v: &View) {
    let place = heading(ui, r, "The computer");
    scrolled(ui, place, "computer", |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        for d in &v.machine.disks {
            let (r, _) = ui.allocate_exact_size(vec2(width, 3.0 * UNIT), Sense::hover());
            let p = ui.painter();
            p.text(r.min + vec2(0.0, 0.3 * UNIT), Align2::LEFT_TOP, format!("{}: used", d.name), look::read(1.0), look::TEXT);
            p.text(
                pos2(r.right(), r.top() + 0.3 * UNIT),
                Align2::RIGHT_TOP,
                format!("{} GB free of {}", d.free, d.whole),
                look::strong(1.0),
                if d.free < 30 { look::AMBER } else { look::WHITE },
            );
            let used = 1.0 - d.free as f32 / d.whole.max(1) as f32;
            bar(p, Rect::from_min_size(pos2(r.left(), r.top() + 1.8 * UNIT), vec2(width, 0.6 * UNIT)), lit(used), if d.free < 30 { look::AMBER } else { look::LINE });
        }
        ui.add_space(0.6 * UNIT);
        look::heading(ui, "Games and tools open");
        if v.machine.open.is_empty() {
            none(ui, "None.");
        }
        for o in &v.open {
            row(ui, o, Shape { when: 0.0, end: 0.0, rows: 1 }, false);
        }
    });
}
