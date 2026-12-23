//! What came in: the commits merged, or what is new for a player, or what the sessions wrote on their board; beside them the branches that hold
//! finished work not merged yet.
use egui::{Rect, Ui, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use crate::parts::{Shape, columns, dropdown, heading, laid, none, row, say, scrolled, under};
use crate::view::View;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [66.0, 46.0], 2.4);
    let names = ["Merged into the game", "New for a player, in plain words", "What the sessions wrote"].map(String::from);
    let (menu, list) = under(left, 2.8);
    let was = shown.came;
    dropdown(ui, Rect::from_min_size(menu.min, vec2(24.0, 2.0) * UNIT), "came", &names, &mut shown.came);
    if was != shown.came {
        shown.commit = None;
    }
    let (rows, shape) = match shown.came {
        0 => (&v.commits, Shape { when: 8.2, end: 6.4, rows: 2 }),
        1 => (&v.news, Shape { when: 5.6, end: 0.0, rows: 3 }),
        _ => (&v.log, Shape { when: 5.6, end: 0.0, rows: 3 }),
    };
    scrolled(ui, list, names[shown.came.min(2)].as_str(), |ui| {
        if rows.is_empty() {
            none(ui, "Nothing yet.");
        }
        for (k, c) in rows.iter().enumerate() {
            if row(ui, c, shape, shown.commit == Some(k)).clicked() {
                shown.commit = (shown.commit != Some(k)).then_some(k);
            }
        }
    });
    let opened = shown.commit.and_then(|k| rows.get(k));
    let (top, below) = under(right, if opened.is_some() { right.height() / UNIT * 0.5 } else { right.height() / UNIT });
    let place = heading(ui, top, "On a branch, not merged yet");
    scrolled(ui, place, "branches", |ui| {
        if v.branches.is_empty() {
            none(ui, "Everything is merged.");
        }
        for b in &v.branches {
            row(ui, b, Shape { when: 7.4, end: 6.0, rows: 3 }, false);
        }
    });
    if let Some(c) = opened {
        let place = heading(ui, below, "In full");
        scrolled(ui, place, "whole", |ui| {
            let width = ui.available_width() - 0.8 * UNIT;
            let words = laid(ui.painter(), &c.whole, look::read(1.0), look::TEXT, width, 200);
            let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y), egui::Sense::hover());
            say(ui.painter(), at.min, words);
        });
    }
}
