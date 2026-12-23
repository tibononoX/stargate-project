//! The tokens the sessions use, over a time picked: how many were written, new to the model, read again; by the hour, by session, by model.
use egui::{Align2, Rect, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use super::past::{Curve, curve};
use crate::parts::{columns, dropdown, heading, laid, none, plaque, say, scrolled, under};
use crate::read::tokens::Spent;
use crate::view::past::OVER;
use crate::view::tokens::{Part, Stretch, Used, count};
use crate::view::{Tile, View};

const ROW: f32 = 2.5;
/// The columns of a table, from its right edge: what each is called, how far its end is, what it says.
type Column = (&'static str, f32, fn(&Part) -> String);
const ENDS: [Column; 5] = [
    ("Answers", 0.4, |p| p.spent.answers.to_string()),
    ("Read again", 5.8, |p| count(p.spent.again)),
    ("New", 12.6, |p| count(p.spent.new)),
    ("By helpers", 18.0, |p| share(p.helpers, p.spent.written)),
    ("Written", 24.0, |p| count(p.spent.written)),
];
const NAME: f32 = 14.4;

/// "12 %", nothing for none.
pub fn share(part: i64, of: i64) -> String {
    if part == 0 { "\u{2013}".into() } else { format!("{:.0} %", 100.0 * part as f64 / of.max(1) as f64) }
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let rest = heading(ui, r, "Tokens, every session of the project");
    let names = OVER.map(|o| o.1.to_string());
    dropdown(ui, Rect::from_min_size(pos2(r.right() - 18.0 * UNIT, r.top() - 0.3 * UNIT), vec2(18.0, 2.0) * UNIT), "tokens over", &names, &mut shown.used);
    let rest = under(rest, 0.9).1;
    let Some(u) = &v.spent else { return };
    let (place, rest) = under(rest, 7.0);
    for (t, r) in tiles(u).iter().zip(columns(place, [1.0; 4], 1.2)) {
        plaque(ui.painter(), r, t, false);
    }
    let (place, rest) = under(under(rest, 1.4).1, 13.6);
    let curves: [(&str, fn(&Spent) -> i64); 3] = [("Written", |s| s.written), ("New to the model", |s| s.new), ("Read again", |s| s.again)];
    for ((name, of), r) in curves.into_iter().zip(columns(place, [1.0; 3], 1.3)) {
        let most = nice(u.stretches.iter().map(|s| of(&s.spent)).max().unwrap_or(0));
        let part = |s: &Stretch| Some(of(&s.spent) as f32 / most as f32);
        if !u.stretches.is_empty() {
            curve(ui, r, &Curve { name, marks: [count(most), count(most / 2)], of: &part, hot: 2.0, says: |s| [s.when.clone(), s.tip.clone()] }, &u.stretches);
        }
    }
    let rest = under(rest, 1.6).1;
    for ((name, all), r) in [("By session", &u.sessions), ("By model", &u.models)].into_iter().zip(columns(rest, [1.0; 2], 3.4)) {
        table(ui, r, name, all);
    }
}

fn tiles(u: &Used) -> [Tile; 4] {
    let tile = |name, n: i64, under: String| Tile { name, figure: count(n), under, marked: false };
    let read = u.part.map_or(String::new(), |p| format!("the records read so far, {p} %"));
    let known = |words: String| if read.is_empty() { words } else { read.clone() };
    [
        tile("Written", u.all.written, known(format!("{} of it by helpers", share(u.helpers, u.all.written)))),
        tile("New to the model", u.all.new, known("what it had not read yet".into())),
        tile("Read again", u.all.again, known("kept from the answer before".into())),
        tile("Answers", u.all.answers, known(format!("{} written each", count(u.all.written / u.all.answers.max(1))))),
    ]
}
/// The round number a scale ends at.
fn nice(most: i64) -> i64 {
    let mut ten = 10;
    while ten * 10 <= most {
        ten *= 10;
    }
    [1, 2, 4, 6, 8, 10].map(|k| k * ten).into_iter().find(|n| *n >= most).unwrap_or(10 * ten)
}

fn table(ui: &mut Ui, r: Rect, name: &str, all: &[Part]) {
    let place = heading(ui, r, name);
    let p = ui.painter();
    for (word, far, _) in ENDS {
        p.text(pos2(place.right() - (far + 0.6) * UNIT, place.top()), Align2::RIGHT_TOP, word, look::read(0.9), look::SECOND);
    }
    let most = all.first().map_or(1, |s| s.spent.written.max(1));
    scrolled(ui, under(place, 1.7).1, name, |ui| {
        if all.is_empty() {
            none(ui, "None in that time.");
        }
        for one in all {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, ROW * UNIT), egui::Sense::hover());
            let (p, y) = (ui.painter(), r.center().y);
            p.hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
            let name = laid(p, &one.name, look::strong(1.0), look::TEXT, (NAME - 0.8) * UNIT, 1);
            say(p, pos2(r.left(), y - name.size().y / 2.0), name);
            let bars = [r.left() + NAME * UNIT, r.right() - (ENDS[4].1 + 4.6) * UNIT];
            let wide = (bars[1] - bars[0]).max(0.0) * one.spent.written as f32 / most as f32;
            p.rect_filled(Rect::from_min_size(pos2(bars[0], y - 0.3 * UNIT), vec2(wide.max(1.0), 0.6 * UNIT)), 0.0, look::LINE);
            for (k, (_, far, says)) in ENDS.iter().enumerate() {
                p.text(pos2(r.right() - far * UNIT, y), Align2::RIGHT_CENTER, says(one), look::read(1.0), if k == 4 { look::WHITE } else { look::TEXT });
            }
        }
    });
}
