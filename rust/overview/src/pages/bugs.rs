//! The Rust game's bugs, open or mended, and what was put off: a list by the menu, the one picked in full beside it.
use egui::{Rect, Sense, Stroke, Ui, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use crate::parts::{columns, dropdown, heading, laid, none, say, scrolled, square, under};
use crate::read::docs::{Bug, Mend};
use crate::read::record::At;
use crate::view::View;

/// A line of the list: the heading it stands under, its first words, all of it, when it was seen.
struct Item<'a> {
    under: &'a str,
    short: &'a str,
    text: &'a str,
    seen: &'a str,
    at: At,
}
fn bug(b: &Bug) -> Item<'_> {
    Item { under: &b.under, short: &b.short, text: &b.text, seen: &b.seen, at: if b.mend == Mend::Open { At::Now } else { At::Done } }
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let of = |m: Mend| v.bugs.iter().filter(move |b| b.mend == m);
    let names = [
        format!("Open: {}", of(Mend::Open).count()),
        format!("Mended, to confirm: {}", of(Mend::ToConfirm).count()),
        format!("Done: {}", of(Mend::Done).count()),
        format!("Put off: {}", v.later.len()),
    ];
    let [left, right] = columns(r, [64.0, 48.0], 2.4);
    let (menu, list) = under(left, 2.8);
    let was = shown.bugs;
    dropdown(ui, Rect::from_min_size(menu.min, vec2(20.0, 2.0) * UNIT), "bugs", &names, &mut shown.bugs);
    if was != shown.bugs {
        shown.bug = 0;
    }
    let items: Vec<Item> = match shown.bugs {
        0 => of(Mend::Open).map(bug).collect(),
        1 => of(Mend::ToConfirm).map(bug).collect(),
        2 => of(Mend::Done).map(bug).collect(),
        _ => v.later.iter().map(|l| Item { under: "", short: &l.name, text: &l.text, seen: "", at: At::Ahead }).collect(),
    };
    scrolled(ui, list, names[shown.bugs.min(3)].split(':').next().unwrap_or(""), |ui| {
        if items.is_empty() {
            none(ui, "None.");
        }
        let mut part = "";
        for (k, i) in items.iter().enumerate() {
            if i.under != part {
                part = i.under;
                ui.add_space(if k == 0 { 0.0 } else { 0.8 * UNIT });
                look::heading(ui, part);
            }
            if line(ui, i, k == shown.bug).clicked() {
                shown.bug = k;
            }
        }
    });
    if let Some(i) = items.get(shown.bug) {
        whole(ui, right, i);
    }
}

fn line(ui: &mut Ui, i: &Item, on: bool) -> egui::Response {
    let width = ui.available_width() - 0.6 * UNIT;
    let words = laid(ui.painter(), i.short, look::read(1.0), if on { look::WHITE } else { look::TEXT }, width - 2.0 * UNIT, 2);
    let (r, seen) = ui.allocate_exact_size(vec2(width, words.size().y + 0.7 * UNIT), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if on || seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, if on { 0.2 } else { 0.08 }));
    }
    square(p, r.min + vec2(0.8, 1.0) * UNIT, i.at);
    say(p, r.min + vec2(1.6, 0.35) * UNIT, words);
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    seen
}

fn whole(ui: &mut Ui, r: Rect, i: &Item) {
    ui.painter().vline(r.left() - 1.2 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.6)));
    let mut place = heading(ui, r, "In full");
    if !i.seen.is_empty() {
        let seen = laid(ui.painter(), i.seen, look::read(0.95), look::LIME, r.width(), 3);
        place.min.y += say(ui.painter(), place.min, seen) + 0.6 * UNIT;
    }
    scrolled(ui, place, i.short, |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        let words = laid(ui.painter(), i.text, look::read(1.05), look::TEXT, width, 400);
        let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y), Sense::hover());
        say(ui.painter(), at.min, words);
    });
}
